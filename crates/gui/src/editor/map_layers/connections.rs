//! Read-only map strips. Only the visible blocks have textures.
//! One background worker reads direct neighbors in declaration order.
use super::*;
use polished_map_core::{Map, PaletteSet, attributed::BankOrder};
use polished_map_project::{Connection, Edge, MapDestination, MapInspection};

pub(in crate::editor) struct Scene<'a> {
    pub sprites: &'a mut Sprites,
    pub map: &'a Map,
    pub origin: Pos2,
    pub size: f32,
    pub options: Options,
    pub set: PaletteSet,
    pub order: BankOrder,
    pub events: bool,
    pub warp_ids: bool,
    pub interact: bool,
}

#[derive(Default)]
pub(in crate::editor) struct Neighbors {
    pending: Option<mpsc::Receiver<Option<Neighbor>>>,
    items: Vec<Neighbor>,
    started: bool,
}

impl Neighbors {
    pub(in crate::editor) fn prepare(
        &mut self,
        ctx: &egui::Context,
        loaded: &Loaded,
        settings: map_loading::LoadSettings,
        enabled: bool,
    ) {
        if !enabled {
            if self.started {
                *self = Self::default();
            }
            return;
        }
        if !self.started && !loaded.layers.connections.is_empty() {
            let Some(root) = loaded.document.metadata().root.clone() else {
                return;
            };
            let links = loaded.layers.connections.clone();
            let (tx, rx) = mpsc::channel();
            let ctx = ctx.clone();
            self.started = true;
            // Dropping the receiver on a map change discards stale results.
            if std::thread::Builder::new()
                .name("connected maps".into())
                .spawn(move || {
                    for link in links {
                        if let Some(neighbor) = Neighbor::read(&root, link, &settings) {
                            if tx.send(Some(neighbor)).is_err() {
                                return;
                            }
                            ctx.request_repaint();
                        }
                    }
                    let _ = tx.send(None);
                    ctx.request_repaint();
                })
                .is_ok()
            {
                self.pending = Some(rx);
            }
        }
        while let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Some(n)) => self.items.push(n),
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
    }

    #[cfg(test)]
    pub(in crate::editor) fn ready(&self) -> Option<usize> {
        (self.started && self.pending.is_none()).then_some(self.items.len())
    }

    pub(in crate::editor) fn show(
        &mut self,
        ui: &mut egui::Ui,
        mut scene: Scene<'_>,
    ) -> Option<MapDestination> {
        let mut selected = None;
        // Later declarations cover earlier ones. The same order resolves pointer hits.
        for (index, n) in self.items.iter_mut().enumerate() {
            let (origin, bounds) = n.region(&scene);
            let clip = bounds.intersect(ui.clip_rect());
            if !clip.is_positive() {
                continue;
            }
            if n.paint(ui, &mut scene, origin, clip).is_none() {
                continue;
            }
            if !scene.interact {
                continue;
            }
            let response = ui.interact(
                clip,
                ui.scope_id().with(("neighbor", index)),
                Sense::click(),
            );
            let name = &n.loaded.document.metadata().name;
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Connected map {name}"))
            });
            if pointer::shift_click(ui, &response)
                || (response.clicked() && response.interact_pointer_pos().is_none())
            {
                selected = Some(n.link.target.clone());
            }
            response.on_hover_text(format!("Shift-click to open {name}"));
        }
        selected
    }
}

struct Neighbor {
    link: Connection,
    loaded: Loaded,
    appearance: Option<(PaletteSet, BankOrder, Options)>,
    textures: std::collections::HashMap<(u8, [u8; 4]), egui::TextureHandle>,
}

fn dimensions(map: &Map) -> [u16; 2] {
    [map.width().into(), map.height().into()]
}

impl Neighbor {
    fn read(
        root: &std::path::Path,
        link: Connection,
        settings: &map_loading::LoadSettings,
    ) -> Option<Self> {
        let path = link.target.path();
        let scan = MapInspection::read_target(path, Some(root), Some(&link.target)).ok()?;
        let (width, height) = scan.metadata().dimensions?;
        let name = scan.metadata().tileset.clone()?;
        let storage = scan.detect(Some(&name)).ok()?.format().attribute_storage();
        let form = OpenForm {
            storage,
            destination: Some(link.target.clone()),
            path: path.to_owned(),
            width,
            height,
            ..Default::default()
        };
        let (doc, 0) = form.read_document(root).ok()? else {
            return None;
        };
        let colors = match storage {
            documents::Storage::TilePaletteMap => documents::PaletteDocument::default(),
            documents::Storage::BlockOccurrences => {
                documents::PaletteDocument::Attributed(Default::default())
            }
        };
        let mut options = settings.graphics.clone();
        options.roof = None;
        let mut loaded =
            Loaded::prepare_assets(doc, &name, colors, &options, settings.bank_order, false)
                .ok()?;
        if !loaded.resolve_imports(&mut Vec::new()).ok()? {
            return None;
        }
        loaded.palette_plan = None;
        loaded.events = event_workflows::auto_load_events(&loaded.document, settings.auto_events).0;
        if storage == documents::Storage::BlockOccurrences {
            loaded.layers.swaps = PaletteSwaps::for_map(&loaded.document).ok().flatten();
        }
        Some(Self {
            link,
            loaded,
            appearance: None,
            textures: Default::default(),
        })
    }

