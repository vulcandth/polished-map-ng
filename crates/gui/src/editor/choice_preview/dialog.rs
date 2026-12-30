//! Change Roof and Change Tileset dialogs.
//! The roof list starts with an option to remove the roof. A tileset label can differ from its
//! filename.
use super::*;
use polished_map_project::TilesetChoice;

const CLIENT_WIDTH: f32 = 280.0;
const SIDE_MARGIN: f32 = 10.0;
const PREVIEW_TOP: f32 = 44.0;
// Gap before actions, button height and bottom margin.
const PREVIEW_OVERHEAD: f32 = PREVIEW_TOP + 14.0 + 22.0 + 10.0;

pub(super) fn tileset_client_size(image: Vec2, screen_height: f32) -> Vec2 {
    // Reserve space for the heading, borders and native frame. On a short display,
    // keep the vertical scrollbar beside the sheet to prevent a horizontal scrollbar.
    let height = (image.y.max(256.0) + PREVIEW_OVERHEAD).min((screen_height - 96.0).max(180.0));
    let gutter = if image.y > height - PREVIEW_OVERHEAD {
        widgets::scrollbar::WIDTH
    } else {
        0.0
    };
    Vec2::new(
        CLIENT_WIDTH.max(image.x + 2.0 * SIDE_MARGIN + gutter),
        height,
    )
}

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
    size: Vec2,
    menu_height: f32,
}

impl Choices {
    fn layout(&self, ctx: &egui::Context, preview: &Preview, retained: Option<Vec2>) -> Layout {
        match self {
            Self::Roof(names) => Layout {
                id: "change-roof",
                title: "Change Roof",
                label: "Roof:",
                combo_id: "roof-choice",
                count: names.len() + 1,
                size: Vec2::new(CLIENT_WIDTH, 300.0),
                menu_height: 220.0,
            },
            Self::Tileset(choices) => {
                let screen_height = if ctx.embed_viewports() {
                    ctx.content_rect().height()
                } else {
                    ctx.input(|i| i.viewport().monitor_size)
                        .map_or(600.0, |s| s.y)
                };
                let size =
                    retained.unwrap_or_else(|| tileset_client_size(preview.size, screen_height));
                Layout {
                    id: "change-tileset",
                    title: "Change Tileset",
                    label: "Tileset:",
                    combo_id: "tileset-choice",
                    count: choices.len(),
                    size,
                    menu_height: size.y - PREVIEW_TOP,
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
    pub(in crate::editor) bounds: Rect,
}

use actions::Decision as Action;

impl Form {
    pub(in crate::editor) fn new(choices: Choices, selected: usize, loaded: &Loaded) -> Self {
        let preview = match choices {
            Choices::Tileset(_) => Preview::for_tileset(loaded),
            Choices::Roof(_) => Preview::default(),
        };
        Self {
            choices,
            selected,
            preview,
            windows_buttons: cfg!(windows),
            bounds: Rect::NOTHING,
        }
    }

    fn name(&self) -> Option<&str> {
        self.choices.name(self.selected)
    }

    /// Keep the draft until the change succeeds or the user cancels.
    /// Preview and OK use the same selection, even when there is no roof.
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

    // An asynchronous preview can change the height between pointer events.
    // Paint it now, but keep the last button and menu positions during interaction.
    fn retained_size(&self, ctx: &egui::Context) -> Option<Vec2> {
        if !self.bounds.is_positive() {
            return None;
        }
        let active = egui::Popup::is_any_open(ctx)
            || ctx.input(|i| {
                i.pointer.any_down()
                    || i.pointer.any_released()
                    || i.pointer.hover_pos().is_some_and(|pos| {
                        actions::row::<2>(self.bounds, self.windows_buttons)
                            .iter()
                            .any(|button| button.contains(pos))
                    })
            });
        active.then(|| self.bounds.size())
    }

    fn show(&mut self, ctx: &egui::Context, editor: &Editor) -> Action {
        self.preview.poll(ctx);
        let layout = self
            .choices
            .layout(ctx, &self.preview, self.retained_size(ctx));
        dialog_host::confirm(ctx, egui::Id::unique(layout.id), |ui| {
            dialog_host::heading(ui, layout.title);
            let (area, _) = ui.allocate_exact_size(layout.size, Sense::hover());
            self.bounds = area;
            let rect =
                |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
            let font = crate::editor::fonts::ui_font(self.windows_buttons);
            ui.style_mut().override_font_id = Some(font.clone());
            let width = |text: &str| crate::editor::fonts::width(ui, &font, text);
            let offset = SIDE_MARGIN + width(layout.label) + 4.0;
            // Include the button padding and arrow in the width. Keep the right margin.
            let combo_width = ((0..layout.count)
                .map(|i| width(self.choices.label(i)))
                .fold(0.0, f32::max)
                + 12.0
                + 22.0)
                .min(area.width() - SIDE_MARGIN - offset);
            widgets::label(ui, rect(11.0, 10.0, offset - 14.0, 22.0), layout.label);
            let current = self.choices.label(self.selected);
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rect(offset, 10.0, combo_width, 22.0)),
                |ui| {
                    ui.spacing_mut().interact_size.y = 22.0;
                    widgets::dropdown::combo(
                        ui,
                        layout.combo_id,
                        current,
                        combo_width,
                        Some(layout.menu_height),
                        |ui| {
                            for i in 0..layout.count {
                                widgets::dropdown::value(
                                    ui,
                                    &mut self.selected,
                                    i,
                                    self.choices.label(i),
                                );
                            }
                        },
                    )
                    .on_hover_text(current);
                },
            );
            let preview_area = rect(
                SIDE_MARGIN,
                PREVIEW_TOP,
                layout.size.x - 2.0 * SIDE_MARGIN,
                layout.size.y - PREVIEW_OVERHEAD,
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(preview_area), |ui| {
                ui.set_clip_rect(preview_area.intersect(ui.clip_rect()));
                let request = Request::new(
                    editor,
                    self.name(),
                    matches!(self.choices, Choices::Roof(_)),
                );
                self.preview.show(ui, request);
            });
            actions::confirm(ui, area, self.windows_buttons)
        })
    }
}
