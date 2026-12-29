//! Full screen mode. See `Main_Window::{initialize,full_screen_cb,exit_cb}` and `main.cpp` in
//! the classic reference source.
//! LGPL-3.0-only. eframe saves the normal window dimensions and full screen state.
use eframe::egui;

fn active(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

pub(super) fn toggle(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!active(ctx)));
}

pub(super) fn menu(ui: &mut crate::editor::menu_popup::Menu<'_>) {
    // Use the state that the system reports. This includes changes outside the editor and the
    // state that eframe restores.
    let mut fullscreen = active(ui.ctx());
    if ui.checkbox(true, &mut fullscreen, super::commands::FULL_SCREEN.name) {
        toggle(ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{Command, Editor, Point, Vec2};
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };

    fn reported(h: &mut Harness<'_, Editor>, fullscreen: Option<bool>) {
        h.input_mut()
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .fullscreen = fullscreen;
    }

    fn commands(h: &Harness<'_, Editor>) -> Vec<bool> {
        h.output()
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .unwrap()
            .commands
            .iter()
            .filter_map(|command| match command {
                egui::ViewportCommand::Fullscreen(value) => Some(*value),
                _ => None,
            })
            .collect()
    }

    fn press(h: &mut Harness<'_, Editor>) -> Vec<bool> {
        h.key_down(egui::Key::F11);
        h.step();
        let result = commands(h);
        h.key_up(egui::Key::F11);
        h.run();
        result
    }

    #[test]
    fn mac_full_screen_uses_both_physical_modifiers_and_never_edits_the_roof() {
        use crate::editor::pointer::MAC_COMMAND;
        use egui::{Key, Modifiers};
        let (_dir, mut h) = crate::editor::roof_editor_tests::fixture();
        h.ctx.set_os(egui::os::OperatingSystem::Mac);
        let chord = MAC_COMMAND | Modifiers::CTRL;
        // Test the frame that processes the shortcut. Include a key release in the same frame.
        // The test key helper stops on a later idle frame.
        let press = |h: &mut Harness<'_, Editor>, modifiers, key| {
            h.input_mut()
                .events
                .extend([true, false].map(|pressed| egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers,
                }));
            h.step();
            commands(h)
        };
        for (mods, key, expected) in [
            (Modifiers::NONE, Key::F11, false),
            (Modifiers::CTRL, Key::F, false),
            (chord | Modifiers::SHIFT, Key::F, false),
            (chord, Key::F, true),
        ] {
            assert_eq!(
                press(&mut h, mods, key),
                if expected { vec![true] } else { vec![] }
            );
            h.run();
            assert!(!h.state().interaction_blocked());
            assert!(commands(&h).is_empty());
        }
        reported(&mut h, Some(true));
        assert_eq!(press(&mut h, chord, Key::F), [false]);
        h.state_mut().prepare_resize();
        h.run();
        assert!(press(&mut h, chord, Key::F).is_empty());
        assert!(h.state().resize_form.is_some());
    }

    #[test]
    fn f11_uses_reported_viewport_state_without_a_loaded_map_or_repeated_requests() {
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .build_eframe(|cc| Editor::new(cc));
        for state in [None, Some(false), Some(true), Some(false)] {
            reported(&mut h, state);
            h.run();
            assert_eq!(press(&mut h), [!state.unwrap_or(false)]);
            assert!(commands(&h).is_empty(), "no request on key release/idle");
            assert!(h.state().loaded.is_none() && !h.state().is_modified());
        }
        h.key_down(egui::Key::Escape);
        h.step();
        assert!(h.output().viewport_output.values().all(|v| {
            v.commands.iter().all(|c| {
                !matches!(
                    c,
                    egui::ViewportCommand::Close | egui::ViewportCommand::Fullscreen(_)
                )
            })
        }));
    }

    #[test]
    fn view_menu_follows_native_transitions_and_requests_the_opposite_state() {
        let mut h = Harness::builder()
            .with_size(Vec2::new(800.0, 600.0))
            .with_theme(egui::Theme::Light)
            .build_eframe(|cc| Editor::new(cc));
        crate::editor::fonts::test_control_size(&h.ctx, 12.0);
        for state in [true, false] {
            reported(&mut h, Some(state));
            h.get_by_label("View").click();
            h.run();
            let node = h.get_by_label("Full Screen");
            assert_eq!(
                node.accesskit_node().toggled(),
                Some(if state {
                    egui::accesskit::Toggled::True
                } else {
                    egui::accesskit::Toggled::False
                })
            );
            assert!(node.rect().top() > h.get_by_label("Palettes").rect().top());
            #[cfg(feature = "visual-tests")]
            if state {
                h.remove_cursor();
                h.run();
                h.snapshot("fullscreen-menu-reported");
            }
            h.get_by_label("Full Screen").click();
            h.step();
            assert_eq!(commands(&h), [!state]);
            h.key_press(egui::Key::Escape);
            h.run();
        }
    }

    #[test]
    fn fullscreen_preserves_dirty_documents_history_and_modal_guards() {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        h.run();
        assert_eq!(press(&mut h), [true]);
        let map = h.state().loaded.as_ref().unwrap().document.map();
        assert_eq!(map.blocks(), [1, 1]);
        assert!(map.can_undo() && map.is_modified());
        for modal in 0..3 {
            match modal {
                0 => h.state_mut().prepare_resize(),
                1 => h.state_mut().prepare_palettes(),
                _ => {
                    let ctx = h.ctx.clone();
                    h.state_mut()
                        .request_document(&ctx, crate::editor::DocumentAction::Close);
                }
            }
            h.run();
            assert!(press(&mut h).is_empty());
            h.get_by_label("Cancel").click();
            h.run();
            assert!(h.state().loaded.as_ref().unwrap().document.map().can_undo());
        }
        h.state_mut().close_map();
        reported(&mut h, Some(true));
        h.run();
        assert_eq!(press(&mut h), [false]);
        assert_eq!(
            std::fs::read(dir.path().join("Map.2x1.blk")).unwrap(),
            [0, 1]
        );
    }
}