    // Intersect the declared map with its edge of the three-block margin.
    // A gap stays blank. Negative distances hide the overlapping part.
    fn region(&self, scene: &Scene<'_>) -> (Pos2, Rect) {
        let neighbor = dimensions(self.loaded.document.map());
        let current = dimensions(scene.map);
        let [x, y] = self.link.origin(current, neighbor);
        let origin = scene.origin + Vec2::new(x as f32, y as f32) * (scene.size * 0.5);
        let size = |[w, h]: [u16; 2]| Vec2::new(f32::from(w), f32::from(h)) * scene.size;
        let active = Rect::from_min_size(scene.origin, size(current));
        let mut edge = active.expand(geometry::MAP_MARGIN * scene.size);
        match self.link.edge {
            Edge::North => edge.max.y = active.min.y,
            Edge::South => edge.min.y = active.max.y,
            Edge::East => edge.min.x = active.max.x,
            Edge::West => edge.max.x = active.min.x,
        }
        (
            origin,
            edge.intersect(Rect::from_min_size(origin, size(neighbor))),
        )
    }

    fn paint(
        &mut self,
        ui: &egui::Ui,
        scene: &mut Scene<'_>,
        origin: Pos2,
        clip: Rect,
    ) -> Option<()> {
        let key = (scene.set, scene.order, scene.options);
        if self.appearance != Some(key) {
            if let Some(assets) = self.loaded.attributed_assets.as_mut() {
                assets.order = scene.order;
            }
            let mut colors = self.loaded.palette_view()?.to_owned();
            if self.loaded.document.metadata().has_outdoor_roof_group() {
                colors.select(scene.set);
            }
            self.loaded.graphics = self.loaded.graphics_with_palettes(colors.view()).ok()?;
            self.appearance = Some(key);
            self.textures.clear();
        }
        let preview = self
            .loaded
            .layers
            .swaps
            .as_ref()
            .filter(|_| scene.options.swaps)
            .and_then(|swaps| swaps.preview(scene.set, scene.options.overcast));
        let painter = ui.painter().with_clip_rect(clip);
        let map = self.loaded.document.map();
        let size = scene.size;
        let range = |lo: f32, hi: f32, base: f32, n: u8| {
            let start = ((lo - base) / size).floor().max(0.) as usize;
            let end = (((hi - base) / size).ceil() as usize).min(n.into());
            start..end
        };
        for y in range(clip.top(), clip.bottom(), origin.y, map.height()) {
            for x in range(clip.left(), clip.right(), origin.x, map.width()) {
                let id = map.blocks()[y * usize::from(map.width()) + x];
                let state = preview.map_or([0; 4], |p| p.block_states(x, y));
                let cell = Rect::from_min_size(
                    origin + Vec2::new(x as f32, y as f32) * size,
                    Vec2::splat(size),
                );
                if self.textures.len() >= 512 {
                    self.textures.clear();
                }
                let texture = match self.textures.entry((id, state)) {
                    std::collections::hash_map::Entry::Occupied(entry) => entry.get().id(),
                    std::collections::hash_map::Entry::Vacant(entry) => {
                        let graphics = &self.loaded.graphics;
                        let rgb = match graphics {
                            MapGraphics::Attributed(g) => g.render_cells(id, preview, state),
                            MapGraphics::Classic(g) => g.render_block(id),
                        }
                        .ok()?;
                        let image = egui::ColorImage::from_rgb([32, 32], &rgb.pixels);
                        entry
                            .insert(ui.ctx().load_texture(
                                "connected-block",
                                image,
                                egui::TextureOptions::NEAREST,
                            ))
                            .id()
                    }
                };
                painter.image(
                    texture,
                    cell,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                    Color32::WHITE,
                );
            }
        }
        if scene.events
            && let Some(events) = &self.loaded.events
        {
            let cell = size / 2.;
            for event in events.script().events().entries() {
                let d = event.definition();
                let area = Rect::from_min_size(
                    origin + Vec2::new(f32::from(d.x), f32::from(d.y)) * cell,
                    Vec2::splat(cell),
                );
                if clip.intersects(Rect::from_min_size(area.min, area.size() * 2.)) {
                    let image = scene.sprites.image(ui.ctx(), d);
                    event_workflows::draw_marker(
                        &painter,
                        image.map_or(area, |i| i.rect(area)),
                        event,
                        scene.warp_ids,
                        image,
                    );
                }
            }
        }
        painter.rect_filled(clip, 0., Color32::from_black_alpha(100));
        Some(())
    }
}
