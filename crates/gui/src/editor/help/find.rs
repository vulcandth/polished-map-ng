//! Search the displayed text, keeping offsets into the original formatted spans.
use super::*;

#[derive(Default)]
pub(super) struct Find {
    visible: bool,
    focus: bool,
    query: String,
    hits: Vec<(usize, std::ops::Range<usize>)>,
    current: usize,
    pub(super) jump: bool,
}

impl Find {
    pub(super) fn start(&mut self) {
        self.visible = true;
        self.focus = true;
        self.jump = true;
    }

    fn search(&mut self, blocks: &[Block]) {
        self.hits.clear();
        self.current = 0;
        self.jump = true;
        let needle = self.query.to_ascii_lowercase();
        if needle.is_empty() {
            return;
        }
        for (i, block) in blocks.iter().enumerate() {
            let mut text: String = block.spans.iter().map(|s| s.text.as_str()).collect();
            text.make_ascii_lowercase();
            self.hits.extend(
                text.match_indices(&needle)
                    .map(|(at, _)| (i, at..at + needle.len())),
            );
        }
    }

    pub(super) fn parts<'a>(
        &self,
        block: usize,
        offset: usize,
        text: &'a str,
    ) -> Vec<(&'a str, Option<bool>)> {
        if !self.visible || self.hits.is_empty() {
            return vec![(text, None)];
        }
        let mut parts = Vec::new();
        let mut from = 0;
        let first = self.hits.partition_point(|(i, _)| *i < block);
        for (idx, (i, range)) in self.hits.iter().enumerate().skip(first) {
            if *i != block || range.start >= offset + text.len() {
                break;
            }
            if range.end <= offset {
                continue;
            }
            let start = range.start.saturating_sub(offset);
            let end = (range.end - offset).min(text.len());
            if from < start {
                parts.push((&text[from..start], None));
            }
            parts.push((&text[start..end], Some(idx == self.current)));
            from = end;
        }
        if from < text.len() {
            parts.push((&text[from..], None));
        }
        parts
    }

    pub(super) fn bar(&mut self, ui: &mut egui::Ui, area: Rect, blocks: &[Block]) -> f32 {
        use egui::{Key, Modifiers};
        if ui.is_enabled()
            && ui.input_mut(|i| shortcuts::consume_exact(i, Modifiers::COMMAND, Key::F))
        {
            self.start();
        }
        if !self.visible {
            return 0.0;
        }
        let mut rect = area.shrink(10.0);
        rect.set_height(24.0);
        // Let the result count and buttons wrap when the window narrows.
        // Reserve the height actually used before laying out the document.
        let bar = ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.spacing_mut().interact_size.y = actions::SIZE.y;
            ui.horizontal_wrapped(|ui| {
                ui.label("Find:");
                let id = ui.make_persistent_id("find-help-query");
                let key = |mods| ui.input_mut(|i| shortcuts::consume_exact(i, mods, Key::Enter));
                let focused = ui.is_enabled() && ui.memory(|m| m.has_focus(id));
                let back = focused && key(Modifiers::SHIFT);
                let enter = back || focused && key(Modifiers::NONE);
                let field = ui.add(
                    widgets::singleline(&mut self.query)
                        .id(id)
                        .desired_width((rect.width() - 300.0).clamp(48.0, 270.0)),
                );
                field.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::TextInput,
                        ui.is_enabled(),
                        "Find in Help",
                    )
                });
                if self.focus {
                    field.request_focus();
                    self.focus = false;
                }
                if field.changed() {
                    self.search(blocks);
                }
                let n = self.hits.len();
                let previous = ui.add_enabled(n > 0, actions::button("Previous")).clicked();
                let next = ui.add_enabled(n > 0, actions::button("Next")).clicked();
                if enter {
                    field.request_focus();
                }
                if n > 0 && (previous || next || enter) {
                    self.current = if previous || back {
                        (self.current + n - 1) % n
                    } else {
                        (self.current + 1) % n
                    };
                    self.jump = true;
                }
                if ui.add(actions::button("Done")).clicked()
                    || ui.is_enabled()
                        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
                {
                    self.visible = false;
                    field.surrender_focus();
                }
                if n > 0 {
                    ui.label(format!("{} of {n}", self.current + 1));
                } else if !self.query.is_empty() {
                    ui.label("No matches");
                }
            })
        });
        bar.response.rect.height().max(rect.height()) + 6.0
    }
}

