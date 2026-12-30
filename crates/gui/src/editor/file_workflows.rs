//! Open, close and exit actions. See
//! `Main_Window::{open_map,close_cb,exit_cb,modified_filename}` and `Modal_Dialog` in the
//! classic reference source.
//! LGPL-3.0-only. The session keeps palettes and view preferences when a document closes.
use super::*;
use polished_map_project::{SaveTarget, prepare_palette_export};

/// Only one action can own the prompt for unsaved changes.
/// Recent files and drops supply a path. A warp can skip Map Options if the editor has all
/// necessary data.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum DocumentAction {
    New,
    Open,
    OpenPath(PathBuf),
    Warp(polished_map_project::MapDestination),
    Close,
    Exit,
}

impl DocumentAction {
    fn proceed(self, editor: &mut Editor, ctx: &egui::Context) {
        match self {
            Self::New => editor.start_new_options(),
            Self::Open => editor.open_map_picker(),
            Self::OpenPath(path) => editor.prepare_open(path),
            Self::Warp(path) => editor.open_warp(path, ctx),
            Self::Close => editor.close_map(),
            Self::Exit => {
                editor.exit_approved = true;
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            }
        }
    }
}

impl Editor {
    /// Process navigation before edits in a batch. If a prompt or file dialog opens, ignore
    /// later Save or Undo requests.
    pub(super) fn document_shortcut(&self, ctx: &egui::Context) -> Option<DocumentAction> {
        let mac = ctx.os().is_mac();
        let native = self.uses_system_menu();
        ctx.input_mut(|input| {
            let (index, action) = input.events.iter().enumerate().find_map(|(index, event)| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = *event
                else {
                    return None;
                };
                let action = if commands::NEW.matches(mac, modifiers, key) {
                    DocumentAction::New
                } else if commands::OPEN.matches(mac, modifiers, key) {
                    DocumentAction::Open
                } else if commands::CLOSE.matches(mac, modifiers, key) {
                    DocumentAction::Close
                } else if !native && commands::EXIT.matches(mac, modifiers, key) {
                    // The system menu owns Quit on macOS.
                    DocumentAction::Exit
                } else if modifiers.matches_exact(egui::Modifiers::ALT) {
                    self.recent_for_key(key)?
                } else {
                    return None;
                };
                Some((index, action))
            })?;
            input.events.remove(index);
            Some(action)
        })
    }

    pub(super) fn request_document(&mut self, ctx: &egui::Context, action: DocumentAction) {
        if self.interaction_blocked()
            || self.exit_approved
            || (action == DocumentAction::Close && self.loaded.is_none())
        {
            return;
        }
        if self.is_modified()
            || (action == DocumentAction::Exit && self.unexported_palettes().is_some())
        {
            self.pending_document = Some(action);
        } else {
            action.proceed(self, ctx);
        }
    }

    pub(super) fn map_length_dialog(&mut self, ctx: &egui::Context) {
        let Some(message) = &self.pending_map_warning else {
            return;
        };
        if message_dialog::show(
            ctx,
            "map-length-warning",
            message_dialog::Kind::Warning,
            message,
        ) {
            self.pending_map_warning = None;
            self.advance_open_palettes(ctx);
        }
    }

    /// Examine the visible draft first. Then check the draft for the other format.
    pub(super) fn unexported_palettes(&self) -> Option<(documents::Storage, bool)> {
        if self.palette_document().is_modified() {
            return Some((
                self.storage(),
                self.palette_document()
                    .export_monochrome(self.palette_monochrome()),
            ));
        }
        self.inactive_palettes
            .as_ref()
            .filter(|p| p.view().is_modified())
            .map(|p| (p.storage(), p.view().export_monochrome(false)))
    }

    fn palette_exit_dialog(
        &mut self,
        ctx: &egui::Context,
        storage: documents::Storage,
        mono: bool,
    ) {
        let (subject, filename) = match (storage == self.storage(), mono) {
            (true, false) => ("Your palettes", "color-palettes.pal"),
            (true, true) => ("Your monochrome palettes", "monochrome-palettes.pal"),
            (false, false) => (
                "Palettes from the previous map",
                "previous-color-palettes.pal",
            ),
            (false, true) => (
                "Monochrome palettes from the previous map",
                "previous-monochrome-palettes.pal",
            ),
        };
        let mut message = format!("{subject} have unsaved changes!");
        if self.is_modified() {
            message.push_str(&format!(
                "\n{} also has unsaved changes.",
                self.modified_filename()
            ));
        }
        message.push_str("\n\nExport the palettes before exiting?");
        let Some(action) =
            message_dialog::confirm_exit(true, ctx, &message, self.discard_windows_buttons)
        else {
            return;
        };
        self.pending_document = None;
        if action == message_dialog::Action::Discard {
            DocumentAction::Exit.proceed(self, ctx);
        } else if action == message_dialog::Action::Accept
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("RGB palettes", &["pal"])
                .set_file_name(filename)
                .save_file()
        {
            let result = prepare_palette_export(&path)
                .map_err(|e| e.to_string())
                .and_then(|target| self.write_exit_palettes(storage, mono, &target));
            match result {
                Ok(()) => self.request_document(ctx, DocumentAction::Exit),
                Err(error) => self.error = Some(error),
            }
        }
    }

    fn write_exit_palettes(
        &mut self,
        storage: documents::Storage,
        mono: bool,
        target: &SaveTarget,
    ) -> Result<(), String> {
        if storage == self.storage() {
            return self.write_palette_target(target, mono);
        }
        self.inactive_palettes
            .as_mut()
            .filter(|p| p.storage() == storage)
            .ok_or("Palette session is unavailable")?
            .export(target, mono)
            .map_err(|e| e.to_string())
    }

    pub(super) fn close_map(&mut self) {
        self.save_ui = Default::default();
        // The original editor keeps colors and the selected set outside Tileset::clear.
        self.unloaded_palettes = self.palette_document().to_owned();
        self.loaded = None;
        self.layers.reset();
        self.roof_choices_available = false;
        self.textures.clear();
        self.reset_block_input();
        self.reset_document_view();
        self.status = "Map closed".into();
    }

    /// Clear gestures and copies of tiles in blocks when the document or storage format
    /// changes.
    pub(super) fn reset_block_input(&mut self) {
        self.block_clipboard = None;
        self.cancel_sidebar_gesture();
        self.paste_shortcut_handled = false;
        self.stroke.clear();
    }

    /// Reset the view after a document change. Use the configured margin for a new map and the
    /// origin for an empty workspace.
    pub(super) fn reset_document_view(&mut self) {
        self.history = Default::default();
        self.pending_document = None;
        self.selected = 0;
        self.block_hotkeys = Default::default();
        self.sidebar_reveal = None;
        self.reset_sidebar_scroll = true;
        self.reset_canvas_scroll = self.loaded.is_none();
        self.initial_canvas_scroll = self.loaded.is_some();
        self.canvas_scroll = Vec2::ZERO;
        self.canvas_pan.reset();
        self.sidebar_pan.reset();
        self.ruler_scroll = Vec2::ZERO;
        self.ruler_cursor = None;
        self.event_ui.clear_document_state();
    }

    pub(super) fn modified_filename(&self) -> String {
        let Some(loaded) = &self.loaded else {
            return "New Map".into();
        };
        let path = if loaded.document.map().differs_from_saved() {
            if !loaded.document.has_backing_file() {
                return "New Map".into();
            }
            loaded.document.path()
        } else if let Some(events) = &loaded.events
            && events.script().events().is_modified()
        {
            events.source().path()
        } else if let Some(assets) = &loaded.attributed_assets {
            if assets.tiles.model().is_modified() {
                return format!("{}.png", assets.tiles.name());
            } else if let Some(roof) = &assets.roof
                && roof.is_modified()
            {
                roof.source().path()
            } else {
                assets.blocks.path()
            }
        } else if let Some(tileset) = &loaded.tileset
            && tileset.tileset().is_modified()
        {
            // The main graphics file comes before the other files in the list.
            return tileset
                .source_files()
                .first()
                .map(|s| basename(s.path()))
                .unwrap_or_else(|| tileset.name().into());
        } else if let Some(roof) = loaded.tileset.as_ref().and_then(|t| t.roof())
            && roof.roof().tileset().is_modified()
        {
            roof.source().path()
        } else if let Some(blockset) = &loaded.blockset {
            blockset.path()
        } else {
            loaded.document.path()
        };
        basename(path)
    }

    pub(super) fn discard_dialog(&mut self, ctx: &egui::Context) {
        let Some(action) = &self.pending_document else {
            return;
        };
        let question = match action {
            DocumentAction::Exit => {
                if let Some((storage, mono)) = self.unexported_palettes() {
                    self.palette_exit_dialog(ctx, storage, mono);
                } else {
                    self.document_exit_dialog(ctx);
                }
                return;
            }
            DocumentAction::Close => "Close it anyway?".into(),
            DocumentAction::New => "Create a new map anyway?".into(),
            DocumentAction::Warp(path) => format!("Warp to {} anyway?", basename(path.path())),
            DocumentAction::Open | DocumentAction::OpenPath(_) => "Open another map anyway?".into(),
        };
        let message = format!(
            "{} has unsaved changes!\n\n{question}",
            self.modified_filename()
        );
        let (accept, cancel) = message_dialog::confirm(
            ctx,
            "unsaved",
            &message,
            self.discard_windows_buttons,
            ["OK", "Cancel"],
        );
        if cancel {
            self.pending_document = None;
        } else if accept && let Some(action) = self.pending_document.take() {
            action.proceed(self, ctx);
        }
    }

    fn document_exit_dialog(&mut self, ctx: &egui::Context) {
        let message = format!(
            "{} has unsaved changes!\n\nSave all modified files before exiting?",
            self.modified_filename()
        );
        if let Some(action) =
            message_dialog::confirm_exit(false, ctx, &message, self.discard_windows_buttons)
        {
            self.pending_document = None;
            match action {
                message_dialog::Action::Discard => DocumentAction::Exit.proceed(self, ctx),
                message_dialog::Action::Cancel => {}
                message_dialog::Action::Accept => {
                    self.save();
                    self.save_ui.exit_after_save = self.save_ui.busy() && self.error.is_none();
                }
            }
        }
    }
}

