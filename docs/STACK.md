# Stack đã kiểm tra · 30/12/2026

Phiên bản tại thời điểm tra cứu. Rust và thư viện trực tiếp đã sử dụng được khóa trong toolchain, Cargo.toml và Cargo.lock. Không nâng bản tự động. Những thư viện để sau chỉ là mốc xem xét, kiểm tra lại trước khi thêm.

| Đang dùng | Version | Ghi chú |
|---|---|---|
| [Rust stable](https://blog.rust-lang.org/releases/) và Cargo | 1.101.0 | Edition 2024, rustfmt, Clippy |
| [gpui](https://docs.rs/gpui/0.3.0/gpui/) | =0.3.0 | Rust desktop, pre-1.0 |
| [gpui_platform](https://docs.rs/gpui_platform/0.3.0/gpui_platform/) | =0.3.0 | Native platform selection, font-kit, x11, wayland |
| [TinyASR](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84) | 0.1.0 tại c2e03f26442ab2e4b9e14c3919a85eede2f86d84 | Bản path đã kiểm tra từng file, Apache-2.0. Không thay bằng crate cùng version. |
| Silero VAD | Cùng revision với TinyASR | Model hash riêng trong resources/models |
| [actions/checkout](https://github.com/actions/checkout/releases/tag/v7.0.1) | 7.0.1 | Workflow dùng SHA đầy đủ |
| serde và serde_json | 1.0.230 và 1.0.157 | Cấu hình, catalog, import và export |
| sha2 và flate2 | 0.11.3 và 1.2.0 | Kiểm SHA-256 và giải nén model |
| semver | 1.0.28 | So sánh file phiên bản ngoại tuyến |
| unicode-segmentation | 1.14.0 | Chọn và xóa cụm ký tự trong ô nhập |

## Chỉ thêm khi có consumer

| Candidate | Mốc crates.io | Thời điểm |
|---|---|---|
| rusqlite | 0.44.0 | History và FTS5 |
| toml | 1.2.3+spec-1.1.0 | Cấu hình cá nhân |
| tracing | 0.1.45 | Số liệu ẩn nội dung, không subscriber từ xa |
| tokio | 1.55.1 | Chỉ thêm khi worker thực sự cần async runtime riêng ngoài GPUI |
| rubato | 5.2.0 | Nếu cần resampling đa nền tảng, macOS ưu tiên AVAudioConverter |
| global-hotkey | 0.11.0 | Thử nghiệm đăng ký shortcut trước khi tự viết bridge |
| arboard | 3.7.0 | Clipboard fallback. macOS cần kiểm tra changeCount bằng native API |

Đối chiếu dữ liệu package ở https://index.crates.io/config.json và trang https://crates.io/crates/ tương ứng. Ví dụ https://crates.io/crates/rusqlite. Chỉ lấy bản stable chưa bị yank. GPUI Kit chưa cần ở cửa sổ đầu.

## SDK dự kiến cho macOS 26

- [App audio của ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos)
- [AVAudioEngine inputNode](https://developer.apple.com/documentation/avfaudio/avaudioengine/inputnode)
- [Kiểm tra ngôn ngữ](https://developer.apple.com/documentation/translation/languageavailability)
- [TranslationSession cho ngôn ngữ đã cài](https://developer.apple.com/documentation/translation/translationsession/init%28installedsource%3Atarget%3A%29)

Không khóa số phiên bản Swift, Xcode hoặc framework hệ thống giả định. Khi làm native, ghi kết quả xcodebuild -version, swift --version và SDK Mac đã thử vào báo cáo. Máy build cần Xcode đầy đủ và công cụ Metal theo yêu cầu GPUI.

## Desktop 0.3.0

Dùng lại GPUI 0.3.0, adapter loi-tinyasr cục bộ và core. Bổ sung raw-window-handle =0.6.2 riêng macOS để điều chỉnh NSPanel. Swift biên dịch với Xcode 26 ở chế độ ngôn ngữ Swift 5, deployment target macOS 26.0. AppKit shim build bằng xcrun clang. Chi tiết [giao tiếp helper](architecture/LIVE.md). Python 3 dùng cho bài tích hợp worker với dữ liệu tổng hợp.

## CI 0.3.1

Python 3 standard library bổ sung bước tạo plist, đóng gói và kiểm thử, không cần Python khi chạy ứng dụng. GitHub Actions dùng checkout v7.0.1 và upload-artifact v7.0.2 khóa theo commit. Chi tiết tại [hướng dẫn build](MACOS-BUILD.md).
