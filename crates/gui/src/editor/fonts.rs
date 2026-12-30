//! Native fonts and their uses in the editor. LGPL-3.0-only.
use super::*;
use polished_map_project::{FontPlatform, NativeFontFace, NativeFonts};
use std::sync::Arc;

const MONO_BOLD: &str = "Reference Courier Bold";
const SANS_BOLD: &str = "Reference Helvetica Bold";

#[derive(Clone, Copy, Default)]
struct Installed {
    consolas: bool,
    mono_bold: bool,
    sans_bold: bool,
}

pub(super) const fn for_os(os: egui::os::OperatingSystem) -> f32 {
    if matches!(os, egui::os::OperatingSystem::Mac) {
        14.
    } else {
        13.
    }
}

/// Body text, fields and command labels use the same size with system and fallback fonts.
pub(super) const fn ui_size(windows: bool) -> f32 {
    for_os(if windows {
        egui::os::OperatingSystem::Windows
    } else if cfg!(target_os = "macos") {
        egui::os::OperatingSystem::Mac
    } else {
        egui::os::OperatingSystem::Nix
    })
}

/// Menus and alerts use the same platform size, including in embedded previews.
pub(super) fn control_size(_ctx: &egui::Context) -> f32 {
    #[cfg(test)]
    if let Some(size) = _ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("test-control-size"))) {
        return size;
    }
    ui_size(cfg!(windows))
}

/// Choose the reference host explicitly for shared screenshots.
#[cfg(test)]
pub(super) fn test_control_size(ctx: &egui::Context, size: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("test-control-size"), size));
}

/// Check the previous small size and each current desktop size.
#[cfg(test)]
pub(super) const TEST_SIZES: [f32; 3] = [
    12.,
    for_os(egui::os::OperatingSystem::Windows),
    for_os(egui::os::OperatingSystem::Mac),
];

/// Use the same size for the form, labels, menus and alerts in a layout test.
#[cfg(test)]
pub(super) fn test_text(ctx: &egui::Context, size: f32) {
    set_text_size(ctx, size);
    test_control_size(ctx, size);
}

pub(super) fn ui_font(windows: bool) -> egui::FontId {
    egui::FontId::proportional(ui_size(windows))
}

/// Round the width up to include fractions of a point.
pub(super) fn width(ui: &egui::Ui, font: &egui::FontId, text: &str) -> f32 {
    measured_width(ui.painter(), font, text)
}

/// Clone the painter if the form must change its parent during layout.
pub(super) fn measured_width(painter: &egui::Painter, font: &egui::FontId, text: &str) -> f32 {
    painter
        .layout_no_wrap(text.into(), font.clone(), egui::Color32::WHITE)
        .size()
        .x
        .ceil()
}

pub(super) fn configure_text(ctx: &egui::Context) {
    set_text_size(ctx, ui_size(cfg!(windows)));
}

fn set_text_size(ctx: &egui::Context, size: f32) {
    ctx.all_styles_mut(|style| {
        for role in [egui::TextStyle::Body, egui::TextStyle::Button] {
            style
                .text_styles
                .insert(role, egui::FontId::proportional(size));
        }
    });
}

// Numbered paint swatches have a fixed cell size independent of form text.
pub(super) fn paint_digit() -> egui::FontId {
    egui::FontId::monospace(14.0)
}

fn key() -> egui::Id {
    egui::Id::unique("native-font-roles")
}

const MENU_SYMBOLS: &str = "Menu Symbols";

pub(super) fn symbol_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(MENU_SYMBOLS.into()))
}

fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    // Ubuntu lacks the right arrow. Keep the proportional fonts first and use Hack for the
    // arrow.
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .push("Hack".into());
    // Only the symbol font has all Mac modifier keys. Use it for shortcuts in menus and
    // tooltips.
    let symbols = egui::FontData::from_static(include_bytes!(
        "../../assets/fonts/NotoSansSymbols2-Regular.ttf"
    ));
    fonts
        .font_data
        .insert("NotoSansSymbols2".into(), Arc::new(symbols));
    fonts.families.insert(
        egui::FontFamily::Name(MENU_SYMBOLS.into()),
        vec!["NotoSansSymbols2".into()],
    );
    fonts
}

pub(super) fn install_bundled(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
    ctx.data_mut(|data| data.remove::<Installed>(key()));
}

pub(super) fn install_native(ctx: &egui::Context) -> Arc<NativeFonts> {
    let faces = Arc::new(NativeFonts::discover(
        FontPlatform::current(),
        polished_map_platform::message_font_family().as_deref(),
    ));
    install(ctx, &faces);
    faces
}

