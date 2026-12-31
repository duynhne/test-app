# Meeting Translator · EN → VI

Xem [hướng dẫn v0.3.2](../MEETING-QUICKSTART.md) và [runtime đã triển khai](../architecture/LIVE.md). Tài liệu này mô tả cả những mục tiêu sau v0.3.0, gồm dual audio, lưu SQLite và nghiệm thu trên máy thật.

Tình huống chính là nghe họp Teams, Google Meet hoặc Zoom với tai nghe, đọc phụ đề tiếng Việt và kiểm tra câu gốc khi cần. Trước khi bắt đầu, xác nhận quyền và sự đồng ý ghi nhận hội thoại. Đây là phụ đề văn bản. Không phát âm thanh dịch ngược vào cuộc họp.

## Ma trận điều kiện nghiệm thu

| ID | Tính năng đã chốt | Tiêu chí kiểm thử trên Mac |
|---|---|---|
| MT-01 | Live English transcript | Thay dòng tạm tại chỗ. Mỗi câu final xuất hiện một lần. Khi mạng tắt, model đã cài vẫn chạy. |
| MT-02 | Live Vietnamese translation | Dịch từng đoạn đã chốt. Không dịch lại mọi token. Hai phản hồi ngược thứ tự vẫn đúng câu, retry không nhân bản. |
| MT-03 | Song ngữ hoặc chỉ tiếng Việt | EN nhỏ hơn, VI nổi bật. Đổi chế độ không làm mất nguồn. Khi chưa có dịch thì tạm ghi [EN] kèm câu gốc. |
| MT-04 | Floating always-on-top | Mở cửa sổ khác không che phụ đề hoặc cướp focus. Test màn hình ngoài, Spaces, fullscreen và camera notch. Có thể tắt ghim. |
| MT-05 | Font và độ trong suốt | Mặc định 18 pt, 95%. Giới hạn 12–32 pt và 40–100%. Cho chỉnh nền độc lập để chữ dễ đọc. |
| MT-06 | Pause / Resume | Ngừng intake cả hai nguồn, xóa draft, bỏ mẫu còn chờ, không phát lại âm thanh khi resume. Giữ câu final cũ. |
| MT-07 | Đánh dấu câu | Bấm sao để bật/tắt theo ID. Đánh dấu vẫn đúng khi câu từ luồng khác đến muộn. TXT và MD có sao, SRT sạch. |
| MT-08 | Copy từng câu | Copy text theo chế độ đang xem. Không copy timestamp hoặc câu kế bên. Không tự dán. |
| MT-09 | Export Markdown, TXT, SRT | UTF-8, dùng final, sắp theo mốc bắt đầu. SRT có số tăng dần, milliseconds ba chữ số, dòng trắng ngăn cue. Không tự ghi đè. |
| MT-10 | Lưu lịch sử tùy chọn | Mặc định RAM. Cho phép lưu bản chữ của phiên được chọn, duyệt trước, xóa từng phiên hoặc toàn bộ. Không tự bật cho lần sau. |
| MT-11 | Không lưu audio | Không PCM, WAV, temp, crash attachment, log payload. Kiểm tra filesystem khi stop, cancel và lỗi. Tắt lịch sử không làm mất quyền export thủ công. |

## Thu hai nguồn và hội thoại

```mermaid
flowchart TD
    A[Ứng dụng họp] --> B[ScreenCaptureKit]
    C[Mic khi bật] --> D[AVAudioEngine]
    B --> E[Hàng đợi Remote]
    D --> F[Hàng đợi Mic]
    E --> G[Session EN]
    F --> H[Session theo ngôn ngữ mic]
    G --> I[Timeline chung]
    H --> I
    I --> J[Caption gốc]
    I --> K[Apple Translation]
    K --> L[Ghép theo ID và revision]
    J --> M[Overlay GPUI]
    L --> M
```

