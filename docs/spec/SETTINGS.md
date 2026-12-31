# Settings · v0.3.0

Chạy `make preview` từ root. Cửa sổ GPUI dùng nội dung 760 × 520 pt, sidebar 182 pt, chữ cơ bản 13 pt. Thanh tiêu đề do hệ điều hành vẽ. Giao diện lấy cảm hứng từ Kaze, giữ bảy mục theo ảnh tham chiếu. Đổi chủ đề trong General. Esc đóng danh sách hoặc hủy ghi phím.

## Hành vi hiện có

| ID | Mục và ảnh GPUI | Thử ngay |
|---|---|---|
| SET-01 | [General](../screenshots/Loi-v030-01-General.png) | Chọn System, Light hoặc Dark. Bật song ngữ hoặc chỉ Việt, ghim, kéo font 12–32 pt và opacity 40–100%. Trên Mac, danh sách mic lấy từ system_profiler. Dùng Refresh Devices sau khi cắm thiết bị. |
| SET-02 | [Shortcut](../screenshots/Loi-v030-02-Shortcut.png) | Bấm tổ hợp để ghi lại. Dùng Ctrl, Option hoặc Cmd với chữ A–Z, chữ số hoặc Space. Có thể thêm Shift. Trùng một trong ba tổ hợp hoặc thuộc danh sách phím dành riêng sẽ giữ nguyên phím cũ. Restore Defaults đặt lại cả ba. |
| SET-03 | [Speech Models](../screenshots/Loi-v030-03-Speech-Models.png) | Bấm Download cho Silero VAD và gói tiếng Anh hoặc Việt, chờ kiểm tra rồi bấm Activate. Disable trước khi Remove gói đang dùng. Bấm Confirm để gỡ. VAD được bảo vệ khi có ngôn ngữ đang active. |
| SET-04 | [Clean Up](../screenshots/Loi-v030-04-Clean-Up.png) | Gõ vào Before. So sánh After khi bật tắt từng quy tắc. Chọn một trong [tám mẫu](PROMPTS.md). Copy Prompt sao chép Task đã xử lý và Expected output, không gửi tới AI. |
| SET-05 | [Vocabulary](../screenshots/Loi-v030-05-Vocabulary.png) | Tìm hai cột, nhập cụm và kết quả rồi bấm Add hoặc Enter. Bấm thùng rác và Confirm để xóa. Import và Export dùng hộp thoại chọn file JSON. |
| SET-06 | [History](../screenshots/Loi-v030-06-History.png) | Mặc định tắt và trống. Bật Save text history rồi chủ động bấm Add from Clipboard để lưu một đoạn. Tìm theo ngày UTC hoặc nội dung, copy hay xóa từng đoạn. Tắt lưu sẽ giữ các mục đã lưu. |
| SET-07 | [About](../screenshots/Loi-v030-07-About.png) | Xem phiên bản, stack, nguồn và giấy phép. Check for Updates mở file phiên bản cục bộ, ví dụ [release.json](../../release.json) của bản mới. So sánh SemVer, không tự tải hoặc cài bản cập nhật. |

## Giới hạn và dữ liệu

- Mở [Meeting captions…](../MEETING-QUICKSTART.md) dưới sidebar. Panel lấy mode, font, độ đậm nền, ghim và từ vựng khi mở. Meeting dùng TinyASR English và Silero VAD. Mic và hotkey hệ thống vẫn chưa kết nối.
- Thư mục mặc định trên macOS là `~/Library/Application Support/Loi`, trên Linux là `~/.local/share/loi`. Đặt `LOI_HOME` để thử ở thư mục riêng. File `settings.json` chứa cả cấu hình lẫn lịch sử đã chủ động thêm, lưu dạng văn bản không mã hóa, mode 0600 trên Unix. Không chia sẻ file này. Đóng ứng dụng trước khi di chuyển, sao lưu hoặc xóa. Bản lỗi không bị ghi đè, ứng dụng dùng cấu hình tạm. Dùng một phiên ứng dụng cho mỗi thư mục.
- Mỗi thay đổi đã xác nhận được lưu bằng file tạm và rename. Lịch sử giới hạn 500 đoạn, tối đa 4096 byte mỗi đoạn. Không ghi audio. Không đọc clipboard ngầm. Không đồng bộ. Không tự kết nối mạng khi khởi động app.
- File từ vựng là danh sách cặp, ví dụ `[["amazon web services","AWS"],["s three","S3"]]`. Tối đa 1.000 cặp, mỗi vế ≤128 byte, một dòng. Import gộp cặp giống nhau, từ chối cả lô khi xung đột. Tìm kiếm bỏ qua hoa thường. Thay thế phân biệt hoa thường, khớp ranh giới từ, ưu tiên cụm dài, không thay đệ quy. Export chỉ chứa từ vựng. Export chỉ tạo file mới để tránh ghi đè cấu hình và tài liệu có sẵn.
- Download gọi curl qua HTTPS tới GitHub ở revision cố định, chỉ sau khi bấm. Giới hạn kích thước, xác minh SHA-256 trước và sau giải nén rồi ghi ở `models/`. Thiếu mạng, curl hoặc ổ đĩa sẽ có thông báo. Không đóng gói weights. [Hướng dẫn CLI](../MODELS.md) dùng LOI_MODELS riêng. Trỏ biến đó tới thư mục models vừa cài để dùng lại.
- Ảnh chụp dùng GPUI headless Linux ở 2×. Dùng model EN và VAD đã xác thực, lịch sử minh họa tách khỏi dữ liệu thật. Máy mới sẽ chưa có model và chưa có lịch sử.