fn basename(path: &std::path::Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use polished_map_core::{
        BlockCommand, ColorSlot, EventCommand, PaletteCommand, PaletteSet, TileCommand,
    };
    use polished_map_project::EventDocument;
    use std::{fs, path::Path};

    fn dirty(editor: &mut Editor, root: &Path, domain: &str) {
        if domain == "map" {
            editor.apply(Command::Paint {
                points: vec![Point { x: 0, y: 0 }],
                block: 1,
            });
            return;
        }
        let loaded = editor.loaded.as_mut().unwrap();
        let paint = TileCommand::Paint {
            tile: 0,
            points: vec![Point { x: 0, y: 0 }],
            hue: 3,
        };
        match domain {
            "events" => {
                let path = root.join("Map.asm");
                fs::write(&path, "Map_Events:\n\twarp_event 0, 0, MAP, 1\n").unwrap();
                let mut events = EventDocument::open(&path).unwrap();
                events
                    .apply(&[EventCommand::Move {
                        index: 0,
                        x: 1,
                        y: 0,
                    }])
                    .unwrap();
                loaded.events = Some(events);
            }
            "tiles" => loaded
                .tileset
                .as_mut()
                .unwrap()
                .apply_batch(&[paint])
                .unwrap(),
            "roof" => loaded
                .tileset
                .as_mut()
                .unwrap()
                .roof_mut()
                .unwrap()
                .roof_mut()
                .apply_batch(&[paint])
                .unwrap(),
            "blocks" => loaded
                .blockset
                .as_mut()
                .unwrap()
                .blockset_mut()
                .apply(&BlockCommand::Set {
                    block: 0,
                    tiles: [1; 16],
                })
                .unwrap(),
            _ => panic!("unknown domain"),
        }
    }

    fn edit_palettes(editor: &mut Editor, ctx: &egui::Context) {
        let mut palettes = editor.palette_document().to_owned();
        palettes
            .apply_batch(&[PaletteCommand::SetRgb {
                slot: ColorSlot {
                    set: PaletteSet::Custom,
                    palette: 0,
                    hue: 0,
                },
                rgb: [17, 34, 51],
            }])
            .unwrap();
        palettes.select(PaletteSet::Custom);
        editor.commit_palettes(ctx, palettes).unwrap();
    }

    fn source_bytes(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        fn collect(path: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(path).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    collect(&path, files);
                } else {
                    files.push((path.clone(), fs::read(path).unwrap()));
                }
            }
        }
        let mut files = Vec::new();
        collect(root, &mut files);
        files.sort_by(|a, b| a.0.cmp(&b.0));
        files
    }

    #[test]
    fn close_clears_document_state_but_preserves_palettes_and_view_preferences() {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, true);
        let before = source_bytes(dir.path());
        let ctx = h.ctx.clone();
        edit_palettes(h.state_mut(), &ctx);
        let palette_hash = h.state().palette_document().content_hash();
        let editor = h.state_mut();
        editor.selected = 1;
        editor.copy_block();
        editor.sidebar_drag = Some(1);
        editor.stroke.push(Point { x: 0, y: 0 });
        editor.canvas_scroll = Vec2::new(35.0, 47.0);
        editor.ruler_scroll = editor.canvas_scroll;
        editor.zoom = true.into();
        editor.rulers = true;
        editor.ids = true;
        editor.hex = true;
        editor.grid = false;
        editor.event_ui.mode = true;
        editor.event_ui.show = false;
        editor.event_ui.warp_ids = false;
        editor.event_ui.auto_load = false;
        editor.event_ui.game_boy = true;
        editor.event_ui.drag = Some(0);
        editor.event_ui.hovered_event = Some(0);
        assert!(
            !editor.is_modified(),
            "palette-only edits do not trigger source unsaved guard"
        );
        editor.request_document(&ctx, DocumentAction::Close);
        assert!(editor.loaded.is_none());
        assert!(editor.textures.is_empty());
        assert!(editor.block_clipboard.is_none());
        assert!(editor.sidebar_drag.is_none());
        assert!(editor.stroke.is_empty());
        assert_eq!(editor.selected, 0);
        assert_eq!(editor.canvas_scroll, Vec2::ZERO);
        assert_eq!(editor.ruler_scroll, Vec2::ZERO);
        assert!(editor.reset_canvas_scroll && editor.reset_sidebar_scroll);
        assert!(editor.event_ui.drag.is_none() && editor.event_ui.hovered_event.is_none());
        assert!(
            editor.zoom.enlarged() && editor.rulers && editor.ids && editor.hex && !editor.grid
        );
        assert!(editor.event_ui.mode && editor.event_ui.game_boy);
        assert!(!editor.event_ui.show && !editor.event_ui.warp_ids && !editor.event_ui.auto_load);
        assert_eq!(editor.palette_document().content_hash(), palette_hash);
        assert!(editor.palette_document().is_modified() && editor.palette_monochrome());
        assert!(editor.pending_document.is_none());
        editor.request_document(&ctx, DocumentAction::Close); // empty close is harmless and retains session state
        assert_eq!(editor.palette_document().content_hash(), palette_hash);
        h.run();
        assert_eq!(source_bytes(dir.path()), before);
        h.state_mut().prepare_palettes();
        h.run();
        assert!(h.state().palette_form.is_some());
    }

    #[test]
    fn ng_history_preserves_edit_order_and_dirty_domains() {
        let (dir, mut h) = crate::editor::roof_editor_tests::fixture();
        let ctx = h.ctx.clone();
        let editor = h.state_mut();
        let path = dir.path().join("Map.asm");
        fs::write(&path, "Map_Events:\n\twarp_event 0, 0, MAP, 1\n").unwrap();
        editor.loaded.as_mut().unwrap().events = Some(EventDocument::open(&path).unwrap());
        let event_x = |e: &Editor| {
            e.loaded
                .as_ref()
                .unwrap()
                .events
                .as_ref()
                .unwrap()
                .script()
                .events()
                .entries()[0]
                .definition()
                .x
        };
        dirty(editor, dir.path(), "map");
        editor.event_action(event_workflows::EventAction::Move(0, 1, 0), &ctx);
        editor.apply(Command::Resize {
            width: 3,
            height: 1,
            anchor: ResizeAnchor::TopRight,
        });
        assert_eq!(event_x(editor), 3);
        assert!(editor.apply_block_commands(
            &ctx,
            &[BlockCommand::Set {
                block: 0,
                tiles: [1; 16]
            }]
        ));
        editor.test_tile_edit(&ctx, false);
        editor.test_tile_edit(&ctx, true);
        edit_palettes(editor, &ctx);
        assert!(editor.palette_document().is_modified());
        editor.navigate_history(&ctx, false);
        assert!(!editor.palette_document().is_modified());
        editor.navigate_history(&ctx, false);
        assert!(!editor.loaded.as_ref().unwrap().roof_modified());
        editor.navigate_history(&ctx, false);
        assert!(
            !editor
                .loaded
                .as_ref()
                .unwrap()
                .tileset
                .as_ref()
                .unwrap()
                .tileset()
                .is_modified()
        );
        editor.navigate_history(&ctx, false);
        assert!(
            !editor
                .loaded
                .as_ref()
                .unwrap()
                .blockset
                .as_ref()
                .unwrap()
                .blockset()
                .is_modified()
        );
        editor.navigate_history(&ctx, false);
        assert_eq!(event_x(editor), 1);
        assert_eq!(editor.loaded.as_ref().unwrap().document.map().width(), 2);
        editor.navigate_history(&ctx, false);
        assert_eq!(event_x(editor), 0);
        editor.navigate_history(&ctx, false);
        assert!(!editor.is_modified() && !editor.can_history(false));
        for _ in 0..7 {
            editor.navigate_history(&ctx, true);
        }
        assert!(editor.is_modified() && editor.palette_document().is_modified());
        assert_eq!(event_x(editor), 3);
        editor.navigate_history(&ctx, false);
        dirty(editor, dir.path(), "map");
        assert!(!editor.can_history(true));
        editor.close_map();
        assert!(!editor.can_history(false));
    }

    #[test]
    fn ng_resize_undo_keeps_saved_baseline() {
        let (_dir, mut h) = crate::editor::roof_editor_tests::fixture();
        let ctx = h.ctx.clone();
        let editor = h.state_mut();
        editor.apply(Command::Resize {
            width: 3,
            height: 1,
            anchor: ResizeAnchor::TopLeft,
        });
        editor.save_map();
        assert!(!editor.is_modified());
        editor.navigate_history(&ctx, false);
        assert!(editor.is_modified());
        editor.navigate_history(&ctx, true);
        assert!(!editor.is_modified());
    }

    #[test]
    fn ng_exit_waits_for_all_saved_files_and_stops_on_conflict() {
        for domains in [&["map"][..], &["blocks"], &["blocks", "map"], &["conflict"]] {
            let (dir, mut h) = crate::editor::roof_editor_tests::fixture();
            let conflict = domains == ["conflict"];
            for domain in domains {
                dirty(
                    h.state_mut(),
                    dir.path(),
                    if conflict { "map" } else { domain },
                );
            }
            let ctx = h.ctx.clone();
            h.state_mut().request_document(&ctx, DocumentAction::Exit);
            h.run();
            h.get_by_label("Cancel").click();
            h.run();
            assert!(
                h.state().is_modified() && h.state().pending_document != Some(DocumentAction::Exit)
            );
            if conflict {
                std::fs::write(h.state().loaded.as_ref().unwrap().document.path(), [42, 42])
                    .unwrap();
            }
            h.state_mut().request_document(&ctx, DocumentAction::Exit);
            h.run();
            h.get_by_label("Save and Exit").click();
            h.run();
            for _ in domains {
                if conflict {
                    break;
                }
                assert!(!h.state().exit_approved);
                h.get_by_label("OK").click();
                h.run();
            }
            assert_eq!(h.state().exit_approved, !conflict);
            assert_eq!(h.state().is_modified(), conflict);
        }
    }

    #[test]
    fn every_dirty_domain_warns_and_cancel_preserves_then_accept_closes_without_writes() {
        for (domain, filename) in [
            ("map", "Map.2x1.blk"),
            ("events", "Map.asm"),
            ("tiles", "demo.2bpp"),
            ("roof", "demo.2bpp"),
            ("blocks", "demo_metatiles.bin"),
        ] {
            let (dir, mut h) = crate::editor::roof_editor_tests::fixture();
            dirty(h.state_mut(), dir.path(), domain);
            let before = source_bytes(dir.path());
            assert_eq!(h.state().modified_filename(), filename);
            h.get_by_label("File").click();
            h.run();
            h.get_by_role_and_label(egui::Role::MenuItem, "Close")
                .click();
            h.run();
            h.get_by_label(&format!(
                "{filename} has unsaved changes!\n\nClose it anyway?"
            ));
            assert!(h.state().pending_document == Some(DocumentAction::Close));
            h.get_by_label("Cancel").click();
            h.run();
            assert!(h.state().loaded.is_some() && h.state().is_modified());
            assert!(h.state().pending_document.is_none());
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
            h.run();
            h.get_by_label("OK").click();
            h.run();
            assert!(h.state().loaded.is_none());
            assert_eq!(source_bytes(dir.path()), before, "{domain}");
        }
    }

    #[test]
    fn save_map_writes_only_map_and_leaves_other_domains_dirty_with_history() {
        let (dir, mut h) = crate::editor::roof_editor_tests::fixture();
        for domain in ["map", "events", "tiles", "roof", "blocks"] {
            dirty(h.state_mut(), dir.path(), domain);
        }
        let before = source_bytes(dir.path());
        // The warning shows the first change in the original priority order.
        assert_eq!(h.state().modified_filename(), "Map.2x1.blk");
        h.get_by_label("File").click();
        h.run();
        h.get_by_role_and_label(egui::Role::MenuItem, "Save Map")
            .click();
        h.run();
        assert!(h.state().error.is_none());
        assert_eq!(fs::read(dir.path().join("Map.2x1.blk")).unwrap(), [1, 1]);
        let loaded = h.state().loaded.as_ref().unwrap();
        assert!(!loaded.document.map().is_modified());
        assert!(loaded.document.map().can_undo());
        assert!(
            loaded
                .events
                .as_ref()
                .unwrap()
                .script()
                .events()
                .is_modified()
        );
        assert!(loaded.tileset.as_ref().unwrap().tileset().is_modified());
        assert!(
            loaded
                .tileset
                .as_ref()
                .unwrap()
                .roof()
                .unwrap()
                .roof()
                .tileset()
                .is_modified()
        );
        assert!(loaded.blockset.as_ref().unwrap().blockset().is_modified());
        assert_eq!(h.state().modified_filename(), "Map.asm");
        for (path, bytes) in before {
            if path.file_name().unwrap() != "Map.2x1.blk" {
                assert_eq!(fs::read(path).unwrap(), bytes);
            }
        }
        // The separate action must keep concurrent map edits.
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 1, y: 0 }],
            block: 0,
        });
        fs::write(dir.path().join("Map.2x1.blk"), [0, 0]).unwrap();
        h.state_mut().save_map();
        assert!(h.state().error.is_some());
        assert!(h.state().loaded.is_some());
        assert_eq!(fs::read(dir.path().join("Map.2x1.blk")).unwrap(), [0, 0]);
    }

    #[test]
    fn palette_exit_warning_names_the_edits_and_requires_a_choice() {
        for windows in [true, false] {
            let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
            let ctx = h.ctx.clone();
            edit_palettes(h.state_mut(), &ctx);
            dirty(h.state_mut(), dir.path(), "map");
            h.state_mut().discard_windows_buttons = windows;
            h.state_mut().request_document(&ctx, DocumentAction::Exit);
            h.run();
            h.get_by_label("Your palettes have unsaved changes!\nMap.2x1.blk also has unsaved changes.\n\nExport the palettes before exiting?");
            let export = h.get_by_label("Export palettes").rect();
            let discard = h.get_by_label("Discard and Exit").rect();
            let cancel = h.get_by_label("Cancel").rect();
            assert_eq!(export.top(), cancel.top());
            assert!(discard.center().x > export.center().x.min(cancel.center().x));
            assert!(discard.center().x < export.center().x.max(cancel.center().x));
            assert_eq!(export.left() < cancel.left(), windows);
            #[cfg(feature = "visual-tests")]
            if windows {
                h.remove_cursor();
                h.run();
                h.snapshot("palette-exit-warning");
            }
            h.key_press(egui::Key::Escape);
            h.run();
            assert!(
                h.state().pending_document != Some(DocumentAction::Exit)
                    && !h.state().exit_approved
            );
            assert!(h.state().is_modified() && h.state().palette_document().is_modified());
            h.state_mut().request_document(&ctx, DocumentAction::Exit);
            h.run();
            h.get_by_label("Discard and Exit").click();
            h.run();
            assert!(h.state().exit_approved);
            assert_eq!(fs::read(dir.path().join("Map.2x1.blk")).unwrap(), [0, 1]);
        }
    }

    #[test]
    fn exit_exports_cached_and_visible_palettes_without_discarding_the_other_draft() {
        let dir = tempfile::tempdir().unwrap();
        let mut editor = Editor::default();
        let context = egui::Context::default();
        edit_palettes(&mut editor, &context);
        let mut cached = polished_map_project::attributed::PaletteDocument::default();
        cached.mark_modified();
        editor.inactive_palettes = Some(cached.into());
        let target = prepare_palette_export(&dir.path().join("active.pal")).unwrap();
        fs::write(target.path(), "other writer").unwrap();
        let (active, mono) = editor.unexported_palettes().unwrap();
        assert!(editor.write_exit_palettes(active, mono, &target).is_err());
        assert!(editor.palette_document().is_modified());
        let target = prepare_palette_export(&dir.path().join("active-copy.pal")).unwrap();
        editor.write_exit_palettes(active, mono, &target).unwrap();
        let (other, mono) = editor.unexported_palettes().unwrap();
        assert!(other == documents::Storage::BlockOccurrences && !mono);
        let target = prepare_palette_export(&dir.path().join("cached.pal")).unwrap();
        editor.write_exit_palettes(other, mono, &target).unwrap();
        assert!(editor.unexported_palettes().is_none());
    }

    #[test]
    fn system_quit_checks_unsaved_palettes_and_allows_cancel() {
        let mut h = egui_kittest::Harness::builder().build_eframe(|cc| Editor::new(cc));
        let ctx = h.ctx.clone();
        edit_palettes(h.state_mut(), &ctx);
        h.state_mut().system_items(&ctx, Some("File/Exit"), false);
        assert!(h.state().pending_document != Some(DocumentAction::Exit));
        h.state_mut().system_items(&ctx, Some("File/Exit"), true);
        h.run();
        assert!(h.state().pending_document == Some(DocumentAction::Exit));
        h.get_by_label("Cancel").click();
        h.run();
        assert!(
            h.state().pending_document != Some(DocumentAction::Exit) && !h.state().exit_approved
        );
        assert!(h.state().unexported_palettes().is_some());
    }

    #[test]
    fn exit_requires_an_explicit_choice_and_acknowledged_save() {
        #[cfg(feature = "visual-tests")]
        let mut snapshots = egui_kittest::SnapshotResults::new();
        for windows in [false, true] {
            let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
            dirty(h.state_mut(), dir.path(), "map");
            h.state_mut().discard_windows_buttons = windows;
            h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::F4);
            h.run();
            assert!(
                h.state().pending_document == Some(DocumentAction::Exit)
                    && !h.state().exit_approved
            );
            h.get_by_label(
                "Map.2x1.blk has unsaved changes!\n\nSave all modified files before exiting?",
            );
            assert_eq!(
                h.get_by_label("Save and Exit").rect().left()
                    < h.get_by_label("Cancel").rect().left(),
                windows
            );
            #[cfg(feature = "visual-tests")]
            {
                h.remove_cursor();
                h.run();
                h.snapshot(if windows {
                    "discard-exit-windows"
                } else {
                    "discard-exit-unix"
                });
            }
            h.key_press(egui::Key::Escape);
            h.run();
            assert!(
                h.state().pending_document != Some(DocumentAction::Exit)
                    && !h.state().exit_approved
            );
            assert!(h.state().loaded.is_some() && h.state().is_modified());
            h.get_by_label("File").click();
            h.run();
            h.get_by_role_and_label(egui::Role::MenuItem, "Exit")
                .click();
            h.run();
            h.key_press(egui::Key::Enter);
            h.run();
            assert!(!h.state().exit_approved && h.state().is_modified());
            h.get_by_label("Save and Exit").click();
            h.run();
            assert!(!h.state().exit_approved && !h.state().is_modified());
            h.get_by_label("OK").click();
            h.run();
            assert!(h.state().exit_approved);
            assert_ne!(fs::read(dir.path().join("Map.2x1.blk")).unwrap(), [0, 1]);
            #[cfg(feature = "visual-tests")]
            snapshots.extend_harness(&mut h);
        }
        let mut editor = Editor::default();
        let ctx = egui::Context::default();
        edit_palettes(&mut editor, &ctx);
        ctx.begin_pass(Default::default());
        editor.request_document(&ctx, DocumentAction::Exit);
        let mut output = ctx.end_pass();
        // This command test uses no renderer.
        output.textures_delta.clear();
        assert!(!editor.exit_approved && editor.pending_document.is_some());
        assert!(!output.viewport_output.values().any(|v| {
            v.commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
        }));
    }

    #[test]
    fn quit_shortcut_waits_for_the_root_and_checks_unsaved_work() {
        use egui::{Key, Modifiers, os::OperatingSystem};
        for os in [OperatingSystem::Nix, OperatingSystem::Windows] {
            let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
            h.ctx.set_os(os);
            dirty(h.state_mut(), dir.path(), "map");
            h.state_mut().prepare_resize();
            h.run();
            let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
            h.key_press_modifiers(ctrl, Key::Q);
            h.run();
            assert!(h.state().resize_form.is_some());
            h.key_press(Key::Escape);
            h.run();
            assert!(h.state().resize_form.is_none());
            assert!(h.state().pending_document.is_none() && !h.state().exit_approved);

            h.key_press_modifiers(ctrl, Key::Q);
            h.run();
            assert_eq!(h.state().pending_document, Some(DocumentAction::Exit));
            assert!(!h.state().exit_approved);
            h.key_press(Key::Escape);
            h.run();
            assert!(h.state().is_modified() && !h.state().exit_approved);
        }
    }

    #[test]
    fn close_shortcut_respects_modal_guard_and_event_unload_binding() {
        let (dir, mut h) = crate::editor::tileset_editor_tests::fixture(false, false);
        dirty(h.state_mut(), dir.path(), "events");
        h.state_mut()
            .loaded
            .as_mut()
            .unwrap()
            .events
            .as_mut()
            .unwrap()
            .save()
            .unwrap();
        h.key_press_modifiers(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::W,
        );
        h.run();
        assert!(h.state().loaded.as_ref().unwrap().events.is_none());
        h.state_mut().prepare_resize();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
        h.run();
        assert!(h.state().loaded.is_some());
        assert!(h.state().pending_document.is_none());
        h.get_by_label("Cancel").click();
        h.run();
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(!h.state().exit_approved);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
        h.run();
        assert!(h.state().loaded.is_none());
    }
}

