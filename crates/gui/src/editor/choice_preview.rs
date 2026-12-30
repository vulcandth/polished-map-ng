//! Read-only previews for Change Roof and Change Tileset.
//! The preview and OK use the same file search and decoders. Only OK replaces the document.
//! One worker prepares the image. Show the result only if it matches the current selection.
use super::*;
use polished_map_core::Tile;

mod dialog;
pub(super) use dialog::{Choices, Form};

const TILE_PIXELS: usize = 8;
const TILESET_COLUMNS: usize = 16;
const TILESET_SCALE: f32 = 2.0;

#[derive(Clone, PartialEq, Eq)]
struct Request {
    root: PathBuf,
    name: Option<String>,
    roof: bool,
}

impl Request {
    fn scale(&self) -> f32 {
        if self.roof { 6.0 } else { TILESET_SCALE }
    }

    fn new(editor: &Editor, name: Option<&str>, roof: bool) -> Option<Self> {
        Some(Self {
            root: editor.loaded.as_ref()?.tileset_location()?.0.to_owned(),
            name: name.map(str::to_owned),
            roof,
        })
    }

    fn load(&self) -> Result<egui::ColorImage, String> {
        self.read().map_err(|error| error.to_string())
    }

    fn read(&self) -> Result<egui::ColorImage, polished_map_project::ProjectError> {
        let name = self.name.as_deref().expect("named preview request");
        if self.roof {
            let roof =
                polished_map_project::RoofDocument::open_in_project(&self.root, name, [0; 9])?;
            return Ok(sheet(roof.roof().tileset().tiles(), true));
        }
        let storage =
            polished_map_project::detect_tileset_format(&self.root, name).map_err(|e| {
                polished_map_project::ProjectError::Format {
                    path: self.root.join(name),
                    message: e.to_string(),
                }
            })?;
        let tiles = match storage.attribute_storage() {
            documents::Storage::TilePaletteMap => ClassicTilesetDocument::open_in_project(
                &self.root,
                name,
                &ClassicGraphicsOptions {
                    monochrome: true,
                    allow_256: true,
                    ..Default::default()
                },
            )?
            .tileset()
            .tiles()
            .to_vec(),
            documents::Storage::BlockOccurrences => {
                polished_map_project::attributed::TilesetDocument::open_in_project(
                    &self.root,
                    name,
                    Default::default(),
                )?
                .model()
                .tiles()
                .to_vec()
            }
        };
        Ok(sheet(&tiles, false))
    }
}

fn sheet(tiles: &[Tile], roof: bool) -> egui::ColorImage {
    let columns = if roof { 3 } else { TILESET_COLUMNS };
    let rows = tiles.len().div_ceil(columns);
    let width = columns * TILE_PIXELS;
    let height = rows * TILE_PIXELS;
    let mut pixels = vec![Color32::WHITE; width * height];
    for (index, tile) in tiles.iter().enumerate() {
        let row = if roof {
            rows - 1 - index / columns
        } else {
            index / columns
        };
        for (p, hue) in tile.hues().iter().enumerate() {
            let x = (index % columns) * TILE_PIXELS + p % TILE_PIXELS;
            let y = row * TILE_PIXELS + p / TILE_PIXELS;
            pixels[y * width + x] = Color32::from_gray([255, 85, 170, 0][usize::from(*hue)]);
        }
    }
    egui::ColorImage::new([width, height], pixels)
}

#[derive(Default)]
struct Preview {
    wanted: Option<Request>,
    worker: Option<(Request, mpsc::Receiver<Result<egui::ColorImage, String>>)>,
    result: Option<Result<egui::TextureHandle, String>>,
    // Keep the previous footprint while the next choice is loading.
    size: Vec2,
}

