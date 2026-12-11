# Kế hoạch xây dựng Windows Video Preview App bằng Rust

## 1. Mục tiêu và phạm vi MVP

Xây dựng ứng dụng desktop Windows phục vụ preview, kiểm tra từng frame và so sánh hai video trên cùng timeline. Rust là ngôn ngữ chính cho giao diện, trạng thái ứng dụng, điều phối playback và tác vụ nền; sử dụng engine media có sẵn qua FFI để giải mã video.

Nền tảng mục tiêu ban đầu: Windows 10/11 x64. Các phiên bản ARM64 và hệ điều hành khác nằm ngoài MVP.

| Nhóm | Chức năng MVP |
|---|---|
| Phát video | Play/pause, seek, tốc độ, âm lượng, mute, fullscreen; Once/Loop cho toàn timeline hoặc đoạn In–Out (A–B) |
| Timeline | Current time trên playhead, layout không co giãn theo chữ số; chuột phải đổi Time/Timecode/Frame |
| Định dạng | MP4, MOV, MKV, AVI, WebM; kiểm thử H.264, H.265, VP9, AV1 và audio AAC, MP3, Opus, PCM |
| Frame by frame | Tiến/lùi một frame khi pause; hiển thị timestamp; nhập thời gian để seek |
| Compare | Side by side, Split/Wipe và Overlay; cùng timeline, offset cho B, chọn audio A/B/mute |
| Viewport | Zoom in/out, pan, Reset to Fit, Actual Size 100%; liên kết zoom/pan khi compare |
| Playlist | Thêm file, kéo thả, sắp xếp, xóa, chuyển bài, lưu/mở lại |
| Audio bar | Waveform dưới timeline, tùy chọn ẩn/hiện và ghi nhớ thiết lập |
| Metadata | Codec, độ phân giải, FPS, thời lượng và thông tin audio |
| Hotkeys | Tùy chỉnh theo hành động, kiểm tra trùng phím, khôi phục mặc định, lưu profile |

Khả năng phát thực tế phụ thuộc container, codec và bản build engine được đóng gói; danh sách hỗ trợ chính thức được xác nhận bằng bộ file kiểm thử.

**Quy ước:** audio bar là waveform âm thanh dọc timeline. Thanh chỉnh âm lượng là điều khiển riêng. Time là thời gian `HH:MM:SS.mmm`; Timecode là `HH:MM:SS:FF` theo timebase xác định; Frame là chỉ số frame tính từ 0. Phân biệt nguồn video A/B với đoạn phát In–Out (thường gọi A–B loop).

Các yêu cầu bổ sung về overlay/split, zoom và hotkeys được đưa vào phạm vi MVP. Những gợi ý mở rộng ở mục 10 chưa phải yêu cầu bắt buộc.

## 2. Công nghệ Rust đề xuất

### Stack chính

| Thành phần | Lựa chọn | Vai trò |
|---|---|---|
| Ngôn ngữ/toolchain | Rust stable, Cargo, target `x86_64-pc-windows-msvc` | Xây dựng và quản lý dependencies |
| Giao diện | `egui` + `eframe`, backend `glow` | Desktop UI, playlist, timeline, waveform, phím tắt |
| Playback | libmpv qua Rust wrapper/FFI | Decode, audio, seek, frame step và tăng tốc phần cứng |
| Render | libmpv Render API với OpenGL + compositor | Texture A/B, zoom/pan, split và alpha overlay trong cùng viewport |
| Metadata/waveform | `ffprobe` và `ffmpeg` subprocess | JSON metadata và PCM dùng xây waveform |
| Lưu trữ | `serde`, `serde_json` | Playlist, phiên compare, hotkey profile, thiết lập có schema version |
| Tác vụ nền | Worker threads + channel có giới hạn | Media events, probe, waveform, hủy tác vụ |
| Tiện ích | `rfd`, `directories`, `tracing`, `thiserror` | File picker, thư mục dữ liệu, log và lỗi |
| Phân phối | Windows portable ZIP, sau đó installer | Đóng gói app và các binary/DLL cần thiết |

Chốt phiên bản crate và native dependencies sau prototype, lưu `Cargo.lock`. Kiểm tra mức hỗ trợ Render API, ABI và Windows của Rust wrapper trước khi chọn; nếu wrapper thiếu chức năng thì bổ sung lớp FFI nhỏ trong crate riêng.

### Lý do lựa chọn

- egui cho phép viết cả UI bằng Rust và phù hợp với giao diện công cụ có timeline tùy biến.
- libmpv cung cấp sẵn hệ thống phát media; tránh tự xây audio clock, demux và decoder trong MVP.
- FFmpeg chạy bằng subprocess giúp tác vụ waveform độc lập với playback, giảm phạm vi FFI cần tự quản lý.
- libmpv/FFmpeg là dependency native; sản phẩm không phải bộ giải mã thuần Rust và không mặc định là một file EXE duy nhất.

Tauri chỉ là phương án thay thế nếu sau này ưu tiên đội ngũ frontend web. Kế hoạch hiện tại chọn UI Rust để giữ một ngôn ngữ chính.

### Điểm phải chứng minh bằng prototype

Tích hợp OpenGL giữa eframe và libmpv không phải chức năng có sẵn chỉ cần bật lên. Cần kiểm tra context hiện hành, framebuffer, thứ tự draw, khôi phục GL state và vòng đời tài nguyên. Prototype phải render được hai video, resize/fullscreen ổn định và đo hiệu năng trên Windows.

Hardware decoding có thể cần sao chép frame tùy GPU/backend; không mặc định cam kết zero-copy hay phát đồng thời hai video 4K mượt trên mọi máy.

## 3. Kiến trúc ứng dụng

```text
UI Rust (egui/eframe)