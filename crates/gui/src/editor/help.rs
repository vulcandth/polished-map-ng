//! Pinned master/plusplus Help_Window and HTML_View, LGPL-3.0-only.
//! Current NG guide is generated from assets/help/ng-help.html by help_assets.py.
//! Pinned upstream manuals remain attributed reference evidence.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

const TITLE: &str = "Polished Map NG Help";

pub(super) fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    // Ubuntu lacks the source's right-arrow glyph. The already-bundled Hack
    // face supplies it; keep the existing proportional faces first.
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .push("Hack".into());
    // Mac menu modifier symbols are absent from the other bundled faces.
    // Use the dedicated family for shortcut modifiers in both menus and tooltips.
    let mut symbols = egui::FontData::from_static(include_bytes!(
        "../../assets/fonts/NotoSansSymbols2-Regular.ttf"
    ));
    // The dedicated symbol face has a higher ink center than the adjacent
    // UI capitals. Offset only the modifier ink, in ems, at every scale.
    symbols.tweak.y_offset_factor = 0.13;
    fonts
        .font_data
        .insert("NotoSansSymbols2".into(), std::sync::Arc::new(symbols));
    fonts.families.insert(
        egui::FontFamily::Name("Menu Symbols".into()),
        vec!["NotoSansSymbols2".into()],
    );
    fonts
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Heading,
    Paragraph,
    Bullet,
    Rule,
}
#[derive(Deserialize)]
struct Span {
    text: String,
    bold: bool,
    italic: bool,
    mono: bool,
    small: bool,
    link: Option<String>,
}
#[derive(Deserialize)]
struct Block {
    #[serde(default)]
    platforms: Vec<String>,
    kind: Kind,
    spans: Vec<Span>,
}

fn document() -> &'static [Block] {
    static DOCUMENT: OnceLock<Vec<Block>> = OnceLock::new();
    DOCUMENT.get_or_init(|| document_for(std::env::consts::OS))
}

/// Select the text once before laying it out or indexing it for Find.
/// Only explicit command tokens change. Ctrl-drag and Ctrl+digit always
/// refer to the physical Control key, including on a Mac.
fn document_for(platform: &str) -> Vec<Block> {
    let (app, command, alt) = match platform {
        "windows" => ("polished-map-ng.exe", "Ctrl", "Alt"),
        "macos" => ("Polished Map NG.app", "Command", "Option"),
        _ => ("polished-map-ng", "Ctrl", "Alt"),
    };
    let mut blocks: Vec<Block> = serde_json::from_str(include_str!("../../assets/help/ng.json"))
        .expect("verified bundled help document");
    blocks.retain(|b| b.platforms.is_empty() || b.platforms.iter().any(|p| p == platform));
    for span in blocks.iter_mut().flat_map(|b| &mut b.spans) {
        span.text = span
            .text
            .replace("{{app}}", app)
            .replace("{{cmd}}", command)
            .replace("{{alt}}", alt);
    }
    blocks
}

fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("help-window")
}

mod find;
pub(super) struct HelpWindow {
    find: find::Find,
    pub(super) application: Application,
    pub(super) storage: documents::Storage,
    pub(super) open: bool,
    reposition: bool,
    reset_scroll: bool,
    native_size: Vec2,
    #[cfg(test)]
    pub(super) bounds: Rect,
    #[cfg(test)]
    scroll: f32,
}

impl Default for HelpWindow {
    fn default() -> Self {
        Self {
            find: Default::default(),
            application: Application::default(),
            storage: documents::Storage::Classic,
            open: false,
            reposition: false,
            reset_scroll: false,
            native_size: Vec2::new(700.0, 500.0),
            #[cfg(test)]
            bounds: Rect::NOTHING,
            #[cfg(test)]
            scroll: 0.0,
        }
    }
}

