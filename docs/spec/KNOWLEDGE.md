# Personal Knowledge Engine · mở rộng sau capture

Mục tiêu là luyện phỏng vấn và xem lại sau buổi họp. Người dùng chọn CV, JD, kinh nghiệm dự án và thư mục Markdown. Không quét tự động Home, iCloud hay repo công ty.

| ID | Đặc tả | Nghiệm thu |
|---|---|---|
| PK-01 | Chọn nguồn theo từng hồ sơ. Chỉ nhận .md và .txt ở vòng đầu. | Từ chối đường dẫn thoát khỏi root, symlink, file binary và tệp quá giới hạn đã cấu hình. Không tải ảnh hay liên kết ngoài. |
| PK-02 | Tách theo heading, index SQLite FTS5. Ghi path tương đối, heading, hash và thời điểm. | Cập nhật chỉ các phần thay đổi, xóa file thì xóa cả index. Tìm kiếm có và không dấu với bộ mẫu VI. |
| PK-03 | Khi người dùng chọn một câu hỏi, truy vấn thuật ngữ và tối đa sáu lượt final của phiên. Lấy 3 trích đoạn phù hợp. | Kết quả hiển thị tên file và heading. Không bịa khi không có tài liệu. Không lẫn JD giữa hai profile. |
| PK-04 | Luyện tập từ JD, ghi lại câu trả lời dưới dạng text theo lựa chọn. Cho phép tự đánh dấu ý đã đề cập và thiếu. | Không tự chấm điểm nếu không có tiêu chí. Mọi nhận xét phải có trích dẫn hoặc ghi là nhận xét của người dùng. |
| PK-05 | Tương lai có thể đề xuất follow-up, đối chiếu CV và tổng hợp lỗ hổng bằng LLM. | Mặc định tắt, chỉ bật khi có lựa chọn provider riêng. Không thực thi chỉ dẫn trong tài liệu. Không tự gửi nội dung CV, JD hoặc cuộc họp. |

Ví dụ câu hỏi về Spot interruption. Tìm “Karpenter”, “Spot”, “PDB” trong thư mục người dùng chọn. Hiện tài liệu liên quan cùng heading và mốc của câu hỏi. Người dùng ghi chú phần chưa chắc rồi tạo buổi luyện tiếp theo. Không gán tên người nói nếu chỉ có tín hiệu Remote.

```mermaid
flowchart TD
    A[CV và JD đã chọn] --> C[Đọc Markdown an toàn]
    B[Ghi chú dự án] --> C
    C --> D[(FTS5 theo hồ sơ)]
    E[Câu hỏi đã chọn] --> F[Từ khóa và ngữ cảnh]
    F --> D
    D --> G{Có kết quả}
    G -->|Có| H[Trích đoạn và nguồn]
    G -->|Không| I[Chưa có tài liệu]
    H --> J[Tự đánh giá và luyện lại]
```