impl Preview {
    /// The first native window measurement happens before the worker can
    /// finish. Reserve the open document's sheet without another file read.
    fn for_tileset(loaded: &Loaded) -> Self {
        let count = if let Some(assets) = &loaded.attributed_assets {
            assets.tiles.model().tiles().len()
        } else {
            loaded
                .tileset
                .as_ref()
                .map_or(0, |t| t.tileset().tiles().len())
        };
        let rows = count.div_ceil(TILESET_COLUMNS);
        Self {
            size: Vec2::new(TILESET_COLUMNS as f32, rows as f32)
                * TILE_PIXELS as f32
                * TILESET_SCALE,
            ..Default::default()
        }
    }

    /// Accept a completed image before the form measures and paints it.
    fn poll(&mut self, ctx: &egui::Context) {
        let Some((request, rx)) = &self.worker else {
            return;
        };
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Disconnected) => Err("Preview worker stopped".into()),
            Err(mpsc::TryRecvError::Empty) => return,
        };
        if self.wanted.as_ref() == Some(request) {
            self.result = Some(result.map(|image| {
                let texture = ctx.load_texture(
                    "selected-graphics-preview",
                    image,
                    egui::TextureOptions::NEAREST,
                );
                self.size = texture.size_vec2() * request.scale();
                texture
            }));
        }
        self.worker = None;
        ctx.request_repaint();
    }

    fn show(&mut self, ui: &mut egui::Ui, request: Option<Request>) {
        if self.wanted != request {
            self.wanted = request;
            self.result = None;
        }
        let Some(request) = &self.wanted else { return };
        if request.name.is_none() {
            ui.centered_and_justified(|ui| {
                ui.label("No roof");
            });
            return;
        }
        if self.result.is_none() && self.worker.is_none() {
            let work = request.clone();
            let ctx = ui.ctx().clone();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(work.load());
                ctx.request_repaint();
            });
            self.worker = Some((request.clone(), rx));
        }
        match &self.result {
            Some(Ok(texture)) => {
                let image = egui::Image::new((texture.id(), self.size))
                    .alt_text("Selected graphics preview");
                if self.size.y <= ui.available_height() {
                    ui.add(image);
                } else {
                    let scroll = widgets::scrollbar::fixed(ui, self.size, Vec2::ZERO);
                    let tile_size = TILE_PIXELS as f32 * request.scale();
                    widgets::scrollbar::show(
                        ui,
                        scroll,
                        "graphics-preview-scroll",
                        tile_size,
                        |ui, _| {
                            ui.add(image);
                        },
                    );
                }
            }
            Some(Err(error)) => {
                ui.label(format!("Preview unavailable: {error}"));
            }
            None => {
                ui.label("Loading preview…");
            }
        }
    }
}

#[cfg(test)]
pub(super) fn choose_and_accept(
    h: &mut egui_kittest::Harness<'_, Editor>,
    current: &str,
    next: &str,
) {
    use egui_kittest::kittest::Queryable;

    h.get_by_label(current).click();
    h.run();
    h.get_by_label(next).click();
    h.run();
    // Accept without waiting for the background preview, as a user can.
    h.get_by_label("OK").click();
    h.run();
}

