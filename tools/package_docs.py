"""Select offline guides and adjust source links in binary packages.

Source archives keep the original documents. Use local links for files in the package.
Link other files to the exact source commit. The tool handles inline and reference Markdown
links in the project guides.
"""
import os
from pathlib import Path
import re
import shutil
from urllib.parse import quote, unquote, urlsplit


USER_DOCS = (
    "usage.md", "menus.md", "project-configuration.md", "preferences.md", "cli.md",
    "testing.md",
)
LINK = re.compile(
    r"(?P<prefix>!?\[[^\]\n]*\]\()(?P<url><[^>\n]+>|[^\s)]+)"
    r"|(?P<reference>^\s{0,3}\[[^\]\n]+\]:\s*)(?P<ref_url><[^>\n]+>|\S+)",
    re.MULTILINE,
)


def rewrite_links(text, source, destination, copies, commit, root=Path(".")):
    """Adjust links. Keep headings, prose and license text unchanged."""
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError("Documentation needs a full source commit")
    root = root.resolve()

    def replace(match):
        prefix = match["prefix"] or match["reference"]
        original = match["url"] or match["ref_url"]
        target = original.removeprefix("<").removesuffix(">")
        url = urlsplit(target)
        if url.scheme or url.netloc or not url.path:
            return match[0]
        resolved = (root / source.parent / unquote(url.path)).resolve()
        relative = resolved.relative_to(root)
        if not resolved.exists():
            raise ValueError(f"Broken documentation link in {source}: {target}")
        if relative in copies:
            link = Path(os.path.relpath(copies[relative], destination.parent)).as_posix()
            link = quote(link, safe="/.-_")
        else:
            kind = "tree" if resolved.is_dir() else "blob"
            link = f"https://github.com/vulcandth/polished-map-ng/{kind}/{commit}/"
            link += quote(relative.as_posix(), safe="/.-_")
        if url.query:
            link += "?" + url.query
        if url.fragment:
            link += "#" + url.fragment
        return prefix + (f"<{link}>" if original.startswith("<") else link)

    return LINK.sub(replace, text)


def copy_documentation(destination, commit):
    """Copy only the specified user guides and credits for binary packages."""
    copies = {Path(name): Path(name) for name in (
        "INSTALL.md", "REBUILD.md", "NOTICE.md", "vendor/NOTICE.md",
    )}
    copies.update({Path("docs") / name: Path("docs") / name for name in USER_DOCS})
    copies.update({p: p for p in Path("crates/gui/assets").rglob("NOTICE.md")})
    # Keep license bytes unchanged. Give their paths to the link mapper.
    exact = [Path("LICENSE.md"), *Path("vendor/licenses").rglob("*")]
    exact += [p for p in Path("LICENSES").rglob("*")
              if "dependency-supplements" not in p.parts]
    for source in exact:
        if source.is_file():
            copies[source] = source
            target = destination / source
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
    for source, relative in copies.items():
        if source in exact:
            continue
        target = destination / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        text = source.read_bytes().decode("utf-8")
        target.write_bytes(rewrite_links(text, source, relative, copies, commit).encode("utf-8"))
