# v0.3.3 · MT-01b

Ảnh thực tế 0.3.2 cho thấy macOS báo từ chối dù Settings hiển thị đã cấp quyền. Chưa đủ bằng chứng để kết luận do chữ ký, bản cài cũ hay chính sách thiết bị. Chuyển sang SCContentSharingPicker để người dùng xác nhận một ứng dụng cho từng phiên. Xem [nghiệm thu trên máy](TESTING.md).

- Baseline 0.3.2 đạt 107 bài trên Linux.
- RED trước khi sửa. `make test-package` thất bại ở test_session_consent_only do còn gọi SCShareableContent. `cargo test --locked --manifest-path apps/desktop/Cargo.toml -- picker_ consent_protocol` có 4 assertion thất bại về hủy, chờ chọn nguồn, mã lỗi và phiên bản helper.
- GREEN trên Linux. Chạy lại các lệnh trên và toàn bộ suite đạt 112 bài khác nhau. Bao gồm make test 44, make test-gpui 56 (đã gồm 49 bài test-ui), test-package 8, test-models 2 và desktop --ignored 2. Có dùng audio tổng hợp và helper test. Đã kiểm tra actionlint, make lint, Clippy desktop và build Linux.
- Chưa chạy Swift compiler, AppKit, bộ chọn, quyền thu, Apple Translation hay Chrome thật trên Mac. Parser Swift chỉ kiểm tra cú pháp. CI trên macos-26 sẽ chạy test logic của SelectionGate và kiểm tra giao thức helper trong gói đã giải nén. Không mở bộ chọn trên runner.

# v0.3.2 · MT-01, MT-04a và CI-01

Các ảnh từ MacBook trên bản 0.3.1 cho thấy nút AppKit chồng lên tiêu đề, khung thừa và phiên Chrome dừng trước gói âm thanh đầu tiên. Bản cũ bỏ mã lỗi helper nên chưa xác định được nguyên nhân riêng của máy này.

| Kiểm tra | Kết quả |
|---|---|
| Baseline | 98 bài của 0.3.1 trên Linux |
| RED cửa sổ | `cargo test --locked --manifest-path apps/desktop/Cargo.toml --features screenshots -- drag_zones capture_status recovery_tests` thất bại 3 assertion, nhận 0 thay vì 2 lần kéo, mất lý do nguồn biến mất và không thể chọn lại khi phiên trống |
| RED trình duyệt | Cùng lệnh với bộ lọc `picker_footer browser_choices distinguish_silent start_needs`, chạy thành hai lượt. Nút cũ phát câu mẫu, thứ tự nguồn chưa đúng, im lặng chưa được phân loại, nút bắt đầu chưa kiểm tra model. Thêm ca click hàng thứ năm vào drag_zones_and_empty_failure, nhận Some(3) thay vì Some(4) |
| GREEN | Chạy lại test lọc và cả suite. Linux x86_64, Rust 1.101.0, 107 bài khác nhau đạt. make test 44, make test-gpui 52 gồm 45 bài test-ui, make test-package 7, make test-models 2 và desktop --ignored 2. Các bài model dùng giọng tổng hợp, helper test và TinyASR thật |
| Build | make lint, Clippy desktop, cargo build desktop, actionlint đạt. Ảnh giao diện dùng GPUI Linux headless với danh sách nguồn giả lập. Swift chỉ kiểm tra cú pháp bằng parser |
| Chưa chạy | Swift, NSPanel, ScreenCaptureKit và Apple Translation trên macOS, thu YouTube, kéo bằng chuột vật lý. make test-bridge có thêm kiểm tra panel ẩn và các mã lỗi. Làm theo [checklist trên máy](../MEETING-QUICKSTART.md) |

# v0.3.1 · CI-01

Linux x86_64, Rust 1.101.0. Tổng **98 test khác nhau đạt** sau khi loại trừ các lần chạy trùng. Không cộng thêm kiểm tra thủ công hoặc lint vào số này.

