# Trạng thái v0.3.3 · CI và bản thử macOS

Bản phát triển cá nhân. Đã build và kiểm tra trên Linux x86_64, GPUI headless và model thật. Code macOS 26, quyền hệ thống và dịch trực tiếp còn cần nghiệm thu trên Mac. Xem [cách chạy](MEETING-QUICKSTART.md), [bằng chứng](quality/RESULTS.md) và [việc tiếp theo](NEXT.md).

| ID | Đã triển khai | Cần kiểm tra hoặc bổ sung |
|---|---|---|
| CI-01 | [CI và đóng gói app](MACOS-BUILD.md), test layout và kiểm tra giao tiếp với bridge | v0.3.1 mở được trên Mac, ảnh thực tế cho thấy lỗi kéo và thu Chrome. Chờ xác nhận v0.3.3 |
| SET-01…07 | [Settings](spec/SETTINGS.md), thêm nút Meeting captions… | Hộp thoại, mic, IME và theme native |
| MT-04a | Thêm vùng kéo, ẩn nút hệ thống, trạng thái sẵn sàng và chọn lại khi lỗi | Cần chạy test AppKit trên runner và kéo trên MacBook |
| MT-01b | Chia sẻ từng phiên bằng bộ chọn macOS, xác nhận PID và bundle, không hỏi quyền liệt kê màn hình | Cần nghiệm thu Chrome và Safari trên Mac, gồm hủy và Resume |
| MT-01 | P0. Chọn nguồn, ScreenCaptureKit, PCM mono, TinyASR timestamp, draft và final | Thu thực, quyền và drift khi họp dài |
| MT-02 | P0. Dịch EN → VI theo câu đã chốt qua Apple Translation, fallback EN | Xác minh gói Apple, độ trễ, lỗi provider trên Mac |
| MT-03 | P0. Hai chế độ chuyển tại chỗ | Nghiệm thu với giọng thật |
| MT-04…05 | P0. Panel, ghim, kéo, resize, font, độ trong suốt, toolbar tự ẩn sau 3 giây | Kiểm thử AppKit, Spaces, focus và fullscreen |
| MT-06 | P0. Pause, hủy thế hệ cũ, Resume, Stop có thời hạn | Đo thời gian nạp lại khi Resume |
| MT-07…08 | P0. Đánh dấu và sao chép theo ID và chế độ đang xem | Pasteboard của macOS |
| MT-09 | P1. Transcript, Older, Newer, Back to Live và Save MD, TXT, SRT | Save panel thật trên Mac |
| MT-10…11 | Chỉ RAM và export chủ động. History dùng clipboard thủ công khi bật. Không ghi audio | Lưu nguyên phiên tùy chọn chưa thuộc P0/P1 |
| AU, CV | Vòng đời một nguồn Remote, không thu mic, giữ generation và revision | Dual capture, phân lượt, nhãn You và kiểm tra chồng lời |
| UX, TXT, PR, OUT | Mẫu prompt, cleanup, exact vocabulary, core policy | Menu bar, hotkey toàn cục, nhập giọng nói và chèn văn bản native |
| PK | Đặc tả | Chưa có index CV, JD hay đánh giá phỏng vấn |