- AU-01. Chỉ thu app đã chọn, mặc định mic tắt. Khi chọn browser, audio có thể bao gồm các tab khác của cùng process. Hiện cảnh báo và đề nghị cửa sổ hoặc app họp riêng. Không quảng cáo cô lập tab nếu chưa xác minh. Không fallback sang toàn hệ thống. Loại trừ app của mình.
- AU-02. Hai nguồn có clock phần cứng khác nhau. Đưa về cùng mốc monotonic từ khi bắt đầu, giữ khoảng pause theo thời gian thực. Dùng AVAudioConverter về 16 kHz mono Float32. Khung 20 ms bằng 320 mẫu. Đề xuất queue tối đa 2 giây mỗi nguồn, đo queue depth và drop count. Khi quá tải bỏ frame cũ, báo gap và reset decoder tại discontinuity. Không khóa callback hoặc cấp phát vô hạn.
- AU-03. Khi bật mic, kiểm tra quyền riêng, route AirPods, đổi thiết bị và sample rate. Dừng nguồn lỗi thay vì thu nhầm. Khuyên dùng tai nghe để tránh echo. Chỉ phân biệt You và Meeting. Không gán tên từng người ở đầu bên kia.
- CV-01. Mỗi session ASR chốt một ngôn ngữ. Hiển thị partial ngay cả khi translation worker đang chậm. Dùng ID phiên, thế hệ capture, ID câu và revision. Bỏ bản dịch lỗi thời ngay cả sau retry. Core hiện tại chỉ nhận ID câu theo từng Meeting, lớp điều phối cần bổ sung generation trước khi gắn capture.
- CV-02. Không xem mỗi Commit là một câu hoàn chỉnh. Gom các từ liên tiếp theo timestamp, dấu câu và end of turn. Partial thay phần chưa chốt. Replace thay toàn bộ nguồn của phiên liên quan và vô hiệu hóa bản dịch cũ. Lớp nối phải giữ timestamp từ TinyASR trước khi tạo Update dạng text. Các cue cùng kênh phải tăng và không đè nhau. Hai kênh được chồng thời gian. Test SRT với trình phát mục tiêu.
- CV-03. Câu kết thúc bằng dấu hỏi được đánh dấu sơ bộ. Sau này bổ sung mẫu câu nghi vấn không có dấu hỏi. Lưu cửa sổ ngữ cảnh 6 lượt final gần nhất trong RAM, xóa khi đóng. Chưa có phân loại ngữ nghĩa.
- CV-04. Pause xóa partial và vô hiệu hóa callback thu cũ. Có thể nhận bản dịch của final đã chốt trước pause. Stop chốt phần còn lại trước khi đóng, hủy job chưa xong và giữ bản gốc. Cancel hủy tất cả, không flush ra ngoài.

```mermaid
sequenceDiagram
    participant S as Nguồn
    participant A as ASR
    participant C as Điều phối
    participant T as Dịch
    participant U as GPUI
    S->>A: Khung 20 ms
    A-->>C: Partial
    C-->>U: Thay dòng tạm
    A-->>C: Từ đã chốt và thời gian
    C-->>U: Hiện câu EN
    C->>T: Dịch kèm khóa phiên và câu
    S->>A: Tiếp tục nhận âm thanh
    T-->>C: Kết quả VI
    alt Khóa còn hợp lệ
        C-->>U: Cập nhật đúng dòng
    else Đã hết hạn
        C->>C: Bỏ kết quả
    end
```

## Lưu và xóa

Phiên chưa lưu mất khi thoát. Luôn giải thích điều này khi đóng. Khi người dùng xác nhận lưu, dùng transaction SQLite cho session và segment, chỉ gồm thời gian, nhãn nguồn, text, bản dịch, đánh dấu. Xóa không để lại FTS row hoặc cache nội dung. Không hứa xóa vật lý khỏi snapshot hoặc backup hệ điều hành. Bản export và clipboard nằm ngoài vòng đời của History.

## Đo hiệu năng

Dùng audio tổng hợp cho kiểm tra tự động. Trên máy thật báo chip, RAM, phiên bản OS, gói ngôn ngữ và trạng thái nóng/lạnh. Đo p50 và p95 từ lúc âm thanh bắt đầu đến partial, từ kết thúc câu đến final và từ final đến dịch. Mục tiêu ban đầu lần lượt 0,6 s, 1,8 s và 1,5 s ở p95 sau warmup. Đo RSS, CPU, số drop và độ lệch timestamp sau 2 giờ. Đây là mục tiêu thử nghiệm, chưa phải số đo. Đo riêng tên tài nguyên, số, phủ định và câu xen EN/VI trước khi tin vào bản dịch.
