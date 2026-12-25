# LumiePlayer (High-Performance Video Inspection & Comparison Tool)

**LumiePlayer** là ứng dụng Windows chuyên dụng phục vụ việc xem trước (preview), kiểm tra chất lượng (inspection) và so sánh video chuẩn xác theo từng frame (frame-by-frame). 

Được phát triển hoàn toàn bằng **Rust** kết hợp với **egui / eframe** cho giao diện đồ họa siêu mượt, độ trễ cực thấp và nhân giải mã phần cứng mạnh mẽ **libmpv** (nhúng trực tiếp qua Win32 Child HWND), LumiePlayer mang lại trải nghiệm tối ưu cho các chuyên gia biên tập video, QA/QC và sáng tạo nội dung.

---

## 1. Tính năng nổi bật

- **Kiến trúc Native Rust Siêu Tốc**:
  - Không phụ thuộc vào WebView2 hay .NET Runtime nặng nề.
  - Khởi động tức thì (< 0.2s), chiếm dụng bộ nhớ cực thấp (~60MB RAM).
  - Tích hợp động cơ phát `libmpv` phần cứng DirectX 11 (D3D11) cho tốc độ render 60+ FPS mượt mà.

- **Chế độ xem & So sánh Chuyên nghiệp**:
  - **Single Mode**: Xem 1 video tràn trọn 100% khung hình viewport.
  - **Compare Mode (So sánh 2 video đồng bộ)**:
    - **Side by Side**: Hai video phát song song độc lập hoặc đồng bộ, tỷ lệ co giãn linh hoạt.
    - **Split / Wipe**: Cắt lát tương tác trực tiếp trên khung hình (Hỗ trợ chiều dọc **Vertical** và chiều ngang **Horizontal**), cho phép soi rõ từng chi tiết pixel giữa bản gốc và bản chỉnh sửa.
    *(Lưu ý: Chế độ Overlay đã được tinh giản nhằm tối ưu quy trình so sánh pixel-accurate)*.
  - **Playback Coordinator**: Đồng bộ hóa timeline giữa Video A và Video B, cho phép bù lệch pha thời gian (Offset B ±1F, ±10F theo FPS danh định của Video B, 0F để đặt lại), chuyển nguồn âm thanh (Audio A, Audio B, Mute) và lưu/nạp Compare Session.

- **Thao tác Frame-by-Frame Chuẩn xác**:
  - Tiến/lùi chính xác từng khung hình với độ trễ 0ms.
  - Hiển thị timecode độ chính xác mili-giây `hh:mm:ss.fff` và số frame (`Frame: X / Total`).
  - Hộp thoại **Jump to Timecode / Frame** nổi độc lập: Nhập `#frame` hoặc timecode để nhảy tức thì.

- **Thanh Audio Waveform Đối Xứng (Symmetrical Spectrum)**:
  - Trích xuất và trực quan hóa phổ âm thanh đối xứng 2 chiều chuẩn phòng dựng NLE.
  - Quét âm ngầm đa luồng qua FFmpeg không gây khựng giao diện; cache tự động tăng tốc lần mở tiếp theo.

- **Trải nghiệm Tương tác & Điều khiển Linh hoạt**:
  - **Zoom & Pan**: Phóng to/thu nhỏ bằng con lăn chuột, kéo lia tự do, hiển thị badge % zoom trực quan.
  - **Context Menu chuột phải**: Nhấp chuột phải trên video để nhanh chóng chọn *Reset Zoom (100%)*, *Fit to Preview*, hoặc phóng to/thu nhỏ.
  - **Native Floating Windows**: Các popup (Hotkeys, Metadata, Jump dialog) mở dưới dạng cửa sổ nổi độc lập, không che khuất hay làm gián đoạn hiển thị video nền.
  - **Export A–B** (`Alt+E`): Chọn A và B, sau đó nhấn **Export A-B** để lưu đoạn [A, B) vào file mới. Frame Accurate xuất MP4 H.264, giữ bố cục viewport, zoom, pan và timing của Video A. Compare ghép cả hai video theo Side by Side hoặc Split, dùng offset và nguồn audio đã chọn. Ngoài thời lượng Video B, giữ hình đầu/cuối và tắt tiếng B. Fast Copy chỉ dùng trong Single ở mức zoom 100% không pan, giữ nguyên codec và có thể cắt lệch theo keyframe. Có thể hủy tác vụ ở thanh trạng thái.
  - **Loop A–B & Loop Once Replay**: Đánh dấu vùng lặp, tự động lặp lại từ đầu hoặc mốc Loop A khi nhấn Play ở cuối video.
  - **Playlist Đa Năng**: Hỗ trợ kéo thả (Drag & Drop) video từ Windows Explorer hoặc nạp trực tiếp vào Player A/B, tự động đọc và hiển thị tổng thời lượng video.

---

## 2. Bảng phím tắt mặc định (Default Hotkeys)

