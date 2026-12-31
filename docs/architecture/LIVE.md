# Luồng phiên v0.3.0

```mermaid
flowchart TD
    A[Chọn PID và bundle] --> P[macOS xác nhận ứng dụng]
    P --> V{Khớp đúng một nguồn?}
    V -->|Có| B[ScreenCaptureKit]
    V -->|Không| X[Dừng phiên]
    B --> C[AVAudioConverter]
    C --> D[PCM mono 16 kHz]
    D --> E[TinyASR và Silero VAD]
    E --> F[Timeline trong RAM]
    F --> G[GPUI]
    F --> H[Apple Translation EN sang VI]
    H --> I[Đối chiếu ID và revision]
    I --> G
    F --> J[Export theo yêu cầu]
```

```mermaid
sequenceDiagram
    participant U as GPUI
    participant C as Capture
    participant R as Rust
    participant T as Translation
    U->>C: Start với ứng dụng đã chọn
    C->>R: PCM từng khung
    R-->>U: Cập nhật dòng tạm
    R->>T: Câu đã chốt
    U->>R: Pause và tăng generation
    R->>C: Dừng thu
    T-->>R: Dịch câu cũ đã chốt
    R-->>U: Cập nhật đúng câu
    U->>R: Resume
    R->>C: Nguồn cũ với generation mới
    U->>R: Stop
    R->>C: Đóng nguồn
    R-->>U: Chốt và cho phép xuất
```

## Biên tiến trình

- apps/desktop/src/overlay.rs quản lý phiên và worker. overlay/surface.rs vẽ giao diện. pipeline.rs chạy nhận dạng trên luồng riêng, giữ model trong worker. View nhận bản chụp cấu hình khi mở và loại lịch sử trước khi chạy. Không gọi model trong render. Hàng đợi kết quả tối đa 64 sự kiện, hàng đợi dịch tối đa 16 câu. Mỗi phiên có hai tiến trình con riêng, không mở cổng mạng. Test build dùng tests/fixtures/bridge.py với giọng tổng hợp thay cho hai tiến trình trên macOS.
- `loi-bridge list` trả JSON gồm pid, bundle và name của các app regular từ NSWorkspace. Không yêu cầu cấp quyền thu tại bước này. `pick-audio <pid> <bundle>` mở SCContentSharingPicker từ helper AppKit với singleApplication và cấm đổi nguồn trong phiên. Chỉ khi filter chứa đúng một ứng dụng và PID cùng bundle khớp, helper mới truyền nguyên filter này vào SCStream. Không gọi SCShareableContent. Kiểm tra tương thích bằng `picker-protocol`, yêu cầu single-app-v1. Bộ lọc chỉ gồm ứng dụng đó. Không có mic. Output screen nhỏ được bỏ tại callback, không truyền cho UI. Không dùng cơ chế chụp lại toàn hệ thống khi lỗi. Theo dõi ứng dụng nguồn và tiến trình cha.
- Swift nhận PCM 48 kHz hai kênh, sao chép CMSampleBuffer trên queue audio tuần tự, AVAudioConverter chuyển thành mono 16 kHz. Dữ liệu đã sở hữu độc lập đi qua writer có tối đa 32 buffer chờ. Khi đầy, kết thúc capture thay vì tích lũy vô hạn. stdout chỉ mang Float32 little-endian. Rust đọc khung 320 mẫu, loại NaN và Infinity, giới hạn giá trị vào ±1. Mốc thời gian gốc tính từ khung đầu tiên nhận bởi worker, cộng timestamp từ TinyASR. Nếu dòng PCM bị gián đoạn nhưng hệ điều hành không báo lỗi, thời gian có thể lệch. Chưa hiệu chỉnh drift bằng PTS gốc.
- `loi-bridge translate` là kênh tuần tự, mỗi dòng stdin là một JSON string UTF-8. Mỗi dòng trả về một JSON string hoặc null. Không truyền câu qua argv. Session dịch chỉ dùng gói đã cài. Không có fallback cloud. Rust giữ job ID ở đầu hàng chờ. Bản dịch muộn cập nhật bằng session + revision + ID. Khi thiếu gói, hiện câu gốc. Khi hết chỗ, giữ EN và bỏ yêu cầu dịch mới. Không tự retry.
- Chỉ có một nguồn Remote. Mỗi Commit được cắt theo dấu kết câu, khoảng nghỉ và độ dài trong lô. Chưa hợp nhất trọn vẹn các mảnh câu đi qua nhiều lô. Replace tái tạo riêng phần của generation hiện tại và vô hiệu kết quả dịch cũ, giữ sao khi mốc bắt đầu khớp. Pause dừng thu, bỏ draft và bỏ mọi audio event của generation đã đóng. Stop cho worker hoàn tất dữ liệu đã nhận và chờ tối đa 8 giây, có thể mất phần chưa chốt. Đóng phiên hủy cả hai helper, không xuất tự động.
- Swift exit 2 cho tham số sai, 3 lỗi thiết lập, 4 mất stream, 5 lỗi chuyển PCM, 6 quá tải, 7 lỗi pipe, 8 từ chối quyền và 9 không tìm thấy app. Mã 10 là hủy, 11 sai nguồn, 12 không mở được bộ chọn và 13 không có PCM trong 20 giây sau khi stream khởi động. Rust đọc exit code khi gặp EOF. Mỗi 250 khung 20 ms liên tục có biên độ tuyệt đối không vượt 0,0001 sẽ chuyển trạng thái Silent. Khi tín hiệu trở lại, xóa cảnh báo. Không in nội dung ra log.

## C ABI duy nhất

`void loi_panel(void *raw, int pinned, double height)` trong native/macos/Panel.m nhận NSView mượn từ GPUI trên main thread, không giữ con trỏ sau khi trả về, không callback và không chuyển quyền sở hữu. Chiều cao tính theo pt, 0 chỉ cập nhật ghim. Thiếu window hoặc sai thread thì bỏ qua. Dùng NSPanel non-activating của GPUI, đổi level, ẩn ba nút, cho kéo chiều rộng và khóa chiều cao theo nội dung, giữ cạnh dưới khi thay frame. Không áp dụng cho Windows hoặc Linux. Không có FFI cho audio. Mọi thay đổi bridge cần chạy make test-bridge trên macOS 26.

## Phạm vi riêng tư

Tránh ghi log đầu vào và bản dịch. Không gửi nội dung qua mạng. Model từ manifest chỉ tải qua hành động Download trong Settings. Đóng ứng dụng để xóa phiên chưa lưu khỏi bộ nhớ ứng dụng, không cam kết xóa khỏi swap, snapshot hệ thống hoặc clipboard. Lịch sử tự động, mic và nhận diện người nói đều ngoài phạm vi v0.3.0.
