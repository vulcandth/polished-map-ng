//! A color draft for the current palette slot. RGB values use the full sRGB byte range.
//! The HSV controls operate on the encoded channels. A display conversion never changes RGB.
use super::*;
use egui::ecolor::{hsv_from_rgb, rgb_from_hsv};

#[derive(Clone, Copy)]
struct Color {
    rgb: [u8; 3],
    hsv: [f32; 3],
}

impl Color {
    fn from_rgb(rgb: [u8; 3], hue: f32) -> Self {
        let (h, s, v) = hsv_from_rgb(rgb.map(|c| f32::from(c) / 255.));
        Self {
            rgb,
            hsv: [if s == 0. { hue } else { h }, s, v],
        }
    }
    fn from_hsv([h, s, v]: [f32; 3]) -> Self {
        Self {
            rgb: rgb_from_hsv((h, s, v)).map(|c| (c * 255.).round() as u8),
            hsv: [h, s, v],
        }
    }
    fn paint(self) -> Color32 {
        Color32::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2])
    }
}

pub(super) struct Picker {
    original: Color,
    current: Color,
    opening: bool,
}

impl Picker {
    pub fn new(rgb: [u8; 3]) -> Self {
        let original = Color::from_rgb(rgb, 0.);
        Self {
            original,
            current: original,
            opening: true,
        }
    }
    pub fn rgb(&self) -> [u8; 3] {
        self.current.rgb
    }
    pub fn changed(&self) -> bool {
        self.current.rgb != self.original.rgb
    }

