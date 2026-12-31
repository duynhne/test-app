"""Build contracts. Only synthetic executables, no Apple tools or audio."""
import json
import plistlib
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from package_macos import assemble

ROOT = Path(__file__).resolve().parents[1]


class BundleTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory(prefix="Loi test ")
        self.addCleanup(temp.cleanup)
        self.stage = Path(temp.name)
        self.ui = self.stage / "loi-desktop"
        self.helper = self.stage / "loi-bridge"
        for binary in (self.ui, self.helper):
            binary.write_bytes(binary.name.encode())
            binary.chmod(0o755)
        self.app = self.stage / "Loi.app"

    def stage_app(self):
        assemble(self.app, self.ui, self.helper)

    def test_launch_metadata(self):
        self.stage_app()
        plist = self.app / "Contents/Info.plist"
        self.assertTrue(plist.exists())
        info = plistlib.loads(plist.read_bytes())
        version = json.loads((ROOT / "release.json").read_text())["version"]
        self.assertEqual(info["CFBundleExecutable"], "loi-desktop")
        self.assertEqual(info["CFBundleIdentifier"], "local.loi.desktop")
        self.assertEqual(info["CFBundleDisplayName"], "Lời")
        self.assertEqual(info["CFBundlePackageType"], "APPL")
        self.assertEqual(info["LSMinimumSystemVersion"], "26.0")
        self.assertEqual(info["CFBundleShortVersionString"], version)
        self.assertRegex(info["CFBundleVersion"], r"^[1-9][0-9]*$")
        self.assertTrue(info["NSAudioCaptureUsageDescription"])
        self.assertIn(f'version = "{version}"', (ROOT / "apps/desktop/Cargo.toml").read_text())

    def test_only_required_payload(self):
        (self.stage / "private.pcm").write_bytes(b"fake")
        (self.stage / "models").mkdir()
        self.stage_app()
        contents = self.app / "Contents"
        self.assertEqual({str(f.relative_to(contents)) for f in contents.rglob("*") if f.is_file()},
                         {"Info.plist", "MacOS/loi-desktop", "MacOS/loi-bridge",
                          "Resources/THIRD_PARTY.md", "Resources/GPUI-APACHE.txt",
                          "Resources/TinyASR-LICENSE.txt"})
        for src in (self.ui, self.helper):
            dest = contents / "MacOS" / src.name
            self.assertEqual(dest.read_bytes(), src.read_bytes())
            self.assertEqual(dest.stat().st_mode & 0o777, 0o755)

    def test_missing_helper(self):
        self.helper.unlink()
        with self.assertRaises(ValueError):
            self.stage_app()
        self.assertFalse(self.app.exists())

    def test_not_executable(self):
        self.ui.chmod(0o644)
        with self.assertRaises(ValueError):
            self.stage_app()

    def test_reject_symlinks(self):
        self.helper.unlink()
        self.helper.symlink_to(self.ui)
        with self.assertRaises(ValueError):
            self.stage_app()

    def test_no_merge(self):
        self.app.mkdir()
        with self.assertRaises(FileExistsError):
            self.stage_app()


class WorkflowTests(unittest.TestCase):
    def test_download_after_tests(self):
        ci = (ROOT / ".github/workflows/ci.yml").read_text()
        for part in ("workflow_dispatch:", "push:", "runs-on: macos-26",
                     "make test-bridge", "make test-gpui", "make app",
                     "actions/upload-artifact@", "archive: false", "if-no-files-found: error"):
            self.assertIn(part, ci)
        self.assertLess(ci.index("make app"), ci.index("actions/upload-artifact@"))
        self.assertNotIn("contents: write", ci)
        self.assertNotIn("secrets.", ci)
        for line in ci.splitlines():
            if "uses:" in line:
                self.assertRegex(line, r"@[0-9a-f]{40}\b")


class PickerPolicy(unittest.TestCase):
    def test_session_consent_only(self):
        swift = "\n".join(p.read_text() for p in (ROOT / "native/macos").glob("*.swift")
                          if not p.name.endswith("Tests.swift"))
        self.assertNotIn("SCShareableContent.", swift)
        self.assertIn("SCContentSharingPicker.shared", swift)
        self.assertIn("allowedPickerModes = [.singleApplication]", swift)
        self.assertIn("allowsChangingSelectedContent = false", swift)
        self.assertIn("filter.includedApplications", swift)
        self.assertNotIn("SCContentFilter(display:", swift)
        self.assertIn("captureMicrophone = false", swift)
        self.assertNotIn("CGRequestScreenCaptureAccess", swift)