fn install(ctx: &egui::Context, faces: &NativeFonts) {
    let mut definitions = font_definitions();
    // If the native bold font is absent, use the supplied bold fonts. Otherwise the regular
    // font can replace the bold font.
    for (name, fallback) in [
        (MONO_BOLD, egui::FontFamily::Monospace),
        (SANS_BOLD, egui::FontFamily::Proportional),
    ] {
        definitions.families.insert(
            egui::FontFamily::Name(name.into()),
            definitions.families[&fallback].clone(),
        );
    }
    let installed = Installed {
        consolas: faces.is_consolas(),
        mono_bold: true,
        sans_bold: true,
    };
    for (role, family, face) in [
        ("UI", egui::FontFamily::Proportional, faces.ui.as_ref()),
        (
            "Monospace",
            egui::FontFamily::Monospace,
            faces.mono.as_ref(),
        ),
        (
            MONO_BOLD,
            egui::FontFamily::Name(MONO_BOLD.into()),
            faces.mono_bold.as_ref(),
        ),
        (
            SANS_BOLD,
            egui::FontFamily::Name(SANS_BOLD.into()),
            faces.sans_bold.as_ref(),
        ),
    ] {
        if let Some(face) = face {
            prepend(&mut definitions, role, family, face);
            eprintln!(
                "Native font {role}: {} (face {})",
                face.family(),
                face.index()
            );
            if let Some(reference) = face.substituted_for() {
                eprintln!(
                    "Native font {role}: substitution for {reference}; GDI synthetic bold parity remains incomplete"
                );
            }
        } else {
            eprintln!(
                "Native font {role}: unavailable; retaining bundled fallback (native font parity incomplete)"
            );
        }
    }
    ctx.set_fonts(definitions);
    ctx.data_mut(|data| data.insert_temp(key(), installed));
    configure_text(ctx);
}

fn prepend(
    definitions: &mut egui::FontDefinitions,
    role: &str,
    family: egui::FontFamily,
    face: &NativeFontFace,
) {
    let mut data = egui::FontData::from_blob(face.data(), face.index());
    data.tweak.coords = egui::epaint::text::VariationCoords::new(
        face.variations().iter().map(|(tag, value)| (tag, *value)),
    );
    // The Mac system font uses display forms by default. Use the AppKit text size for layout
    // and display.
    #[cfg(target_os = "macos")]
    if role == "UI"
        && !face.variations().iter().any(|(tag, _)| tag == b"opsz")
        && let Some(axis) = data
            .variation_axes()
            .into_iter()
            .find(|axis| axis.tag == egui::epaint::text::Tag::new(b"opsz"))
    {
        data.tweak
            .coords
            .push(b"opsz", axis.range.clamp(ui_size(false)));
    }
    if matches!(role, "Monospace" | MONO_BOLD) && face.family().eq_ignore_ascii_case("Consolas") {
        // At 13 points, the glyphs sit about 2.5 points above center. Move only the glyphs to
        // keep the layout and input areas unchanged.
        data.tweak.y_offset_factor = 0.21;
    }
    let name = format!("Native {role}");
    definitions.font_data.insert(name.clone(), Arc::new(data));
    let fallback = if role == MONO_BOLD {
        egui::FontFamily::Monospace
    } else {
        egui::FontFamily::Proportional
    };
    let fallback = definitions.families[&fallback].clone();
    let stack = definitions.families.entry(family).or_insert(fallback);
    stack.insert(0, name);
}

fn installed(ctx: &egui::Context) -> Installed {
    ctx.data(|data| data.get_temp(key())).unwrap_or_default()
}

pub(super) fn mono_bold(ctx: &egui::Context, size: f32) -> egui::FontId {
    if installed(ctx).mono_bold {
        egui::FontId::new(size, egui::FontFamily::Name(MONO_BOLD.into()))
    } else {
        egui::FontId::monospace(size)
    }
}

pub(super) fn sans_bold(ctx: &egui::Context, size: f32) -> egui::FontId {
    if installed(ctx).sans_bold {
        egui::FontId::new(size, egui::FontFamily::Name(SANS_BOLD.into()))
    } else {
        egui::FontId::proportional(size)
    }
}

pub(super) fn mono_size(ctx: &egui::Context, normal: f32) -> f32 {
    normal + if installed(ctx).consolas { 1.0 } else { 0.0 }
}