    pub fn show(&mut self, ctx: &egui::Context, windows: bool) -> actions::Decision {
        dialog_host::confirm(ctx, egui::Id::unique("choose-palette-color"), |ui| {
            dialog_host::heading(ui, "Choose Color");
            let fields = ["Red:", "Green:", "Blue:", "Hue:", "Saturation:", "Value:"];
            let font = egui::TextStyle::Body.resolve(ui.style());
            let label = fields
                .iter()
                .map(|s| fonts::width(ui, &font, s))
                .fold(0., f32::max)
                .ceil()
                + 6.;
            let input = (fonts::width(ui, &font, "888") + 26.).ceil().max(48.);
            let width = (210. + label + input).max(332.);
            let (area, _) = ui.allocate_exact_size(Vec2::new(width, 204.), Sense::hover());
            let rect =
                |x, y, w, h| Rect::from_min_size(area.min + Vec2::new(x, y), Vec2::new(w, h));
            let square = rect(10., 10., 152., 152.);
            let strip = rect(170., 10., 20., 152.);
            self.control(ui, square, false);
            self.control(ui, strip, true);
            for (i, name) in fields.iter().enumerate() {
                let y = 10. + 26. * i as f32;
                widgets::label(ui, rect(200., y, label, 22.), name);
                let maximum = [255, 255, 255, 360, 100, 100][i];
                let mut value = if i < 3 {
                    i32::from(self.current.rgb[i])
                } else {
                    (self.current.hsv[i - 3] * maximum as f32).round() as i32
                };
                let field = ui.put(
                    rect(200. + label, y, input, 22.),
                    numeric_input::IntegerInput::new(&mut value, 0..=maximum),
                );
                let title = [
                    "Red (0–255)",
                    "Green (0–255)",
                    "Blue (0–255)",
                    "Hue (degrees)",
                    "Saturation (%)",
                    "Value (%)",
                ][i];
                field
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, title));
                if field.changed() {
                    if i < 3 {
                        let mut rgb = self.current.rgb;
                        rgb[i] = value as u8;
                        self.current = Color::from_rgb(rgb, self.current.hsv[0]);
                    } else {
                        let mut hsv = self.current.hsv;
                        hsv[i - 3] = value as f32 / maximum as f32;
                        self.current = Color::from_hsv(hsv);
                    }
                }
                field.on_hover_text(title);
            }
            let old = widgets::palette::swatch(
                ui,
                rect(10., 172., 22., 22.).min,
                self.original.rgb,
                "Restore original color",
            );
            if old.on_hover_text("Restore original color").clicked() {
                self.current = self.original;
            }
            widgets::palette::paint_swatch(ui, rect(36., 172., 22., 22.), self.current.rgb);
            let [r, g, b] = self.current.rgb;
            ui.painter().text(
                area.min + Vec2::new(65., 183.),
                egui::Align2::LEFT_CENTER,
                format!("#{r:02X}{g:02X}{b:02X}"),
                egui::TextStyle::Monospace.resolve(ui.style()),
                ui.visuals().text_color(),
            );
            actions::confirm(ui, area, windows)
        })
    }

    fn control(&mut self, ui: &mut egui::Ui, area: Rect, hue: bool) {
        let name = if hue {
            "Hue strip"
        } else {
            "Saturation and value"
        };
        let response = ui.interact(area, ui.make_persistent_id(name), Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        if !hue && std::mem::take(&mut self.opening) {
            response.request_focus();
        }
        let [mut h, mut s, mut v] = self.current.hsv;
        if (response.is_pointer_button_down_on() || response.clicked() || response.dragged())
            && let Some(pos) = response.interact_pointer_pos()
        {
            response.request_focus();
            let uv = ((pos - area.min) / area.size()).clamp(Vec2::ZERO, Vec2::splat(1.));
            if hue {
                h = uv.y;
            } else {
                s = uv.x;
                v = 1. - uv.y;
            }
        }
        if response.has_focus() {
            let (dx, dy) = ui.input_mut(|input| {
                let mut arrow = |key| i32::from(input.consume_key(egui::Modifiers::NONE, key));
                (
                    arrow(egui::Key::ArrowRight) - arrow(egui::Key::ArrowLeft),
                    arrow(egui::Key::ArrowUp) - arrow(egui::Key::ArrowDown),
                )
            });
            if hue {
                h = (h + (dx - dy) as f32 / 360.).clamp(0., 1.);
            } else {
                s = (s + dx as f32 / 100.).clamp(0., 1.);
                v = (v + dy as f32 / 100.).clamp(0., 1.);
            }
        }
        if self.current.hsv != [h, s, v] {
            self.current = Color::from_hsv([h, s, v]);
        }
        let painter = ui.painter();
        if hue {
            gradient(painter, area, 1, 6, |_, y| {
                Color::from_hsv([y, 1., 1.]).paint()
            });
            let y = area.top() + h * area.height();
            for (w, c) in [(4., Color32::BLACK), (2., Color32::WHITE)] {
                painter.hline(area.x_range(), y, (w, c));
            }
        } else {
            gradient(painter, area, 12, 12, |x, y| {
                Color::from_hsv([h, x, 1. - y]).paint()
            });
            let center = area.min + Vec2::new(s, 1. - v) * area.size();
            for (radius, c) in [(5., Color32::BLACK), (3.5, Color32::WHITE)] {
                painter.circle_stroke(center, radius, (1.5, c));
            }
        }
        if response.has_focus() || response.hovered() {
            painter.rect_stroke(
                area.expand(2.),
                1.,
                ui.visuals().selection.stroke,
                egui::StrokeKind::Outside,
            );
        }
    }
}

fn gradient(
    painter: &egui::Painter,
    area: Rect,
    columns: u32,
    rows: u32,
    color: impl Fn(f32, f32) -> Color32,
) {
    let mut mesh = egui::Mesh::default();
    for row in 0..=rows {
        for col in 0..=columns {
            let x = col as f32 / columns as f32;
            let y = row as f32 / rows as f32;
            mesh.colored_vertex(area.min + Vec2::new(x, y) * area.size(), color(x, y));
            if row > 0 && col > 0 {
                let i = row * (columns + 1) + col;
                mesh.add_triangle(i - columns - 2, i - columns - 1, i);
                mesh.add_triangle(i - columns - 2, i, i - 1);
            }
        }
    }
    painter.add(mesh);
}
