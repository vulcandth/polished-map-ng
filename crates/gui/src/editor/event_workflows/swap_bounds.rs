//! Edit the static rectangles in the active map script. A form can change several rows in one step.
use super::*;
use polished_map_project::palette_swaps::PaletteArea;

mod canvas;
pub(super) use canvas::{Drag, Overlay};

struct Row {
    values: [u8; 4],
    defaults: [default_value::DefaultValue<u8>; 4],
    label: String,
    description: String,
}

pub(super) struct Form {
    rows: Vec<Row>,
    selected: Option<usize>,
    first: bool,
}

fn description(area: &PaletteArea) -> String {
    let [outside, inside] = area.operands();
    format!(
        "Line: {}\nOutside: {outside}\nInside: {inside}",
        area.line()
    )
}

impl Editor {
    pub(in crate::editor) fn open_swap_bounds(&mut self, selected: Option<usize>) {
        let Some(areas) = self.loaded.as_ref().and_then(Loaded::editable_swaps) else {
            return;
        };
        self.event_ui.cancel_drag();
        self.event_ui.swap_form = Some(Form {
            rows: areas
                .iter()
                .enumerate()
                .map(|(index, area)| {
                    let values = area.bounds().values();
                    Row {
                        values,
                        defaults: values.map(default_value::DefaultValue::new),
                        label: format!("{}. {}", index + 1, area.slot_name()),
                        description: description(area),
                    }
                })
                .collect(),
            selected,
            first: true,
        });
    }

    pub(super) fn change_swap_bounds(&mut self, index: usize, bounds: SwapBounds) {
        let Some(areas) = self.loaded.as_ref().and_then(Loaded::editable_swaps) else {
            return;
        };
        let mut next: Vec<_> = areas.iter().map(PaletteArea::bounds).collect();
        let Some(row) = next.get_mut(index) else {
            return;
        };
        *row = bounds;
        self.apply_swap_bounds(&next);
    }

    fn apply_swap_bounds(&mut self, next: &[SwapBounds]) -> bool {
        self.edit_script("Palette swap bounds updated".into(), |doc| {
            doc.set_palette_swap_bounds(next)
        })
    }

    pub(super) fn swap_bounds_dialog(&mut self, ctx: &egui::Context, mut form: Form) {
        let mut clicked = actions::Decision::Pending;
        let mut invalid = None;
        let modal = dialog_host::client(ctx, egui::Id::unique("palette-swap-bounds"), |ui| {
            dialog_host::heading(ui, "Edit Palette Swap Bounds");
            let windows = self.windows_dialogs;
            let font = fonts::ui_font(windows);
            ui.style_mut().override_font_id = Some(font.clone());
            let measure = |s: &str| fonts::width(ui, &font, s).ceil();
            let headings = ["Left", "Right", "Top", "Bottom"];
            let field = (measure("999") + 28.0)
                .max(measure("Bottom") + 6.0)
                .max(52.0);
            let gap = 6.0;
            let label = (measure("8. YELLOW") + gap).max(82.0);
            let pitch = 26.0;
            let margin = actions::MARGIN;
            let hint = "Right and bottom are the first cells outside the area.";
            let width = (label + 4.0 * (field + gap)).max(measure(hint)) + margin * 2.0;
            let height = margin * 2.0 + pitch * (form.rows.len() + 2) as f32 + actions::FOOTER;
            let (area, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
            let row = |line: usize| {
                Rect::from_min_size(
                    area.min + Vec2::new(margin, margin + pitch * line as f32),
                    Vec2::new(width - 2.0 * margin, 22.0),
                )
            };
            let name = |r: Rect| Rect::from_min_size(r.min, Vec2::new(label, r.height()));
            let cell = |r: Rect, col: usize| {
                Rect::from_min_size(
                    r.right_top() - Vec2::new((4 - col) as f32 * (field + gap) - gap, 0.0),
                    Vec2::new(field, r.height()),
                )
            };
            widgets::label(ui, name(row(0)), "Swap");
            for (col, heading) in headings.iter().enumerate() {
                widgets::label(ui, cell(row(0), col), heading);
            }
            for (index, draft) in form.rows.iter_mut().enumerate() {
                let r = row(index + 1);
                if form.selected == Some(index) {
                    ui.painter().rect_filled(
                        r.expand(2.0),
                        2.0,
                        ui.visuals().selection.bg_fill.gamma_multiply(0.35),
                    );
                }
                widgets::label(ui, name(r), &draft.label).on_hover_text(&draft.description);
                for (col, heading) in headings.iter().enumerate() {
                    let label = format!("Swap {} {heading}", index + 1);
                    if dialog::coordinate_input(
                        ui,
                        cell(r, col),
                        &mut draft.values[col],
                        &mut draft.defaults[col],
                        0..=255,
                        false,
                        &label,
                    )
                    .has_focus()
                    {
                        form.selected = Some(index);
                    }
                }
                if SwapBounds::new(draft.values).is_none() && invalid.is_none() {
                    invalid = Some(index + 1);
                }
            }
            let info = row(form.rows.len() + 1);
            if let Some(index) = invalid {
                let text = format!("Swap {index} needs Left < Right and Top < Bottom.");
                ui.scope(|ui| {
                    ui.visuals_mut().override_text_color = Some(ui.visuals().error_fg_color);
                    widgets::label(ui, info, &text);
                });
            } else {
                widgets::label(ui, info, hint);
            }
            clicked = dialog::form_actions(ui, area, windows, form.first, invalid.is_none());
            form.first = false;
        });
        match modal.decision(ctx, clicked, invalid.is_none()) {
            actions::Decision::Cancel => return,
            actions::Decision::Accept => {
                if let Some(bounds) = form
                    .rows
                    .iter()
                    .map(|r| SwapBounds::new(r.values))
                    .collect::<Option<Vec<_>>>()
                    && self.apply_swap_bounds(&bounds)
                {
                    return;
                }
            }
            actions::Decision::Pending => (),
        }
        self.event_ui.swap_form = Some(form);
    }
}
