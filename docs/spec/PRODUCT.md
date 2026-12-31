# Đặc tả sản phẩm · Lời

Bản cá nhân, macOS 26 trên Apple Silicon trước. Mục đích là viết prompt cho coding agent, soạn tiếng Anh bằng giọng nói và đọc phụ đề tiếng Việt trong cuộc họp. TinyASR là ASR duy nhất. Mọi mô tả dưới đây là tiêu chí đích. Đối chiếu [trạng thái thực tế](../STATUS.md) trước khi giao việc.

## Luồng chung

| ID | Hành vi đích | Nghiệm thu |
|---|---|---|
| UX-01 | Menu bar mở ba tác vụ và Settings. Giữ phím để nói, thả để chốt. Bấm nhanh để bật hoặc tắt khi rảnh tay. | Mỗi thao tác tạo đúng một phiên. Esc hủy cả lời tạm và kết quả chờ. |
| UX-02 | Prompt Option+Space, Dịch Option+T, Họp Option+M. Có thể gán lại. | Xung đột phím giữ cấu hình cũ. Không giành phím ngoài phiên khi chưa đăng ký thành công. |
| UX-03 | Thanh thu gọn cạnh notch hiện nguồn, sóng, thời gian và nút hủy. Màn hình ngoài đặt giữa mép trên. | Không giật focus khi nói. Không che camera, dùng safe area. Có chữ thay cho tín hiệu màu. |
| UX-04 | Xem nguồn và kết quả, sửa, sao chép hoặc dán. | Enter trong trình soạn tạo dòng mới. Chỉ dán khi xác nhận. Không gửi hoặc chạy lệnh. |
| UX-05 | Bật quyền đúng lúc. | Cần mic khi nói, quyền ghi âm ứng dụng khi họp, Accessibility khi dán. Thiếu một quyền không được khóa toàn ứng dụng. |

## Settings theo ảnh tham chiếu Kaze

Một cửa sổ khoảng 760 × 520 pt, sidebar 182 pt, chữ 13–14 pt, icon đơn sắc, hàng đang chọn nền xám bo góc. Giữ 7 mục, chia nhóm 2 / 3 / 2. Không thêm sidebar thứ hai. Xem [SET-01…07 và ảnh](SETTINGS.md) cho phạm vi v0.3.0.

| Mục | Nội dung khi hoàn thiện |
|---|---|
| General | Micro, app họp, ngôn ngữ từng nguồn, cửa sổ nổi, cỡ chữ, độ mờ, khởi động cùng máy mặc định tắt |
| Shortcut | Gán phím, giữ để nói, chạm để bật, reset |
| Speech Models | Engine, ngôn ngữ, dung lượng, tiến độ, lỗi checksum, gỡ gói không dùng |
| Clean Up | Quy tắc tối thiểu, mẫu prompt, dịch, xem trước, phong cách tương lai |
| Vocabulary | Cụm từ, cách viết, phạm vi ngôn ngữ, nhập/xuất, kiểm tra trùng |
| History | Mặc định tắt. Xem phiên hiện tại, sao chép, đánh dấu, xuất hoặc xóa |
| About | Phiên bản, model revision, giấy phép, chẩn đoán không chứa nội dung |

## Nhập liệu và xử lý chữ

- TXT-01. Chọn ngôn ngữ theo phiên. VI và EN là hai gói riêng. Câu xen từ kỹ thuật cần tập mẫu đánh giá riêng. Không tự đổi model giữa câu.
- TXT-02. Giữ bản gốc trong RAM, chuẩn hóa khoảng trắng khi ở chế độ văn xuôi. Từ điển khớp nguyên cụm, phân biệt hoa thường, dài nhất trước và chỉ thay một lần. Ví dụ “ca pen tơ” → “Karpenter”. Không tự chỉnh số, phủ định, vùng AWS, phiên bản hay tên tài nguyên.
- TXT-03. Trước khi dịch phải bảo vệ code, URL, cờ CLI và thuật ngữ trong glossary bằng token có đối chiếu. Nếu thiếu hoặc lặp token, hiển thị bản gốc kèm cảnh báo. Không dùng chuẩn hóa văn xuôi trên code block.
- OUT-01. Ghi nhận ứng dụng và ô nhập ban đầu. Trước khi dán kiểm tra lại process, cửa sổ, trường, secure input và quyền. Nếu đổi app hoặc trường, chỉ xem trước. Không dán vào password hay chạy prompt như lệnh. Khôi phục clipboard cũ chỉ khi changeCount không thay đổi. Nếu người dùng copy trong lúc chờ thì giữ nguyên clipboard mới.
- OUT-02. Khi hủy, không thêm lịch sử, không sửa clipboard. Khi phiên mới thay thế phiên cũ, bỏ mọi kết quả cũ kể cả khi callback đến sau.

## Voice Translator

| ID | Đầu vào | Xử lý và điều kiện đạt |
|---|---|---|
| TR-01 | VI → EN khi soạn chat, EN → VI khi đọc họp | Kiểm tra riêng từng chiều qua LanguageAvailability. Hiển thị Installed, Download required hoặc Unsupported. |
| TR-02 | Câu đã chốt | Dịch cục bộ bằng Apple Translation nếu khả dụng. Khi mất gói hoặc lỗi, hiển thị nguyên văn, nút thử lại. Không gửi text lên mạng. |
| TR-03 | “Mình sẽ kiểm tra IAM trước 3 giờ chiều” | Giữ IAM và mốc thời gian. Người dùng duyệt câu trước khi dán. Không biến dự kiến thành cam kết mới. |
| TR-04 | Phong cách | Direct là mặc định. Casual cho chat, Professional cho email, Technical giữ jargon, Concise cho cập nhật ngắn. Ẩn lựa chọn chưa có bộ xử lý hỗ trợ. Các kiểu viết lại tự do để sau. |

## Ngoài bản cá nhân đầu tiên

Không cần server, tài khoản, đồng bộ đám mây, Telegram, billing hoặc LLM. Không mặc định thu âm khi mở app. Windows và Linux dùng chung Rust core, cần adapter native và bộ test riêng. Không ghép model B khi model A lỗi.