#[cfg(test)]
mod navigation_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn first_navigation_request_owns_the_prompt_until_cancel_or_accept() {
        let (dir, mut h) = super::super::tileset_editor_tests::fixture(false, false);
        h.state_mut().apply(Command::Paint {
            points: vec![Point { x: 0, y: 0 }],
            block: 1,
        });
        h.state_mut()
            .recent_maps
            .remember(dir.path().join("recent.2x1.blk"));
        // Native key events can arrive in a batch before one editor frame.
        for (key, modifiers) in [
            (egui::Key::Num1, egui::Modifiers::ALT),
            (egui::Key::W, egui::Modifiers::COMMAND),
            (egui::Key::N, egui::Modifiers::COMMAND),
            (egui::Key::S, egui::Modifiers::COMMAND),
            (egui::Key::Z, egui::Modifiers::COMMAND),
        ] {
            h.input_mut().events.push(egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat: false,
                modifiers,
            });
        }
        h.run();
        assert_eq!(
            std::fs::read(dir.path().join("Map.2x1.blk")).unwrap(),
            [0, 1]
        );
        assert_eq!(
            h.state().loaded.as_ref().unwrap().document.map().blocks(),
            [1, 1]
        );
        assert!(
            h.query_by_label("Map.2x1.blk has unsaved changes!\n\nOpen another map anyway?")
                .is_some()
        );
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(h.state().is_modified());
        assert!(h.state().loaded.is_some() && !h.state().interaction_blocked());
        // Reverse the sequence. If Recent always has priority over Close, the prompt resumes
        // the wrong action.
        for (key, modifiers) in [
            (egui::Key::W, egui::Modifiers::COMMAND),
            (egui::Key::Num1, egui::Modifiers::ALT),
        ] {
            h.input_mut().events.push(egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat: false,
                modifiers,
            });
        }
        h.run();
        h.get_by_label("Map.2x1.blk has unsaved changes!\n\nClose it anyway?");
        h.get_by_label("OK").click();
        h.run();
        assert!(h.state().loaded.is_none() && !h.state().interaction_blocked());
        assert!(!h.state().exit_approved);
    }
}
