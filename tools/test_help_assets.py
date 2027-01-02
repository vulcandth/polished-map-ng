"""Compare the section sequence, controls and examples with the reference manual."""
import unittest

from help_assets import ASSETS, Document, expand


class HelpAdaptationTests(unittest.TestCase):
    def test_original_prose_structure_and_attributed_controls_are_retained(self):
        original = Document()
        original.feed(expand((ASSETS / 'master-help.html.inc').read_text(encoding='utf-8'), False))
        current = Document()
        # Compare the Windows shortcuts with the original Windows manual.
        template = (ASSETS / 'ng-help.html').read_text(encoding='utf-8')
        current.feed(template.replace('{{cmd}}', 'Ctrl').replace('{{alt}}', 'Alt')
                     .replace('{{app}}', 'polished-map-ng.exe'))
        current.blocks = [dict(kind=block['kind'], spans=block['spans'])
                          for block in current.blocks
                          if 'windows' in block.get('platforms', ['windows'])]
        # Compare the position of each reference list item between horizontal rules. Keep the
        # option names when descriptions change.
        def outline(blocks):
            for block in blocks:
                if block['kind'] == 'rule':
                    yield ('rule', '')
                elif block['kind'] == 'bullet':
                    text = ''.join(span['text'] for span in block['spans'])
                    if block['spans'][0]['bold']:
                        yield ('label', text.split(': ', 1)[0])
                    else:
                        yield ('gesture', text)

        additions = {('label', name) for name in [
            '512 Tiles', 'VRAM Bank Order', 'Blocks on Right',
            'X flip', 'Y flip', 'Priority', 'Color',
        ]}
        additions.add(('gesture', 'Hold Shift and right-click a block to select it and open Edit Block.'))
        actual = list(outline(current.blocks))
        for item in additions:
            self.assertEqual(actual.count(item), 1, item)
        retained = [item for item in actual if item not in additions]
        expected = list(outline(original.blocks))
        self.assertEqual(len(expected), len(retained))

        # Compare the gesture text. Five corrections cover map placement, events and the
        # reverse row sequence.
        corrections = {
            'Left-click or drag to place the selected block': 'onto the map.',
            'Double-click an event': 'system application for .asm files.',
            'Hold Shift and left-click a warp event': 'UnionCaveB1F.blk or UnionCaveB1F.ablk.',
            'Hold Ctrl+Alt and left-click to place a sequential 2-2': 'The rows go in reverse order.',
            'Hold Ctrl+Alt+Shift and left-click to place a sequential 4-4-4-4': 'The rows go in reverse order.',
        }
        for (kind, old), (new_kind, new) in zip(expected, retained):
            self.assertEqual(kind, new_kind)
            match = next((key for key in corrections if old.startswith(key)), None)
            if match:
                self.assertEqual(new.split()[:4], old.split()[:4])
                self.assertIn(corrections.pop(match), new)
            else:
                self.assertEqual(old, new)
        self.assertFalse(corrections)
        prose = [''.join(s['text'] for s in b['spans']) for b in current.blocks]
        anchors = ['The sidebar array uses these mouse controls.',
                   'The block editor window has these mouse controls.',
                   'To place multiple tiles at once, use the selected tile as the top-left tile.']
        positions = [prose.index(anchor) for anchor in anchors]
        self.assertEqual(positions, sorted(positions))
        joined = '\n'.join(prose)
        for phrase in ['Monochrome:', '256 Tiles:', '512 Tiles:', 'X flip:', 'Y flip:',
                       'Priority:', 'Color:', 'Polished Map NG',
                       'maps/PalletTown.asm', 'data/maps/objects/PalletTown.asm',
                       'maps/IcePath1F.pal', 'gfx/tilesets/ice_path.pal',
                       'bg_tiles.pal', 'ice_path.pal']:
            self.assertIn(phrase, joined)
        # Keep the selection names and the file order in the same paragraph.
        order, = [p for p in prose if p.startswith("VRAM Bank Order:")]
        for name in ("A-C-D-B", "A-C-B-D", "A-B-C-D"):
            self.assertEqual(order.count(name), 1, name)
        for label in ("Palette Swaps", "Palette Swap Bounds", "Overcast", "Connections", "Object Sprites",
                      "Interface Scale", "Theme Style", "Choose Color", "Custom bit 4",
                      "Finish Save", "Roll Back"):
            self.assertIn(label, joined.replace('\xa0', ' '), label)
        # The original manual gave the wrong shortcut for Events. Test the action with each
        # shortcut.
        self.assertIn('Events mode (Ctrl+Shift+E', joined)
        for key, noun in [('T', 'tilesets'), ('F', 'roofs')]:
            shortcut = f'Ctrl+Shift+{key}'
            self.assertIn(f'{shortcut} to change {noun}', joined)
            for mode in ['Event', 'Events']:
                self.assertNotIn(f'{mode} mode ({shortcut}', joined)
        for stale in ['implemented with C++', 'FLTK', 'install.bat',
                      'Polished Map++', 'development is in progress']:
            self.assertNotIn(stale, joined)


if __name__ == '__main__':
    unittest.main()
