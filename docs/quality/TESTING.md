# Kế hoạch kiểm thử

## Quy trình bắt buộc

Viết unit test thất bại vì hành vi chưa đúng. Chạy và ghi kết quả. Viết code vừa đủ. Chạy lại test đó rồi chạy hồi quy. Refactor khi đã xanh. Mọi lỗi mới phải có test tái hiện trước khi sửa. Không lấy lỗi môi trường làm bằng chứng RED.

Ví dụ khi sửa logic pause, chạy các lệnh từ root.

```bash
cargo test -p loi-core --locked --test contract pause_discards_drafts_blocks_late_input
make test
make lint
make test-ui
```

## Ma trận tự động

| Suite | Số test | Bằng chứng hành vi |
|---|---:|---|
| crates/core/src/output.rs | 5 | Đổi app, quyền, xác nhận, trường nhạy cảm, clipboard race |
| crates/core/tests/contract.rs | 17 | Mặc định riêng tư, nguồn, partial, pause, stop, cue lỗi, đảo thứ tự, đánh dấu, phụ đề, từ điển, mẫu và pane |
| apps/cli/tests/commands.rs | 3 | 3 định dạng, prompt và lỗi không echo argument |
| crates/tinyasr/tests/cli.rs | 1 | Không in input khi số tham số sai |
| crates/tinyasr/tests/stream.rs | 5 | Dấu câu, ghép từ, partial, replace, PCM và model trống |
| crates/tinyasr/tests/stream.rs với model | 1 | EN tổng hợp, VI im lặng, ngôn ngữ sai, NaN và biên PCM |
| apps/desktop/src/navigation.rs | 1 | Khởi động và chọn cả 7 pane, bỏ index sai |
| apps/desktop/src/tests.rs | 27 | SET-01…07, trạng thái, biên dữ liệu, lỗi và quyền lưu |
| crates/core/tests/live.rs | 10 | Phiên, ID, generation, revision, hiển thị, export, toolbar |
| crates/tinyasr/tests/timed.rs | 3 + 1 có model | Timestamp, partial, câu, thay thế, PCM thật tới SRT |
| apps/desktop/src/pipeline_tests.rs | 6 + 1 có model | Chọn nguồn, khung, hủy, giao thức, tích hợp worker |
| apps/desktop/src/overlay.rs và overlay/surface.rs | 3 | Dòng tạm, lỗi capture, sự kiện trễ |
| Desktop real_pack_roundtrip | 1 | Kiểm gói nén, giải nén và SHA-256 |
| GPUI screenshots trên Linux | 3 | Settings, hai chế độ phụ đề, transcript |

make test chạy 44 bài mặc định. make test-ui chạy thêm 37. make test-models chạy riêng 2 bài cần model. Không cộng trùng việc chạy navigation độc lập. CI không tự tải model. Xem [quy trình tải và chuẩn bị](../MODELS.md).

## Bài kiểm tra thật trước khi release

- [ ] Mở Settings và chuyển 7 trang bằng chuột. Kiểm tra font macOS, light/dark, keyboard focus và cửa sổ hẹp. Ghi lại ảnh sau khi loại dữ liệu riêng tư.
- [ ] Microphone quyền từ chối, cấp lại, tắt giữa phiên. Không gửi raw samples sang disk, stdout hay log.
- [ ] Họp Teams và browser với tai nghe. Không đăng ký mic khi chỉ nghe. Mở nhạc ở app khác để phát hiện lọt nguồn. Không thu toàn desktop nếu lựa chọn app hỏng.
- [ ] Bật mic, nói đè phía remote. Hai kênh độc lập, mốc thời gian không trôi. Thử Bluetooth và đổi thiết bị.
- [ ] Tắt mạng sau khi cài gói. Thử EN → VI, VI → EN, thiếu một gói, sai cặp, lỗi hệ thống. Đúng hàng khi hai callback hoàn tất ngược thứ tự.
- [ ] Tạm dừng, bỏ qua audio trong khoảng dừng, nối lại. Dừng và hủy giữa callback. Cửa sổ không hiện câu trễ từ phiên cũ.
- [ ] Xác nhận font, opacity, ghim và chuyển màn hình. Đổi trường nhập ngay trước paste, thử secure input, copy nội dung khác trong thời gian chờ. Không gửi Enter.
- [ ] Xuất ba định dạng với Unicode, mark, khoảng nghỉ, overlap, hơn 1 giờ. Mở SRT bằng trình phát. Hủy Save không ghi file. Không tự ghi đè.
- [ ] Đóng app khi History tắt. Mở lại không có transcript. Sau khi bật, chỉ lưu các phiên được chọn. Xóa sạch bản ghi liên quan và index.
- [ ] Soak 2 giờ trên máy Mac đích, ghi p50 và p95 theo docs/spec/MEETING.md. Phân biệt lỗi do ASR, dịch, UI hoặc sai đồng hồ.

Mục chưa đánh dấu là yêu cầu tương lai, không phải xác nhận đã chạy.

## SET-01…07 · kiểm thử bổ sung

Từ root, dùng thư mục model theo [hướng dẫn tải](../MODELS.md). Bài real_pack_roundtrip cần đủ ba file nén và ba file giải nén. Chụp ảnh GPUI headless cần Linux, font có tiếng Việt và Vulkan hoặc Mesa lavapipe. Nếu bỏ biến LOI_MODELS khi chụp, Speech Models sẽ hiển thị chưa cài. Để tái tạo đúng trạng thái ảnh tài liệu, trỏ biến này đến thư mục chứa cả ba model đã giải nén.