#[test]
fn search_preserves_span_offsets_and_no_result_state() {
    let mut find = Find::default();
    find.start();
    find.query = "CoLLiSion".into();
    find.search(document());
    assert!(!find.hits.is_empty());
    find.hits = vec![(0, 2..6)];
    assert_eq!(find.parts(0, 0, "abCD"), [("ab", None), ("CD", Some(true))]);
    assert_eq!(find.parts(0, 4, "efg"), [("ef", Some(true)), ("g", None)]);
    find.query = "no such help topic xyz".into();
    find.search(document());
    assert!(find.hits.is_empty());
}

#[test]
fn review_keyboard_find_navigation_keeps_focus_and_closes_only_the_bar() {
    use egui_kittest::{Harness, kittest::Queryable};
    let mut help = HelpWindow::default();
    help.open();
    let mut h = Harness::builder()
        .with_context_setup(fonts::install_bundled)
        .with_size(Vec2::new(690., 400.))
        .build_ui_state(
            |ui, state: &mut HelpWindow| state.content(ui, document()),
            help,
        );
    h.ctx.set_os(egui::os::OperatingSystem::Mac);
    h.run();
    let command = crate::editor::pointer::MAC_COMMAND;
    h.key_press_modifiers(command | egui::Modifiers::CTRL, egui::Key::F);
    h.run();
    assert!(h.query_by_label("Find in Help").is_none());
    h.key_press_modifiers(command, egui::Key::F);
    h.run();
    h.get_by_label("Find in Help").type_text("palette");
    h.run();
    let count = h.state().find.hits.len();
    assert!(count > 1);
    for (mods, index) in [
        (egui::Modifiers::SHIFT, count - 1),
        (egui::Modifiers::NONE, 0),
        (egui::Modifiers::NONE, 1),
    ] {
        h.key_press_modifiers(mods, egui::Key::Enter);
        h.run();
        assert_eq!(h.state().find.current, index);
        assert!(h.state().open);
    }
    // AppKit can still offer text services while the window has no field.
    // Closing Find must stop advertising an insertion point or accepting text.
    for escape in [true, false] {
        assert!(h.ctx.egui_wants_keyboard_input());
        assert!(h.output().platform_output.ime.is_some());
        if escape {
            h.key_press(egui::Key::Escape);
        } else {
            h.get_by_label("Done").click();
        }
        h.run();
        assert!(h.state().open && !h.state().find.visible);
        assert!(!h.ctx.egui_wants_keyboard_input());
        assert!(h.output().platform_output.ime.is_none());
        h.event(egui::Event::Text("z".into()));
        h.event(egui::Event::Ime(egui::ImeEvent::Commit("é".into())));
        h.run();
        h.key_press_modifiers(command, egui::Key::F);
        h.run();
        assert_eq!(h.state().find.query, "palette");
        assert_eq!(h.state().find.hits.len(), count);
    }
}

#[test]
fn narrow_find_bar_wraps_and_routes_button_enter_only_once() {
    use egui_kittest::{Harness, kittest::Queryable};
    for dpi in [1., 1.5, 2.] {
        let mut help = HelpWindow::default();
        help.open();
        help.find.start();
        let mut h = Harness::builder()
            .with_context_setup(fonts::install_bundled)
            .with_pixels_per_point(dpi)
            .with_size(Vec2::new(300., 220.))
            .build_ui_state(
                |ui, state: &mut HelpWindow| state.content(ui, document()),
                help,
            );
        h.run();
        h.get_by_label("Find in Help").type_text("palette");
        h.run();
        let bounds = h.state().bounds.shrink(9.);
        for label in ["Find:", "Find in Help", "Previous", "Next", "Done"] {
            let rect = h.get_by_label(label).rect();
            assert!(
                bounds.contains_rect(rect),
                "{label} at {rect:?} outside {bounds:?}"
            );
        }
        for (label, index) in [("Next", 1), ("Previous", 0), ("Done", 0)] {
            h.get_by_label(label).focus();
            h.run();
            h.key_press(egui::Key::Enter);
            h.run();
            assert!(h.state().open);
            assert_eq!(h.state().find.visible, label != "Done");
            assert_eq!(h.state().find.current, index);
        }
    }
}