impl HelpWindow {
    fn title(&self) -> &'static str {
        if self.application.is_ng() {
            TITLE
        } else if self.storage == documents::Storage::Attributed {
            "Polished Map NG++ Help"
        } else {
            TITLE
        }
    }
    pub(super) fn open(&mut self) {
        self.open = true;
        self.reposition = true;
        self.reset_scroll = true;
    }

    fn builder(&self, parent: Pos2) -> egui::ViewportBuilder {
        let builder = egui::ViewportBuilder::default()
            .with_title(self.title())
            .with_resizable(true);
        if self.reposition {
            builder
                // Let the OS drive live resizing. Reissuing the rounded
                // size on every frame can fight native resize events.
                .with_inner_size(self.native_size)
                .with_position(parent + Vec2::splat(48.0))
                .with_active(true)
        } else {
            builder
        }
    }

    pub(super) fn show(&mut self, ctx: &egui::Context, enabled: bool) {
        if !self.open {
            return;
        }
        let parent = ctx.input(|i| i.viewport().outer_rect.map_or(Pos2::ZERO, |r| r.min));
        if ctx.embed_viewports() {
            // Egui's automatic embedded viewport currently omits a close button
            // and ignores position. Use its ordinary nonmodal Window fallback.
            let mut open = self.open;
            let mut window = egui::Window::new(self.title())
                .id(egui::Id::unique("embedded-help-window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_size([700.0, 500.0]);
            if self.reposition {
                window = window.current_pos(Pos2::new(48.0, 48.0));
            }
            window.show(ctx, |ui| {
                if !enabled {
                    ui.disable();
                }
                self.content(ui, document());
            });
            if enabled {
                self.open &= open;
            }
        } else {
            ctx.show_viewport_immediate(viewport_id(), self.builder(parent), |ui, _class| {
                if !enabled {
                    ui.disable();
                }
                // Remember only the native client size. Laying out wrapped spans
                // can expand the Ui, which must never resize its own viewport.
                self.native_size = ui.max_rect().size();
                self.content(ui, document());
                if ui.input(|i| i.viewport().close_requested()) {
                    if enabled {
                        self.open = false;
                    } else {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                }
            });
        }
        self.reposition = false;
    }

    fn content(&mut self, ui: &mut egui::Ui, blocks: &[Block]) {
        let area = ui.max_rect();
        // Native Help has no enclosing panel to paint the margins or footer.
        ui.painter().rect_filled(area, 0.0, ui.visuals().panel_fill);
        #[cfg(test)]
        {
            self.bounds = area;
        }
        let extra = self.find.bar(ui, area, blocks);
        let body = Rect::from_min_size(
            area.min + Vec2::new(10.0, 10.0 + extra),
            (area.size() - Vec2::new(20.0, 52.0 + extra)).max(Vec2::ZERO),
        );
        let ok = Rect::from_min_size(
            Pos2::new(area.right() - 90.0, area.bottom() - 32.0),
            Vec2::new(80.0, 22.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            ui.set_clip_rect(body.intersect(ui.clip_rect()));
            egui::Frame::new()
                .fill(ui.visuals().extreme_bg_color)
                .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                .inner_margin(4.0)
                .show(ui, |ui| {
                    // Reserve the scrollbar gutter on the first frame as well
                    // as during resize. Text wrapping cannot depend on the
                    // previous frame's content height or scrollbar animation.
                    ui.spacing_mut().scroll.floating = false;
                    let mut scroll = egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                        .max_height((body.height() - 8.0).max(0.0))
                        .auto_shrink([false, false]);
                    if self.reset_scroll {
                        scroll = scroll.vertical_scroll_offset(0.0);
                    }
                    let line = ui.text_style_height(&egui::TextStyle::Body);
                    let result = widgets::scrollbar::show(ui, scroll, "help-content", line, |ui, viewport| {
                        ui.set_width(viewport.width());
                        ui.style_mut().interaction.selectable_labels = true;
                        if !self.application.is_ng() {
                            ui.label("This compatibility launcher uses a fixed asset format. The main Polished Map NG application supports both formats described below.");
                            ui.add_space(8.0);
                        }
                        render_document(ui, blocks, &self.find);
                    });
                    #[cfg(test)]
                    {
                        self.scroll = result.state.clamped_offset().y;
                    }
                    #[cfg(not(test))]
                    let _ = result;
                });
        });
        self.reset_scroll = false;
        self.find.jump = false;
        if ui
            .put(ok, crate::editor::widgets::action_button("OK"))
            .on_hover_text("OK (Enter)")
            .clicked()
            || (ui.is_enabled()
                && ui.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                        || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                }))
        {
            self.open = false;
        }
        // Keep the resizable body independent of document length.
        ui.allocate_rect(area, Sense::hover());
    }
}

fn render_document(ui: &mut egui::Ui, blocks: &[Block], find: &find::Find) {
    let mut after_list = false;
    for (i, block) in blocks.iter().enumerate() {
        if after_list && !matches!(block.kind, Kind::Bullet) {
            ui.add_space(8.0);
        }
        render_block(ui, block, i, find);
        after_list = matches!(block.kind, Kind::Bullet);
    }
}

fn render_block(ui: &mut egui::Ui, block: &Block, index: usize, find: &find::Find) {
    if matches!(block.kind, Kind::Rule) {
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
        return;
    }
    let bullet = matches!(block.kind, Kind::Bullet);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if bullet {
            ui.label(egui::RichText::new("• ").size(16.0));
            ui.add_space(4.0);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let mut offset = 0;
            for span in &block.spans {
                let start = offset;
                offset += span.text.len();
                for (part, hit) in find.parts(index, start, &span.text) {
                    let size = if matches!(block.kind, Kind::Heading) {
                        32.0
                    } else if span.small {
                        14.0
                    } else {
                        16.0
                    };
                    let mut text = egui::RichText::new(part).size(size);
                    if let Some(current) = hit {
                        text = text
                            .background_color(if current {
                                Color32::from_rgb(255, 166, 56)
                            } else {
                                Color32::from_rgb(255, 234, 139)
                            })
                            .color(Color32::BLACK);
                    }
                    if span.bold || matches!(block.kind, Kind::Heading) {
                        text = text.strong();
                    }
                    if span.italic {
                        text = text.italics();
                    }
                    if span.mono {
                        text = text.monospace();
                    }
                    let response = if let Some(link) = &span.link {
                        ui.hyperlink_to(text, link)
                    } else {
                        ui.add(egui::Label::new(text).wrap())
                    };
                    if hit == Some(true) && find.jump {
                        response.scroll_to_me(Some(egui::Align::Center));
                    }
                }
            }
        });
    });
    if !bullet {
        ui.add_space(8.0);
    }
}

#[cfg(test)]
mod tests;
