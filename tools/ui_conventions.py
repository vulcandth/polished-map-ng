"""Catch previously duplicated editor policy in new production code.

These are narrow source checks for known constructors and constants. Rust
interaction tests cover the actual behavior, including runtime style overrides.
"""
from pathlib import Path
import re
import sys

EDITOR = Path(__file__).resolve().parents[1] / "crates/gui/src/editor"

# Each entry names the source-level escape hatch and its intended owner.
RULES = (
    (r"\bTextEdit\s*::\s*singleline", ("widgets.rs",), "the shared single-line field"),
    (r"\bComboBox\s*::\s*(?:new|from_\w+)", ("widgets/dropdown.rs",), "the shared dropdown"),
    (r"\bModal\s*::\s*new", ("dialog_host.rs",), "the shared modal host"),
    # The root startup builder creates the app itself, never a secondary window.
    (r"\bViewportBuilder\s*::\s*default", ("dialog_host.rs", "preferences/native_startup.rs"),
     "the shared child window builder"),
    (r"\.bar_width\s*=\s*\d", ("widgets/scrollbar.rs",), "the shared scrollbar width or sheet geometry"),
    (r"\bFontId\s*::\s*(?:proportional|monospace)\s*\(\s*1[23]\.0",
     ("fonts.rs",), "a text style or the shared UI font"),
    (r"\{\s*12\.0\s*\}\s*else\s*\{\s*13\.0\s*\}", ("fonts.rs",), "the platform text size"),
    (r"\bVec2::new\(\s*80\.0,\s*22\.0\s*\)", ("widgets/actions.rs",), "the standard action size"),
    (r"\.is_ng\s*\(", (), "the active document's storage rules"),
)


def violations(path: str, source: str):
    """Yield actionable messages. Independent test vectors may use literals."""
    if any(part in ("tests", "tests.rs") or part.endswith("_tests.rs")
           for part in Path(path).parts):
        return
    source = re.split(r"#\[cfg\(test\)\]\s*mod tests\s*\{", source, maxsplit=1)[0]
    source = re.sub(r"//[^\n]*", "", source)
    for pattern, owners, target in RULES:
        if path in owners:
            continue
        for match in re.finditer(pattern, source):
            line = source.count("\n", 0, match.start()) + 1
            yield f"{path}:{line} uses a local policy. Use {target}."


def main() -> int:
    problems = [
        problem
        for file in [EDITOR.with_suffix(".rs"), *sorted(EDITOR.rglob("*.rs"))]
        for problem in violations(file.relative_to(EDITOR.parent).as_posix().removeprefix("editor/"),
                                  file.read_text(encoding="utf-8"))
    ]
    for problem in problems:
        print(problem, file=sys.stderr)
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
