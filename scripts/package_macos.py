"""Stage and verify a personal macOS build. Run via make app."""
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
VERSION = json.loads((ROOT / "release.json").read_text())["version"]


def assemble(app, ui, helper):
    for binary in (ui, helper):
        if (binary.is_symlink() or not binary.is_file() or not binary.stat().st_size
                or not os.access(binary, os.X_OK)):
            raise ValueError(f"Expected a regular executable at {binary}")
    app.mkdir()
    contents = app / "Contents"
    binaries = contents / "MacOS"
    resources = contents / "Resources"
    binaries.mkdir(parents=True)
    resources.mkdir()
    for binary, name in ((ui, "loi-desktop"), (helper, "loi-bridge")):
        shutil.copyfile(binary, binaries / name)
        (binaries / name).chmod(0o755)
    shutil.copyfile(ROOT / "THIRD_PARTY.md", resources / "THIRD_PARTY.md")
    shutil.copyfile(ROOT / "docs/licenses/GPUI-APACHE.txt", resources / "GPUI-APACHE.txt")
    shutil.copyfile(ROOT / "vendor/tinyasr/LICENSE", resources / "TinyASR-LICENSE.txt")
    bridge_info = plistlib.loads((ROOT / "native/macos/Info.plist").read_bytes())
    info = {
        "CFBundleExecutable": "loi-desktop",
        "CFBundleIdentifier": "local.loi.desktop",
        "CFBundleName": "Loi",
        "CFBundleDisplayName": "Lời",
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleShortVersionString": VERSION,
        "CFBundleVersion": os.getenv("GITHUB_RUN_NUMBER", "1"),
        "LSMinimumSystemVersion": "26.0",
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
        "NSAudioCaptureUsageDescription": bridge_info["NSAudioCaptureUsageDescription"],
    }
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))


def run(*args, **kwargs):
    subprocess.run(args, check=True, timeout=60, **kwargs)


def verify(app):
    run("plutil", "-lint", app / "Contents/Info.plist")
    run("codesign", "--verify", "--deep", "--strict", "--verbose=2", app)
    binaries = app / "Contents/MacOS"
    for name in ("loi-desktop", "loi-bridge"):
        binary = binaries / name
        if not os.access(binary, os.X_OK):
            raise ValueError(f"Missing execute permission on {name}")
        run("xcrun", "lipo", binary, "-verify_arch", "arm64")
    run("codesign", "--verify", "--strict", binaries / "loi-bridge")
    # Runs the packaged desktop, which must find and parse its Swift sibling.
    run(binaries / "loi-desktop", "--check-bridge", cwd=app.parent)


def package(ui, helper):
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Expected an Apple Silicon Mac running macOS 26 or later.")
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    output = dist / "Loi.app"
    if output.is_symlink() or (output.exists() and not (output / "Contents/MacOS/loi-desktop").is_file()):
        raise SystemExit(f"Refusing to replace an unrelated path: {output}")
    with TemporaryDirectory(dir=dist) as temp:
        stage = Path(temp)
        app = stage / output.name
        assemble(app, ui, helper)
        for target in (app / "Contents/MacOS/loi-bridge", app):
            run("codesign", "--force", "--sign", "-", "--timestamp=none", target)
        archive = stage / f"Loi-v{VERSION}-macos-arm64.zip"
        run("ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", app, archive)
        unpacked = stage / "round trip"
        run("ditto", "-x", "-k", archive, unpacked)
        verify(unpacked / app.name)
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        if output.exists():
            output.rename(stage / "previous.app")
        app.rename(output)
        archive.replace(dist / archive.name)
        print(f"{digest}  {archive.name}")
        summary = os.environ.get("GITHUB_STEP_SUMMARY")
        if summary:
            with open(summary, "a", encoding="utf-8") as report:
                print(f"### {archive.name}\n\nApple Silicon · macOS 26+ · ad hoc\n\n"
                      f"SHA-256 `{digest}`\n", file=report)


if __name__ == "__main__":
    package(Path(sys.argv[1]), Path(sys.argv[2]))
