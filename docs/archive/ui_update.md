# Bản kế hoạch nâng cấp & Tối ưu Giao diện UI (LumiePlayer)

> **Ngày lập:** 2026-11-19  
> **Trạng thái:** ✅ Đã hoàn thành toàn bộ và đóng gói bản phát hành v1.0  
> **Tiêu chuẩn áp dụng:** UI Design Review (Monochrome Studio Style, Edge-to-Edge Timeline, Native Floating Sub-Windows)

---

## 1. Quyết định thiết kế đã chốt qua phỏng vấn (/grill-me)

| Hạng mục | Quyết định đã chốt | Chi tiết kỹ thuật |
|---|---|---|
| **Cơ chế hiển thị Popup** | **Cửa sổ nổi độc lập (Native Floating Window)** | Sử dụng `ctx.show_viewport_immediate` trong `eframe`. Popup mở thành cửa sổ OS độc lập, có bóng đổ Windows native, di chuyển tự do (kể cả sang màn hình thứ 2), **video nền phía sau giữ nguyên 100% hiển thị và tiếp tục phát mượt mà**, không bao giờ bị ẩn hay chớp đen. |
| **Main Timeline** | **Edge-to-Edge Custom Canvas** | Vẽ bằng `Painter` chiếm 100% chiều rộng khung chứa (tương tự Waveform), loại bỏ `egui::Slider`. |
| **Đầu đọc & Nhãn thời gian** | **Floating Playhead Time Badge** | Nhãn thời gian `HH:MM:SS.mmm` (hoặc Frame) nổi ngay phía trên đầu đọc playhead và di chuyển đồng bộ theo thời gian thực. |
| **Hệ thống Icon** | **Monochrome Studio Icons** | Loại bỏ 100% emoji màu mè. Thay thế bằng bộ ký hiệu biểu tượng chuyên dụng Studio/NLE đơn sắc (`▶`, `⏸`, `⏮`, `⏭`, `🔊`, `🔈`, `⛶`, `🔁`, `📁`, `⚙`, `ℹ`, `⫽`). |
| **Tính năng bổ sung 1** | **Time Ticks Ruler & Hover Preview** | Thước đo vạch chia giây/phút nhỏ trên thanh timeline kèm tooltip hiển thị trước timecode khi rê chuột dọc timeline. |
| **Tính năng bổ sung 2** | **Audio Stereo VU Meter** | Thanh đo mức âm lượng stereo (Left / Right) sinh động với dải màu chuyển tiếp (Xanh - Vàng - Đỏ) đặt cạnh thanh trượt volume. |

---

## 2. Thiết kế chi tiết từng thành phần

### 2.1. `src/ui/timeline.rs` — Main Timeline Widget
* **Cấu trúc vẽ (2 tầng)**:
  * **Tầng 1 (Timeline Canvas tràn 100% chiều ngang, chiều cao ~32px)**:
    * Thước vạch chia thời gian (Time Ticks Ruler): các vạch 1s, 5s, 10s, 1m tinh tế ở nửa trên.
    * Rãnh tiến trình chính (Track): Chiều cao 6px, nền `#1f1f24`, phần đã phát màu `#38bdf8`.
    * Vùng A-B Loop: Vùng màu vàng hổ phách trong suốt `#eab30840` với hai mốc In/Out `[` và `]`.
    * Đầu đọc (Playhead): Vạch trắng 2px thẳng đứng xuyên suốt timeline kèm điểm neo tròn sáng.
    * **Nhãn Timecode nổi (Floating Current Time Badge)**:
      * Tọa độ x bám theo `played_x`, neo ngay trên đầu đọc playhead.
      * Hộp chứa nền `#0d0d12ee`, viền `#38bdf8`, chữ trắng/cyan sắc nét hiển thị thời gian hiện tại.
    * Hover preview: Khi rê chuột dọc timeline, vẽ đường kẻ mờ và tooltip timecode tại vị trí chuột.
    * Click / Drag seek: Bấm hoặc kéo bất kỳ đâu trên toàn bộ chiều ngang để tua tức thì.
  * **Tầng 2 (Bảng điều khiển nút bấm NLE)**:
    * Nút Play/Pause: `▶` / `⏸` (kích thước lớn, rõ ràng).
    * Nút Frame Step: `⏮ 1F` và `1F ⏭` (chuẩn NLE).
    * Khối hiển thị Timecode tổng: `00:00:17.484 / 00:02:05.440` (monospace, bấm vào để mở Jump dialog).
    * Chế độ Loop: `🔁 Loop` / `⤿ Once`.
    * Bộ điều chỉnh Volume & **Audio VU Meter**:
      * Nút loa `🔊` / `🔈` / `🔇`.
      * Thanh trượt Volume 0–100%.
      * **VU Peak Meter**: Hai thanh LED mini (Kênh Trái / Kênh Phải) dao động theo âm lượng và biên độ phát.
    * Cụm nút tốc độ: `0.5x`, `1x`, `2x`, `4x`.

### 2.2. Chuẩn hóa Bộ Icon Studio
* **Top Toolbar**:
  * `📁 Video A` / `📁 Video B`
  * `⇄ Compare` (kèm các layout `Side by Side`, `Overlay`, `Split / Wipe`)
  * `〰 Waveform`
  * `☰ Playlist`
  * `🔍 Zoom %` kèm nút reset `↺ 100%`
  * Góc phải: `ℹ Metadata`, `⌨ Hotkeys`, `⛶ Fullscreen`
* **Playlist Panel**:
  * `＋ Add Files`, `📁 Load`, `💾 Save`, `🗑 Clear`, `✕ Remove`.

### 2.3. Cửa sổ nổi độc lập (Native Floating Windows) cho Popup
* Triển khai qua `ctx.show_viewport_immediate`:
  * **Hotkey Settings Dialog**: Cửa sổ OS riêng biệt kích thước 620x520, có thanh tiêu đề OS riêng, kéo thả tự do sang màn hình bất kỳ.
  * **Metadata Inspector Dialog**: Cửa sổ OS riêng biệt kích thước 620x480.
  * **Jump to Timecode Dialog**: Cửa sổ mini 380x180.
* **Loại bỏ hoàn toàn lệnh `host.hide_all()`**:
  * Cửa sổ video Direct3D11 phía sau **luôn luôn hiển thị 100% và tiếp tục phát mượt mà**, không còn bất kỳ hiện tượng màn hình đen khi mở popup.

---

## 3. Nhật ký triển khai (Execution Log)

- [x] Tạo file kế hoạch `ui_update.md` và chốt phương án phỏng vấn với người dùng (/grill-me).
- [x] Tái cấu trúc `timeline.rs`: Edge-to-edge custom timeline, Floating Timecode Badge, Time Ticks Ruler, Audio VU Meter.
- [x] Chuẩn hóa toàn bộ icon đơn sắc trên `toolbar.rs`, `timeline.rs`, `playlist_panel.rs`, `video_viewport.rs`.
- [x] Chuyển các hộp thoại popup sang `ctx.show_viewport_immediate` và giữ nguyên 100% hiển thị video nền trong `app.rs`.
- [x] Chạy `cargo test` kiểm thử tự động, biên dịch release và đóng gói zip.
