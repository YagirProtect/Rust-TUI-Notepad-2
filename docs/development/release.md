# Release procedure

[Developer guide](README.md) · [Third-party notices](../../THIRD_PARTY.md)

This repository is prepared for publication; these instructions do not publish a GitHub
release, create a tag, sign binaries, or upload user data. Version 0.1.0 is still unreleased.

## Before tagging

1. Run all [validation commands](testing.md) and interactive platform checks.
2. Update the version in `Cargo.toml`/lockfile, CHANGELOG, and affected plugin manifests.
3. Review documentation, runtime API coverage, release defaults, and known limitations.
4. Review `git status` and staged content: no IDE state, settings, logs, frame/video data,
   temporary backups, credentials, or local paths should be added. Existing staged changes
   still require human review; adding `.gitignore` does not unstage already tracked files.
5. Confirm MIT ownership/notices for project code and review dependency license reports.

## Build and package

```sh
cargo build --locked --release
python tools/package_release.py --binary target/release/NOTEPAD2.exe --target x86_64-pc-windows-msvc --output dist
```

For Linux/macOS, point `--binary` at `target/release/NOTEPAD2` and supply the actual target
triple. The packager creates a portable ZIP on Windows and a tar.gz for other targets.
It includes the executable, installed plugin sources, documentation/examples, icon source,
license/notices, and dependency license metadata/files. Bundled plugin folders are selected
from `plugins/init.example.json`; arbitrary locally installed plugins are excluded. It uses that template
as the packaged `plugins/init.json`; local activation and preference files are never copied.
Frames, videos, logs, caches, and development executables are excluded. The packager uses
an allowlist rather than recursively archiving the workspace.

The dependency report records packages that lack discoverable notice files. Review and
resolve any required notices before distribution; metadata alone is not a legal audit.
No claim is made that an unsigned archive bypasses Windows reputation warnings or macOS
Gatekeeper. Installer integration, code signing/notarization, automatic updates, OS file
association installation, and single-instance routing are separate future work.

## GitHub automation

The CI workflow builds/tests Windows, Linux, and macOS, checks documentation, and formats
Lua. The manual release-build workflow produces downloadable archives as Actions artifacts.
It has read-only repository permissions and does not automatically publish GitHub releases.
Run it only after the source has been reviewed and pushed. Workflow files cannot prove a
remote run succeeded; inspect the Actions results for each platform before publishing.

To publish, review the archives, create the desired version tag/release through GitHub,
attach only reviewed assets, and record the tested platforms and remaining limitations.
