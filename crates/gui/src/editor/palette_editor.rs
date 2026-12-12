//! master palette-window.cpp and Main_Window palette callbacks. LGPL-3.0-only.
//! Swatch transfers and borders follow Color_Button in master map-buttons.cpp.
//! Text-measured offsets preserve the original 20px colors and 21px grid pitch.
use super::*;
use documents::{PaletteDocument, PaletteRef};
use polished_map_core::{ColorSlot, PaletteCommand, PaletteSet};
use polished_map_project::{SaveTarget, prepare_palette_export};

const NAMES: [&str; 9] = [
    "GRAY",
    "RED",
    "GREEN",
    "WATER",
    "YELLOW",
    "BROWN",
    "ROOF",
    "TEXT",
    "MONOCHROME",
];
const HUES: [u8; 4] = [0, 2, 1, 3];
const SET_NAMES: [&str; 6] = ["Morn", "Day", "Night", "Dark", "Indoor", "Custom"];

pub(super) struct PaletteForm {
    pub(super) draft: PaletteDocument,
    monochrome: bool,
    selected: ColorSlot,
    hex: String,
    packed: String,
    defaults: [[default_value::DefaultValue<u8>; 2]; 3],
    clipboard: Option<(ColorSlot, [u8; 3])>,
    drag: Option<ColorSlot>,
    drag_press: Option<(ColorSlot, Pos2)>,
    paste_handled: bool,
    swap_held: bool,
    pub(super) windows_buttons: bool,
    #[cfg(test)]
    pub(super) bounds: Rect,
    #[cfg(test)]
    pub(super) client_bounds: Rect,
}
impl PaletteForm {
    fn select(&mut self, slot: ColorSlot) {
        self.selected = slot;
        let rgb = self.draft.color(slot).expect("validated color button");
        self.defaults = rgb.map(|c| {
            [
                default_value::DefaultValue::new(c / 8),
                default_value::DefaultValue::slider(c / 8),
            ]
        });
        self.refresh_hex();
    }
    fn refresh_hex(&mut self) {
        let [r, g, b] = self
            .draft
            .color(self.selected)
            .expect("validated color button");
        self.packed = format!("{:04X}", polished_map_core::pack_rgb555([r, g, b]));
        self.hex = format!("{r:02X}{g:02X}{b:02X}");
    }
    fn apply(&mut self, command: PaletteCommand) -> Result<(), String> {
        self.draft
            .apply_batch(&[command])
            .map_err(|e| e.to_string())?;
        // Channel/hex/native-chooser edits preserve the values captured when
        // the swatch was selected. Clipboard and drag operations reselect below.
        self.refresh_hex();
        Ok(())
    }
    fn copy(&mut self) {
        self.clipboard = Some((
            self.selected,
            self.draft
                .copy_color(self.selected)
                .expect("validated color button"),
        ));
    }
    fn paste(&mut self) -> Result<(), String> {
        if let Some((_, rgb)) = self.clipboard {
            self.apply(PaletteCommand::SetRgb {
                slot: self.selected,
                rgb,
            })?;
            self.select(self.selected);
        }
        Ok(())
    }
    fn swap(&mut self) -> Result<(), String> {
        if let Some((source, _)) = self.clipboard {
            self.apply(PaletteCommand::Swap {
                a: source,
                b: self.selected,
            })?;
            self.select(self.selected);
        }
        Ok(())
    }
    fn shortcuts(&mut self, ctx: &egui::Context) -> Result<(), String> {
        // Text fields retain their own copy/paste behavior; swatch shortcuts apply
        // when no text editor owns keyboard input. Key-up covers an empty OS clipboard.
        if ctx.egui_wants_keyboard_input() {
            return Ok(());
        }
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                egui::Event::Copy => self.copy(),
                egui::Event::Paste(_) | egui::Event::PasteImage(_) => {
                    self.paste()?;
                    self.paste_handled = true;
                }
                egui::Event::Cut if !self.swap_held => {
                    self.swap()?;
                    self.swap_held = true;
                }
                egui::Event::Key {
                    key: egui::Key::X,
                    pressed: false,
                    ..
                } => self.swap_held = false,
                egui::Event::Key {
                    key: egui::Key::V,
                    pressed: false,
                    modifiers,
                    ..
                } => {
                    if modifiers.command && !self.paste_handled {
                        self.paste()?;
                    }
                    self.paste_handled = false;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl Editor {
    #[cfg(windows)]
    pub(super) fn choose_palette_color(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let Some(slot) = self.native_color_request.take() else {
            return;
        };
        let Some(form) = &mut self.palette_form else {
            return;
        };
        let rgb = form.draft.color(slot).expect("validated color button");
        let result = egui_winit::modal_windows::with_window(
            ctx,
            dialog_host::main_id("palette"),
            |window| self.native_color_picker.choose(window, rgb),
        )
        .unwrap_or_else(|| self.native_color_picker.choose(frame, rgb));
        match result {
            Ok(Some(rgb)) => {
                if let Err(e) = form.apply(PaletteCommand::SetRgb { slot, rgb }) {
                    self.error = Some(e);
                }
            }
            Ok(None) => {}
            Err(e) => self.error = Some(e),
        }
    }
    pub(super) fn palette_document(&self) -> PaletteRef<'_> {
        self.loaded
            .as_ref()
            .and_then(Loaded::palette_view)
            .unwrap_or_else(|| self.unloaded_palettes.view())
    }
    pub(super) fn palette_monochrome(&self) -> bool {
        if matches!(self.palette_document(), PaletteRef::Attributed(_)) {
            return false;
        }
        self.loaded
            .as_ref()
            .and_then(|l| l.tileset.as_ref())
            .map_or(self.monochrome, |t| t.monochrome())
    }
    pub(super) fn prepare_palettes(&mut self) {
        let draft = self.palette_document().to_owned();
        let monochrome = self.palette_monochrome();
        let selected = ColorSlot {
            set: draft.selected(),
            palette: if monochrome { 8 } else { 0 },
            hue: 0,
        };
        let mut form = PaletteForm {
            draft,
            monochrome,
            selected,
            hex: String::new(),
            packed: String::new(),
            defaults: std::array::from_fn(|_| {
                std::array::from_fn(|_| default_value::DefaultValue::new(0))
            }),
            clipboard: None,
            drag: None,
            drag_press: None,
            paste_handled: false,
            swap_held: false,
            windows_buttons: cfg!(target_os = "windows"),
            #[cfg(test)]
            bounds: Rect::NOTHING,
            #[cfg(test)]
            client_bounds: Rect::NOTHING,
        };
        form.select(selected);
        self.palette_form = Some(form);
    }
    pub(super) fn commit_palettes(
        &mut self,
        ctx: &egui::Context,
        palettes: impl Into<PaletteDocument>,
    ) -> Result<(), String> {
        let palettes = palettes.into();
        if !matches!(
            (self.storage(), &palettes),
            (documents::Storage::Classic, PaletteDocument::Classic(_))
                | (
                    documents::Storage::Attributed,
                    PaletteDocument::Attributed(_)
                )
        ) {
            return Err("Palette session belongs to the other editor profile".into());
        }
        if let Some(assets) = self
            .loaded
            .as_mut()
            .and_then(|l| l.attributed_assets.as_mut())
        {
            let PaletteDocument::Attributed(palettes) = palettes else {
                return Err("Cannot apply master palettes to plusplus assets".into());
            };
            let graphics = assets.graphics(&palettes);
            let textures = documents::block_textures(ctx, &graphics)?;
            assets.palettes = palettes;
            self.loaded.as_mut().unwrap().graphics = graphics;
            self.textures = textures;
            return Ok(());
        }
        if let Some(loaded) = &mut self.loaded
            && let Some(tileset) = &loaded.tileset
        {
            let PaletteDocument::Classic(palettes) = palettes else {
                return Err("Cannot apply plusplus palettes to master assets".into());
            };
            let mut draft = tileset.clone();
            *draft.palettes_mut() = palettes;
            let blocks = loaded
                .blockset
                .as_ref()
                .ok_or("Block definitions are unavailable")?;
            let graphics = draft
                .graphics(blocks.blockset())
                .map_err(|e| e.to_string())?;
            let graphics: MapGraphics = graphics.into();
            let textures = documents::block_textures(ctx, &graphics)?;
            loaded.tileset = Some(draft);
            loaded.graphics = graphics;
            self.textures = textures;
        } else {
            self.unloaded_palettes = palettes;
        }
        Ok(())
    }
    pub(super) fn load_palette_path(
        &mut self,
        ctx: &egui::Context,
        path: &std::path::Path,
    ) -> Result<(), String> {
        let mut draft = self.palette_document().to_owned();
        draft.load(path).map_err(|e| e.to_string())?;
        self.commit_palettes(ctx, draft)?;
        self.status = format!("Loaded palettes from {}", path.display());
        Ok(())
    }
    pub(super) fn request_palette_load(&mut self, ctx: &egui::Context, path: PathBuf) {
        if self.palette_document().is_modified() {
            self.pending_palette_load = Some(path);
        } else if let Err(e) = self.load_palette_path(ctx, &path) {
            self.error = Some(e);
        }
    }
    pub(super) fn choose_palettes(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("RGB palettes", &["pal"])
            .pick_file()
        {
            self.request_palette_load(ctx, path);
        }
    }
    pub(super) fn palette_load_dialog(&mut self, ctx: &egui::Context) {
        let Some(path) = self.pending_palette_load.as_ref() else {
            return;
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let message = format!("The palettes have been edited!\n\nLoad {name} anyway?");
        let (load, cancel) = message_dialog::confirm(
            ctx,
            "replace-palettes",
            &message,
            self.discard_windows_buttons,
            ["Load", "Cancel"],
        );
        if load {
            let path = self.pending_palette_load.take().unwrap();
            if let Err(e) = self.load_palette_path(ctx, &path) {
                self.error = Some(e);
            }
        } else if cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.pending_palette_load = None;
        }
    }
    pub(super) fn write_palette_target(
        &mut self,
        target: &SaveTarget,
        mono: bool,
    ) -> Result<(), String> {
        if let Some(assets) = self
            .loaded
            .as_mut()
            .and_then(|l| l.attributed_assets.as_mut())
        {
            assets.palettes.export(target).map_err(|e| e.to_string())?;
        } else if let Some(tiles) = self.loaded.as_mut().and_then(|l| l.tileset.as_mut()) {
            tiles
                .palettes_mut()
                .export(target, mono)
                .map_err(|e| e.to_string())?;
        } else {
            self.unloaded_palettes
                .export(target, mono)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub(super) fn export_palette_target(&mut self, target: &SaveTarget) -> Result<(), String> {
        self.write_palette_target(target, self.palette_monochrome())?;
        self.status = format!("Exported palettes to {}", target.path().display());
        self.save_ui.messages.push_back(save_feedback::Message {
            text: format!("Exported {}!", save_feedback::basename(target.path())),
            acknowledge_meta128: false,
        });
        Ok(())
    }
    pub(super) fn export_palettes(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("RGB palettes", &["pal"])
            .set_file_name("palettes.pal")
            .save_file()
        {
            let result = prepare_palette_export(&path)
                .map_err(|e| e.to_string())
                .and_then(|target| self.export_palette_target(&target));
            if let Err(e) = result {
                self.error = Some(e);
            }
        }
    }
    pub(super) fn palette_set_toolbar(&mut self, ui: &mut egui::Ui) {
        // Main_Window::initialize and utils.cpp::text_width(s, 3): six
        // points of text padding, 24 extra for the dropdown, then four-space.
        // Toolbar::draw centers the 22-point dropdown in its 24-point row.
        let font = egui::FontId::proportional(13.0);
        let text_width = |text: &str| {
            ui.painter()
                .layout_no_wrap(text.into(), font.clone(), ui.visuals().text_color())
                .size()
                .x
        };
        let label_width = text_width("Palettes:") + 6.0;
        let dropdown_width = text_width("Custom") + 6.0 + 24.0;
        let (label, response) =
            ui.allocate_exact_size(Vec2::new(label_width, 24.0), Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), "Palettes:")
        });
        ui.painter().text(
            Pos2::new(label.left() + 3.0, label.center().y),
            egui::Align2::LEFT_CENTER,
            "Palettes:",
            font.clone(),
            ui.visuals().text_color(),
        );
        let selected = self.palette_document().selected();
        let name = SET_NAMES[selected as usize];
        let response = ui
            .scope(|ui| {
                ui.style_mut().override_font_id = Some(font.clone());
                ui.spacing_mut().interact_size.y = 22.0;
                ui.spacing_mut().button_padding = Vec2::splat(3.0);
                ui.spacing_mut().icon_width = 16.0;
                ui.spacing_mut().item_spacing.x = 3.0;
                crate::editor::widgets::dropdown::combo("map-palette-set")
                    .width(dropdown_width)
                    .selected_text(egui::RichText::new(name).font(font))
                    .show_ui(ui, |ui| {
                        self.palette_set_menu(&mut menu_popup::Menu::Window(ui), false)
                    })
                    .response
            })
            .inner;
        response.widget_info(|| {
            let mut info =
                egui::WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), "Map palette set");
            info.current_text_value = Some(name.into());
            info
        });
        ui.add_space(4.0);
    }
    pub(super) fn palette_set_menu(&mut self, ui: &mut menu_popup::Menu<'_>, source_menu: bool) {
        let selected = self.palette_document().selected();
        for (set, name) in PaletteSet::ALL.into_iter().zip(SET_NAMES) {
            let clicked = match ui {
                menu_popup::Menu::Window(window) if !source_menu => {
                    widgets::dropdown::label(window, selected == set, name).clicked()
                }
                _ => ui.radio(selected == set, name),
            };
            if clicked {
                let mut draft = self.palette_document().to_owned();
                draft.select(set);
                if let Err(e) = self.commit_palettes(ui.ctx(), draft) {
                    self.error = Some(e);
                } else if self.application.is_ng() {
                    self.preferred_palette = Some(set);
                }
                ui.close();
            }
        }
    }
    pub(super) fn palette_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut form) = self.palette_form.take() else {
            return;
        };
        if !self.drag_and_drop {
            form.drag = None;
        }
        if let Err(e) = form.shortcuts(ctx) {
            self.error = Some(e);
        }
        let mut command = None;
        let mut accept = false;
        let mut cancel = false;
        let mut hex_enter = false;
        let _modal = dialog_host::client(ctx, egui::Id::unique("edit-palettes"), |ui| {
            dialog_host::heading(ui, "Edit Current Palettes");
            let font = egui::TextStyle::Body.resolve(ui.style());
            let text = ui.visuals().text_color();
            let measure = |s: &str, pad: f32, font: egui::FontId| {
                ui.painter().layout_no_wrap(s.into(), font, text).size().x + pad * 2.0
            };
            let off = if form.monochrome {
                measure("MONOCHROME:", 2.0, font.clone())
            } else {
                measure("YELLOW:", 2.0, font.clone()).max(measure("BROWN:", 2.0, font.clone()))
            };
            let (width, height, ox, oy, ss, bx, by) = if form.monochrome {
                (
                    107.0 + off,
                    if self.application.is_ng() {
                        208.0
                    } else {
                        192.0
                    },
                    10.0,
                    44.0,
                    81.0 + off,
                    off - 77.0,
                    if self.application.is_ng() {
                        176.0
                    } else {
                        160.0
                    },
                )
            } else {
                (
                    295.0 + off,
                    191.0,
                    107.0 + off,
                    10.0,
                    172.0,
                    111.0 + off,
                    159.0,
                )
            };
            let wo = measure("R:", 2.0, font.clone())
                .max(measure("G:", 2.0, font.clone()))
                .max(measure("B:", 2.0, font.clone()));
            let ww = measure("99", 2.0, font.clone()) + 22.0;
            let packed_width = measure("Game Boy: $", 3.0, font.clone());
            let hw = measure("Hex: #", 2.0, font.clone());
            let hex_width = measure("AAAAAA", 4.0, egui::FontId::monospace(13.0)).max(measure(
                "FFFFFF",
                4.0,
                egui::FontId::monospace(13.0),
            ));
            let (area, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
            #[cfg(test)]
            {
                form.client_bounds = area;
            }
            let rect =
                |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
            ui.painter().rect_filled(
                rect(
                    10.0 + off,
                    10.0,
                    87.0,
                    if form.monochrome { 24.0 } else { 171.0 },
                ),
                0.0,
                if ui.visuals().dark_mode {
                    ui.visuals().widgets.inactive.bg_fill
                } else {
                    // The light control fill vanishes between pale colors.
                    Color32::from_gray(112)
                },
            );
            let cells: Vec<_> = (0..if form.monochrome { 1 } else { 8 })
                .flat_map(|row| {
                    HUES.into_iter()
                        .enumerate()
                        .map(move |(col, hue)| (row, col, hue))
                })
                .map(|(row, col, hue)| {
                    (
                        ColorSlot {
                            set: form.draft.selected(),
                            palette: if form.monochrome { 8 } else { row },
                            hue,
                        },
                        rect(
                            12.0 + off + col as f32 * 21.0,
                            12.0 + f32::from(row) * 21.0,
                            20.0,
                            20.0,
                        ),
                    )
                })
                .collect();
            let drops = asset_drag::transfers(
                ui,
                self.drag_and_drop,
                &mut form.drag_press,
                &mut form.drag,
                |pos| {
                    cells
                        .iter()
                        .find(|(_, rect)| {
                            rect.contains(pos) && pos.x < rect.right() && pos.y < rect.bottom()
                        })
                        .map(|(slot, _)| *slot)
                },
            );
            for asset_drag::Transfer { from, to, copy } in drops {
                if from == to {
                    form.select(to);
                    continue;
                }
                let transfer = if copy {
                    // Source Color_Button copies live RGB8, not clipboard RGB5.
                    PaletteCommand::SetRgb {
                        slot: to,
                        rgb: form.draft.color(from).expect("validated drag source"),
                    }
                } else {
                    PaletteCommand::Swap { a: from, b: to }
                };
                match form.apply(transfer) {
                    Ok(()) => form.select(to),
                    Err(error) => self.error = Some(error),
                }
            }
            for row in 0..if form.monochrome { 1 } else { 8 } {
                let palette = if form.monochrome { 8 } else { row };
                ui.painter().text(
                    area.min + Vec2::new(8.0 + off, 22.0 + 21.0 * f32::from(row)),
                    egui::Align2::RIGHT_CENTER,
                    format!("{}:", NAMES[usize::from(palette)]),
                    font.clone(),
                    text,
                );
                for (col, hue) in HUES.into_iter().enumerate() {
                    let slot = ColorSlot {
                        set: form.draft.selected(),
                        palette,
                        hue,
                    };
                    let rgb = form.draft.color(slot).unwrap();
                    let r = rect(
                        12.0 + off + col as f32 * 21.0,
                        12.0 + f32::from(row) * 21.0,
                        20.0,
                        20.0,
                    );
                    let response = ui.put(
                        r,
                        egui::Button::new("")
                            .sense(Sense::click_and_drag())
                            .stroke(egui::Stroke::NONE)
                            .fill(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
                            .corner_radius(0.0),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            true,
                            format!("{} color {}", NAMES[usize::from(palette)], col + 1),
                        )
                    });
                    if slot == form.selected
                        || form
                            .drag
                            .is_some_and(|from| from == slot || response.contains_pointer())
                    {
                        super::block_editor::selection_border(ui, r);
                    }
                    if response.clicked() {
                        form.select(slot);
                    }
                }
            }
            let rgb = form.draft.color(form.selected).unwrap();
            for (channel, name) in ["R", "G", "B"].into_iter().enumerate() {
                let y = oy + channel as f32 * 26.0;
                ui.painter().text(
                    area.min + Vec2::new(ox + wo - 3.0, y + 11.0),
                    egui::Align2::RIGHT_CENTER,
                    format!("{name}:"),
                    font.clone(),
                    text,
                );
                let mut value = rgb[channel] / 8;
                let input = numeric_input::IntegerInput::new(&mut value, 0..=31);
                let spin = ui.put(
                    rect(ox + wo, y, ww, 22.0),
                    if self.hex { input.hex() } else { input },
                );
                spin.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::SpinButton,
                        true,
                        format!("{name} channel"),
                    )
                });
                let slider = ui.put(
                    rect(ox + wo + ww + 6.0, y, ss - wo - ww, 22.0),
                    nice_slider::NiceSlider(&mut value),
                );
                slider.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Slider, true, format!("{name} slider"))
                });
                let reset_spin = form.defaults[channel][0].restore(ui, &spin, &mut value);
                let reset_slider = form.defaults[channel][1].restore(ui, &slider, &mut value);
                if spin.changed() || slider.changed() || reset_spin || reset_slider {
                    command = Some(PaletteCommand::Channel {
                        slot: form.selected,
                        channel: channel as u8,
                        value,
                    });
                }
            }
            ui.painter().text(
                area.min + Vec2::new(ox + hw - 3.0, oy + 89.0),
                egui::Align2::RIGHT_CENTER,
                "Hex: #",
                font.clone(),
                text,
            );
            let hex = ui.put(
                rect(ox + hw, oy + 78.0, hex_width, 22.0),
                egui::TextEdit::singleline(&mut form.hex)
                    .align(egui::Align2::LEFT_CENTER)
                    .char_limit(6)
                    .font(egui::TextStyle::Monospace),
            );
            hex.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Hex color"));
            if hex.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                hex_enter = true;
                command = Some(PaletteCommand::Hex {
                    slot: form.selected,
                    value: form.hex.clone(),
                });
            }
            if self.application.is_ng() {
                ui.painter().text(
                    area.min + Vec2::new(ox, oy + 115.0),
                    egui::Align2::LEFT_CENTER,
                    "Game Boy: $",
                    font.clone(),
                    text,
                );
                let field = ui.put(
                    rect(ox + packed_width, oy + 104.0, hex_width, 22.0),
                    egui::TextEdit::singleline(&mut form.packed)
                        .align(egui::Align2::LEFT_CENTER)
                        .font(egui::TextStyle::Monospace)
                        .char_limit(8),
                );
                field.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Packed Game Boy color")
                });
                let expected = format!("{:04X}", polished_map_core::pack_rgb555(rgb));
                let dirty = form.packed != expected;
                if field.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                    hex_enter = true;
                }
                if dirty
                    && field.lost_focus()
                    && command.is_none()
                    && !ctx.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    let digits = form.packed.trim().trim_start_matches('$');
                    if let Some(rgb) = (digits.len() == 4
                        && digits.bytes().all(|b| b.is_ascii_hexdigit()))
                    .then(|| u16::from_str_radix(digits, 16).ok())
                    .flatten()
                    .and_then(polished_map_core::unpack_rgb555)
                    {
                        command = Some(PaletteCommand::SetRgb {
                            slot: form.selected,
                            rgb,
                        });
                    } else {
                        form.packed = expected;
                        self.error =
                            Some("Enter a four-digit Game Boy color from $0000 to $7FFF.".into());
                    }
                }
            }
            let sample = rect(ox + hw + hex_width + 4.0, oy + 78.0, 22.0, 22.0);
            let preview = ui.put(sample, egui::Button::new("").frame(false));
            // Keep a contrasting edge even for pure white or black samples.
            for (inset, color) in [
                (0.0, Color32::BLACK),
                (1.0, Color32::WHITE),
                (2.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2])),
            ] {
                ui.painter().rect_filled(sample.shrink(inset), 0.0, color);
            }
            preview.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, "Color preview")
            });
            if preview.clicked() {
                #[cfg(windows)]
                {
                    self.native_color_request = Some(form.selected);
                }
                #[cfg(not(windows))]
                form.refresh_hex();
            }
            let (ok, no) = if form.windows_buttons {
                (bx, bx + 94.0)
            } else {
                (bx + 94.0, bx)
            };
            accept = ui
                .put(
                    rect(ok, by, 80.0, 22.0),
                    crate::editor::widgets::action_button("OK"),
                )
                .clicked();
            cancel = ui
                .put(
                    rect(no, by, 80.0, 22.0),
                    crate::editor::widgets::action_button("Cancel"),
                )
                .clicked();
        });
        #[cfg(test)]
        {
            form.bounds = _modal.response.rect;
        }
        if !hex_enter && !ctx.egui_wants_keyboard_input() {
            accept |= ctx.input(|i| i.key_pressed(egui::Key::Enter));
        }
        cancel |= ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if let Some(command) = command
            && let Err(e) = form.apply(command)
        {
            self.error = Some(e);
            accept = false;
        }
        if accept && !cancel {
            if self.application.is_ng() && self.palette_document().same_colors(form.draft.view()) {
                return;
            }
            form.draft.mark_modified();
            match self.commit_palettes(ctx, form.draft.clone()) {
                Ok(()) => {
                    self.status =
                        "Palettes edited; use Export Palettes to write a palette file".into()
                }
                Err(e) => {
                    self.error = Some(e);
                    self.palette_form = Some(form);
                }
            }
        } else if !cancel {
            self.palette_form = Some(form);
        }
    }
}
