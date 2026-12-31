# Lời v0.3.2 · YouTube và cuộc họp

## Xem video tiếng Anh trên Mac

1. [Tải Loi.app từ Actions](MACOS-BUILD.md). Thoát bản đang chạy rồi mở bản mới. Nếu dùng source, chạy `make preview` để cài model từ Settings. `make captions` mở thẳng danh sách ứng dụng.
2. Trong **Speech Models** tải **English** và **Silero VAD**. Chuẩn bị gói English và Vietnamese cho Apple Translation. TinyASR nhận dạng tiếng Anh. Không cần model ASR tiếng Việt cho chiều dịch này.
3. Mở YouTube bằng Chrome hoặc Safari. Phát một video tiếng Anh có người nói rõ, bật âm thanh của video và tab. Tắt tiếng các tab khác. Lời lấy âm thanh từ ứng dụng đã chọn, không tách tab và không dùng phụ đề có sẵn của YouTube.
4. Mở **Meeting captions…**. Chờ dòng **English · Silero VAD ready**, chọn tên trình duyệt rồi bấm **Start captions**. Nếu đang tải model hoặc vừa mở trình duyệt, bấm **Refresh** sau khi hoàn tất. Không có nguồn nào được chọn tự động.
5. Nếu macOS yêu cầu quyền, kiểm tra **System Settings → Privacy & Security → Screen & System Audio Recording** cho Lời. Thoát hẳn ứng dụng, mở lại rồi chọn lại nguồn nếu macOS yêu cầu. [Hướng dẫn của Apple](https://support.apple.com/guide/mac-help/control-access-to-screen-and-system-audio-recording-mchld6aa7d23/mac).
6. Đợi chữ tiếng Anh xuất hiện. Bản dịch đến sau khi chốt câu. Bấm **VI** để chỉ hiện bản dịch. Kéo bằng tiêu đề, tên ứng dụng hoặc chữ phụ đề. Chiều rộng thay đổi theo cạnh cửa sổ, chiều cao theo nội dung.

![Chọn nguồn](screenshots/Loi-v032-Browser.png)

Nếu chưa có câu nào và phiên gặp lỗi, bấm **Choose app** để chọn lại. Nếu đã có câu, xuất nội dung cần giữ trước khi đóng. Hình minh họa dưới là trường hợp hệ thống báo từ chối quyền.

![Quyền bị từ chối](screenshots/Loi-v032-Permission.png)

## Họp thật trên macOS 26

Đây là bản phát triển. Bridge Swift và panel AppKit cần nghiệm thu trên Mac. Để kiểm tra lần đầu, chọn cuộc gọi thử hoặc audio tổng hợp. Xcode 26 đầy đủ, SDK macOS 26 và Command Line Tools cần cùng trỏ tới phiên bản phù hợp.

1. Chạy các lệnh dưới để kiểm tra compiler, bridge rồi mở Settings. `make preview` trên macOS biên dịch cả helper. `cargo run` riêng chỉ build Rust và panel AppKit.
2. Trong **Speech Models** tải **English** và **Silero VAD**. Trạng thái Installed/Active yêu cầu hash đúng. Meeting luôn nhận giọng Anh, kể cả khi bạn chọn model khác cho tác vụ khác. Gói TinyASR Vietnamese không dịch câu tiếng Anh.
3. Cài ngôn ngữ English và Vietnamese cho dịch trên thiết bị của macOS. Thử dịch một câu khi tắt mạng. Nếu máy hoặc cặp ngôn ngữ chưa hỗ trợ, Lời vẫn giữ tiếng Anh. Xem [Apple TranslationSession](https://developer.apple.com/documentation/translation/translationsession/init(installedsource:target:)).
4. Mở ứng dụng họp. Trong Settings bấm **Meeting captions…** dưới sidebar, Refresh nếu cần. Chọn đúng ứng dụng theo tên và bundle ID. Với cuộc họp trên browser, dùng riêng ứng dụng trình duyệt cho cuộc gọi vì âm thanh tab khác có thể đi cùng. Không hứa tách riêng từng tab.
5. Sau khi các bên đồng ý, bấm **Start captions**. Cấp quyền khi macOS yêu cầu. Nếu bị từ chối, kiểm tra System Settings → Privacy & Security → Screen & System Audio Recording rồi thử lại. Nếu phiên đã Ended, đóng bằng × và mở phiên mới. Không tự chuyển sang thu toàn máy.
6. **Live** xuất hiện sau khi nhận được khung audio đầu. Dùng **… → Stop meeting** để kết thúc. Đợi Ended, chọn **… → MD / TXT / SRT**, đặt tên file mới. Chỉ xuất khi bạn yêu cầu. Phiên chưa xuất sẽ mất khi đóng.

```bash
xcodebuild -version
xcrun --sdk macosx --show-sdk-version
make test-bridge
make preview
```

## Thao tác

| Nút | Hành vi |
|---|---|
| EN + VI / VI | Đổi ngay trong phiên, không restart model. Khi chưa có dịch, VI hiện [EN] cùng câu gốc. |
| Logo hoặc khoảng trống giữa toolbar | Kéo đổi vị trí. Dùng cạnh để đổi chiều rộng. Chiều cao tự điều chỉnh theo số dòng, chế độ và toolbar. |
| Pause / Resume | Dừng tiến trình thu, xóa bản nháp. Resume mở luồng mới và nạp lại model. Kết quả dịch của câu đã chốt trước Pause vẫn có thể đến. |
| Ghim, Aa | Ghim trên Mac, thay font 12–32 pt và độ đậm nền 40–100%. Thiết lập trong panel áp dụng cho phiên. General đặt giá trị mặc định cho lần mở tiếp theo. |
| Sao và Copy | Áp dụng đúng ID câu đã chốt. Copy theo chế độ hiện tại, không tự paste. |
| Cuộn lên hoặc … → Transcript | Xem từng nhóm tối đa bốn câu, mới nhất ở trên. Older / Newer dịch mốc xem từng câu. Bấm Back to Live để trở lại. |
| … → MD / TXT / SRT | Xuất toàn bộ câu đã chốt theo chế độ đang xem, kể cả khi đang họp. MD và TXT có sao. SRT giữ mốc thời gian và bỏ sao. Tránh ghi đè bằng tên file mới. |

![Transcript](screenshots/Loi-v030-Transcript.png)

## Khi có lỗi

- **Silent** cho biết bridge đã gửi khoảng 5 giây âm thanh gần như im lặng. Thử bật tiếng tab, chọn đúng trình duyệt và phát lại video. Nếu video vẫn có tiếng nhưng không có chữ, thử cùng video trong Safari để kiểm tra riêng nguồn.
- **Couldn’t start captions** cho biết phiên kết thúc trước câu đầu tiên. Đọc dòng lỗi bên dưới. Không tự quy lỗi cho quyền nếu bridge báo sai nguồn, chuyển đổi PCM hay quá tải.

- **Starting** kéo dài có thể do âm thanh chưa tới, quyền đang chờ hoặc model đang nạp. Kiểm tra app đang phát, quyền, rồi Stop meeting. Nếu app đã khởi động lại, chọn lại vì PID có thể thay đổi.
- **English only** hoặc **[EN]** có thể do thiếu gói dịch Apple hoặc hàng đợi dịch đầy. Bản tiếng Anh vẫn có trong transcript. Lời không tự tải ngôn ngữ và không chuyển nội dung lên máy chủ.
- **Capture interrupted** xuất hiện nếu app đóng, quyền bị thu hồi, bridge lỗi hoặc bị quá tải. Xuất phần còn lại, kiểm tra quyền và nguồn rồi bắt đầu phiên mới.
- **Bridge unavailable** hoặc không có ứng dụng trên Mac. Chạy lại make preview tại root bằng Xcode 26, kiểm tra file loi-bridge cạnh loi-desktop. Mặc định hai file nằm trong apps/desktop/target/debug.
- Meeting không ghi PCM, video hoặc transcript xuống ổ đĩa. Nội dung nằm trong bộ nhớ phiên. Clipboard và file xuất do người dùng quản lý. Công tắc History của Settings chỉ áp dụng cho đoạn thêm bằng tay. Khi chia sẻ toàn màn hình, người khác có thể thấy panel. Ưu tiên chia sẻ một cửa sổ đã kiểm tra.

## Biên bản nghiệm thu trên Mac

- [ ] Build hai binary, chạy make test-bridge, thử video tiếng Anh và hai mức font biên.
- [ ] Từ chối quyền, cấp lại, phát âm thanh khác từ ứng dụng thứ hai để kiểm tra cách ly nguồn. Thử đóng app nguồn, tắt mạng, thiếu gói dịch, Pause khi đang nói và Resume.
- [ ] Thử ghim, kéo, resize, Spaces, fullscreen, màn hình phụ, đổi focus và gõ ở editor. Thử Clipboard với dấu tiếng Việt và Save/Cancel trên hộp thoại.
- [ ] Kiểm tra khoảng dừng trên timeline, so khớp EN với VI, xuất ba định dạng, kiểm tra không lưu audio. Ghi thời gian nạp và độ trễ p50/p95 cho phiên dài trước khi dùng cho cuộc họp quan trọng.
