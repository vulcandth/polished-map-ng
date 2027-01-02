//! The active map and its neighbors share a sprite reader. Each pose can have a color and a gray texture.
//! A new document drops the reader. Late results cannot enter the next project.
use super::*;
use polished_map_core::{EventDefinition, PaletteSet};
use polished_map_project::sprites::{SpriteLibrary, SpritePreview, SpriteRequest};
use std::{collections::HashMap, path::Path};

const LIMIT: usize = 256;

struct Worker {
    requests: mpsc::Sender<SpriteRequest>,
    results: mpsc::Receiver<(SpriteRequest, Option<SpritePreview>)>,
}

impl Worker {
    fn start(ctx: egui::Context, path: PathBuf) -> Option<Self> {
        let (requests, next) = mpsc::channel();
        let (tx, results) = mpsc::channel();
        std::thread::Builder::new()
            .name("event sprites".into())
            .spawn(move || {
                let Ok(Some(mut library)) = SpriteLibrary::open(&path) else {
                    return;
                };
                while let Ok(first) = next.recv() {
                    // Draw a batch of new poses together. A sheet on a slow share must not delay all results.
                    let mut start = std::time::Instant::now();
                    for key in std::iter::once(first).chain(next.try_iter()) {
                        let image = library.preview(&key);
                        if tx.send((key, image)).is_err() {
                            return;
                        }
                        if start.elapsed() >= std::time::Duration::from_millis(32) {
                            ctx.request_repaint();
                            start = std::time::Instant::now();
                        }
                    }
                    ctx.request_repaint();
                }
            })
            .ok()?;
        Some(Self { requests, results })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::editor) enum EventLayer {
    Active,
    Connected,
}

impl EventLayer {
    fn color_image(self, size: [usize; 2], rgba: &[u8]) -> egui::ColorImage {
        let mut image = egui::ColorImage::from_rgba_unmultiplied(size, rgba);
        if self == Self::Connected {
            for pixel in &mut image.pixels {
                let gray = (pixel.intensity() * 255.).round() as u8;
                *pixel = Color32::from_rgba_premultiplied(gray, gray, gray, pixel.a());
            }
        }
        image
    }
}

struct Asset {
    preview: SpritePreview,
    textures: [Option<(PaletteSet, egui::TextureHandle)>; 2],
}

/// A sprite starts at the event cell. The symmetric pose covers two rows and two columns.
#[derive(Clone, Copy)]
pub(in crate::editor) struct Image {
    texture: egui::TextureId,
    scale: Vec2,
}
impl Image {
    pub fn rect(self, area: Rect) -> Rect {
        Rect::from_min_size(area.min, area.size() * self.scale)
    }
    pub fn paint(self, painter: &egui::Painter, rect: Rect) {
        painter.image(
            self.texture,
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Color32::WHITE,
        );
    }
}

#[derive(Default)]
pub(in crate::editor) struct Sprites {
    started: bool,
    worker: Option<Worker>,
    // A missing value means that the sheet is unavailable or the read is in progress.
    images: HashMap<SpriteRequest, Option<Box<Asset>>>,
    set: PaletteSet,
}
impl Sprites {
    pub fn prepare(
        &mut self,
        ctx: &egui::Context,
        root: Option<&Path>,
        enabled: bool,
        set: PaletteSet,
    ) {
        if !enabled {
            if self.started {
                *self = Self::default();
            }
            return;
        }
        self.set = set;
        if !self.started
            && let Some(root) = root
        {
            self.started = true;
            self.worker = Worker::start(ctx.clone(), root.to_owned());
        }
        while let Some(worker) = &self.worker {
            match worker.results.try_recv() {
                Ok((key, value)) => {
                    if let Some(value) = value {
                        self.images.insert(
                            key,
                            Some(Box::new(Asset {
                                preview: value,
                                textures: Default::default(),
                            })),
                        );
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.images.clear();
                }
            }
        }
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.images.values().flatten().count()
    }

    #[cfg(test)]
    pub fn has_image(&self, event: &EventDefinition) -> bool {
        SpriteRequest::from_event(event)
            .is_some_and(|key| self.images.get(&key).is_some_and(Option::is_some))
    }

    pub fn image(
        &mut self,
        ctx: &egui::Context,
        event: &EventDefinition,
        layer: EventLayer,
    ) -> Option<Image> {
        let worker = self.worker.as_ref()?;
        let key = SpriteRequest::from_event(event)?;
        let Some(asset) = self.images.get_mut(&key) else {
            if self.images.len() < LIMIT && worker.requests.send(key.clone()).is_ok() {
                self.images.insert(key, None);
            }
            return None;
        };
        let asset = asset.as_mut()?;
        let size = asset.preview.size();
        let slot = &mut asset.textures[layer as usize];
        if !matches!(slot,Some((set,_)) if *set==self.set) {
            let image = layer.color_image(size, &asset.preview.rgba(self.set));
            *slot = Some((
                self.set,
                ctx.load_texture("object", image, egui::TextureOptions::NEAREST),
            ));
        }
        Some(Image {
            texture: slot.as_ref()?.1.id(),
            scale: Vec2::new(size[0] as f32, size[1] as f32) / 16.,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_sprite_preserves_transparency_and_active_colors() {
        let rgba = [192, 50, 25, 255, 54, 184, 67, 128, 30, 22, 18, 0];
        let active = EventLayer::Active.color_image([3, 1], &rgba);
        let connected = EventLayer::Connected.color_image([3, 1], &rgba);
        assert_eq!(active.pixels[0], Color32::from_rgb(192, 50, 25));
        for (before, after) in active.pixels.iter().zip(&connected.pixels) {
            assert_eq!(before.a(), after.a());
            assert_eq!(after.r(), after.g());
            assert_eq!(after.g(), after.b());
            assert!((before.intensity() - after.intensity()).abs() <= 1.0 / 255.0);
        }
        assert_eq!(connected.pixels[2], Color32::TRANSPARENT);
    }
}
