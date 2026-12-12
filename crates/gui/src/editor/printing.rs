//! master Print_Options_Dialog, Main_Window::print_cb and print preferences.
//! LGPL-3.0-only. Native picker/worker dispatch is separate from headless UI tests.
use super::*;
use polished_map_core::{
    BlocksetLayout, Events, Map, PrintError, PrintFont, PrintOptions, PrintStyle, PrintTextMask,
};
use polished_map_project::{PngExportTarget, PrintFonts, prepare_png_export, write_png_export};

#[cfg(test)]
mod tests;

/// Block sheets have their own layout and never inherit map overlays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct BlocksetPrint {
    pub(super) layout: BlocksetLayout,
    pub(super) grid: bool,
    pub(super) ids: bool,
}

pub(super) struct PrintForm {
    sheet: Option<BlocksetLayout>,
    options: PrintOptions,
    windows_buttons: bool,
    focus_export: bool,
    #[cfg(test)]
    bounds: Rect,
}

pub(super) enum Destination {
    ChooseFile,
    File(PngExportTarget),
    Clipboard,
}
pub(super) struct PrintJob {
    sheet: Option<BlocksetLayout>,
    filename: std::ffi::OsString,
    fonts: Option<std::sync::Arc<polished_map_project::NativeFonts>>,
    map: Map,
    graphics: MapGraphics,
    events: Option<Events>,
    options: PrintOptions,
    style: PrintStyle,
    destination: Destination,
}
pub(super) enum PrintOutput {
    Exported(PathBuf),
    Copied(egui::ColorImage),
}

impl PrintJob {
    fn run_with(
        self,
        rasterize: impl FnMut(PrintFont, &str) -> Result<PrintTextMask, PrintError>,
    ) -> Result<PrintOutput, String> {
        let image = if let Some(layout) = self.sheet {
            self.graphics
                .print_blockset(layout, self.options, self.style, rasterize)
                .map_err(|e| e.to_string())?
        } else {
            self.graphics
                .render_print(
                    &self.map,
                    self.events.as_ref(),
                    self.options,
                    self.style,
                    rasterize,
                )
                .map_err(|e| e.to_string())?
        };
        match self.destination {
            Destination::File(target) => {
                write_png_export(&target, &image).map_err(|e| e.to_string())?;
                Ok(PrintOutput::Exported(target.path().to_owned()))
            }
            Destination::Clipboard => Ok(PrintOutput::Copied(egui::ColorImage::from_rgb(
                [image.width as usize, image.height as usize],
                &image.pixels,
            ))),
            Destination::ChooseFile => Err("Print destination was not selected".into()),
        }
    }
}

pub(super) fn run(job: PrintJob) -> Result<PrintOutput, String> {
    let needs_fonts = job.options.ids
        || (job.options.events && job.events.as_ref().is_some_and(|e| !e.entries().is_empty()));
    let fonts = needs_fonts
        .then(|| match job.fonts.as_ref() {
            Some(fonts) => PrintFonts::from_native(fonts),
            None => PrintFonts::system(),
        })
        .transpose()
        .map_err(|e| e.to_string())?;
    job.run_with(|font, text| {
        fonts
            .as_ref()
            .ok_or_else(|| PrintError::Text("font adapter not initialized".into()))?
            .rasterize(font, text)
    })
}

fn export_file(
    title: &str,
    format: &str,
    extension: &str,
    filename: &std::ffi::OsStr,
) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter(format, &[extension])
        .set_file_name(filename.to_string_lossy())
        .save_file()
}

/// Native choosers confirm the selected file. Confirm again only if the
/// default extension changes the destination to another existing file.
fn approved_export(path: &std::path::Path, extension_added: bool, exists: bool) -> bool {
    !extension_added
        || !exists
        || rfd::MessageDialog::new()
            .set_title("Replace file?")
            .set_description(format!("{} already exists. Replace it?", path.display()))
            .set_level(rfd::MessageLevel::Warning)
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            == rfd::MessageDialogResult::Yes
}