| Phím tắt | Chức năng |
|---|---|
| `Space` | Phát / Tạm dừng (Play / Pause) |
| `,` *(phẩy)* | **Đặt điểm bắt đầu lặp (Set Loop A / Loop In)** |
| `.` *(chấm)* | **Đặt điểm kết thúc lặp (Set Loop B / Loop Out)** |
| `/` *(gạch chéo)* | **Xóa đoạn lặp A–B (Clear Loop A-B)** |
| `F1` | Keyboard Shortcuts |
| `Ctrl + N` | Xóa playlist, đóng video A/B và ngừng theo dõi thư mục. Giữ nguyên file trên đĩa. |
| `Alt + E` | Export A–B |
| `Alt + T` | Copy Current Time theo chế độ Frames hoặc Timecode. Có trong context menu viewport, cho phép gán lại qua F1. |
| `Alt + ←` / `Alt + →` | Compare và Split, giảm / tăng Offset B 1F |
| `Alt + Shift + ←` / `Alt + Shift + →` | Compare và Split, giảm / tăng Offset B 10F |
| `Ctrl + ←` | Di chuyển về đầu video (hoặc điểm Loop A nếu đang bật Loop) |
| `Ctrl + →` | Di chuyển về cuối video (hoặc điểm Loop B nếu đang bật Loop) |
| `←` / `→` | Lùi / Tiến 1 khung hình (`Step Frame Back / Forward`) |
| `Shift + ←` / `Shift + →` | Tua lùi / tiến 1 giây |
| `W` | Bật / tắt thanh Audio Waveform |
| `M` | Bật / tắt tiếng (Mute Audio) |
| `F` | Bật / tắt chế độ toàn màn hình (Fullscreen) |
| `Esc` | Hủy gán phím, đóng các cửa sổ popup hoặc thoát Fullscreen |
| `Ctrl + O` | Mở Video A (Video chính) |
| `Ctrl + Shift + O` | Mở Video B (Video so sánh) |

> 💡 *Bạn có thể tùy biến bất kỳ phím tắt nào trong **Help → Keyboard Shortcuts** (`F1`). Các phím tùy chỉnh sẽ được lưu trữ tự động vào tệp cấu hình `settings.json`.*

---

## 3. Cấu trúc Dự án

```text
MVP_AG_Rust/
├── lumie-player/               # Mã nguồn ứng dụng chính viết bằng Rust
│   ├── Cargo.toml              # Định nghĩa dependencies (eframe, egui, tokio, windows-sys, ...)
│   ├── build.rs                # Kịch bản liên kết thư viện libmpv MSVC
│   ├── libs/                   # Import libraries (mpv.lib, mpv.def)
│   ├── src/
│   │   ├── app.rs              # Điều phối giao diện trung tâm eframe
│   │   ├── main.rs             # Điểm khởi chạy ứng dụng
│   │   ├── models/             # Kiểu dữ liệu (media_item, audio_source, playlist, ...)
│   │   ├── services/           # Backend (mpv_controller, ffmpeg, waveform, hotkey_mgr, ...)
│   │   ├── state/              # Quản lý trạng thái (app_state, split_wipe)
│   │   ├── ui/                 # Thành phần giao diện (toolbar, timeline, video_viewport, ...)
│   │   └── utils/              # Tiện ích timecode, format
│   └── tests/                  # Bộ kiểm thử tự động (Unit & Integration tests)
├── dist/                       # Thư mục chứa gói phát hành Windows x64
├── docs/
│   └── archive/                # Kế hoạch cũ và nhật ký cập nhật
└── test_samples/               # Video mẫu phục vụ kiểm thử
```

---

## 4. Hướng dẫn Biên dịch & Chạy từ mã nguồn

### Yêu cầu tiên quyết
- **Hệ điều hành**: Windows 10/11 (64-bit).
- **Rust Toolchain**: Rust phiên bản 1.80 trở lên (Cài đặt qua [rustup.rs](https://rustup.rs/)).
- **Runtime Dependencies**:
  - `libmpv-2.dll` (Đặt cùng thư mục thực thi hoặc trong thư mục `dist/windows`).
  - `ffmpeg.exe` & `ffprobe.exe` (Đặt trong thư mục thực thi hoặc khai báo trong biến môi trường `PATH`).

### Các bước thực hiện

1. **Clone repository về máy:**
   ```powershell
   git clone https://github.com/longht1989/MVP_AG_Rust.git
   cd MVP_AG_Rust\lumie-player
   ```

2. **Chạy ứng dụng trong chế độ Development:**
   ```powershell
   cargo run
   ```

3. **Chạy bộ kiểm thử tự động:**
   ```powershell
   cargo test
   ```

4. **Biên dịch bản Release tối ưu hóa cao:**
   ```powershell
   cargo build --release
   ```
   Tệp thực thi đầu ra nằm tại: `lumie-player/target/release/lumie-player.exe`.

---

## 5. Giấy phép

Bản quyền © 2026 các tác giả LumiePlayer. LumiePlayer được cấp phép theo GNU General Public License phiên bản 3 hoặc mới hơn (GPL-3.0-or-later). [Toàn văn GPLv3](LICENSE)

Các thành phần bên thứ ba được cấp phép theo điều khoản riêng. [Giấy phép bên thứ ba](THIRD_PARTY_LICENSES.md)

Ô thời gian trên thanh điều khiển hỗ trợ nhấp trái để Copy Current Time, nhấp phải để Jump to Timecode / Frame.
