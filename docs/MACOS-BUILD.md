# Lời v0.3.3 · Từ source đến Loi.app

Bản thử cá nhân dành cho Mac Apple Silicon chạy macOS 26 trở lên. Kiểm tra trong  → About This Mac. Bản này không hỗ trợ Mac Intel. Muốn dùng GitHub Actions, MacBook của bạn chỉ cần công cụ Git để push. Runner sẽ cài và chạy các công cụ build.

## 1. Đẩy source

Tạo một repo **private trống** trên GitHub, ví dụ `loi`. Đừng khởi tạo README trên GitHub khi dùng các lệnh dưới đây. Giải nén `loi-v0.3.3.zip` rồi mở Terminal tại thư mục `loi` có Makefile. Giữ nguyên thư mục ẩn `.github`. Đổi YOUR_USER thành tên tài khoản của bạn và dùng phương thức xác thực GitHub đã thiết lập.

```bash
git init -b main
git add .
git ls-files .github/workflows/ci.yml
git commit -m "Build Loi v0.3.3 for Apple Silicon"
git remote add origin https://github.com/YOUR_USER/loi.git
git push -u origin main
```

Nếu đã có repo thì đưa **nội dung** thư mục loi vào root của checkout, gồm cả file ẩn, kiểm tra diff, commit và push theo quy trình hiện tại. Không đưa nguyên ZIP lên repo. Workflow dùng quyền đọc nội dung và không cần khai báo secrets. Đảm bảo tài khoản có quyền cập nhật workflow và repo cho phép GitHub Actions. Kiểm tra hạn mức Actions của repo riêng trước khi chạy nhiều lần.

## 2. Chờ build và tải bản thử

1. Mở **Actions → Lời CI** rồi chọn đúng commit. Push tự chạy. Để chạy lại bằng tay sau khi workflow có trên nhánh mặc định, chọn **Run workflow**. Với cùng một ref, bản chạy mới sẽ hủy bản đang chạy.
2. Đợi cả hai job xanh. Mở **Summary → Artifacts → Loi-v0.3.3-macos-arm64.zip**. Artifact lưu 14 ngày theo cấu hình, chỉ tải lên khi push hoặc chạy thủ công. PR chỉ kiểm tra và đóng gói. Không tạo GitHub Release.
3. So sánh SHA-256 với giá trị ghi trong Summary, sau đó giải nén bằng Finder. Có thể kiểm tra tại thư mục chứa ZIP bằng Terminal thay cho Finder.

```bash
shasum -a 256 Loi-v0.3.3-macos-arm64.zip
ditto -x -k Loi-v0.3.3-macos-arm64.zip .
codesign --verify --deep --strict --verbose=2 Loi.app
open Loi.app
```

Đây là chữ ký ad hoc cho thử nghiệm, chưa có Developer ID hoặc notarization. Nếu bị chặn do nhà phát triển chưa được xác minh, chỉ khi đã kiểm tra source, commit và SHA-256, xem [hướng dẫn của Apple](https://support.apple.com/en-us/102445) về System Settings → Privacy & Security → Open Anyway. Không tắt Gatekeeper. Nếu chữ ký lỗi hoặc mã băm sai, bỏ bản tải và kiểm tra lại workflow.

## 3. Thử trên MacBook

- Thử [phụ đề YouTube](MEETING-QUICKSTART.md) rồi đổi EN + VI ↔ VI, thử Pause, Resume, sao, copy và Export.
- Để họp thật, tải **English** và **Silero VAD** từ Speech Models. Chuẩn bị English và Vietnamese trong Apple Translation. Chọn riêng ứng dụng họp và chỉ nhấn Start captions khi các bên đồng ý. Xem [hướng dẫn họp](MEETING-QUICKSTART.md). Bản ZIP không chứa model hay audio.
- Nếu bridge có vấn đề, thoát app và chạy `./Loi.app/Contents/MacOS/loi-desktop --check-bridge`. Lệnh in `Bridge OK` hoặc trả mã lỗi, không in tên các ứng dụng. Đây chỉ là kiểm tra giao tiếp với Swift, không xác nhận quyền thu hoặc chất lượng dịch.

## CI kiểm tra gì?

| Bước | Tiêu chí |
|---|---|
| Ubuntu 24.04 | Kiểm tra gói, SHA-256 của vendor, core và adapter TinyASR, định dạng và Clippy |
| macos-26 arm64 | Kiểm tra SDK, Xcode, Metal, Rust theo rust-toolchain.toml |
| make test-bridge | Kiểm tra NSPanel ẩn, nút hệ thống, độ cao và trạng thái ghim. Build Swift, chuyển PCM stereo tổng hợp 48 kHz sang mono 16 kHz, kiểm tra PID và bundle ID |
| make test-gpui | Chạy suite desktop cùng test GPUI headless, đổi chế độ phụ đề, pause/resume, đánh dấu và vẽ lại với text system giả lập |
| make app | Build Rust release cùng AppKit shim. Đặt hai executable cạnh nhau trong Contents/MacOS, ký helper trước rồi ký app. Đóng gói bằng ditto, giải nén sang thư mục mới, kiểm tra plist, chữ ký, arm64, quyền thực thi và lệnh list cùng phiên bản giao thức picker của bridge qua chính desktop |
| Upload | Chỉ đưa một ZIP lên khi tất cả bước trước đạt. Mã băm trong Summary dùng cho chính file tải về |

Runner không cần quyền thu âm, dữ liệu họp hay gói ngôn ngữ. Ba test ảnh GPUI chạy riêng trên Linux. Cần kiểm tra cửa sổ native, Metal, quyền, capture và Apple Translation thật trên MacBook.

## Build tại chỗ và xử lý lỗi

Cần Xcode đầy đủ với SDK macOS 26+, Metal Toolchain, [rustup](https://rustup.rs/) và Python 3. Chạy tại thư mục gốc.

```bash
make check-mac
make test-package
make test-bridge
make test-gpui
make app
open dist/Loi.app
```

- Thiếu Metal compiler thì chọn đúng Xcode, mở Xcode để hoàn tất thiết lập, sau đó chạy `xcodebuild -downloadComponent MetalToolchain`.
- Nếu GitHub không hiện workflow, kiểm tra root của repo có `.github/workflows/ci.yml`, không nằm dưới thư mục con. Nếu job đỏ, xem bước lỗi đầu tiên. Khi báo lỗi, gửi tên bước cùng đoạn compiler báo lỗi đã bỏ dữ liệu cá nhân.
- `make app` tạo lại `dist/Loi.app` và `dist/Loi-v0.3.3-macos-arm64.zip`. Chỉ dùng dist cho đầu ra build. `make preview` vẫn dùng cho phát triển.

Tham khảo [runner GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [ảnh macOS 26 arm64](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md) và [upload-artifact](https://github.com/actions/upload-artifact).
