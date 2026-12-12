//! Shared Change Roof and Change Tileset dialog. The optional roof has a
//! synthetic first row. Tilesets may have a display label distinct from the file.
use super::*;
use polished_map_project::TilesetChoice;

pub(in crate::editor) enum Choices {
    Roof(Vec<String>),
    Tileset(Vec<TilesetChoice>),
}

struct Layout {
    id: &'static str,
    title: &'static str,
    label: &'static str,
    combo_id: &'static str,
    count: usize,
    height: f32,
    menu_height: f32,
}

impl Choices {
    fn layout(&self, ctx: &egui::Context, preview: &Preview) -> Layout {
        match self {
            Self::Roof(names) => Layout {
                id: "change-roof",
                title: "Change Roof",
                label: "Roof:",
                combo_id: "roof-choice",
                count: names.len() + 1,
                height: 300.0,
                menu_height: 220.0,
            },
            Self::Tileset(choices) => {
                let height = preview.tileset_client_height(ctx);
                Layout {
                    id: "change-tileset",
                    title: "Change Tileset",
                    label: "Tileset:",
                    combo_id: "tileset-choice",
                    count: choices.len(),
                    height,
                    menu_height: height - 44.0,
                }
            }
        }
    }

    fn name(&self, index: usize) -> Option<&str> {
        match self {
            Self::Roof(names) => index.checked_sub(1).map(|i| names[i].as_str()),
            Self::Tileset(choices) => Some(&choices[index].name),
        }
    }

    fn label(&self, index: usize) -> &str {
        match self {
            Self::Roof(_) => self.name(index).unwrap_or("(none)"),
            Self::Tileset(choices) => &choices[index].label,
        }
    }
}

pub(in crate::editor) struct Form {
    pub(in crate::editor) choices: Choices,
    pub(in crate::editor) selected: usize,
    pub(super) preview: Preview,
    pub(in crate::editor) windows_buttons: bool,
    #[cfg(test)]
    pub(in crate::editor) bounds: Rect,
}

enum Action {
    Pending,
    Accept,
    Cancel,
}

impl Form {
    pub(in crate::editor) fn new(choices: Choices, selected: usize) -> Self {
        Self {
            choices,
            selected,
            preview: Default::default(),
            windows_buttons: cfg!(windows),
            #[cfg(test)]
            bounds: Rect::NOTHING,
        }
    }

    fn name(&self) -> Option<&str> {
        self.choices.name(self.selected)
    }

    /// Keep the draft while choosing or after a failed application.
    /// The same selection drives preview and commit, including the empty roof.
    pub(in crate::editor) fn run(
        mut self,
        ctx: &egui::Context,
        editor: &mut Editor,
    ) -> Option<Self> {
        match self.show(ctx, editor) {
            Action::Cancel => return None,
            Action::Pending => return Some(self),
            Action::Accept => {}
        }
        let result = match &self.choices {
            Choices::Roof(_) => editor.change_loaded_roof(ctx, self.name()),
            Choices::Tileset(choices) => {
                editor.change_loaded_tileset(ctx, &choices[self.selected].name)
            }
        };
        if let Err(error) = result {
            editor.error = Some(error);
            Some(self)
        } else {
            None
        }
    }

    fn show(&mut self, ctx: &egui::Context, editor: &Editor) -> Action {
        let layout = self.choices.layout(ctx, &self.preview);
        let height = layout.height;
        let mut accept = false;
        let mut cancel = false;
        let choosing = egui::Popup::is_any_open(ctx);
        dialog_host::client(ctx, egui::Id::unique(layout.id), |ui| {
            dialog_host::heading(ui, layout.title);
            let (area, _) = ui.allocate_exact_size(Vec2::new(280.0, height), Sense::hover());
            #[cfg(test)]
            {
                self.bounds = area;
            }
            let rect =
                |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
            let font = egui::FontId::proportional(if self.windows_buttons { 12.0 } else { 13.0 });
            ui.style_mut().override_font_id = Some(font.clone());
            let width = |text: &str| {
                ui.painter()
                    .layout_no_wrap(text.into(), font.clone(), ui.visuals().text_color())
                    .size()
                    .x
                    .ceil()
            };
            let offset = 10.0 + width(layout.label) + 4.0;
            // Include button padding and arrow, and retain the right margin.
            let combo_width = ((0..layout.count)
                .map(|i| width(self.choices.label(i)))
                .fold(0.0, f32::max)
                + 12.0
                + 22.0)
                .min(area.width() - 10.0 - offset);
            map_options::label(ui, rect(11.0, 10.0, offset - 14.0, 22.0), layout.label);
            let current = self.choices.label(self.selected);
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rect(offset, 10.0, combo_width, 22.0)),
                |ui| {
                    ui.spacing_mut().interact_size.y = 22.0;
                    widgets::dropdown::combo(layout.combo_id)
                        .height(layout.menu_height)
                        .width(combo_width)
                        .truncate()
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            for i in 0..layout.count {
                                widgets::dropdown::value(
                                    ui,
                                    &mut self.selected,
                                    i,
                                    self.choices.label(i),
                                );
                            }
                        })
                        .response
                        .on_hover_text(current);
                },
            );
            let preview_area = rect(10.0, 44.0, 260.0, height - 90.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(preview_area), |ui| {
                ui.set_clip_rect(preview_area.intersect(ui.clip_rect()));
                let request = Request::new(
                    editor,
                    self.name(),
                    matches!(self.choices, Choices::Roof(_)),
                );
                self.preview.show(ui, request);
            });
            let (ok, no) = if self.windows_buttons {
                (96.0, 190.0)
            } else {
                (190.0, 96.0)
            };
            accept = ui
                .put(
                    rect(ok, height - 32.0, 80.0, 22.0),
                    widgets::action_button("OK"),
                )
                .clicked();
            cancel = ui
                .put(
                    rect(no, height - 32.0, 80.0, 22.0),
                    widgets::action_button("Cancel"),
                )
                .clicked();
            // Enter in the open dropdown selects an item, not the entire form.
            if !choosing && !egui::Popup::is_any_open(ctx) {
                accept |= ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                cancel |= ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            }
        });
        if cancel {
            Action::Cancel
        } else if accept {
            Action::Accept
        } else {
            Action::Pending
        }
    }
}