/// Keep the first-launch size in points constant as the pixel density varies.
#[cfg(test)]
pub(super) fn native_harness(scale: f32) -> egui_kittest::Harness<'static, Editor> {
    egui_kittest::Harness::builder()
        .with_size(NativeStartup.viewport().inner_size.unwrap())
        .with_pixels_per_point(scale)
        .build_eframe(|cc| Editor::new_native(cc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_sizes_and_bold_roles_do_not_leak_between_contexts() {
        let native = egui::Context::default();
        native.data_mut(|data| {
            data.insert_temp(
                key(),
                Installed {
                    consolas: true,
                    mono_bold: true,
                    sans_bold: true,
                },
            )
        });
        assert_eq!(mono_size(&native, 9.0), 10.0);
        assert_eq!(mono_size(&native, 11.0), 12.0);
        assert_eq!(
            mono_bold(&native, 14.0),
            egui::FontId::new(14.0, egui::FontFamily::Name(MONO_BOLD.into()))
        );
        assert_eq!(
            sans_bold(&native, 24.0),
            egui::FontId::new(24.0, egui::FontFamily::Name(SANS_BOLD.into()))
        );
        let fixture = egui::Context::default();
        assert_eq!(mono_size(&fixture, 9.0), 9.0);
        assert_eq!(mono_size(&fixture, 11.0), 11.0);
        assert_eq!(mono_bold(&fixture, 14.0), egui::FontId::monospace(14.0));
        assert_eq!(sans_bold(&fixture, 24.0), egui::FontId::proportional(24.0));
        install_bundled(&native);
        assert_eq!(mono_size(&native, 9.0), 9.0);
        assert_eq!(mono_bold(&native, 14.0), egui::FontId::monospace(14.0));
    }

    #[test]
    #[ignore = "reads host-installed fonts; run in the native OS CI matrix"]
    fn installed_native_fonts_reach_egui_and_preserve_symbol_fallback() {
        let mut h = native_harness(1.0);
        h.run();
        assert!(
            installed(&h.ctx).mono_bold,
            "desktop startup must install the dedicated label family"
        );
        let size = ui_size(cfg!(windows));
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            assert_eq!(
                h.ctx.style_of(theme).text_styles[&egui::TextStyle::Body].size,
                size
            );
        }
        h.ctx.fonts(|fonts| {
            let definitions = fonts.definitions();
            #[cfg(target_os = "macos")]
            {
                let ui = &definitions.font_data["Native UI"];
                let tag = egui::epaint::text::Tag::new(b"opsz");
                let coords = ui.tweak.coords.as_ref();
                if let Some(axis) = ui.variation_axes().into_iter().find(|a| a.tag == tag) {
                    let faces = h.state().native_fonts.as_ref().unwrap();
                    let expected = faces
                        .ui
                        .as_ref()
                        .unwrap()
                        .variations()
                        .iter()
                        .find(|(key, _)| key == b"opsz")
                        .map_or_else(|| axis.range.clamp(size), |(_, value)| *value);
                    assert!(coords.contains(&(tag, expected)));
                } else {
                    assert!(!coords.iter().any(|(key, _)| *key == tag));
                }
            }
            for (family, name) in [
                (egui::FontFamily::Proportional, "Native UI"),
                (egui::FontFamily::Monospace, "Native Monospace"),
                (
                    egui::FontFamily::Name(MONO_BOLD.into()),
                    "Native Reference Courier Bold",
                ),
            ] {
                assert_eq!(definitions.families[&family][0], name);
                assert!(definitions.font_data.contains_key(name));
            }
        });
        for (font, text) in [
            (egui::FontId::proportional(size), "Map: 999 x 999"),
            (egui::FontId::monospace(mono_size(&h.ctx, 9.0)), "254"),
            (mono_bold(&h.ctx, 14.0), "FF"),
            (sans_bold(&h.ctx, 24.0), "W"),
            (symbol_font(13.0), "⌘⌥⇧^"),
        ] {
            let galley = h.ctx.fonts_mut(|fonts| {
                assert!(fonts.has_glyphs(&font, text), "missing glyphs: {text}");
                fonts.layout_no_wrap(text.into(), font, Color32::WHITE)
            });
            assert!(galley.size().x.is_finite() && galley.size().x > 0.0);
            assert!(galley.size().y.is_finite() && galley.size().y > 0.0);
        }
        for scale in [1.0, 1.5, 2.0] {
            h.set_pixels_per_point(scale);
            h.run();
            h.ctx.fonts_mut(|fonts| {
                for title in ["View", "Mode", "Tools"] {
                    let label = fonts.layout_no_wrap(
                        title.into(),
                        egui::FontId::proportional(size),
                        Color32::WHITE,
                    );
                    eprintln!(
                        "Menu {title} at {size} pt, {scale}×: layout {:?}, ink {:?}",
                        label.size(),
                        label.mesh_bounds
                    );
                    assert!(label.size().y <= 24.0);
                }
            });
        }
        if installed(&h.ctx).consolas {
            for scale in [1.0, 2.0] {
                h.set_pixels_per_point(scale);
                h.run();
                h.ctx.fonts_mut(|fonts| {
                    for text in ["ds:", "DEFFDE"] {
                        let galley = fonts.layout_no_wrap(
                            text.into(),
                            egui::FontId::monospace(13.0),
                            Color32::WHITE,
                        );
                        let offset = galley.mesh_bounds.center().y - galley.rect.center().y;
                        assert!(offset.abs() <= 0.5, "{text} at {scale}×: {offset}pt");
                    }
                });
            }
        }
    }
}