#[cfg(not(test))]
pub(super) fn choose_export(filename: &std::ffi::OsStr) -> Result<Option<PngExportTarget>, String> {
    let Some(path) = export_file("Export PNG", "PNG image", "png", filename) else {
        return Ok(None);
    };
    let target = prepare_png_export(&path).map_err(|e| e.to_string())?;
    Ok(approved_export(target.path(), target.extension_added(), target.exists()).then_some(target))
}

impl Loaded {
    pub(super) fn export_tilemap(&self) -> Result<Option<PathBuf>, String> {
        let map = self.document.map();
        let bytes = if let Some(assets) = &self.attributed_assets {
            map.gbc_tilemap(assets.blocks.blockset())
        } else {
            map.tilemap(
                self.blockset
                    .as_ref()
                    .ok_or("No blockset loaded")?
                    .blockset(),
            )
        }
        .map_err(|e| e.to_string())?;
        let suggestion = self.document.path().with_extension("tilemap");
        let Some(path) = export_file(
            "Export Tilemap",
            "Tilemap",
            "tilemap",
            suggestion.file_name().unwrap_or_default(),
        ) else {
            return Ok(None);
        };
        let target =
            polished_map_project::prepare_tilemap_export(&path).map_err(|e| e.to_string())?;
        if !approved_export(target.path(), path.extension().is_none(), target.exists()) {
            return Ok(None);
        }
        polished_map_project::write_tilemap_export(&target, &bytes).map_err(|e| e.to_string())?;
        Ok(Some(target.path().to_owned()))
    }
}

impl Editor {
    pub(super) fn print_available(&self) -> bool {
        self.print_worker.is_none()
            && self.print_clipboard.is_none()
            && self.print_request.is_none()
            && self.print_form.is_none()
    }

    pub(super) fn prepare_print(&mut self) {
        self.open_print_options(None);
    }

    pub(super) fn prepare_blockset_print(&mut self) {
        if self
            .loaded
            .as_ref()
            .is_some_and(|l| l.blockset.is_some() || l.attributed_assets.is_some())
        {
            self.open_print_options(Some(self.blockset_print.layout));
        }
    }

    fn open_print_options(&mut self, sheet: Option<BlocksetLayout>) {
        if self.loaded.is_none() || !self.print_available() {
            return;
        }
        self.print_form = Some(PrintForm {
            sheet,
            options: if sheet.is_some() {
                PrintOptions {
                    grid: self.blockset_print.grid,
                    ids: self.blockset_print.ids,
                    ..Default::default()
                }
            } else {
                self.print_options
            },
            windows_buttons: cfg!(windows),
            focus_export: true,
            #[cfg(test)]
            bounds: Rect::NOTHING,
        });
    }

    fn queue_print(&mut self, destination: Destination, form: Option<&PrintForm>) {
        let sheet = form.and_then(|f| f.sheet);
        let Some(loaded) = &self.loaded else {
            return;
        };
        self.print_request = Some(PrintJob {
            sheet,
            filename: if sheet.is_some() {
                "metatileset.png".into()
            } else {
                loaded.print_filename()
            },
            fonts: self.native_fonts.clone(),
            map: loaded.document.map().clone(),
            graphics: loaded.graphics.clone(),
            events: loaded.events.as_ref().map(|d| d.script().events().clone()),
            options: form.map_or(self.print_options, |f| f.options),
            style: PrintStyle {
                hexadecimal_ids: self.hex,
                grid_rgb: [if self.dark { 38 } else { 85 }; 3],
            },
            destination,
        });
    }

