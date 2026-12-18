"""Regression tests for the editor and headless dependency boundaries."""

import unittest

from native_features import CLI, CORE, PROJECT, headless_errors


class HeadlessBackendTests(unittest.TestCase):
    def test_shared_file_and_cpu_rendering_dependencies_are_allowed(self):
        for crate in (PROJECT, CLI):
            with self.subTest(crate=crate):
                packages = {crate, CORE, PROJECT, "fontique", "skrifa", "vello_cpu", "png"}
                self.assertEqual(headless_errors(crate, packages), [])

    def test_core_is_independent_of_the_file_adapter(self):
        self.assertEqual(headless_errors(CORE, {CORE, "serde"}), [])
        self.assertTrue(headless_errors(CORE, {CORE, PROJECT}))

    def test_desktop_and_gpu_dependencies_are_rejected_for_each_entry_point(self):
        for crate, packages in [(CORE, {CORE}), (PROJECT, {CORE, PROJECT}), (CLI, {CORE, PROJECT, CLI})]:
            for dependency in ("polished-map-platform", "polished-map-gui", "winit", "egui",
                               "eframe", "wgpu", "rfd", "arboard"):
                with self.subTest(crate=crate, dependency=dependency):
                    self.assertTrue(headless_errors(crate, packages | {dependency}))

    def test_cli_uses_both_shared_crates(self):
        for missing in (CORE, PROJECT):
            self.assertTrue(headless_errors(CLI, {CORE, PROJECT, CLI} - {missing}))


if __name__ == "__main__":
    unittest.main()
