# Voice Prompt · tám mẫu dùng hằng ngày

## Hợp đồng

- PR-01. Người dùng chọn template rõ ràng và nói yêu cầu. Tách trường Task và Constraints bằng hai ô riêng hoặc hai lần bấm micro. Không suy đoán phạm vi hay tự bịa dữ kiện.
- PR-02. Chuỗi xử lý dự kiến là chốt transcript, áp glossary, bảo vệ định danh, dịch từng trường nếu bật, trả định danh, ghép template và xem trước. Khi chưa cài dịch, có thể nhập sẵn tiếng Anh hoặc giữ tiếng Việt.
- PR-03. Renderer hiện tại thực thi phần ghép mẫu. Tên template thuộc allowlist. Task bắt buộc sau trim. Không có Constraints thì bỏ cả tiêu đề. Nội dung là dữ liệu nguyên văn. Chuỗi có dấu ngoặc, dollar hay backtick không được thực thi. Preview là ranh giới kiểm duyệt, không bảo đảm chống prompt injection bên trong text gửi cho agent khác.
- PR-04. Mỗi file resources/templates/*.md chứa chỉ phần Expected output. Được nhúng khi build. Thay file rồi biên dịch lại. UI chỉnh mẫu theo người dùng là phần mở rộng sau, không tự đọc template từ repo đang mở.
- PR-05. Khi người dùng dán sang Codex hay Claude, không auto-submit, không tự lấy selection hoặc mã nguồn, không tự nâng quyền.

## Danh mục và ví dụ

| ID CLI | Tình huống và Task | Constraints ví dụ | Expected output |
|---|---|---|---|
| general | Explain the deployment flow for staging. | Use five bullets. | Trả lời ngắn, giả định và câu hỏi chưa rõ |
| review | Review this Terraform module for resource replacement. | Read only. | Xếp phát hiện theo độ nghiêm trọng, file, tác động, đề xuất và test thiếu |
| debug | Investigate the staging ECR push failure. | Inspect logs only. | Bằng chứng, giả thuyết, tái hiện, nguyên nhân, cách sửa và xác minh |
| architecture | Design a multi-AZ EKS service. | Keep the current regions. | Ranh giới, luồng dữ liệu, phương án, lỗi và đánh đổi |
| refactor | Split the audio controller into independent services. | Keep public behavior. | Bất biến, test hành vi cũ, bước nhỏ và rollback |
| research | Compare two local translation frameworks. | Use official sources. | Tiêu chí chung, nguồn sơ cấp, điều chưa chắc |
| docs | Document microphone permission recovery. | Write in Vietnamese. | Điều kiện, bước, kết quả và xử lý sự cố |
| incident | Prepare an RCA for intermittent 502s. | Do not invent times. | Ảnh hưởng, timeline, bằng chứng, giảm thiểu, follow-up và phần chưa rõ |

## Mẫu đầu ra chuẩn

Đứng ở root và dùng dữ liệu minh họa. Tham số dòng lệnh có thể xuất hiện trong shell history và danh sách process. Không truyền bí mật.

```bash
cargo run --locked -q -p loi -- prompt debug 'Investigate the staging ECR push failure.' 'Inspect logs only.'
```

```markdown
## Task
Investigate the staging ECR push failure.

## Constraints
Inspect logs only.

## Expected output
Separate evidence from hypotheses. Give reproduction steps, likely cause, a minimal fix and verification.
```

## Trường hợp cần review

1. “Không apply” phải vẫn có phủ định khi dịch. Nếu không chắc, yêu cầu duyệt lại.
2. “produs” và “prodeu” không được đổi cho nhau. So sánh từng identifier sau bước dịch.
3. Người dùng đổi từ terminal sang Teams trước khi dán. Giữ preview, không ghi vào ứng dụng mới.
4. Template không hợp lệ phải fail closed. Không lấy tên từ đường dẫn người dùng và không fallback sang general.
5. Gửi nhiều dòng Markdown là có chủ đích khi người dùng yêu cầu. Không tự chèn block lệnh hay tải tài liệu ngoài.