    pub(super) fn print_dialog(&mut self, ctx: &egui::Context) {
        if let Some(message) = &self.print_success {
            if message_dialog::show(ctx, "print-success", message_dialog::Kind::Success, message) {
                self.print_success = None;
            }
            return;
        }
        let Some(mut form) = self.print_form.take() else {
            return;
        };
        let busy = self.print_request.is_some()
            || self.print_worker.is_some()
            || self.print_clipboard.is_some();
        let (mut export, mut copy, mut cancel) = (false, false, false);
        dialog_host::client(ctx, egui::Id::unique("print-options"), |ui| {
            if busy {
                ui.disable();
            }
            let blockset = form.sheet.is_some();
            dialog_host::heading(
                ui,
                if blockset {
                    "Print Blockset"
                } else {
                    "Print Options"
                },
            );
            let font = egui::TextStyle::Body.resolve(ui.style());
            let measure = |label: &str| {
                ui.painter()
                    .layout_no_wrap(label.into(), font.clone(), ui.visuals().text_color())
                    .size()
                    .x
                    .ceil()
            };
            // text_width(label,pad) adds pad on BOTH sides in master utils.cpp.
            let heading = measure("Show:") + 8.0;
            let labels = ["Grid", "IDs", "Priority", "Events", "Warp IDs"];
            let widths = labels.map(|label| measure(label) + 4.0 + 22.0);
            let width = if blockset {
                (measure("4 per row, wrapping after 16 rows") + 50.0).max(288.0)
            } else {
                (10.0 + heading + 4.0 + widths.iter().sum::<f32>() + 4.0 * 4.0 + 10.0).max(288.0)
            };
            let button_y = if blockset { 122.0 } else { 48.0 };
            let (area, _) =
                ui.allocate_exact_size(Vec2::new(width, button_y + 32.), Sense::hover());
            #[cfg(test)]
            {
                form.bounds = area;
            }
            let rect =
                |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
            ui.put(
                rect(10.0, 10.0, heading, 22.0),
                egui::Label::new(egui::RichText::new("Show:").font(font.clone())),
            );
            let mut x = 10.0 + heading + 4.0;
            for ((label, w), value) in labels
                .into_iter()
                .zip(widths)
                .zip([
                    &mut form.options.grid,
                    &mut form.options.ids,
                    &mut form.options.priority,
                    &mut form.options.events,
                    &mut form.options.warp_ids,
                ])
                .take(if blockset { 2 } else { 5 })
            {
                ui.put(
                    rect(x, 10.0, w, 22.0),
                    egui::Checkbox::new(value, egui::RichText::new(label).font(font.clone())),
                );
                x += w + 4.0;
            }
            if let Some(layout) = &mut form.sheet {
                for (i, (value, label)) in [
                    (BlocksetLayout::Sidebar, "4 per row"),
                    (BlocksetLayout::Wide, "16 per row"),
                    (BlocksetLayout::Wrapped, "4 per row, wrapping after 16 rows"),
                ]
                .into_iter()
                .enumerate()
                {
                    let row = rect(15., 40. + i as f32 * 24., width - 30., 22.);
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(row)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        |ui| ui.radio_value(layout, value, label),
                    );
                }
            }
            let (export_x, cancel_x) = if form.windows_buttons {
                (width - 278.0, width - 90.0)
            } else {
                (width - 90.0, width - 278.0)
            };
            let response = ui
                .put(
                    rect(export_x, button_y, 80.0, 22.0),
                    crate::editor::widgets::action_button("Export…"),
                )
                .on_hover_text("Export (Enter)");
            if form.focus_export {
                response.request_focus();
                form.focus_export = false;
            }
            export = response.clicked();
            copy = ui
                .put(
                    rect(width - 184.0, button_y, 80.0, 22.0),
                    crate::editor::widgets::action_button("Copy"),
                )
                .on_hover_text("Copy (Ctrl+C)")
                .clicked();
            cancel = ui
                .put(
                    rect(cancel_x, button_y, 80.0, 22.0),
                    crate::editor::widgets::action_button("Cancel"),
                )
                .on_hover_text("Cancel (Esc)")
                .clicked();
            cancel |= ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            copy |= ui.input_mut(shortcuts::consume_copy);
            export |= ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        });
        cancel &= !busy;
        copy &= !busy;
        export &= !busy;
        if cancel || export || copy {
            // The source stores all five values BEFORE checking cancellation.
            if let Some(layout) = form.sheet {
                self.blockset_print = BlocksetPrint {
                    layout,
                    grid: form.options.grid,
                    ids: form.options.ids,
                };
            } else {
                self.print_options = form.options;
            }
            if cancel {
                self.print_request = None;
                self.print_worker = None;
                if let Some(id) = self.print_clipboard.take() {
                    egui_winit::image_clipboard::cancel(ctx, egui::ViewportId::ROOT, id);
                }
            } else {
                self.queue_print(
                    if copy {
                        Destination::Clipboard
                    } else {
                        Destination::ChooseFile
                    },
                    Some(&form),
                );
                // Keep the native surface focused until Wayland has accepted the
                // asynchronous selection. Closing it first can clear seat focus.
                if copy {
                    self.print_form = Some(form);
                }
            }
        } else {
            self.print_form = Some(form);
        }
    }

    /// Native App adapter injects picker and worker; interaction tests can supply
    /// deterministic adapters without opening a chooser or touching the clipboard.
    pub(super) fn dispatch_print(
        &mut self,
        ctx: &egui::Context,
        choose: impl FnOnce(&std::ffi::OsStr) -> Result<Option<PngExportTarget>, String>,
        work: fn(PrintJob) -> Result<PrintOutput, String>,
    ) {
        let Some(mut job) = self.print_request.take() else {
            return;
        };
        if matches!(job.destination, Destination::ChooseFile) {
            match choose(&job.filename) {
                Ok(Some(target)) => job.destination = Destination::File(target),
                Ok(None) => return,
                Err(e) => {
                    self.error = Some(e);
                    return;
                }
            }
        }
        let (tx, rx) = mpsc::channel();
        let context = ctx.clone();
        match std::thread::Builder::new()
            .name("map-print".into())
            .spawn(move || {
                let _ = tx.send(work(job));
                context.request_repaint();
            }) {
            Ok(_) => {
                self.print_worker = Some(rx);
                self.status = "Printing…".into();
            }
            Err(e) => self.finish_print(Err(format!("Could not start Print worker: {e}"))),
        }
    }

    pub(super) fn poll_print(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.print_clipboard {
            if let Some(result) =
                egui_winit::image_clipboard::take_reply(ctx, egui::ViewportId::ROOT, id)
            {
                self.print_clipboard = None;
                self.finish_print(result.map(|()| "Copied to clipboard!".into()));
            }
            return;
        }
        let result = self
            .print_worker
            .as_ref()
            .and_then(|rx| match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Print worker stopped unexpectedly".into()))
                }
                Err(_) => None,
            });
        let Some(result) = result else {
            return;
        };
        self.print_worker = None;
        match result {
            Ok(PrintOutput::Copied(image)) => {
                match egui_winit::image_clipboard::request(ctx, egui::ViewportId::ROOT, image) {
                    Ok(id) => {
                        self.print_clipboard = Some(id);
                        self.status = "Copying image…".into();
                    }
                    Err(reason) => self.finish_print(Err(reason)),
                }
            }
            Ok(PrintOutput::Exported(path)) => self.finish_print(Ok(format!(
                "Printed {}!",
                path.file_name().unwrap_or_default().to_string_lossy()
            ))),
            Err(reason) => self.finish_print(Err(reason)),
        }
    }

    fn finish_print(&mut self, result: Result<String, String>) {
        self.print_form = None;
        match result {
            Ok(message) => {
                self.status = message.clone();
                self.print_success = Some(message);
            }
            Err(e) => {
                self.status = "Print failed".into();
                self.error = Some(e);
            }
        }
    }
}
