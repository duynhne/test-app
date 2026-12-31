# Quyết định kỹ thuật

## ADR 01 · Chọn Rust core và GPUI

macOS 26 Apple Silicon là đích đầu tiên. Dùng GPUI cho Settings, trong tương lai cho caption và waveform. AppKit quản lý menu bar, safe area, quyền và cửa sổ nổi khi GPUI không đáp ứng. Không dựng WebView. GPUI trước 1.0 nên thay đổi phiên bản là PR riêng, phải chạy lại test focus, copy, chọn font, DPI và hotkey.

```mermaid
flowchart TD
    A[Menu và GPUI] --> B[App controller]
    B --> C[Meeting và phiên nhập liệu]
    B --> D[Capture port]
    D --> E[macOS bridge]
    C --> F[SpeechEngine]
    F --> G[TinyASR]
    C --> H[Translator]
    H --> I[Apple Translation]
    C --> J[Text và templates]
    J --> K[Preview và xuất]
    C --> L[Knowledge index tùy chọn]
```

Đây là kiến trúc đích. Bản seed có ba manifest và lockfile để lõi chạy offline, phần ASR kiểm tra riêng model, desktop giải quyết dependency đồ họa. Cả hai consumer dùng chung crates/core qua path. Khi gắn ASR vào desktop, khai báo loi-tinyasr ở composition root rồi cập nhật lockfile desktop. Chưa cần microservice hoặc hệ thống plugin động.

| Học từ | Cách áp dụng | Khác biệt có chủ đích |
|---|---|---|
| Kaze/Engines/SpeechEngine.swift | Tách backend đã load và session ngắn hạn | Rust lifetime giữ model sống lâu hơn session |
| Kaze/Core/DictationController.swift | Một controller điều phối và hủy tác vụ | Worker không nắm tham chiếu cửa sổ |
| Kaze/Formatting/RuleCleanUp.swift | Tách quy tắc văn bản khỏi ASR | Tránh rule tiếng Anh làm hỏng tiếng Việt, không thêm LLM |
| Kaze/Output/TextInserter.swift | Khôi phục theo revision clipboard | Thiếu quyền thì giữ preview, tránh tự ghi dữ liệu nhạy cảm |
| Kaze/UI/Settings/SettingsView.swift | 3 nhóm điều hướng, mỗi mục một pane | Giữ 7 mục trong ảnh người dùng. Chưa cần Voice Edits |
| TinyVoice src-tauri/src/models.rs | Model có catalog, hash và phiên bản | Kiểm tra thủ công trước. Chưa có auto-update |
| TinyVoice src-tauri/src/output.rs | Lưu nhận dạng ứng dụng đích | Cần thêm kiểm tra trường nhập trước dán thật |

## ADR 02 · Thêm engine qua hợp đồng

1. Viết contract test cho cùng chuỗi fake events trên backend cũ và backend mới. Kiểm tra load lỗi, ngôn ngữ không hỗ trợ, partial thay thế, final đúng một lần, cancel không flush, model drop sau session. Bộ test thật dùng fixture công khai hoặc tổng hợp.
2. Tạo crate adapter khi có nhu cầu. Lưu ID độc lập phiên bản model. Tách capability streaming, timestamps, language và vocabulary. UI chỉ đọc capability. Batch-only không chạy trong meeting realtime.
3. Implement SpeechEngine và SpeechSession. Adapter điều khiển load, warmup, tài nguyên và chuyển event. Core không dùng tên engine để rẽ nhánh. Mỗi stream thuộc một worker, không ép Send bằng unsafe.
4. Đăng ký constructor tại composition root, chọn theo ID. Chuẩn bị model mới riêng rồi hoán đổi giữa các phiên. Nếu load hỏng giữ engine cũ và hiển thị lỗi, không đổi silently. Chưa cần registry khi chỉ có TinyASR.
5. Dịch dùng Translator, viết lại sau này dùng TextProcessor riêng. Mọi provider mạng phải được người dùng yêu cầu rõ và độc lập cấu hình mặc định. CLI hiện chỉ nhận text, chưa chuyển timestamps. Cần mở rộng Update có timing trước live capture.

```mermaid
classDiagram
    class SpeechEngine {
        +start(language) SpeechSession
    }
    class SpeechSession {
        +push(frames) Updates
        +finish() Updates
        +cancel()
    }
    class Translator {
        +translate(text, from, to)
    }
    SpeechEngine <|.. TinyASR
    SpeechEngine ..> SpeechSession
    SpeechSession <|.. TinyStream
    Translator <|.. AppleTranslation
    Controller --> SpeechEngine
    Controller --> Translator
```

## ADR 03 · Native bridge dự kiến

Phần native chỉ phát triển trên Mac với Xcode. Swift Package xuất C ABI tối thiểu cho callback capture và dịch, một crate Rust bọc FFI. Không dùng SwiftUI để dựng toàn bộ UI. SwiftUI sheet nhỏ có thể cần cho bước xin phép tải ngôn ngữ. TranslationSession(installedSource:target:) trên macOS 26 dùng cặp đã cài, kiểm tra trạng thái từng chiều. Nếu chưa hỗ trợ, giữ transcript gốc, không tự gọi API mạng.

| Biên | Trách nhiệm |
|---|---|
| start(source, config, callback) | Trả handle hoặc lỗi quyền. Callback chỉ mượn samples, count và thời điểm trong thời gian gọi. Sao chép vào ring đã cấp phát trước khi trả về. |
| pause / stop | Ngừng callback, drain và join trước khi giải phóng context. Hủy là idempotent. Không để callback giữ buffer của Swift quá hạn. |
| translate(request, completion) | Copy chuỗi đầu vào, trả UTF-8 với độ dài rõ ràng, giải phóng bởi bên cấp phát. Tránh callback sau khi hủy. Dùng khóa phiên và revision. |
| app integration | AppKit chỉ chạy trên main thread. Không gọi SQLite, model, dịch hoặc thao tác file trong audio callback. |

| OS | App audio | Mic | Dịch |
|---|---|---|---|
| macOS | ScreenCaptureKit, lọc application | AVFoundation / AVAudioEngine | Apple Translation nếu cặp ngôn ngữ khả dụng |
| Windows sau | WASAPI loopback, kiểm tra giới hạn process | WASAPI | Cần chọn adapter local riêng |
| Linux sau | PipeWire, kiểm tra portal | PipeWire | Cần chọn adapter local riêng |

## ADR 04 · Dữ liệu cục bộ

Không phụ thuộc SQLite ở bản seed. Khi làm History, lưu trong Application Support của người dùng, tách profiles, packs và transcript. Không lưu văn bản khi chưa opt in. Lịch sử index cá nhân tách khỏi lịch sử họp. Dùng migration xuôi có test với DB rỗng và DB phiên bản trước, giao dịch khi xóa. Không đưa nội dung hội thoại vào crash dump tự sinh, thông tin debug hoặc clipboard khi chưa yêu cầu.

## ADR 05 · Vòng đời caption v0.3.0

Desktop đã nối adapter TinyASR. Tách audio và Apple Translation thành hai helper chạy local để có thể hủy riêng nguồn thu. AppKit chỉ nhận NSView mượn trong một lần gọi. Chưa lưu phiên vào SQLite. Xem [luồng, giao thức và giới hạn](LIVE.md).
