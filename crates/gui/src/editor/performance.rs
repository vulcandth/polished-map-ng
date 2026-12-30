//! Native measurements for a fixed sequence of map opens. Only the test example uses this module.

use super::*;
use eframe::App;
use serde_json::json;
use std::time::{Duration, Instant};

const IDLE: Duration = Duration::from_secs(2);
const ROUNDS: usize = 4;

enum Phase {
    FirstFrame,
    Settling(Instant),
    Opening(Instant),
    Zoom(Instant),
    Reset,
    Done,
}

struct Measurement {
    editor: Editor,
    start: Instant,
    phase: Phase,
    paths: Vec<PathBuf>,
    opens: usize,
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.
}

impl NativeStartup {
    /// Run four cycles of a map sequence in a new temporary profile.
    /// Print one JSON record for each measurement. End the sequence on the initial map.
    ///
    /// # Errors
    /// Return an error if the native editor cannot start or create its temporary profile.
    ///
    /// # Panics
    /// This test requires at least two files. Each map must open without additional input.
    pub fn measure(self, paths: Vec<PathBuf>) -> eframe::Result {
        assert!(paths.len() >= 2, "specify at least two map paths");
        let start = Instant::now();
        let profile = tempfile::tempdir().map_err(|e| eframe::Error::AppCreation(Box::new(e)))?;
        let mut options = self.options();
        options.persistence_path = Some(profile.path().join("test.ron"));
        options.viewport = options
            .viewport
            .with_active(false)
            .with_taskbar(false)
            .with_window_level(egui::WindowLevel::AlwaysOnBottom);
        eframe::run_native(
            WINDOW_TITLE,
            options,
            Box::new(move |cc| {
                let info = cc
                    .wgpu_render_state
                    .as_ref()
                    .expect("wgpu")
                    .adapter
                    .get_info();
                println!(
                    "{}",
                    json!({"event":"device","pid":std::process::id(),"version":env!("CARGO_PKG_VERSION"),
                "adapter":info.name,"driver":info.driver,"driver_info":info.driver_info,"backend":format!("{:?}",info.backend),
                "time_ms":ms(start.elapsed())})
                );
                Ok(Box::new(Measurement {
                    editor: self.create_editor(cc),
                    start,
                    phase: Phase::FirstFrame,
                    paths,
                    opens: 0,
                }))
            }),
        )
    }
}

impl Measurement {
    fn sample(&self, ctx: &egui::Context, frame: &eframe::Frame, event: &str, elapsed: Duration) {
        let at = ms(self.start.elapsed());
        let textures = ctx.tex_manager();
        let textures = textures.read();
        let gpu = frame
            .wgpu_render_state()
            .and_then(|r| r.device.generate_allocator_report());
        let size = ctx.content_rect().size();
        let map=self.editor.loaded.as_ref().map(|l|{
            let doc=&l.document;
            json!({"storage":format!("{:?}",doc.storage()),"width":doc.map().width(),"height":doc.map().height()})
        });
        println!(
            "{}",
            json!({
                "event":event,"time_ms":at,"duration_ms":ms(elapsed),"open":self.opens,"map":map,
                "width":size.x,"height":size.y,"pixels_per_point":ctx.pixels_per_point(),
                "textures":textures.allocated().len(),
                "texture_bytes":textures.allocated().map(|(_,t)|t.bytes_used()).sum::<usize>(),
                "allocated_bytes":gpu.as_ref().map(|r|r.total_allocated_bytes),
                "reserved_bytes":gpu.as_ref().map(|r|r.total_reserved_bytes),
                "gpu_allocations":gpu.as_ref().map(|r|r.allocations.len()),
            })
        );
    }

    fn next_map(&mut self, ctx: &egui::Context) {
        if self.opens > self.paths.len() * ROUNDS {
            assert!(!self.editor.is_modified());
            self.phase = Phase::Done;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let started = Instant::now();
        self.editor
            .prepare_open(self.paths[self.opens % self.paths.len()].clone());
        let form = self.editor.open_form.take().expect("the project must open");
        assert!(
            form.ready(),
            "the map must have complete metadata and no interrupted saves"
        );
        self.editor.start_load(form, ctx);
        self.opens += 1;
        self.phase = Phase::Opening(started);
        ctx.request_repaint();
    }
}

impl App for Measurement {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.clear();
        input.hovered_files.clear();
        input.dropped_files.clear();
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.editor.ui(ui, frame);
        let ctx = ui.ctx();
        assert!(self.editor.error.is_none(), "{:?}", self.editor.error);
        assert!(
            self.editor.dialog_kind().is_none(),
            "unexpected prompt: {:?}",
            self.editor.dialog_kind()
        );
        match self.phase {
            Phase::FirstFrame => {
                self.sample(ctx, frame, "first_frame", self.start.elapsed());
                self.phase = Phase::Settling(Instant::now());
                ctx.request_repaint_after(IDLE);
            }
            Phase::Settling(since) => {
                let elapsed = since.elapsed();
                if elapsed < IDLE {
                    ctx.request_repaint_after(IDLE - elapsed);
                    return;
                }
                self.sample(ctx, frame, "idle", elapsed);
                self.next_map(ctx);
            }
            Phase::Opening(since) => {
                assert!(
                    since.elapsed() < Duration::from_secs(60),
                    "map load timeout"
                );
                if self.editor.loading.is_some() {
                    ctx.request_repaint_after(Duration::from_secs(1));
                    return;
                }
                assert!(self.editor.loaded.is_some());
                self.sample(ctx, frame, "open", since.elapsed());
                self.phase = Phase::Zoom(Instant::now());
                self.editor.zoom = self.editor.zoom.toggled();
                ctx.request_repaint();
            }
            Phase::Zoom(since) => {
                self.sample(ctx, frame, "zoom_frame", since.elapsed());
                self.editor.zoom = self.editor.zoom.toggled();
                self.phase = Phase::Reset;
                ctx.request_repaint();
            }
            Phase::Reset => {
                self.phase = Phase::Settling(Instant::now());
                ctx.request_repaint_after(IDLE);
            }
            Phase::Done => {}
        }
    }
}
