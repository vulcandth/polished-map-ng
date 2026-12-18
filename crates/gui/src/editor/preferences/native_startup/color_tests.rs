//! Exercise the native WGPU shader. Snapshot tests normally use a different
//! renderer preset, which has dithering disabled even if the app enables it.
use super::*;
use crate::editor::{documents, tileset_editor_tests, widgets::palette};
use egui::{Color32, Mesh, Pos2, Rect, Vec2, pos2, vec2};
use egui_kittest::{
    Harness,
    wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup},
};

#[test]
fn display_preserves_flat_colors_and_nearest_map_samples() {
    let (dir, fixture) = tileset_editor_tests::fixture(false, false);
    let loaded = fixture.state().loaded.as_ref().unwrap();
    let cpu = loaded.graphics.render_map(loaded.document.map()).unwrap();
    let path = dir.path().join("map.png");
    polished_map_project::write_png(&path, &cpu).unwrap();
    let original = std::fs::read(&path).unwrap();
    let swatches = polished_map_core::day_palettes()[1];
    let panels = [(8., egui::Theme::Light), (144., egui::Theme::Dark)]
        .map(|(x, theme)| (x, fixture.ctx.style_of(theme).visuals.panel_fill));
    let shipping = NativeStartup.options().dithering;
    assert!(!shipping);
    for dithering in [true, shipping] {
        // Let wgpu choose its normal adapter. The snapshot selector prefers
        // software rendering, where the hardware artifact may never appear.
        let mut setup = default_wgpu_setup();
        if let eframe::egui_wgpu::WgpuSetup::CreateNew(props) = &mut setup {
            props.native_adapter_selector = None;
        }
        let state = create_render_state(
            setup,
            eframe::egui_wgpu::RendererOptions {
                dithering,
                ..Default::default()
            },
        );
        let adapter = state.adapter.get_info();
        eprintln!(
            "{} {:?} {:?}",
            adapter.name, adapter.backend, state.target_format
        );
        let mut textures = None;
        let size = vec2(288.0, 144.0);
        let mut h = Harness::builder()
            .with_size(size)
            .renderer(WgpuTestRenderer::from_render_state(state))
            .build_ui(|ui| {
                let blocks = textures.get_or_insert_with(|| {
                    documents::block_textures(ui.ctx(), &loaded.graphics).unwrap()
                });
                for (x, color) in panels {
                    ui.painter().rect_filled(
                        Rect::from_min_size(pos2(x, 8.), vec2(128., 24.)),
                        0.,
                        color,
                    );
                }
                for (i, texture) in blocks.iter().enumerate() {
                    ui.painter().image(
                        texture.id(),
                        Rect::from_min_size(pos2(8. + i as f32 * 64., 36.), Vec2::splat(64.)),
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        Color32::WHITE,
                    );
                }
                for (i, rgb) in swatches.into_iter().enumerate() {
                    palette::swatch(ui, pos2(144. + i as f32 * 32., 40.), rgb, "Sample");
                }
                let mut mesh = Mesh::default();
                for y in [108., 132.] {
                    mesh.colored_vertex(pos2(8., y), Color32::BLACK);
                    mesh.colored_vertex(pos2(264., y), Color32::WHITE);
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(1, 2, 3);
                ui.painter().add(mesh);
            });
        for scale in [1., 1.5, 2.] {
            // Apply the pending scale before fixing logical dimensions.
            h.set_pixels_per_point(scale);
            h.step();
            h.set_size(size);
            h.run();
            let frame = h.render().unwrap();
            let px = |point: f32| (point * scale).round() as u32;
            assert_eq!(frame.dimensions(), (px(size.x), px(size.y)));
            let sample = |x, y| {
                let [r, g, b, _] = frame.get_pixel(x, y).0;
                [r, g, b]
            };
            let mut differences = [0u32; 3];
            for (x, color) in panels {
                for y in px(10.)..px(30.) {
                    for x in px(x + 2.)..px(x + 126.) {
                        differences[0] += u32::from(sample(x, y) != color.to_array()[..3]);
                    }
                }
            }
            for (i, rgb) in swatches.into_iter().enumerate() {
                let left = 144. + i as f32 * 32.;
                for x in px(left + 4.)..px(left + 18.) {
                    for y in px(44.)..px(58.) {
                        differences[1] += u32::from(sample(x, y) != rgb);
                    }
                }
            }
            for y in 0..px(64.) {
                for x in 0..px(128.) {
                    let index = (((y / px(2.)) * cpu.width + x / px(2.)) * 3) as usize;
                    differences[2] +=
                        u32::from(sample(px(8.) + x, px(36.) + y) != cpu.pixels[index..index + 3]);
                }
            }
            let ramp: Vec<_> = (px(8.)..px(264.)).map(|x| sample(x, px(120.))[0]).collect();
            let levels = ramp
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let reversals = ramp.windows(2).filter(|p| p[1] < p[0]).count();
            eprintln!(
                "dither={dithering} {scale}x differences (flat, swatches, map)={differences:?}, ramp levels={levels}, reversals={reversals}"
            );
            if !dithering {
                assert_eq!(differences, [0; 3]);
                assert_eq!(reversals, 0);
                assert!(levels >= 254);
            }
        }
        let after = loaded.graphics.render_map(loaded.document.map()).unwrap();
        polished_map_project::write_png(&path, &after).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
}