| Giai đoạn | Lệnh và kết quả |
|---|---|
| Baseline | make test 44, make test-ui 37, make lint đạt |
| RED gói | `python3 -B -m unittest discover -s scripts -v` thất bại 7 assertion, gồm test_launch_metadata, test_missing_helper, test_download_after_tests. Lần bổ sung giấy phép, test_only_required_payload phát hiện thiếu GPUI-APACHE.txt |
| RED bridge | `cargo test --locked --manifest-path apps/desktop/Cargo.toml --features screenshots -- bridge_check headless_caption` thất bại ở bridge_check_accepts_empty_and_valid_lists_only và bridge_check_runs_list_protocol. headless_caption_actions đạt ngay trên view có sẵn |
| GREEN gói và bridge | Chạy lại lệnh Python qua make test-package đạt 7. Lệnh Rust lọc như trên đạt 3 |
| GREEN đầy đủ | make test đạt 44, make test-gpui đạt 43 bao gồm 39 bài của make test-ui, make test-models đạt 2, desktop --ignored đạt 2 với model thật và nguồn tổng hợp. Thêm 7 bài Python |
| Công cụ | actionlint 1.7.12, make lint, Clippy desktop và cargo build desktop đạt. Cảnh báo code0 của upstream giữ nguyên |
| Kiểm tra bổ sung | Linux desktop chạy --check-bridge trong layout tạm có khoảng trắng. Helper mô phỏng trả JSON hợp lệ hoặc mảng rỗng thì exit 0. Helper thiếu hoặc trả sai định dạng thì exit 1. Không in danh sách ứng dụng |
| Chưa chạy | Runner GitHub, Xcode, Swift, AppKit, ký và giải nén bằng ditto, mở app trên Mac, quyền và dịch trực tiếp. Máy kiểm tra chỉ có Linux. Người dùng sẽ push source lên GitHub |

# v0.3.0 · Bằng chứng kiểm thử

Linux x86_64, Rust 1.101.0, GPUI headless. **88 test khác nhau đạt**. Xem [trích xuất log](evidence/meeting-v030.txt) và [cách chạy](TESTING.md).

| Giai đoạn | Kết quả |
|---|---|
| Baseline v0.2.0 | make test 31, make test-ui 28, make lint đạt |
| RED core | cargo test --locked -p loi-core --test live thất bại 10 assertion, gồm translation_order_and_identity và pause_drops_old_audio_but_keeps_committed_translation |
| RED adapter | cargo test --locked --manifest-path crates/tinyasr/Cargo.toml --test timed thất bại 3 assertion, gồm timed_sentences |
| RED desktop | Từ apps/desktop, cargo test --locked pipeline_tests thất bại 6 assertion. cargo test --locked --features screenshots caption_modes nhận None thay vì Some(1) |
| RED hồi quy | cargo test --locked overlay:: phát hiện partial_never_pairs_with_old_translation và late_translation_does_not_erase_capture_error. Đã sửa cả hai. Bài workers_stream_and_translate báo thiếu nguồn trước khi nối test double |
| GREEN mặc định | make test 44 và make test-ui 37 đạt, gồm các ca RED trên |
| GREEN model | make test-models 2 đạt, trong đó hello_to_timed_export kiểm tra âm thanh tổng hợp qua TinyASR, timestamp và SRT |
| GREEN tích hợp | Desktop --ignored 2 đạt, gồm real_pack_roundtrip và workers_stream_and_translate. Audio qua pipe và bản dịch dùng helper mô phỏng, nhận dạng thật |
| GREEN giao diện | 3 test bổ sung với --features screenshots. Tổng 40 đạt trong lần chạy này có 37 bài mặc định trùng. Ảnh 2× dùng dữ liệu demo |
| Build | make lint, Clippy desktop --all-targets -- -D warnings và cargo build --locked desktop đều đạt. Vendor giữ nguyên cảnh báo code0 |
| NOT RUN | Máy Linux không có Xcode, SDK Apple, ScreenCaptureKit và Apple Translation. Chưa build Swift/ObjC hoặc chạy make test-bridge, chưa thử gọi thật, quyền, clipboard, cửa sổ ghim, focus hay Save panel Mac. Chỉ kiểm tra cú pháp ba file Swift bằng tree-sitter. CI macOS đã cấu hình, chưa thực thi |

---

# Báo cáo v0.2.0 · Settings

Linux x86_64. Đã xác minh 62 test khác nhau. Chi tiết lệnh và cách chạy lại ở [TESTING.md](TESTING.md), kết quả trích từ lần chạy tại [settings-v020.txt](evidence/settings-v020.txt).

