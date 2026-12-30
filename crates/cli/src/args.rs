//! CLI arguments and value parsers. LGPL-3.0-only.
use crate::printing;
use clap::{Args, Parser, Subcommand};
use polished_map_core::PaletteSet;
use polished_map_project::PngPlatform;
use serde_json::Value;
use std::path::PathBuf;

const VERSION: &str = if option_env!("POLISHED_MAP_DEV_COMMIT").is_some() {
    concat!(env!("CARGO_PKG_VERSION"), "-dev")
} else {
    env!("CARGO_PKG_VERSION")
};

#[derive(Parser)]
#[command(name = "polished-map", version = VERSION, about = "Polished Map NG experimental headless editor")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) action: Action,
}

#[derive(Args)]
pub(crate) struct MapArgs {
    pub(crate) map: PathBuf,
    /// Project directory. Without this option, the editor searches for the nearest project
    /// root.
    #[arg(long)]
    pub(crate) root: Option<PathBuf>,
    #[arg(long)]
    pub(crate) width: Option<u16>,
    #[arg(long)]
    pub(crate) height: Option<u16>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum RecoveryDecision {
    /// Complete the interrupted save.
    Finish,
    /// Restore the originals. Remove verified new files.
    Rollback,
}

impl From<RecoveryDecision> for polished_map_project::recovery::Action {
    fn from(value: RecoveryDecision) -> Self {
        match value {
            RecoveryDecision::Finish => Self::Finish,
            RecoveryDecision::Rollback => Self::Rollback,
        }
    }
}

#[derive(Subcommand)]
pub(crate) enum Action {
    /// Inspect interrupted saves. An explicit action, preview hash and --apply permit recovery.
    Recover {
        /// Project directory to inspect.
        root: PathBuf,
        /// Relative directory from the report.
        #[arg(long)]
        journal: Option<PathBuf>,
        #[arg(long, value_enum)]
        action: Option<RecoveryDecision>,
        /// Exact fingerprint from the report for this journal.
        #[arg(long)]
        expected_hash: Option<String>,
        #[arg(long)]
        apply: bool,
    },
    /// Inspect event coordinates, source lines and warp destinations in assembly.
    InspectEvents { input: PathBuf },
    /// Preview event edits. Use the preview hash to apply them.
    EditEvents {
        input: PathBuf,
        #[arg(long)]
        commands: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        /// The previous_hash from the preview. It covers the source bytes and event indices.
        expected_hash: Option<String>,
    },
    /// Inspect all six palette sets after an RGB palette import.
    InspectPalettes { input: PathBuf },
    /// Preview color edits and RGB5 export. Specify an output path for the export.
    EditPalettes {
        input: PathBuf,
        #[arg(long)]
        commands: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        monochrome: bool,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        expected_hash: Option<String>,
        #[arg(long)]
        expected_output_hash: Option<String>,
    },
    /// Inspect nine roof tiles in file order (indices 0 to 8, slots $0A to $12).
    InspectRoof {
        #[command(flatten)]
        input: RoofArgs,
    },
    /// Preview roof pixel edits. Use the file state hash to apply them.
    EditRoof {
        #[command(flatten)]
        input: RoofArgs,
        #[arg(long)]
        commands: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        expected_hash: Option<String>,
    },
    /// Inspect classic tile pixels, attributes, input hashes and PNG destinations.
    InspectTileset {
        #[command(flatten)]
        input: TilesetArgs,
    },
    /// Preview tileset edits. Use the preview state hash to apply them.
    EditTileset {
        #[command(flatten)]
        input: TilesetArgs,
        #[arg(long)]
        commands: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        expected_hash: Option<String>,
    },
    /// Inspect a binary or assembly blockset without graphics.
    InspectBlockset {
        path: PathBuf,
        #[arg(long)]
        collisions: Option<PathBuf>,
    },
    /// Preview block edits. With --apply, the editor writes only if all commands are valid.
    EditBlockset {
        path: PathBuf,
        #[arg(long)]
        collisions: Option<PathBuf>,
        #[arg(long)]
        expected_collision_hash: Option<String>,
        #[arg(long)]
        commands: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        expected_hash: Option<String>,
        /// Save a binary copy. To save a CEL assembly import, use this option.
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        expected_output_hash: Option<String>,
        #[arg(long, requires = "output")]
        output_collisions: Option<PathBuf>,
        #[arg(long)]
        expected_output_collision_hash: Option<String>,
    },
    /// Preview or create a map with all blocks set to zero. The editor keeps the project
    /// constants.
    Create {
        #[arg(long)]
        root: PathBuf,
        #[arg(long, default_value_t = 10)]
        width: u16,
        #[arg(long, default_value_t = 9)]
        height: u16,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        expected_output_hash: Option<String>,
    },
    /// Inspect dimensions, block IDs and the source content hash.
    Inspect {
        #[command(flatten)]
        input: MapArgs,
    },
    /// Preview edits. Use --apply to write the changes.
    Edit {
        #[command(flatten)]
        input: MapArgs,
        /// JSON file with an array of paint, fill, replace, swap or resize commands.
        #[arg(long)]
        commands: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        expected_hash: Option<String>,
    },
    /// Preview or save a binary map copy from binary or assembly input.
    SaveAs {
        #[command(flatten)]
        input: MapArgs,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        apply: bool,
        /// Hash from the preview. Use this value to replace an existing file.
        #[arg(long)]
        expected_output_hash: Option<String>,
    },
    /// Render a classic map to PNG without a display or GPU.
    Render {
        #[command(flatten)]
        input: MapArgs,
        /// Use this tileset in place of the one from the filename or project metadata.
        #[arg(long)]
        tileset: Option<String>,
        #[arg(long)]
        allow_256: bool,
        #[command(flatten)]
        png: PngArgs,
        /// Override automatic map palette selection.
        #[arg(long, value_parser = parse_palette_set)]
        palette: Option<PaletteSet>,
        /// Name of a roof with nine tiles.
        #[arg(long)]
        roof: Option<String>,
        #[command(flatten)]
        print: printing::PrintArgs,
        #[arg(long)]
        output: PathBuf,
    },
}

#[derive(Args)]
pub(crate) struct PngArgs {
    /// PNG transparency rules for unix (Linux and macOS) or windows. The default is the
    /// current system.
    #[arg(long, value_parser = parse_png_platform)]
    pub(crate) png_platform: Option<PngPlatform>,
}

impl PngArgs {
    pub(crate) fn platform(&self) -> PngPlatform {
        self.png_platform.unwrap_or_default()
    }
}

fn parse_png_platform(value: &str) -> Result<PngPlatform, String> {
    serde_json::from_value(Value::String(value.into()))
        .map_err(|_| "expected unix (Linux/macOS) or windows".into())
}

#[derive(Args)]
pub(crate) struct RoofArgs {
    pub(crate) roof: String,
    #[arg(long)]
    pub(crate) root: PathBuf,
    #[command(flatten)]
    pub(crate) png: PngArgs,
}

#[derive(Args)]
pub(crate) struct TilesetArgs {
    pub(crate) tileset: String,
    #[arg(long)]
    pub(crate) root: PathBuf,
    #[arg(long)]
    pub(crate) allow_256: bool,
    #[arg(long)]
    pub(crate) monochrome: bool,
    #[command(flatten)]
    pub(crate) png: PngArgs,
}

fn parse_palette_set(value: &str) -> Result<PaletteSet, String> {
    serde_json::from_value(Value::String(value.into()))
        .map_err(|_| "expected morn, day, nite, darkness, indoor, or custom".into())
}