#[cfg(test)]
pub(super) fn wait_for_preview(h: &mut egui_kittest::Harness<'_, Editor>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        h.run();
        let preview = h
            .state()
            .roof_choice_form
            .as_ref()
            .map(|f| &f.preview)
            .or_else(|| h.state().tileset_choice_form.as_ref().map(|f| &f.preview))
            .unwrap();
        if preview.result.is_some() || preview.wanted.as_ref().is_some_and(|r| r.name.is_none()) {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "preview timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[cfg(test)]
pub(super) fn scroll_to_last_choice(
    h: &mut egui_kittest::Harness<'_, Editor>,
    current: &str,
    last: &str,
    bounds: Rect,
) {
    use egui_kittest::kittest::Queryable;
    let combo = h.get_by_label(current).rect();
    h.get_by_label(current).click();
    h.run();
    // Exercise the actual popup while its preview has its own scroll area.
    let down = h.get_by_label("Scroll down").rect();
    assert_eq!(down.width(), widgets::scrollbar::WIDTH);
    assert!(bounds.contains_rect(down));
    h.get_by_label("Scroll down").click();
    h.run();
    assert!(h.ctx.any_popup_open());
    h.get_by_label("Scroll up").click();
    h.run();
    h.hover_at(combo.center() + Vec2::new(0.0, 60.0));
    h.run();
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        delta: Vec2::new(0.0, -10000.0),
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
    let last_rect = h.get_by_label(last).rect();
    assert!(
        bounds.contains_rect(last_rect),
        "last item must be reachable inside the bounded client: {last_rect:?} vs {bounds:?}"
    );
    h.get_by_label(last).click();
    h.run();
    assert!(!h.ctx.any_popup_open());
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn tileset_preview_fits_full_sheets_or_reserves_screen_space() {
        let size = |height, screen| dialog::tileset_client_size(Vec2::new(256.0, height), screen);
        assert_eq!(size(256.0, 768.0), Vec2::new(280.0, 346.0));
        assert_eq!(size(512.0, 698.0), Vec2::new(280.0, 602.0));
        assert_eq!(size(512.0, 697.0), Vec2::new(292.0, 601.0));
        assert_eq!(size(512.0, 600.0), Vec2::new(292.0, 504.0));
        assert_eq!(size(4096.0, 1080.0), Vec2::new(292.0, 984.0));
    }

    fn painted_sheet(h: &Harness<'_, Editor>) -> (Rect, Rect) {
        let preview = &h.state().tileset_choice_form.as_ref().unwrap().preview;
        let id = preview.result.as_ref().unwrap().as_ref().unwrap().id();
        let painted = h
            .output()
            .shapes
            .iter()
            .find(|s| s.shape.texture_id() == id)
            .unwrap();
        let egui::Shape::Rect(image) = &painted.shape else {
            panic!("expected a textured sheet");
        };
        (image.rect, painted.clip_rect)
    }

    fn preview_bars(h: &Harness<'_, Editor>) -> Vec<Rect> {
        let bounds = h.state().tileset_choice_form.as_ref().unwrap().bounds;
        h.get_all_by_role(egui::Role::ScrollBar)
            .map(|bar| bar.rect())
            .filter(|rect| bounds.intersects(*rect))
            .collect()
    }

    #[test]
    fn first_tileset_preview_fits_from_the_frame_the_worker_finishes() {
        for (scale, rows) in [(1.0, 256), (1.5, 256), (2.0, 384)] {
            let (_dir, mut h) = crate::editor::attributed_assets::tests::fixture();
            h.set_pixels_per_point(scale);
            h.run();
            h.set_size(egui::vec2(800.0, 1400.0));
            h.ctx
                .all_styles_mut(|s| s.animation_time = egui::Style::default().animation_time);
            h.run();
            let request = Request::new(h.state(), Some("demo"), false).unwrap();
            h.state_mut().request_tileset_change();
            // Finish on a known frame after the loading placeholder has been laid out.
            let (tx, rx) = mpsc::channel();
            h.state_mut()
                .tileset_choice_form
                .as_mut()
                .unwrap()
                .preview
                .worker = Some((request, rx));
            h.run();
            h.get_by_label("Loading preview…");
            assert_eq!(
                h.state()
                    .tileset_choice_form
                    .as_ref()
                    .unwrap()
                    .bounds
                    .size(),
                Vec2::new(280.0, 602.0)
            );
            tx.send(Ok(egui::ColorImage::filled([128, rows], Color32::RED)))
                .unwrap();
            let size = Vec2::new(256.0, rows as f32 * 2.0);
            for frame in 0..16 {
                h.step();
                let bounds = h.state().tileset_choice_form.as_ref().unwrap().bounds;
                let (image, clip) = painted_sheet(&h);
                let bars = preview_bars(&h);
                assert_eq!(
                    bounds.size(),
                    Vec2::new(280.0, size.y + 90.0),
                    "frame {frame}"
                );
                assert_eq!(image.size(), size, "frame {frame}");
                assert!(
                    bounds.contains_rect(image),
                    "frame {frame}: {image:?} in {bounds:?}"
                );
                assert!(
                    clip.contains_rect(image),
                    "frame {frame}: {image:?} clipped by {clip:?}"
                );
                assert!(bars.is_empty(), "frame {frame}: {bars:?}");
            }
            h.key_press(egui::Key::Escape);
            h.run();
            assert!(h.state().tileset_choice_form.is_none());
        }
    }

    #[test]
    fn completed_sheet_never_moves_the_action_under_the_pointer() {
        for (grow, action) in [(true, "OK"), (false, "Cancel")] {
            let (_dir, mut h) = if grow {
                crate::editor::roof_editor_tests::fixture()
            } else {
                crate::editor::attributed_assets::tests::fixture()
            };
            let request = Request::new(h.state(), Some("demo"), false).unwrap();
            h.state_mut().request_tileset_change();
            let (tx, rx) = mpsc::channel();
            let form = h.state_mut().tileset_choice_form.as_mut().unwrap();
            form.windows_buttons = grow;
            form.preview.worker = Some((request, rx));
            h.run();
            h.get_by_label("Loading preview…");
            let button = h.get_by_label(action).rect();
            let height = if grow { 256 } else { 128 };
            tx.send(Ok(egui::ColorImage::filled([128, height], Color32::RED)))
                .unwrap();
            // The worker finishes after the user targets a button but before the next input frame.
            h.get_by_label(action).click();
            h.run();
            assert!(
                h.state().tileset_choice_form.is_none(),
                "{action} at {button:?}"
            );
            assert!(h.state().error.is_none(), "{:?}", h.state().error);
            assert_eq!(h.state().status.starts_with("Tileset: "), grow);
        }
    }

    #[test]
    fn leaving_the_action_row_releases_the_preview_size_and_preserves_enter() {
        let (_dir, mut h) = crate::editor::attributed_assets::tests::fixture();
        let request = Request::new(h.state(), Some("demo"), false).unwrap();
        h.state_mut().request_tileset_change();
        let (tx, rx) = mpsc::channel();
        h.state_mut()
            .tileset_choice_form
            .as_mut()
            .unwrap()
            .preview
            .worker = Some((request, rx));
        h.run();
        let cancel = h.get_by_label("Cancel").rect();
        h.hover_at(cancel.center());
        h.run();
        tx.send(Ok(egui::ColorImage::filled([128, 128], Color32::GRAY)))
            .unwrap();
        h.step();
        h.run();
        h.get_by_label("Selected graphics preview");
        assert_eq!(h.get_by_label("Cancel").rect(), cancel);
        h.remove_cursor();
        h.run();
        let bounds = h.state().tileset_choice_form.as_ref().unwrap().bounds;
        assert_eq!(bounds.size(), Vec2::new(280.0, 346.0));
        assert_ne!(h.get_by_label("Cancel").rect(), cancel);
        h.key_press(egui::Key::Enter);
        h.run();
        assert!(h.state().tileset_choice_form.is_none());
        assert!(h.state().error.is_none(), "{:?}", h.state().error);
    }

    #[test]
    fn short_screen_scrolls_to_the_last_row_then_fits_without_a_stale_gutter() {
        let (_dir, mut h) = crate::editor::attributed_assets::tests::fixture();
        h.state_mut().request_tileset_change();
        wait_for_preview(&mut h);
        h.run();
        let (top, clip) = painted_sheet(&h);
        assert_eq!(top.size(), Vec2::new(256.0, 512.0));
        assert_eq!(top.intersect(clip).size(), Vec2::new(256.0, 414.0));
        let bars = preview_bars(&h);
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].width(), widgets::scrollbar::WIDTH);
        assert!(bars[0].left() >= top.right());
        for _ in 0..7 {
            h.get_by_label("Scroll down").click();
            h.run();
        }
        let (bottom, clip) = painted_sheet(&h);
        assert_eq!(bottom.bottom(), clip.bottom());
        assert_eq!(bottom.left(), top.left());
        h.set_size(Vec2::new(800.0, 768.0));
        for _ in 0..8 {
            h.step();
            let (image, clip) = painted_sheet(&h);
            assert!(preview_bars(&h).is_empty());
            assert!(clip.contains_rect(image), "{image:?} clipped by {clip:?}");
        }
    }

    #[test]
    fn sheet_uses_grayscale_hues_and_editor_roof_row_order() {
        let tiles: Vec<_> = (0..9).map(|i| Tile::new([i % 4; 64]).unwrap()).collect();
        let roof = sheet(&tiles, true);
        assert_eq!(roof.size, [24, 24]);
        assert_eq!(roof.pixels[0], Color32::from_gray(170)); // tile 6
        assert_eq!(roof.pixels[16 * 24], Color32::WHITE); // tile 0
        let sheet = sheet(&tiles, false);
        assert_eq!(sheet.size, [128, 8]);
        assert_eq!(sheet.pixels[8], Color32::from_gray(85));
        assert_eq!(sheet.pixels[24], Color32::BLACK);
    }

    #[test]
    fn late_preview_cannot_replace_the_current_selection() {
        let old = Request {
            root: PathBuf::new(),
            name: Some("old".into()),
            roof: true,
        };
        let none = Request {
            name: None,
            ..old.clone()
        };
        let (tx, rx) = mpsc::channel();
        let preview = Preview {
            wanted: Some(old.clone()),
            worker: Some((old, rx)),
            ..Default::default()
        };
        let mut h = Harness::builder().build_ui_state(
            move |ui, state: &mut Preview| {
                state.poll(ui.ctx());
                state.show(ui, Some(none.clone()));
            },
            preview,
        );
        tx.send(Ok(egui::ColorImage::filled([24, 24], Color32::RED)))
            .unwrap();
        h.run();
        assert!(h.state().result.is_none());
        assert!(h.state().worker.is_none());
        h.get_by_label("No roof");
    }

    #[test]
    fn preview_loads_both_profiles_without_changing_documents_or_files() {
        for plus in [false, true] {
            let (_dir, mut h) = if plus {
                crate::editor::attributed_assets::tests::fixture()
            } else {
                crate::editor::roof_editor_tests::fixture()
            };
            let before = h
                .state()
                .loaded
                .as_ref()
                .unwrap()
                .graphics
                .render_block(0)
                .unwrap();
            for roof in [true, false] {
                let name = if roof {
                    h.state().loaded.as_ref().unwrap().roof_name().unwrap()
                } else {
                    h.state()
                        .loaded
                        .as_ref()
                        .unwrap()
                        .tileset_location()
                        .unwrap()
                        .1
                };
                let image = Request::new(h.state(), Some(name), roof)
                    .unwrap()
                    .load()
                    .unwrap();
                assert_eq!(
                    image.size,
                    if roof {
                        [24, 24]
                    } else if plus {
                        [128, 256]
                    } else {
                        [128, 128]
                    }
                );
                if roof {
                    h.state_mut().request_roof_change();
                } else {
                    h.state_mut().request_tileset_change();
                }
                h.run();
                wait_for_preview(&mut h);
                h.get_by_label("Cancel").click();
                h.run();
                assert_eq!(
                    h.state()
                        .loaded
                        .as_ref()
                        .unwrap()
                        .graphics
                        .render_block(0)
                        .unwrap(),
                    before
                );
                assert!(!h.state().is_modified());
            }
        }
    }
}
