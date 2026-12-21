"""Validate repository-local documentation, manifests, and the generated Lua contract."""

import json
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit

from generate_plugin_reference import functions, render_reference, render_types

ROOT = Path(__file__).resolve().parents[1]
EXCLUDED = {".git", ".idea", ".vscode", "target", "dist", "__pycache__"}
LINK = re.compile(r"\[[^\]\n]*\]\(([^\s)]+)(?:\s+[^)]*)?\)")


def heading_anchors(text):
    anchors = set(re.findall(r'<a\s+id="([^"]+)"', text))
    counts = {}
    in_code = False
    for line in text.splitlines():
        if line.startswith("```"):
            in_code = not in_code
        if in_code or not re.match(r"^#{1,6} ", line):
            continue
        heading = re.sub(r"^#+ ", "", line).strip().lower()
        heading = re.sub(r"[^\w\- ]", "", heading).replace(" ", "-")
        count = counts.get(heading, 0)
        counts[heading] = count + 1
        anchors.add(heading + (f"-{count}" if count else ""))
    return anchors


def local_link_errors(path, root):
    text = path.read_text(encoding="utf-8-sig")
    errors = []
    # Fenced examples may contain illustrative, non-navigational Markdown.
    prose = re.sub(r"(?ms)^```.*?^```[^\n]*", "", text)
    for raw in LINK.findall(prose):
        url = urlsplit(raw.strip("<>"))
        if url.scheme or url.netloc:
            continue
        target = (path.parent / unquote(url.path)).resolve() if url.path else path.resolve()
        if not target.is_relative_to(root.resolve()):
            errors.append(f"{path}: link leaves repository: {raw}")
        elif not target.exists():
            errors.append(f"{path}: missing target: {raw}")
        elif url.fragment and target.suffix == ".md":
            if unquote(url.fragment) not in heading_anchors(target.read_text(encoding="utf-8-sig")):
                errors.append(f"{path}: missing anchor: {raw}")
    return errors


def validate(root):
    errors = []
    pages = [path for path in root.rglob("*.md") if not EXCLUDED.intersection(path.parts)]
    for path in pages:
        errors.extend(local_link_errors(path, root))
        if path.is_relative_to(root / "docs/plugins"):
            text = path.read_text(encoding="utf-8-sig")
            if re.search(r"\b(?:Rust|Ratatui|Crossterm|RegistryKey)\b|\bsrc/", text):
                errors.append(f"{path}: implementation details leaked into the plugin manual")
    for parent in [root / "plugins", root / "examples/plugins"]:
        for path in parent.glob("*/data.json"):
            data = json.loads(path.read_text(encoding="utf-8-sig"))
            if not all(isinstance(data.get(key), str) and data[key].strip() for key in ("name", "version", "description")):
                errors.append(f"{path}: required manifest fields are missing")
            if len(data.get("description", "")) > 255:
                errors.append(f"{path}: description exceeds 255 characters")
            if not path.with_name("plugin.lua").is_file():
                errors.append(f"{path}: missing plugin.lua")
            if not path.with_name("README.md").is_file() and parent == root / "plugins":
                errors.append(f"{path}: missing installed-plugin README")
    source = (root / "lua_api/editor.lua").read_text(encoding="utf-8-sig")
    for name, content in [("reference.md", render_reference(source)), ("types.md", render_types(source))]:
        path = root / "docs/plugins/api" / name
        if not path.exists() or path.read_text(encoding="utf-8") != content:
            errors.append(f"{path}: stale generated reference")
    print(f"Documentation: {len(pages)} Markdown pages; {len(functions(source))} Lua functions")
    return errors


if __name__ == "__main__":
    problems = validate(ROOT)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        raise SystemExit(1)
    print("Documentation checks passed")
