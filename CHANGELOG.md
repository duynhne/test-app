# Changelog

## 0.3.3 · Per-session macOS sharing

- Replace broad screen enumeration with the native single-application sharing picker. Require the same PID and bundle before starting. Resume requires a new selection.
- Distinguish cancellation, mismatched sources, policy denial, picker startup and missing PCM. Verify the packaged bridge protocol without requesting capture.
- Test the native picker and actual browser audio on a Mac before relying on this build.

## 0.3.2 · Browser captions and macOS window fixes

- Removed desktop demo playback from production. Browser and meeting sources appear first. Check the English and VAD assets before enabling capture.
- Added drag regions, a compact recovery view and AppKit panel tests. Hide macOS titlebar controls only on the overlay.
- Distinguish silence, permission denial, unavailable sources and conversion errors. Preserve finalized captions on interruption.

## 0.3.1 · macOS CI

- Added push, pull request and manual builds with pinned Actions, Swift tests and a headless GPUI caption test.
- Added a personal arm64 app bundle, ad hoc signing and an archive round trip. The extracted desktop checks its Swift helper without audio capture.
- Added a [build and download guide](docs/MACOS-BUILD.md). Native tests await the first macOS run.

## 0.3.0 · Meeting captions
- Added a GPUI floating window, bilingual and Vietnamese modes, auto-hide controls, live draft, pause, pin, text sizing and opacity.
- Added a macOS 26 app-audio helper, independent Apple Translation worker, bounded queues and timed TinyASR adapter.
- Added per-sentence copy and stars, transcript review, Back to Live, manual Markdown/TXT/SRT export and an offline visual demo.
- Added controller tests, synthetic-audio integration coverage, screenshots, Mac test target and acceptance checklist. macOS build and real meetings remain unverified.

## 0.2.0 · Interactive desktop settings

- Seven GPUI panes, compact sidebar, native titlebar, SVG icons, light and dark themes.
- Editable local preferences and shortcut validation. Live cleanup, eight prompt templates and vocabulary import/export.
- Explicit model installation and verification. Opt-in manual history. Local version comparison.
- Test-first desktop unit coverage, GPUI capture harness and screenshots. Core phrase replacement optionally preserves spacing.
- Desktop package version only. CLI and engine API versions stay at 0.1.0.

## 0.1.0 · Initial developer seed

- Rust workspace, isolated GPUI preview and native TinyASR adapter.
- Seven-pane Settings shell, prompt CLI, meeting domain, export, vocabulary and paste safety policies.
- English and Vietnamese model manifest and manual verification instructions.
- Test-first contribution contract, CI, detailed feature requirements and native integration backlog.
