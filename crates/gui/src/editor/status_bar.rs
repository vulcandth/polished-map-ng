//! master Main_Window::{initialize,update_status,update_event_cursor},
//! widgets.cpp::{Label,Toolbar::draw} and Greybird/Dark frames in themes.cpp.
//! Label's three-point inset follows FLTK 1.4.5 fl_labeltype.cxx; based in part
//! on the work of the FLTK project (see NOTICE.md and LICENSES/FLTK.txt).
//! Rust adaptation: LGPL-3.0-only. Bundled font metrics remain an approximation.
use super::*;

const SAMPLES: [&str; 5] = [
    "Blocks: 999",
    "Map: 999 x 999",
    "ID: $99",
    "X/Y ($99, $99)",
    "Event: X/Y ($999, $999)",
];

fn field_rects<const N: usize>(bounds: Rect, text_widths: [f32; N]) -> [Rect; N] {
    // Match the toolbar's one-point vertical inset and retain fixed source
    // field widths; only the final empty spacer absorbs window resize.
    let mut x = bounds.left() + 1.0;
    text_widths.map(|width| {
        let rect = Rect::from_min_size(
            Pos2::new(x, bounds.top() + 1.0),
            Vec2::new(width.ceil() + 16.0, (bounds.height() - 2.0).max(0.0)),
        );
        x = rect.right() + 2.0;
        rect
    })
}

fn hover_fields(id: u8, cursor: geometry::EventCursor, hex: bool, events: bool) -> [String; 3] {
    let (id, xy, event) = if hex {
        (
            format!("ID: ${id:02X}"),
            format!("X/Y (${:X}, ${:X})", cursor.block_x, cursor.block_y),
            format!("Event: X/Y (${:X}, ${:X})", cursor.event_x, cursor.event_y),
        )
    } else {
        (
            format!("ID: {id}"),
            format!("X/Y ({}, {})", cursor.block_x, cursor.block_y),
            format!("Event: X/Y ({}, {})", cursor.event_x, cursor.event_y),
        )
    };
    [id, xy, if events { event } else { String::new() }]
}

impl Editor {
    fn status_fields(&self) -> [String; 5] {
        let mut fields = std::array::from_fn(|_| String::new());
        let Some(loaded) = &self.loaded else {
            return fields;
        };
        let map = loaded.document.map();
        fields[0] = format!("Blocks: {}", loaded.graphics.block_count());
        fields[1] = format!("Map: {} x {}", map.width(), map.height());
        if let Some(cursor) = self.ruler_cursor
            && let Some(&id) = map.blocks().get(
                usize::from(cursor.block_y) * usize::from(map.width())
                    + usize::from(cursor.block_x),
            )
        {
            // Source Block IDs change during painting. Our history command is
            // committed on release, so report the same live stroke preview.
            let point = Point {
                x: u16::from(cursor.block_x),
                y: u16::from(cursor.block_y),
            };
            let id = if self.stroke.contains(&point) {
                self.selected
            } else {
                id
            };
            let [id, xy, event] = hover_fields(id, cursor, self.hex, self.event_ui.mode);
            fields[2] = id;
            fields[3] = xy;
            fields[4] = event;
        }
        fields
    }

    pub(super) fn draw_status_bar(&self, ui: &mut egui::Ui) {
        // Keep NG's operation feedback discoverable without replacing the
        // original fixed fields. Errors continue to use their existing dialogs.
        let diagnostic = format!(
            "{}\n{}",
            if self.is_modified() {
                "Modified"
            } else {
                "Saved"
            },
            self.status
        );
        let fields = self.status_fields();
        if self.application.is_ng() {
            let [count, size, id, xy, event] = fields;
            let block = if self
                .loaded
                .as_ref()
                .is_none_or(|l| usize::from(self.selected) >= l.graphics.block_count())
            {
                String::new()
            } else if self.hex {
                format!("Block: ${:02X}", self.selected)
            } else {
                format!("Block: {}", self.selected)
            };
            let mut assets = Vec::new();
            if let Some(l) = &self.loaded {
                if let Some((_, name)) = l.tileset_location() {
                    assets.push(format!("Tileset: {name}"));
                }
                if let Some(name) = l.roof_name() {
                    assets.push(format!("Roof: {name}"));
                }
            }
            let [a, b, c, d, e] = SAMPLES;
            draw_fields(
                ui,
                ui.max_rect(),
                &[count, size, block, id, xy, event],
                [
                    a,
                    b,
                    "Block: $FF",
                    c,
                    d,
                    if self.event_ui.mode { e } else { "" },
                ],
                &assets,
                &diagnostic,
            );
        } else {
            draw(ui, ui.max_rect(), &fields, &diagnostic);
        }
    }
}

fn draw(ui: &mut egui::Ui, bounds: Rect, fields: &[String; 5], diagnostic: &str) {
    draw_fields(ui, bounds, fields, SAMPLES, &[], diagnostic);
}

fn draw_fields<const N: usize>(
    ui: &mut egui::Ui,
    bounds: Rect,
    fields: &[String; N],
    samples: [&str; N],
    assets: &[String],
    diagnostic: &str,
) {
    let clip = bounds.intersect(ui.clip_rect());
    let painter = ui.painter().with_clip_rect(clip);
    painter.rect_filled(bounds, 0.0, ui.visuals().panel_fill);
    let font = egui::FontId::proportional(if ui.ctx().os() == egui::os::OperatingSystem::Windows {
        12.0
    } else {
        13.0
    });
    let color = ui.visuals().text_color();
    let widths = samples.map(|sample| {
        painter
            .layout_no_wrap(sample.into(), font.clone(), color)
            .size()
            .x
    });
    let rects = field_rects(bounds, widths);
    ui.interact(bounds, ui.scope_id().with("map-status"), Sense::hover())
        .on_hover_text(diagnostic);
    let mut right = bounds.right() - 4.0;
    let left = rects[N - 1].right() + 4.0;
    for (index, label) in assets.iter().enumerate().rev() {
        let width = (right - left - index as f32 * 14.0) / (index + 1) as f32;
        if width < 48.0 {
            break;
        }
        let mut job = egui::text::LayoutJob::simple_singleline(label.clone(), font.clone(), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(width);
        let galley = painter.layout_job(job);
        let pos = Pos2::new(
            right - galley.size().x,
            (bounds.center().y - galley.size().y / 2.0).floor(),
        );
        let response = ui.interact(
            Rect::from_min_size(pos, galley.size()),
            ui.scope_id().with(("status-asset", index)),
            Sense::hover(),
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), label));
        if galley.elided {
            response.on_hover_text(label);
        }
        painter.galley(pos, galley, color);
        right = pos.x - 14.0;
    }

    for (index, (rect, text)) in rects.into_iter().zip(fields).enumerate() {
        let response = ui.interact(
            rect,
            ui.scope_id().with(("status-field", index)),
            Sense::hover(),
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
        let text_rect = rect.shrink2(Vec2::new(3.0, 0.0));
        let galley = painter.layout_no_wrap(text.clone(), font.clone(), color);
        painter.with_clip_rect(text_rect.intersect(clip)).galley(
            Pos2::new(
                text_rect.left(),
                (text_rect.center().y - galley.size().y / 2.0).floor(),
            ),
            galley,
            color,
        );
        if index + 1 < N && !samples[index + 1].is_empty() {
            painter.vline(
                rect.right() + 0.5,
                rect.y_range(),
                ui.visuals().widgets.noninteractive.bg_stroke,
            );
        }
    }
}

#[cfg(test)]
mod tests;
