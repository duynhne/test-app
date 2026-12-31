# Bàn giao v0.3.1

Đọc AGENTS.md, [trạng thái](STATUS.md), [thiết kế runtime](architecture/LIVE.md), [cách chạy và checklist](MEETING-QUICKSTART.md). Chạy make test, make lint, make test-ui trước khi sửa.

1. [Chạy CI và tải gói đã kiểm tra](MACOS-BUILD.md). Nghiệm thu macOS 26 Apple Silicon với Xcode 26. Chạy make test-bridge rồi make preview. Kiểm tra cấp quyền và đúng nguồn âm bằng ứng dụng thứ hai. Đo thời gian tới partial và dịch. Chỉ dùng dữ liệu tổng hợp trong test, không log nội dung họp. Ghi phiên bản toolchain và kết quả pass/fail vào docs/quality/RESULTS.md.
2. Nếu phát hiện lỗi, viết regression test RED trước. Ưu tiên kiểm tra NSPanel không cướp focus, điều hướng Spaces, mất nguồn audio, app họp dạng browser, clipboard, file picker và tình huống thiếu ngôn ngữ Apple.
3. Kiểm tra tải liên tục 2 giờ, drift theo PTS và khi Pause/Resume. Xem xét giữ model trong bộ nhớ khi tạm dừng, thêm timeout theo từng yêu cầu dịch và ghép fragment qua nhiều Commit. Giữ yêu cầu giới hạn hàng đợi.
4. Các mốc sau gồm mic tách riêng với AVAudioEngine, history opt-in theo phiên, global hotkey, Voice Prompt, Voice Translator, dữ liệu CV/JD và các nền tảng khác. Chưa bật tự lưu, LLM hoặc phát hành công khai. Chỉ ký ad hoc cho bản thử.
