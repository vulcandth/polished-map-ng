//! Optional Print overlays for the CLI. The default export has no overlays.
use crate::output::Failure;
use clap::Args;
use polished_map_core::{Graphics, PrintFont, PrintOptions, PrintStyle, RgbImage};
use polished_map_project::{EventDocument, MapDocument, PrintFontFace, PrintFonts, read_bounded};
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Args, Default)]
pub(super) struct PrintArgs {
    #[arg(long)]
    print_grid: bool,
    #[arg(long)]
    print_ids: bool,
    #[arg(long)]
    print_priority: bool,
    #[arg(long)]
    print_events: bool,
    /// This option has no effect without --print-events.
    #[arg(long)]
    print_warp_ids: bool,
    /// Use hexadecimal block IDs. Warp IDs keep the number base of the event coordinates.
    #[arg(long)]
    print_hex: bool,
    /// Use the grid color from the dark theme.
    #[arg(long)]
    print_dark: bool,
    /// Override automatic event-script discovery.
    #[arg(long, requires = "print_events")]
    events_file: Option<PathBuf>,
    /// Bold monospaced font (first face in a TTF or OTF file). Use with --print-sans-font.
    #[arg(long, requires = "print_sans_font")]
    print_mono_font: Option<PathBuf>,
    /// Bold sans serif font (first face in a TTF or OTF file). Use with --print-mono-font.
    #[arg(long, requires = "print_mono_font")]
    print_sans_font: Option<PathBuf>,
}

impl PrintArgs {
    pub(super) fn render(
        &self,
        graphics: &Graphics,
        doc: &MapDocument,
    ) -> Result<(RgbImage, Value), Failure> {
        let options = PrintOptions {
            grid: self.print_grid,
            ids: self.print_ids,
            priority: self.print_priority,
            events: self.print_events,
            warp_ids: self.print_warp_ids,
        };
        let events = match (self.print_events, &self.events_file) {
            (false, _) => None,
            (true, Some(path)) => Some(EventDocument::open(path)?),
            (true, None) => EventDocument::open_for_map(doc)?,
        };
        let needs_fonts = options.ids
            || events
                .as_ref()
                .is_some_and(|e| !e.script().events().entries().is_empty());
        let fonts = if needs_fonts {
            Some(match (&self.print_mono_font, &self.print_sans_font) {
                (Some(mono), Some(sans)) => PrintFonts::from_faces(
                    PrintFontFace::from_bytes(&read_bounded(mono, 32 * 1024 * 1024)?, 0)
                        .map_err(|e| Failure::new("print_font", e))?,
                    PrintFontFace::from_bytes(&read_bounded(sans, 32 * 1024 * 1024)?, 0)
                        .map_err(|e| Failure::new("print_font", e))?,
                ),
                _ => PrintFonts::system().map_err(|e| Failure::new("print_font", e))?,
            })
        } else {
            None
        };
        let style = PrintStyle {
            hexadecimal_ids: self.print_hex,
            grid_rgb: [if self.print_dark { 38 } else { 85 }; 3],
        };
        let pixels = graphics
            .render_print(
                doc.map(),
                events.as_ref().map(|e| e.script().events()),
                options,
                style,
                |font, text| {
                    fonts
                        .as_ref()
                        .ok_or_else(|| {
                            polished_map_core::PrintError::Text(
                                "font adapter not initialized".into(),
                            )
                        })?
                        .rasterize(font, text)
                },
            )
            .map_err(|e| Failure::new("print_render", e))?;
        let details = if options != PrintOptions::default() || self.print_hex || self.print_dark {
            json!({"options":options, "style":style, "event_script":events.as_ref().map(|e| e.source().path()), "fonts":fonts.as_ref().map(|f| json!({
                "courier":f.face_name(PrintFont::CourierBold14), "helvetica":f.face_name(PrintFont::HelveticaBold14), "rasterizer":"skrifa-vello-cpu",
                "instances": {
                    "courier": face_details(f.face(PrintFont::CourierBold14)),
                    "helvetica": face_details(f.face(PrintFont::HelveticaBold14))
                }
            }))})
        } else {
            Value::Null
        };
        Ok((pixels, details))
    }
}

fn face_details(face: &PrintFontFace) -> Value {
    json!({
        "collection_index": face.collection_index(),
        "variations": face.variations().iter().map(|(tag, value)| json!({"tag": String::from_utf8_lossy(tag), "value": value})).collect::<Vec<_>>(),
        "substituted_for": face.substituted_for()
    })
}
