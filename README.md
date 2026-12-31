# Lời

Ứng dụng giọng nói cá nhân cho macOS, thiết kế hướng đến Windows và Linux. Nói để soạn prompt, dịch tin nhắn và đọc phụ đề cuộc họp Anh–Việt. Rust core, GPUI và TinyASR. Mặc định không ghi âm hoặc lưu transcript.

**v0.3.3 · [Build Loi.app bằng GitHub Actions](docs/MACOS-BUILD.md)**

Giải nén source rồi push nội dung thư mục `loi` lên root repo private, bao gồm `.github`. Sau khi **Actions → Lời CI** thành công, tải **Loi-v0.3.3-macos-arm64.zip** ở mục Artifacts, giải nén và mở **Loi.app**. Dành cho Apple Silicon, macOS 26+. Bản thử ký ad hoc, chưa notarize.

Lời có [phụ đề nổi và dịch Anh–Việt](docs/MEETING-QUICKSTART.md) cùng [7 mục Settings](docs/spec/SETTINGS.md). Bản source cá nhân, chưa có DMG. Đã kiểm thử GPUI và TinyASR trên Linux. Chưa kiểm chứng thu và dịch cuộc họp thật trên Mac.

## Xem YouTube với phụ đề Anh–Việt

1. Trong Speech Models, tải English và Silero VAD. Cài English và Vietnamese trong macOS Translation để dịch.
2. Phát video có lời nói tiếng Anh. Vào **Meeting captions…**, chọn đúng trình duyệt và bấm **Start captions**. Chỉ phát tiếng ở một tab trong trình duyệt đã chọn.
3. Trong bộ chọn chia sẻ của macOS, chọn lại đúng ứng dụng đã chọn ở Lời và xác nhận chia sẻ. Resume mở bộ chọn lần nữa. Xem [cách xử lý lỗi âm thanh](docs/MEETING-QUICKSTART.md). Kéo bằng tiêu đề, tên nguồn hoặc chữ phụ đề. Kéo cạnh bên để đổi chiều rộng.

![Chọn ứng dụng](docs/screenshots/Loi-v033-Browser.png)

## Phát triển từ source trên Mac

1. Giải nén, mở Terminal tại thư mục loi. Cài Xcode đầy đủ, mở Xcode một lần để hoàn tất thiết lập. Dùng Rust qua [rustup](https://rustup.rs/). Nếu Xcode báo thiếu Metal Toolchain, cài thành phần Metal trong Xcode. Bản thử dành cho macOS 26 trên Apple Silicon.
2. Chạy kiểm thử và demo bằng các lệnh dưới. Lần đầu rustup tải toolchain được khóa. Các lệnh cho core không cần model, microphone hay API key.

```bash
rustup show
make test
make lint
make demo
cargo run --locked -q -p loi -- prompt debug 'Review staging ECR errors' 'Read logs only'
```

3. Thử cửa sổ Settings. Cargo tải dependency GPUI ở lần đầu. Có thể chuyển General, Shortcut, Speech Models, Clean Up, Vocabulary, History và About. Chỉnh theme hoặc nhập từ vựng, đóng cửa sổ rồi mở lại để kiểm tra. Dữ liệu lưu cục bộ. Mặc định chưa cài model, không lưu lịch sử. Xem [ảnh và hướng dẫn](docs/spec/SETTINGS.md).

```bash
make test-ui
make preview
```

4. Muốn chép lời từ file thật, xem [tải model và thử TinyASR](docs/MODELS.md). Muốn phát triển tiếp với Claude Code hoặc Codex, mở đúng root, đọc [AGENTS.md](AGENTS.md) và [prompt giao việc đầu tiên](docs/NEXT.md). Không cần tạo repo khác.

## Ví dụ export

```bash
cargo run --locked -q -p loi -- demo md
cargo run --locked -q -p loi -- demo txt
cargo run --locked -q -p loi -- demo srt
```

Câu tiếng Việt trong demo là fixture cố định để kiểm format. CLI chưa tự dịch.

```mermaid
flowchart TD
    A[File PCM 16 kHz] --> B[loi-transcribe]
    B --> C[Adapter TinyASR]
    C --> D[Text stdout]
    E[Task và giới hạn] --> F[CLI loi]
    G[Phiên mẫu] --> F
    F --> H[Core Rust]
    H --> I[Prompt hoặc MD TXT SRT]
    J[GPUI Settings] --> K[settings.json]
    J --> L[Kho model cục bộ]
    J --> H
```

## Bản đồ repo

| Đường dẫn | Trách nhiệm |
|---|---|
| apps/desktop | GPUI Settings, panel, worker, manifest và lockfile riêng |
| .github/workflows/ci.yml và scripts | CI, dựng app và kiểm tra ZIP |
| native/macos | Bridge Swift cho audio, dịch và AppKit shim |
| apps/cli | CLI prompt và demo, thuộc workspace root |
| crates/core | Domain, port, policy, test hành vi |
| crates/tinyasr | Native adapter và CLI đọc PCM, manifest và lockfile riêng |
| resources/templates | Tám mẫu Expected output |
| resources/models | Catalog nguồn và checksum, không chứa weights |
| vendor/tinyasr | Source đã khóa của engine |
| docs | Đặc tả, kiến trúc, nghiệm thu và giao việc |

## Đọc theo nhu cầu

- [Tình trạng từng tính năng](docs/STATUS.md) · [Công việc tiếp theo](docs/NEXT.md)
- [App, Settings, cleanup và dịch](docs/spec/PRODUCT.md) · [8 Prompt Templates](docs/spec/PROMPTS.md)
- [Meeting, Dual Audio và Conversation](docs/spec/MEETING.md) · [Personal Knowledge](docs/spec/KNOWLEDGE.md)
- [Kiến trúc và hợp đồng engine](docs/architecture/DECISIONS.md) · [Stack và phiên bản](docs/STACK.md)
- [Kiểm thử](docs/quality/TESTING.md) · [Kết quả](docs/quality/RESULTS.md) · [Nguồn và giấy phép](THIRD_PARTY.md)

ZIP là bản mã nguồn sạch. Nếu cần lịch sử Git cục bộ mới, chạy git init -b main ở thư mục này. Không có remote hoặc token đóng gói sẵn.
