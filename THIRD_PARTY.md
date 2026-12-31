# Provenance and distribution

The original Lời source is for personal use. No open-source license has been selected for that original work. Do not publish it on the owner's behalf.

- vendor/tinyasr contains 22 upstream build inputs including its original [Apache 2.0 license](vendor/tinyasr/LICENSE) from [dkaraush/tinyasr, revision c2e03f2](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84). Retain upstream copyright, attribution and license. Excluded non-build materials include models, web demo and headers. No implementation file was edited. Hashes and model descriptors were cross-checked against [TinyVoice engine.json](https://github.com/itskabanov/tinyvoice/blob/c76d4f7b4088c6af6e47037cbfccbaf245a8a7a2/engine.json). Local file lists are in vendor/SHA256SUMS and resources/models/.
- The published [tinyasr 0.1.0](https://crates.io/crates/tinyasr/0.1.0) archive examined in this review identifies GPL-3.0-or-later in Cargo.toml.orig, with a different session constructor. The selected Git revision identifies Apache-2.0. Do not substitute a registry build based on semver alone.
- Models are separate downloads. See upstream README for YODAS v3 attribution, Silero VAD (MIT) and training credits. Recheck all notices before any redistribution.
- Design references only: [Kaze, MIT](https://github.com/fayazara/Kaze/tree/c8f68a919ed7ee290eea8a20fd13de79e2e84dcc), [TinyVoice, Apache-2.0](https://github.com/itskabanov/tinyvoice/tree/c76d4f7b4088c6af6e47037cbfccbaf245a8a7a2). No application source, stickers, screenshot or artwork copied into the product. Model manifest metadata references TinyVoice, Ivan Kabanov, 2026. The local manifest selects English, Vietnamese and VAD only. All bundled fields were set to false for this source distribution.
- [GPUI](https://github.com/zed-industries/gpui) is fetched by Cargo for desktop builds. Review transitive notices on the target system before packaging a release.

## Desktop 0.2.0

- apps/desktop/src/input.rs adapts the GPUI 0.3.0 text input example from Zed Industries, Apache-2.0. The field layout, key bindings, construction and colors were modified for Lời. See [Apache 2.0](docs/licenses/GPUI-APACHE.txt).
- Direct desktop dependencies serde 1.0.230, serde_json 1.0.157, semver 1.0.28, sha2 0.11.3, flate2 1.2.0 and unicode-segmentation 1.14.0 are each declared MIT OR Apache-2.0 in their Cargo manifests. See apps/desktop/Cargo.lock for transitive versions. curl is an external system executable.

## Desktop 0.3.0

- raw-window-handle 0.6.2 (MIT OR Apache-2.0 OR Zlib) is pinned on macOS to borrow GPUI's NSView for panel level and resizing. No new Rust speech dependency beyond the local loi-tinyasr adapter.
- AppKit, AVFoundation, CoreMedia, ScreenCaptureKit and Translation come from the Apple SDK. The package includes original bridge sources only. SDKs, model weights, Apple language assets and test audio are not redistributed.
