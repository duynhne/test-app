# TinyASR · chạy offline trên file của bạn

Bản seed có adapter Rust cho stream và một CLI nhận PCM s16le mono 16 kHz. Chưa mở microphone. Model không được đóng gói, tự tải hoặc tải trong CI. Tổng dung lượng ba file nén khoảng 69 MiB. Gọi lệnh từ thư mục root của repo.

Có thể dùng [Speech Models](spec/SETTINGS.md) để cài từng gói. Nếu đã cài đủ qua giao diện, trỏ LOI_MODELS đến thư mục models trong thư mục dữ liệu của Lời rồi bỏ qua các bước tải và giải nén.

## 1. Xác thực source đi kèm

```bash
make verify-vendor
```

Tất cả 22 dòng phải là OK. Chỉ dùng file từ revision đã ghi. Không thay lib bằng crate cùng số phiên bản.

## 2. Tải ba asset vào thư mục local

Chạy một lần trong thư mục trống. Kiểm tra URL trước khi tải. Nếu file đã có sẵn, có thể kiểm checksum trước và bỏ qua bước tải lại.

```bash
export LOI_MODELS="$PWD/local/models"
mkdir -p "$LOI_MODELS"
BASE=https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models
curl -fL "$BASE/en-ru-uk.tzf.gz" -o "$LOI_MODELS/en-ru-uk.tzf.gz"
curl -fL "$BASE/vi.tzf.gz" -o "$LOI_MODELS/vi.tzf.gz"
curl -fL "$BASE/silero_vad.onnx.gz" -o "$LOI_MODELS/silero_vad.onnx.gz"
```

## 3. Xác minh rồi giải nén

Chỉ chạy bước giải nén nếu cả ba dòng báo OK. CLI đọc model đã giải nén từ đường dẫn được tin cậy. CLI chưa tự kiểm checksum.

```bash
(cd "$LOI_MODELS" && shasum -a 256 -c "$OLDPWD/resources/models/SHA256SUMS")
```

```bash
gzip -dk "$LOI_MODELS/en-ru-uk.tzf.gz"
gzip -dk "$LOI_MODELS/vi.tzf.gz"
gzip -dk "$LOI_MODELS/silero_vad.onnx.gz"
```

Nếu hash không khớp, không dùng model và không sửa manifest cho khớp file tải được. Kiểm tra revision, proxy và response. Kiểm tra còn khoảng 160 MiB trống cho cả file nén và đã giải nén.

## 4. Kiểm thử tổng hợp

FFmpeg chỉ dành cho bước chuẩn bị fixture, không phải dependency của app. Nếu FFmpeg có bộ lọc flite, dùng lệnh sau để tạo câu tiếng Anh tổng hợp.

```bash
ffmpeg -v error -f lavfi -i "flite=text='Hello world. This is a simple test of speech recognition.':voice=slt" -ar 16000 -ac 1 -f s16le "$LOI_MODELS/hello.pcm"
make test-models
```

Nếu bản FFmpeg trên Mac không có flite, tạo cùng câu bằng giọng hệ thống và đổi sang PCM. Chỉ chọn một trong hai cách.

```bash
say -v Samantha -o "$LOI_MODELS/hello.aiff" 'Hello world. This is a simple test of speech recognition.'
ffmpeg -v error -i "$LOI_MODELS/hello.aiff" -ar 16000 -ac 1 -f s16le "$LOI_MODELS/hello.pcm"
make test-models
```

Test kiểm tra EN có từ hello, VI im lặng không trả text, ngôn ngữ sai và PCM không hợp lệ bị từ chối. Khác biệt giọng tổng hợp có thể ảnh hưởng nhận dạng. Không dùng test này làm chỉ số WER.

## 5. Chạy CLI

```bash
cargo run --release --locked --manifest-path crates/tinyasr/Cargo.toml -- "$LOI_MODELS" en "$LOI_MODELS/hello.pcm"
```

Thay en bằng vi và đường dẫn PCM tương ứng nếu muốn thử tiếng Việt. Ví dụ trên Mac đã cài giọng Linh, dùng dữ liệu tổng hợp bên dưới.

```bash
say -v Linh -o "$LOI_MODELS/vi.aiff" 'Hãy kiểm tra tỷ lệ lỗi trước khi tiếp tục triển khai.'
ffmpeg -v error -i "$LOI_MODELS/vi.aiff" -ar 16000 -ac 1 -f s16le "$LOI_MODELS/vi.pcm"
cargo run --release --locked --manifest-path crates/tinyasr/Cargo.toml -- "$LOI_MODELS" vi "$LOI_MODELS/vi.pcm"
```

Không đưa file WAV có header vào decoder raw. CLI đọc theo khung 20 ms và in kết quả cuối ra stdout. Không bật shell logging cho nội dung riêng tư. File tổng hợp tạo thủ công nằm trong local/ bị Git bỏ qua. App không tự ghi audio người dùng.
