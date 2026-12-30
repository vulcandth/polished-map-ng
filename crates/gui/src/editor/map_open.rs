//! Map selection and background work for Open and New. See `Main_Window` in the reference
//! sources. LGPL-3.0-only.
use super::*;

impl Editor {
    pub(super) fn graphics_options(&self) -> ClassicGraphicsOptions {
        ClassicGraphicsOptions {
            allow_256: self.allow_256,
            allow_priority: self.allow_priority,
            roof_layout: self.roof_palette_layout,
            special_palettes: self.auto_special_palettes,
            roof_colors: self.auto_roof_colors,
            ..Default::default()
        }
    }

    // Use the same extension filter before and after the user discards changes.
    pub(super) fn open_map_picker(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Map blocks", &["ablk", "blk", "map"])
            .pick_file()
        {
            self.prepare_open(path);
        }
    }

    pub(super) fn start_new_options(&mut self) {
        let root = self
            .loaded
            .as_ref()
            .and_then(|l| l.document.metadata().root.clone())
            .or_else(|| rfd::FileDialog::new().pick_folder());
        if let Some(root) = root {
            self.prepare_new_in(root);
        }
    }

    /// Prepare New Map options for a project directory. This step creates no files. The usual
    /// dialog and document checks also apply.
    pub fn prepare_new_in(&mut self, root: PathBuf) {
        self.prepare_map_options(root, None, None);
    }

    /// Prepare Open options for the selected path. Keep the active map until confirmation.
    pub fn prepare_open(&mut self, path: PathBuf) {
        let root = match polished_map_project::try_find_project_root(&path) {
            Ok(Some(root)) => root,
            Ok(None) => path.parent().unwrap_or(&path).to_owned(),
            Err(error) => {
                self.error = Some(error.to_string());
                return;
            }
        };
        self.prepare_map_options(root, Some(path), None);
    }

    pub(super) fn prepare_map_options(
        &mut self,
        root: PathBuf,
        path: Option<PathBuf>,
        destination: Option<polished_map_project::MapDestination>,
    ) {
        let storage = self.storage();
        let mut form = OpenForm {
            destination,
            roof_layout: Some(self.roof_palette_layout),
            storage,
            allow_512: self.allow_512,
            allow_256: self.allow_256,
            root: root.to_string_lossy().into_owned(),
            ..Default::default()
        };
        if let Some(path) = path {
            form.path = path;
        } else {
            form.new_map = true;
            form.path = root.join(format!("NewMap.{}", storage.default_extension()));
            (form.width, form.height) = (10, 9);
        }
        match form.refresh_choices() {
            Ok(()) => self.open_form = Some(form),
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    pub(super) fn start_load(&mut self, mut form: OpenForm, ctx: &egui::Context) {
        if form.recovery.is_some() {
            self.open_form = Some(form);
            return;
        }
        let input = form.confirm_input();
        if let Some(error) = &form.detection_error {
            self.error = Some(error.clone());
            self.open_form = Some(form);
            return;
        }
        self.pending_map_warning = None;
        self.pending_palette_warnings.clear();
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        let mut palettes = self.palettes_for_open(form.storage);
        // Start with the last manual choice. An automatic Indoor or Custom selection applies
        // only to its map.
        if let Some(preferred) = self.preferred_palette {
            palettes.select(preferred);
        }
        let settings = map_loading::LoadSettings {
            graphics: ClassicGraphicsOptions {
                roof_layout: form.roof_layout.unwrap_or(self.roof_palette_layout),
                ..self.graphics_options()
            },
            bank_order: self.bank_order,
            auto_events: self.event_ui.auto_load,
        };
        std::thread::spawn(move || {
            let _ = sender.send(Loaded::open(form, input, palettes, settings));
            ctx.request_repaint();
        });
        self.loading = Some(receiver);
        self.status = "Loading map…".into();
    }

    pub(super) fn poll_workers(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.loading.as_ref().and_then(|rx| match rx.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err("Loading worker stopped unexpectedly".into()))
            }
            Err(_) => None,
        }) {
            self.loading = None;
            match result {
                Ok(loaded) => {
                    self.pending_open = Some(loaded);
                    self.advance_open_palettes(ctx);
                }
                Err(error) => {
                    self.status = "Open failed".into();
                    self.error = Some(error);
                }
            }
        }
        self.poll_recovery(ctx);
        self.poll_print(ctx);
    }
}
