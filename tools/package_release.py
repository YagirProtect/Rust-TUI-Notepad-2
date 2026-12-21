"""Create a portable release from an explicit source allowlist and a reviewed binary."""

import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ROOT_FILES = ["README.md", "LICENSE", "THIRD_PARTY.md", "CHANGELOG.md", "CONTRIBUTING.md",
              "SECURITY.md", "ARCHITECTURE.md", "LAUNCHING.md"]
SOURCE_DIRS = ["examples/plugins", "docs", "lua_api", "assets"]
SOURCE_SUFFIXES = {".md", ".lua", ".json", ".svg", ".ico", ".ps1"}


def project_files(root):
    """Do not package arbitrary root files, activation choices, media, or build output."""
    result = {}
    for name in ROOT_FILES:
        path = root / name
        if path.is_file():
            result[name] = path.read_bytes()
    template_path = root / "plugins/init.example.json"
    template = json.loads(template_path.read_text(encoding="utf-8-sig"))
    directories = list(SOURCE_DIRS)
    for entry in template["plugins"]:
        folder = entry["folder"]
        if not re.fullmatch(r"[A-Za-z0-9_-]+", folder):
            raise ValueError(f"Invalid bundled plugin folder: {folder}")
        directories.append(f"plugins/{folder}")
    for name in ["plugins/README.md", "plugins/init.example.json"]:
        path = root / name
        result[name] = path.read_bytes()
    for directory in directories:
        for path in (root / directory).rglob("*"):
            if not path.is_file() or path.suffix not in SOURCE_SUFFIXES:
                continue
            relative = path.relative_to(root).as_posix()
            if relative == "plugins/init.json" or path.name.endswith(".invalid.json"):
                continue
            if not path.resolve().is_relative_to(root.resolve()):
                raise ValueError(f"Source path leaves repository: {relative}")
            result[relative] = path.read_bytes()
    result["plugins/init.json"] = template_path.read_bytes()
    return result


def dependency_notices(metadata, supplemental_root=ROOT / "tools/release-notices"):
    """Collect package-declared licenses and discoverable notice text without inventing rights."""
    files, packages = {}, []
    sources_path = supplemental_root / "sources.json"
    supplemental = json.loads(sources_path.read_text(encoding="utf-8")) if sources_path.exists() else []
    for package in sorted(metadata["packages"], key=lambda item: (item["name"], item["version"])):
        if package.get("source") is None:
            continue
        directory = Path(package["manifest_path"]).parent
        identifier = re.sub(r"[^\w.+-]", "_", f'{package["name"]}-{package["version"]}')
        candidates = set()
        for path in directory.rglob("*"):
            if path.is_file() and re.match(r"^(?:LICEN[CS]E|COPYING|COPYRIGHT|NOTICE)(?:$|[._-])", path.name, re.I):
                candidates.add(path)
        declared = package.get("license_file")
        if declared:
            candidate = directory / declared
            if candidate.is_file():
                candidates.add(candidate)
        notices = []
        for path in sorted(candidates):
            if not path.resolve().is_relative_to(directory.resolve()):
                raise ValueError(f"Dependency notice leaves package: {path}")
            relative = path.relative_to(directory).as_posix()
            name = f"third_party/{identifier}/{relative}"
            files[name] = path.read_bytes()
            notices.append(name)
        notice_sources = []
        if not notices:
            for source in supplemental:
                if (source["package"], source["version"]) != (package["name"], package["version"]):
                    continue
                path = supplemental_root / source["file"]
                if not path.resolve().is_relative_to(supplemental_root.resolve()):
                    raise ValueError(f"Supplemental notice leaves notice directory: {path}")
                name = f"third_party/{identifier}/{path.name}"
                files[name] = path.read_bytes()
                notices.append(name)
                notice_sources.append(source["source"])
        packages.append({"name": package["name"], "version": package["version"],
                         "license": package.get("license"), "notice_files": notices,
                         "notice_sources": notice_sources,
                         "review_required": not notices or not package.get("license")})
    files["third_party/manifest.json"] = (json.dumps(packages, indent=2) + "\n").encode()
    return files, packages


def write_archive(destination, payload, executable_name):
    """Write only supplied entries; preserve executable mode on Unix archives."""
    if destination.suffix == ".zip":
        with zipfile.ZipFile(destination, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for name, data in sorted(payload.items()):
                archive.writestr(name, data)
    else:
        with tarfile.open(destination, "w:gz") as archive:
            for name, data in sorted(payload.items()):
                entry = tarfile.TarInfo(name)
                entry.size = len(data)
                entry.mode = 0o755 if name == executable_name else 0o644
                archive.addfile(entry, io.BytesIO(data))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "dist")
    args = parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_-]+", args.target):
        parser.error("Invalid target triple")
    if not args.binary.is_file():
        parser.error(f"Binary not found: {args.binary}")
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--offline", "--format-version", "1",
        "--filter-platform", args.target,
    ], cwd=ROOT, text=True, encoding="utf-8"))
    package = next(package for package in metadata["packages"] if package["name"] == "NOTEPAD2")
    payload = project_files(ROOT)
    executable_name = "NOTEPAD2.exe" if "windows" in args.target else "NOTEPAD2"
    payload[executable_name] = args.binary.read_bytes()
    notices, packages = dependency_notices(metadata)
    payload.update(notices)
    args.output.mkdir(parents=True, exist_ok=True)
    suffix = ".zip" if "windows" in args.target else ".tar.gz"
    destination = args.output / f'NOTEPAD2-{package["version"]}-{args.target}{suffix}'
    write_archive(destination, payload, executable_name)
    digest = hashlib.sha256(destination.read_bytes()).hexdigest()
    destination.with_name(destination.name + ".sha256").write_text(f"{digest}  {destination.name}\n", encoding="ascii")
    missing = [f'{p["name"]} {p["version"]}' for p in packages if p["review_required"]]
    print(f"Created {destination} with {len(payload)} entries")
    print(f"Dependency notice review required: {', '.join(missing) if missing else 'none flagged'}")


if __name__ == "__main__":
    main()
