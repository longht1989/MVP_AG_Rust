# LumiePlayer Crate (Rust)

Crate chứa toàn bộ mã nguồn của ứng dụng LumiePlayer được xây dựng bằng ngôn ngữ **Rust**.

## Cấu trúc module

- `src/main.rs`: Entry point khởi chạy ứng dụng với `eframe::run_native`.
- `src/app.rs`: Quản lý ứng dụng trung tâm `LumiePlayerApp`, triển khai `eframe::App`, bắt sự kiện chuột/phím và điều phối video viewports.
- `src/models/`: Chứa các cấu trúc dữ liệu cốt lõi: `MediaItem`, `AudioSource`, `LoopMode`, `ViewMode`, `VideoMetadata`, `PlaylistItem`.
- `src/services/`:
  - `mpv_controller.rs`: Giao tiếp trực tiếp với `libmpv-2.dll` qua C FFI API.
  - `ffmpeg_service.rs`: Trích xuất metadata và phổ âm thanh đa luồng bằng FFmpeg / ffprobe ngầm (không hiện console window).
  - `waveform_cache.rs`: Quản lý lưu và đọc bộ nhớ đệm waveform trên ổ đĩa.
  - `coordinator.rs`: Điều phối phát đồng bộ giữa Player A và Player B, tính toán offset thời gian.
  - `hotkey_manager.rs`: Định nghĩa danh sách hành động, bảng phím tắt mặc định và lưu trữ tùy biến.
  - `settings_service.rs`: Đọc và ghi tệp cấu hình `settings.json`.
- `src/ui/`: Các widget và panel giao diện:
  - `toolbar.rs`: Thanh công cụ điều khiển phía trên (Mở video, chọn chế độ so sánh Side by Side / Split Wipe, Zoom %, Waveform, Playlist, Popups).
  - `timeline.rs`: Canvas timeline hiển thị toàn màn hình, kèm Floating Time Badge, vạch chia thời gian (Time Ticks) và thước đo Stereo VU Meter.
  - `video_viewport.rs`: Viewport tính toán tọa độ video, kéo thả tệp, Zoom/Pan và context menu chuột phải (Reset Zoom, Fit Preview).
  - `waveform_view.rs`: Biểu diễn sóng âm đối xứng 2 chiều qua GPU canvas của egui.
  - `playlist_view.rs`: Danh sách phát video hỗ trợ kéo thả và hiển thị thời lượng tổng.
  - `hotkey_dialog.rs`, `metadata_dialog.rs`, `jump_dialog.rs`: Các cửa sổ nổi độc lập OS (`ctx.show_viewport_immediate`) không che khuất màn hình video.
- `src/render/`:
  - `video_host.rs`: Quản lý Win32 child HWND embedding, lớp cửa sổ chuyên biệt khử nhấp nháy (`WS_CLIPCHILDREN`, `LumieVideoHostClass`), và kỹ thuật cắt khung hình `SetWindowRgn` cho Split/Wipe.

## Lệnh kiểm thử & Biên dịch

```powershell
# Chạy toàn bộ unit & integration tests:
cargo test

# Chạy bản debug:
cargo run

# Biên dịch bản release:
cargo build --release
```

## Giấy phép (License)
LumiePlayer được cấp phép theo **GPL-3.0-or-later**. Xem [LICENSE](../LICENSE) và [giấy phép bên thứ ba](../THIRD_PARTY_LICENSES.md).