```bash
cargo clippy --locked --manifest-path apps/desktop/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path apps/desktop/Cargo.toml real_pack_roundtrip -- --ignored
mkdir -p local/shots
LOI_SHOTS="$PWD/local/shots" cargo test --locked --manifest-path apps/desktop/Cargo.toml --features screenshots capture_all_panes -- --nocapture
```

Ảnh lấy từ cùng Desktop::render với make preview. Test bấm sidebar bằng chuột, kiểm tra tiêu đề và ảnh 1520 × 1040. Sau đó test đổi song ngữ, cỡ chữ và giao diện tối, gán Ctrl + K, nhập một cặp từ, xác nhận xóa dòng lịch sử và đọc lại settings.json tạm. Không cần thư mục thật của người dùng.

### Smoke trên Mac còn phải chạy

- [ ] Dùng `LOI_HOME="$(mktemp -d)" make preview`. Kiểm tra titlebar, 7 pane, theme theo hệ thống, font và tên mic sau Refresh Devices. Mở Settings không xin quyền thu âm.
- [ ] Ghi phím, thử trùng, Esc, reset. Đảm bảo không giành phím ở ứng dụng khác. Thử bộ gõ tiếng Việt, chọn, copy, dán, xóa ký tự tổ hợp, Enter trong Vocabulary và hủy hộp thoại.
- [ ] Bật History để thêm chữ thử từ clipboard. Tắt rồi mở lại, xóa thử và kiểm tra file. Kiểm tra Import/Export JSON và so phiên bản bằng release.json. Không dùng thông tin thật.
- [ ] Cài từng model, thử mất mạng, thiếu VAD, disable và remove. Kiểm tra checksum thất bại không ghi đè gói tốt.

## MT-01…11 · tái hiện bộ kiểm tra v0.3.0

Đặt LOI_MODELS như trong [MODELS.md](../MODELS.md), gồm cả .gz, file đã giải nén và hello.pcm tổng hợp. Bài workers_stream_and_translate cần Python 3 để mô phỏng đầu vào của helper và trả bản dịch cố định. Nhận dạng dùng TinyASR thật. Không kết nối mic hoặc dịch vụ mạng.

```bash
make test
make lint
make test-ui
make test-models
cargo test --locked --manifest-path apps/desktop/Cargo.toml -- --ignored
cargo clippy --locked --manifest-path apps/desktop/Cargo.toml --all-targets -- -D warnings
cargo build --locked --manifest-path apps/desktop/Cargo.toml
mkdir -p local/shots
LOI_SHOTS="$PWD/local/shots" cargo test --locked --manifest-path apps/desktop/Cargo.toml --features screenshots -- --test-threads=1
```

Chạy lệnh cuối trên Linux với renderer Vulkan. Bài caption_modes bấm EN + VI, VI, Pause, Resume và sao, kiểm tra trạng thái sau mỗi thao tác. transcript_review_and_back kiểm tra anchor, Older, Back to Live và Stop. Ảnh lấy trước khi bấm đổi chế độ và ở trạng thái Review. Trên Mac, chạy make test-bridge rồi làm theo [checklist trên thiết bị](../MEETING-QUICKSTART.md). Chỉ smoke thật mới chứng minh được quyền hệ thống và cặp dịch khả dụng.

## CI-01 · Kiểm tra gói cá nhân

Chạy `make test-package` và `make test-gpui`. Trên Linux cần Vulkan cho các bài ảnh. Trên macOS, test headless_caption_actions tạo view GPUI với NoopTextSystem để kiểm tra cập nhật trạng thái và lệnh vẽ mà không cần GPU. Quy trình native nằm trong [hướng dẫn CI](../MACOS-BUILD.md). Xác nhận SHA-256, mở bản giải nén bằng Finder, kiểm tra Settings, trạng thái model và danh sách ứng dụng trước khi cấp quyền. Phiên thật phải kiểm tra riêng trên thiết bị theo checklist MT-01…11.

## MT-01 và MT-04a

Chạy `make test-bridge` trên macOS, sau đó thử [video và quyền thu](../MEETING-QUICKSTART.md). Xác nhận nút Start bị khóa trước khi chọn nguồn và có cả hai model. Trong phiên thật, thử tắt âm thanh video 6 giây rồi bật lại, kéo bằng tiêu đề và lời thoại, đổi chiều rộng, ghim, đổi chế độ, pause, resume, kiểm tra không thu từ app khác. Nếu có phụ đề đã chốt, phải xuất được kể cả khi nguồn bị đóng.

## MT-01b · Quyền chia sẻ theo phiên

Trên macOS 26 mở bản 0.3.3 từ Applications. Phát một video có tiếng Anh và chọn Chrome. Kiểm tra các trường hợp sau mà không cần reset TCC.

1. Hủy bộ chọn macOS. Kỳ vọng Sharing cancelled, không có phụ đề, có thể chọn lại.
2. Chọn Chrome ở Lời và Safari trong macOS. Kỳ vọng từ chối nguồn trước khi tạo SCStream.
3. Chọn Chrome ở cả hai nơi. Kỳ vọng Live và transcript. Không được hỏi lại quyền liệt kê toàn màn hình. Nếu không có PCM sau 20 giây kể từ lúc stream chạy, kỳ vọng thông báo timeout.
4. Pause và Resume. Xác nhận lại nguồn. Đóng Chrome khi đang thu. Kiểm tra dữ liệu đã chốt vẫn xuất được, không tự chuyển nguồn, không còn tiến trình thu sau khi đóng panel.
5. Nếu có lỗi, ghi phiên bản hệ điều hành, mã build, bước xảy ra và dòng trạng thái. Không thu thập nội dung cuộc họp.