| Giai đoạn | Lệnh | Kết quả |
|---|---|---|
| RED | make test-ui hoặc cargo test --locked trong apps/desktop | Đầu tiên 20, sau đó 25 assertion thất bại với stub. Ví dụ defaults_are_private, conflict_preserves_old_key, import_is_atomic, bad_archive_never_installs. Test điều hướng cũ vẫn đạt. |
| RED | cargo test --locked --features screenshots capture_all_panes trong apps/desktop | Ở bố cục cũ, click vị trí Shortcut trả về Speech Models. Khi đổi UI, test còn phát hiện đăng ký hover hai lần. |
| RED | cargo test --locked trong apps/desktop | Sau 26 test xanh, thêm microphone_channels_as_strings và vocabulary_export_protects_other_files, cả hai thất bại. Đã sửa parser và ngăn ghi đè file khi export. |
| GREEN | make test | 31 test, không đổi vendor |
| GREEN | make test-ui | 28 test, gồm 27 test mới và 1 test điều hướng |
| GREEN | make test-models | 1 bài với TinyASR và VAD trên fixture tổng hợp |
| GREEN | real_pack_roundtrip | 1 bài kiểm tra hash, giải nén và so byte cả 3 model thật |
| GREEN | capture_all_panes | 1 bài GPUI kiểm tra 7 ảnh, chuột, phím và lưu cấu hình trong thư mục tạm |
| GREEN | make lint, Clippy desktop --all-targets -- -D warnings, cargo build --locked cho desktop | Đạt. TinyASR upstream vẫn có warning code0 chưa dùng. |

Máy chạy không có desktop macOS. Ảnh lấy từ renderer GPUI headless Linux thay cho cửa sổ native của make preview. Đã đối chiếu cả bảy PNG ở hai lần chạy. Chưa kiểm thử trên Mac, hộp thoại và clipboard hệ điều hành, tải trực tiếp bằng nút Download, thu âm, hotkey toàn cục, overlay hoặc dịch cuộc họp. Không suy ra hiệu năng từ kết quả test.

## Bản seed v0.1.0


Linux x86_64, Rust 1.101.0, Cargo 1.101.0. Host này không có macOS SDK. Số test được tính theo case khác nhau. Tài liệu này lưu kết quả thực tế, không lưu đường dẫn máy, audio hoặc nội dung cá nhân.

| Giai đoạn | Lệnh | Kết quả |
|---|---|---|
| RED | cargo test -p loi-core --tests | 17 test contract fail với stub sau khi khai báo API |
| RED | cargo test -p loi --tests | 3 CLI test fail với entrypoint rỗng |
| RED | cargo test --manifest-path crates/tinyasr/Cargo.toml --test stream | 5 fail, 1 test model tách riêng |
| RED | cargo test --manifest-path crates/tinyasr/Cargo.toml --test cli | 1 fail vì gọi sai không trả lỗi |
| RED | cargo test -p loi-core --lib | 5 test fail vì policy thử trả Paste và restore vô điều kiện |
| RED | rustc --test cho navigation.rs, liên kết loi-core | 1 fail vì không trả General |
| GREEN | make test | 31 pass, bài model tách riêng |
| GREEN | make lint | rustfmt cho 3 manifest, Clippy cho workspace và adapter, không kiểm Clippy desktop |
| GREEN | make test-models | 1 pass với model EN và VI thật, VAD thật |
| GREEN | make test-ui | 1 test navigation pass, không cần display |
| GREEN | cargo build --locked --manifest-path apps/desktop/Cargo.toml | Build dev GPUI Linux thành công |
| GREEN | make demo | 1 cue SRT, EN và VI |
| GREEN | loi-transcribe với giọng tổng hợp flite slt | Hello world, this is a simple test of speech recognition. |

Tổng 33 test khác nhau. Xem evidence/test-results.txt cho trích xuất từ log. Lần compile thiếu kiểu không tính là RED. Đã chạy lại với stub tối thiểu cho từng nhóm. Bài tích hợp thật chạy sau các unit test. Input VI là khoảng lặng, không phải benchmark phát âm tiếng Việt. Model tests không mở microphone.

Trên Linux, lần build desktop đầu thiếu file pkg-config của fontconfig. Đã liên kết tới thư viện hệ thống trong thư mục build tạm, không đóng gói đường dẫn đó. TinyASR upstream cảnh báo dead_code ở LangInfo.code0. Giữ nguyên vendor để không làm lệch SHA. Chưa chạy macOS CI, kiểm thử giao diện trực quan, thu mic/hệ thống, dịch thật hay soak 2 giờ. Không suy luận các chức năng đó từ kết quả CLI.
