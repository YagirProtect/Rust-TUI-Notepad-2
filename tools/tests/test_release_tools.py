import json
from pathlib import Path
import sys
import tempfile
import unittest
import tarfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from check_docs import local_link_errors
from package_release import dependency_notices, project_files, write_archive


class ReleaseToolsTests(unittest.TestCase):
    def test_local_links_report_missing_targets_and_anchors(self):
        with tempfile.TemporaryDirectory(prefix="notepad2-doc-tests-") as directory:
            root = Path(directory)
            page = root / "page.md"
            page.write_text("# Page\n[ok](#page)\n[bad](#missing)\n[missing](gone.md)\n", encoding="utf-8")
            errors = local_link_errors(page, root)
            self.assertEqual(len(errors), 2)
            self.assertTrue(any("missing anchor" in error for error in errors))
            self.assertTrue(any("missing target" in error for error in errors))

    def test_payload_excludes_personal_activation_and_media(self):
        with tempfile.TemporaryDirectory(prefix="notepad2-package-tests-") as directory:
            root = Path(directory)
            for name in ["plugins/init.json", "plugins/README.md", "plugins/demo/plugin.lua",
                         "plugins/personal/plugin.lua",
                         "examples/plugins/bad_apple/frames.txt", "examples/plugins/bad_apple/video.mp4",
                         "editor.config", "logs/secret.log", "docs/README.md"]:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(name, encoding="utf-8")
            template = json.dumps({"plugins": [{"folder": "demo", "enabled": True}]}).encode()
            (root / "plugins/init.example.json").write_bytes(template)
            payload = project_files(root)
            self.assertEqual(payload["plugins/init.json"], template)
            self.assertIn("plugins/demo/plugin.lua", payload)
            self.assertNotIn("plugins/personal/plugin.lua", payload)
            self.assertNotIn("editor.config", payload)
            self.assertNotIn("logs/secret.log", payload)
            self.assertFalse(any(name.endswith((".mp4", "frames.txt")) for name in payload))

    def test_unix_archive_preserves_binary_permission(self):
        with tempfile.TemporaryDirectory(prefix="notepad2-archive-tests-") as directory:
            path = Path(directory) / "release.tar.gz"
            write_archive(path, {"NOTEPAD2": b"binary", "README.md": b"documentation"}, "NOTEPAD2")
            with tarfile.open(path) as archive:
                self.assertEqual(archive.getmember("NOTEPAD2").mode, 0o755)
                self.assertEqual(archive.getmember("README.md").mode, 0o644)

    def test_missing_dependency_notices_are_reported_instead_of_invented(self):
        with tempfile.TemporaryDirectory(prefix="notepad2-notice-tests-") as directory:
            root = Path(directory)
            metadata = {"packages": [{"name": "example", "version": "1.0.0", "source": "registry",
                                      "manifest_path": str(root / "Cargo.toml"), "license": "MIT"}]}
            files, packages = dependency_notices(metadata)
            self.assertTrue(packages[0]["review_required"])
            self.assertEqual(json.loads(files["third_party/manifest.json"])[0]["notice_files"], [])
            (root / "LICENSE-MIT").write_text("Package-specific notice", encoding="utf-8")
            files, packages = dependency_notices(metadata)
            self.assertFalse(packages[0]["review_required"])
            self.assertEqual(files[packages[0]["notice_files"][0]], b"Package-specific notice")

    def test_supplemental_notice_requires_the_exact_package_version(self):
        with tempfile.TemporaryDirectory(prefix="notepad2-notice-tests-") as directory:
            root = Path(directory)
            notices = root / "supplemental"
            notices.mkdir()
            (notices / "LICENSE").write_text("Upstream notice", encoding="utf-8")
            (notices / "sources.json").write_text(json.dumps([{
                "package": "example", "version": "1.0.0", "file": "LICENSE",
                "source": "https://example.invalid/commit/LICENSE",
            }]), encoding="utf-8")
            metadata = {"packages": [{"name": "example", "version": "1.0.0", "source": "registry",
                                      "manifest_path": str(root / "package/Cargo.toml"), "license": "MIT"}]}
            _, packages = dependency_notices(metadata, notices)
            self.assertFalse(packages[0]["review_required"])
            self.assertEqual(packages[0]["notice_sources"], ["https://example.invalid/commit/LICENSE"])
            metadata["packages"][0]["version"] = "2.0.0"
            _, packages = dependency_notices(metadata, notices)
            self.assertTrue(packages[0]["review_required"])


if __name__ == "__main__":
    unittest.main()
