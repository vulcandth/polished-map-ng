use super::*;
use polished_map_core::{PaletteSet, attributed::BankOrder, palette_swaps::SwapColor};

#[test]
fn only_changed_cells_get_textures_and_editor_changes_release_them() {
    let (_dir, mut h) = crate::editor::attributed_assets::tests::fixture();
    let ctx = h.ctx.clone();
    let e = h.state_mut();
    let mut preview = PalettePreview::default();
    preview
        .push(
            [0, 1, 0, 1],
            0,
            SwapColor::Keep,
            SwapColor::Full([[254, 1, 242]; 4]),
        )
        .unwrap();
    let loaded = e.loaded.as_ref().unwrap();
    let MapGraphics::Attributed(g) = &loaded.graphics else {
        panic!("expected attributes")
    };
    // Only the first cell uses the alternate palette. Block 1 uses a different slot.
    let states = preview.block_states(0, 0);
    assert_eq!(states, [1, 0, 0, 0]);
    for (id, xy, changed) in [(0, [0, 0], true), (0, [1, 0], false), (1, [0, 0], false)] {
        let states = preview.block_states(xy[0], xy[1]);
        let expected = g.render_cells(id, Some(&preview), states).unwrap();
        assert_eq!(
            expected.pixels != g.render_block(id).unwrap().pixels,
            changed
        );
        let image = e.layers.texture(
            &ctx,
            loaded,
            Some(&preview),
            e.textures.get(usize::from(id)),
            id,
            xy,
        );
        assert_eq!(image.is_some(), changed);
    }
    assert_eq!(e.layers.cache.values().flatten().count(), 1);
    let mut palettes = e.palette_document().to_owned();
    palettes.select(PaletteSet::Nite);
    e.install_palettes(&ctx, palettes).unwrap();
    assert!(e.layers.cache.is_empty());
    e.layers
        .texture(
            &ctx,
            e.loaded.as_ref().unwrap(),
            Some(&preview),
            e.textures.first(),
            0,
            [0, 0],
        )
        .unwrap();
    e.change_bank_order(&ctx, BankOrder::Contiguous).unwrap();
    assert!(e.layers.cache.is_empty());
    assert!(!e.is_modified());
}
