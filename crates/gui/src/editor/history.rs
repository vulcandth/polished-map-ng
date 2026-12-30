//! Undo and redo for accepted edits. Paint uses the core map history. Other edits store one
//! reversible state each.
use super::*;
use polished_map_project::attributed;
use std::{collections::VecDeque, mem::swap};

#[derive(Default)]
pub(super) struct History {
    past: VecDeque<Step>,
    future: VecDeque<Step>,
}

pub(super) enum Step {
    Paint,
    Resize(
        Box<polished_map_core::Map>,
        Option<Box<documents::EventDocument>>,
    ),
    Events(Box<documents::EventDocument>),
    Blocks(Box<polished_map_core::Blockset>),
    Attributes(Box<polished_map_core::attributed::AttributeBlockset>),
    Classic(Box<ClassicTilesetDocument>),
    Tiles(Box<attributed::TilesetDocument>),
    Roof(Box<Option<attributed::RoofDocument>>),
    Palette(Box<documents::PaletteDocument>),
}

impl History {
    pub fn record(&mut self, step: Step) {
        self.future.clear();
        // Keep the limit at or below the core paint history limit.
        if self.past.len() == 100 {
            self.past.pop_front();
        }
        self.past.push_back(step);
    }

    // After a save or replacement, discard states with an obsolete source hash.
    // Keep the resize step for a paint command from a different map size.
    fn forget(&mut self, remove: impl Fn(&Step) -> bool) {
        for stack in [&mut self.past, &mut self.future] {
            if let Some(index) = stack
                .iter()
                .rposition(|s| matches!(s, Step::Resize(..)) && remove(s))
            {
                stack.drain(..=index);
            }
            stack.retain(|s| !remove(s));
        }
    }
    pub fn events_changed(&mut self) {
        self.forget(|s| matches!(s, Step::Events(_) | Step::Resize(..)));
    }
    pub fn blocks_saved(&mut self) {
        self.forget(|s| matches!(s, Step::Blocks(_) | Step::Attributes(_)));
    }
    pub fn graphics_changed(&mut self) {
        self.forget(|s| matches!(s, Step::Classic(_) | Step::Tiles(_) | Step::Roof(_)));
    }
    pub fn palettes_saved(&mut self) {
        self.forget(|s| matches!(s, Step::Palette(_)));
    }
}

impl Step {
    fn swap_asset(&mut self, l: &mut Loaded) -> Result<(), String> {
        match self {
            Self::Blocks(old) => swap(
                &mut **old,
                l.blockset.as_mut().ok_or("No blockset")?.blockset_mut(),
            ),
            Self::Attributes(old) => swap(
                &mut **old,
                l.attributed_assets
                    .as_mut()
                    .ok_or("No attributed blocks")?
                    .blocks
                    .blockset_mut(),
            ),
            Self::Classic(old) => {
                let current = l.tileset.as_mut().ok_or("No tileset")?;
                swap(old.palettes_mut(), current.palettes_mut());
                swap(&mut **old, current);
            }
            Self::Tiles(old) => swap(
                &mut **old,
                &mut l.attributed_assets.as_mut().ok_or("No tileset")?.tiles,
            ),
            Self::Roof(old) => swap(
                &mut **old,
                &mut l.attributed_assets.as_mut().ok_or("No roof")?.roof,
            ),
            _ => return Err("Wrong history domain".into()),
        }
        Ok(())
    }

    fn restore(
        &mut self,
        editor: &mut Editor,
        ctx: &egui::Context,
        redo: bool,
    ) -> Result<(), String> {
        if let Self::Palette(old) = self {
            let current = editor.palette_document().to_owned();
            let mut draft = (**old).clone();
            draft.select(current.selected());
            editor.install_palettes(ctx, draft)?;
            **old = current;
            return Ok(());
        }
        let l = editor.loaded.as_mut().ok_or("No map loaded")?;
        match self {
            Self::Paint => {
                let map = l.document.map_mut();
                if !(if redo { map.redo() } else { map.undo() }) {
                    return Err("No matching map edit".into());
                }
            }
            Self::Resize(map, events) => {
                let current = l.events.take();
                l.events = events.take().map(|e| *e);
                *events = current.map(Box::new);
                l.document.map_mut().swap_edits(map);
                editor.reset_canvas_scroll = true;
                editor.initial_canvas_scroll = false;
                editor.ruler_cursor = None;
            }
            Self::Events(old) => swap(&mut **old, l.events.as_mut().ok_or("No events")?),
            _ => {
                self.swap_asset(l)?;
                let prepared = l
                    .refresh_graphics()
                    .and_then(|g| Ok((documents::block_textures(ctx, &g)?, g)));
                match prepared {
                    Ok((textures, graphics)) => {
                        l.graphics = graphics;
                        editor.replace_block_textures(textures);
                        editor.reconcile_block_selection();
                    }
                    Err(e) => {
                        self.swap_asset(l)?;
                        return Err(e);
                    }
                }
            }
        }
        Ok(())
    }
}

impl Editor {
    pub(super) fn can_history(&self, redo: bool) -> bool {
        if redo {
            !self.history.future.is_empty()
        } else {
            !self.history.past.is_empty()
        }
    }

    pub(super) fn navigate_history(&mut self, ctx: &egui::Context, redo: bool) {
        let stack = if redo {
            &mut self.history.future
        } else {
            &mut self.history.past
        };
        let Some(mut step) = stack.pop_back() else {
            return;
        };
        let result = step.restore(self, ctx, redo);
        // If the operation fails, return the state to its original stack.
        let to_past = if result.is_ok() { redo } else { !redo };
        if to_past {
            self.history.past.push_back(step);
        } else {
            self.history.future.push_back(step);
        }
        if let Err(error) = result {
            self.error = Some(error);
        }
    }
}
