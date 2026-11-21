# Kế hoạch cập nhật ứng dụng LumiePlayer (Rust) & Báo cáo Bug

> **Ngày tạo:** 2026-11-19  
> **Cập nhật lần cuối:** 2026-11-19 (Bản vá đợt 3: Ẩn popup ffprobe, Loop Once replay, Zoom % indicator & Viewport Context Menu)  
> **Trạng thái:** ✅ Đã hoàn thành triển khai toàn bộ  
> **Giai đoạn hiện tại theo `migration_plan_rust.md`:** **Đã hoàn thành Phase 0, 1, 2 và đang hoàn thiện Phase 3 (Polish & Advanced Features)**.

---

## 1. Danh sách các vấn đề & Giải pháp kỹ thuật

| # | Vấn đề / Yêu cầu | Nguyên nhân gốc (Root Cause) | Giải pháp kỹ thuật | Trạng thái |
|---|---|---|---|---|
| **1** | **Chỉ có tiếng, không có video** | `MpvController` khởi tạo `vo=null` (headless); viewport chỉ vẽ rectangle nền tối tĩnh | Tạo module `VideoHost` (Win32 child HWND lồng trong `LumiePlayer`), cấu hình `vo=gpu`, `gpu-api=d3d11`, gán `wid` cho Video A và Video B. Đồng bộ tọa độ theo Viewport rect, hỗ trợ Side by Side, Overlay và Split/Wipe qua `SetWindowRgn` | ✅ Đã hoàn thành |
| **2** | **Playlist: Hiển thị thời lượng tổng nếu có, nếu chưa load được thì ẩn đi** | `MediaItem::duration_text()` format `00:00` khi duration = 0; file thêm mới chưa quét metadata ngầm | Sửa `duration_text()` trả về chuỗi rỗng khi duration <= 0; ẩn nhãn trong UI nếu rỗng; bổ sung `AsyncEvent::PlaylistItemMetadataLoaded` tự động quét metadata ngầm qua `FfmpegService` cho mọi item khi nạp hoặc thêm vào playlist | ✅ Đã hoàn thành |
| **3** | **Hotkey `Ctrl + Left/Right` về đầu/cuối video hoặc mốc Loop A/B** | `app.rs` chưa xử lý `JUMP_TO_START_LOOP_IN` và `JUMP_TO_END_LOOP_OUT` trong `execute_action` | Bổ sung xử lý: `Ctrl+Left` nhảy về `loop_start` (nếu không có thì về 0.0), `Ctrl+Right` nhảy về `loop_end` (nếu không có thì về duration) với thông báo trạng thái tức thì | ✅ Đã hoàn thành |
| **4** | **Custom Hotkey chưa hoạt động** | `hotkey_dialog.rs` chỉ là bảng text tĩnh, chưa có state ghi nhận phím (`recording_action`) và chưa lưu vào `settings.json` | Cập nhật `hotkey_dialog.rs` cho phép click vào phím tắt để ghi nhận phím mới, chặn xung đột hotkey toàn cục khi đang ghi, và tự động xuất ra `settings.json` qua `SettingsService` | ✅ Đã hoàn thành |
| **5** | **Đóng popup / dialog bằng nút Esc** | Phím `Esc` chưa được ưu tiên đóng các dialog đang mở | Bắt `Key::Escape` ở đầu `handle_keyboard_shortcuts`: hủy ghi phím tắt nếu đang ghi; đóng dialog Hotkey, Metadata, Jump to Timecode; hoặc thoát Fullscreen | ✅ Đã hoàn thành |
| **6** | **Kéo thả (Drag & Drop) video vào player và playlist** | Chưa đọc danh sách file kéo thả từ `ctx.input(\|i\| i.raw.dropped_files)` | Đọc dropped files, kiểm tra định dạng video hợp lệ (`is_supported_video`). Tự động phân loại dựa trên vị trí chuột: thả vào panel Playlist -> thêm vào playlist & quét metadata; thả vào Viewport Compare -> nạp Video A (nửa trái) hoặc Video B (nửa phải) | ✅ Đã hoàn thành |
| **7** | **Video bị nhấp nháy liên tục khi play & khi di chuột qua** | 1. Cửa sổ cha thiếu style `WS_CLIPCHILDREN`, khiến OpenGL của egui vẽ đè nền đen lên cửa sổ con mỗi khi có `WM_MOUSEMOVE` hoặc repaint frame.<br>2. Cửa sổ con mang style `WS_EX_TRANSPARENT` kích hoạt repaint đệ quy vùng nền.<br>3. `set_geometry_a/b` gọi `ShowWindow(SW_SHOW)` liên tục mỗi frame.<br>4. Lớp `STATIC` bị GDI xóa nền bằng `WM_ERASEBKGND`. | 1. Gán `WS_CLIPCHILDREN` cho `parent_hwnd` để OpenGL không vẽ đè lên vùng video con.<br>2. Đăng ký lớp riêng `LumieVideoHostClass` với `hbrBackground = NULL` và bắt `WM_ERASEBKGND => 1`.<br>3. Bắt `WM_NCHITTEST => HTTRANSPARENT` để chuột xuyên qua về egui mượt mà không cần `WS_EX_TRANSPARENT`.<br>4. Chỉ gọi `SetWindowPos` khi kích thước thực sự thay đổi và bỏ `painter.rect_filled` đè nền khi đã có video. | ✅ Đã hoàn thành |
| **8** | **Một số video không hiển thị waveform (dù có tiếng)** | 1. `stderr` bị pipe nhưng không đọc, làm ffmpeg bị deadlock đầy pipe buffer trên file lớn hoặc file có warning.<br>2. Tham số `-map 0:a:0?` bỏ sót các track âm thanh phụ/khác index.<br>3. Đọc nhầm tệp cache rỗng 0-byte từ lần chạy lỗi trước đó. | 1. Chuyển `stderr` sang `Stdio::null()` để triệt tiêu vĩnh viễn deadlock pipe buffer.<br>2. Sử dụng chuỗi bộ lọc âm thanh robust: `-filter:a "aresample=100,aformat=sample_fmts=s16:channel_layouts=mono"` tự động chuẩn hóa mọi định dạng audio/codec/kênh, kèm fallback đa tầng.<br>3. Kiểm tra file cache rỗng, tự động xóa cache 0-byte và hỗ trợ đọc cả hash hoa/thường từ bản C# cũ.<br>4. Tự động gom nhóm điểm mẫu (downsample bucket) khi vẽ waveform để tránh tràn vertex egui. | ✅ Đã hoàn thành |
| **9** | **Cửa sổ console `ffprobe.exe` / `ffmpeg.exe` hiện lên màn hình rồi tắt** | Subprocess gọi qua `tokio::process::Command` trên Windows không set cờ `CREATE_NO_WINDOW`, khiến Windows tự tạo console đen | Thêm `.creation_flags(0x08000000)` (`CREATE_NO_WINDOW`) cho toàn bộ lệnh gọi `ffprobe` và `ffmpeg` trên Windows, triệt tiêu 100% việc tạo cửa sổ đen | ✅ Đã hoàn thành |
| **10** | **Khi chọn Loop Once, nếu hết video bấm Play/Space phát lại từ đầu** | Khi tới cận trên (`upper`), player pause ở cuối nhưng không đồng bộ `time_pos` tức thì, và `play()` không seek đồng bộ cho cả Player B | Trong `play()`: nếu `player_a.time_pos >= upper - threshold` hoặc `is_ended`, tự động seek cả Player A và Player B về `lower` (0.0 hoặc mốc A) rồi play | ✅ Đã hoàn thành |
| **11** | **Hiển thị tỉ lệ % Zoom khi Zoom In/Out** | Badge % zoom trong viewport bị HWND che, toolbar chưa có hiển thị zoom trực quan | Hiển thị % Zoom trực tiếp trên Top Toolbar và thanh trạng thái dưới cùng, kèm nút "↺ 100%" để reset nhanh | ✅ Đã hoàn thành |
| **12** | **Menu chuột phải trên video để Reset Zoom, Fit Video Preview** | Chưa có context menu chuột phải cho viewport | Bổ sung `response.context_menu` với các nút: Reset Zoom (100%), Fit to Preview, Zoom In (+15%), Zoom Out (-15%) | ✅ Đã hoàn thành |
| **13** | **Thanh Main Timeline Edge-to-Edge** | Dùng `egui::Slider` ngắn ở giữa thanh điều khiển | Thiết kế lại custom Timeline canvas tràn 100% chiều ngang màn hình tương tự Waveform | ✅ Đã hoàn thành |
| **14** | **Floating Current Time Badge** | Chưa có nhãn thời gian nổi | Tạo badge thời gian nổi phía trên đầu đọc playhead bám theo tọa độ thời gian thực | ✅ Đã hoàn thành |
| **15** | **Giữ nguyên màn hình video nền khi mở popup** | Cửa sổ video bị ẩn (`host.hide_all()`) khi popup mở | Chuyển tất cả popup sang cửa sổ nổi độc lập OS (`ctx.show_viewport_immediate`), loại bỏ ẩn video nền | ✅ Đã hoàn thành |
| **16** | **Chuẩn hóa Icon & Bổ sung Time Ticks + Stereo VU Meter** | Icon chưa đồng nhất | Chuẩn hóa bộ biểu tượng NLE đơn sắc, thêm thước chia vạch timecode và thanh đo âm lượng Stereo VU Meter | ✅ Đã hoàn thành |
| **17** | **Loại bỏ tính năng Overlay compare** | Chế độ Overlay ít được dùng cho kiểm tra pixel-accurate, gây phức tạp mã nguồn và khó duy trì render child HWND trong suốt | Gỡ bỏ hoàn toàn `CompareLayout::Overlay`, xóa trường `overlay_opacity` và phím `Tab` quick flip. Tập trung tối ưu 2 chế độ Side by Side và Split/Wipe | ✅ Đã hoàn thành |
| **18** | **Đổi hotkey mặc định Loop In/Out/Clear sang `,` `.` `/`** | Hotkey cũ `[` `]` `\` khó thao tác 1 tay | Cập nhật phím tắt mặc định trong `HotkeyManager`: `SET_LOOP_A` = `,`, `SET_LOOP_B` = `.`, `CLEAR_LOOP` = `/`, cập nhật UI bảng hotkeys và unit test | ✅ Đã hoàn thành |
| **19** | **Publish source lên GitHub Private Repository** | Chưa có repository từ xa cho toàn bộ source Rust | Khởi tạo Git repo, cấu hình `.gitignore` chuẩn (loại trừ file nhị phân lớn, target/), tạo Private Repo `MVP_AG_Rust` qua GitHub API và push mã nguồn lên nhánh `main`, cập nhật toàn bộ `README.md` | ✅ Đã hoàn thành |
| **20** | **Cập nhật giấy phép bản quyền lưu hành nội bộ (Internal Use Only)** | Cần ràng buộc tính chất bảo mật, nghiêm cấm phân phối bên ngoài | Tạo tệp `LICENSE` chuẩn song ngữ Anh - Việt, cập nhật điều khoản tại `README.md` gốc và `lumie-player/README.md`, cấu hình `publish = false`, `license = "Proprietary"` trong `Cargo.toml`, hiển thị nhãn nội bộ trong Media Inspector popup | ✅ Đã hoàn thành |
| **21** | **Rà soát & Bổ sung giấy phép OSS (MIT, LGPL, GPL) + Thêm nút "About"** | Cần ghi nhận và tuân thủ các giấy phép nguồn mở bên thứ ba đang sử dụng | Tạo `THIRD_PARTY_LICENSES.md` tổng hợp 18 thành phần mã nguồn mở (MIT, Apache-2.0, LGPL-2.1, GPL-3.0), dẫn chiếu trong `LICENSE` & `README.md`, bổ sung nút `ⓘ About` trên toolbar điều hướng và popup `AboutDialog` hiển thị bản quyền nội bộ & credits OSS | ✅ Đã hoàn thành |
| **22** | **Xử lý sự cố & Ghi log crash độc lập (Rust Panic + Windows SEH)** | Cần kiểm soát và chẩn đoán lỗi khi app crash, ghi ra file log riêng cho từng lần crash | Xây dựng module `crash_handler` bắt đa tầng: Rust Panic Hook (Backtrace đầy đủ) + Windows SEH (`SetUnhandledExceptionFilter` bắt crash native C/libmpv/DirectX). Ghi ra tệp `crash_YYYYMMDD_HHmmss.log` (ưu tiên cạnh file exe, fallback AppData), hiển thị Win32 `MessageBoxW`, tự động dọn dẹp giữ tối đa 20 file gần nhất | ✅ Đã hoàn thành |
| **23** | **Loại bỏ dải màu 1px, Tích hợp Google Fonts tiếng Việt, Sửa 4 Icon lỗi và Overlay Menu chuột phải lên Video** | 1. Dải màu 1px ở đáy viewport do video mẫu mang test pattern color bar 28px đáy + sai số làm tròn pixel subpixel + child HWND B chưa dời off-screen.<br>2. Font mặc định egui thiếu Unicode tiếng Việt Latin Extended-A/Additional dẫn đến ô vuông `□`.<br>3. Bốn icon `about`, `compare`, `add file`, `remove item` dùng ký tự Unicode đặc biệt (fullwidth `＋`, `✕`, `ⓘ`, `⇄`) bị thiếu glyph.<br>4. Menu chuột phải của viewport vẽ lên mặt OpenGL cha nên bị child HWND của mpv che khuất nửa trên. | 1. Tự động crop loại bỏ test color bar trong video mẫu, làm tròn `floor/ceil` tọa độ HWND, và luôn dời `hwnd_b` off-screen `(-10000, -10000, 1, 1)` khi ẩn.<br>2. Nhúng trực tiếp Google Font `Roboto-Medium.ttf` và `Roboto-Regular.ttf` vào mã nhị phân qua `include_bytes!`, cấu hình làm font ưu tiên cho toàn bộ UI egui.<br>3. Thay thế các icon lỗi bằng các biểu tượng chuẩn (ASCII `+`, `×`/`x`, `About`, `Compare: ON/OFF`).<br>4. Triển khai Win32 `TrackPopupMenu` dạng Top-level popup (`#32768`) nổi 100% trên bề mặt video Direct3D của mpv. Cập nhật `THIRD_PARTY_LICENSES.md` dẫn nguồn Google Roboto theo Apache 2.0. | ✅ Đã hoàn thành |
| **24** | **Sử dụng Favicon cho App Icon trên Windows (Taskbar) & Cố định hoàn toàn Dark Mode** | 1. Icon trên Taskbar Windows bị rơi về icon mặc định của hệ thống do file `.exe` thiếu nhúng tài nguyên PE `.ico`, và `load_icon()` chỉ tìm file rời thay vì nhúng trực tiếp.<br>2. Giao diện thay đổi linh hoạt theo theme sáng/tối của Windows do `egui` mặc định theo dõi `ThemePreference::System`, làm mất tính nhất quán của giao diện Studio NLE. | 1. Tích hợp `winres` compile trực tiếp [assets/app.ico](file:///d:/LONGHT/AI/MVP_AG_Rust/lumie-player/assets/app.ico) vào tài nguyên nhị phân PE của `LumiePlayer.exe`; nhúng [assets/favicon.png](file:///d:/LONGHT/AI/MVP_AG_Rust/lumie-player/assets/favicon.png) vào binary qua `include_bytes!` và gửi thông điệp `WM_SETICON` (`ICON_BIG` & `ICON_SMALL`) lên cửa sổ chính.<br>2. Khóa cứng toàn diện Dark Theme: cấu hình `set_theme(Dark)`, gán đồng bộ bảng màu Studio Dark cho cả `set_visuals_of(Theme::Dark)` và `set_visuals_of(Theme::Light)`.<br>3. Bật Windows DWM Immersive Dark Mode (`DwmSetWindowAttribute` thuộc tính 19/20) cho thanh tiêu đề gốc của Windows. | ✅ Đã hoàn thành |
| **25** | **Điều hướng bàn phím Playlist (`Up`/`Down`/`Enter`), Khắc phục tính năng Fullscreen và Chuyển đổi toàn diện theme Monokai** | 1. Người dùng cần dùng bàn phím (`ArrowUp`/`ArrowDown`) để duyệt danh sách video trong playlist và bấm `Enter` để phát ngay mà không cần dùng chuột.<br>2. Nút bấm Fullscreen trên Toolbar và phím tắt F11 trước đó chỉ lật biến bool `is_fullscreen` nội bộ mà không gửi lệnh `ViewportCommand::Fullscreen` đến egui/eframe viewport, khiến màn hình không phóng to toàn màn hình.<br>3. Theme của ứng dụng cần đồng bộ theo bảng mã màu Monokai kinh điển của lập trình viên. | 1. Bổ sung bắt sự kiện phím `ArrowUp`, `ArrowDown` và `Enter` trong `handle_keyboard_shortcuts`: tự động dịch chuyển `selected_playlist_index`, kích hoạt `scroll_to_selected` để tự động cuộn item vào giữa khung nhìn (`scroll_to_me(Align::Center)`), và khi nhấn `Enter` tự động nạp video A phát ngay lập tức.<br>2. Viết hàm `toggle_fullscreen` và `exit_fullscreen` gửi lệnh `ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(...))` trực tiếp đến OS viewport, đồng thời hỗ trợ phím `F11`, phím `Esc` để thoát fullscreen mượt mà, và cập nhật nhãn nút toolbar giữa `⛶ Fullscreen` và `🗗 Exit Fullscreen`.<br>3. Xây dựng module trung tâm [theme.rs](file:///d:/LONGHT/AI/MVP_AG_Rust/lumie-player/src/ui/theme.rs) định nghĩa toàn bộ bảng màu Monokai (`MONOKAI_BG #272822`, `MONOKAI_PANEL #1e1f1c`, `MONOKAI_CYAN #66d9ef`, `MONOKAI_YELLOW #e6db74`, `MONOKAI_GREEN #a6e22e`, `MONOKAI_PINK #f92672`, `MONOKAI_ORANGE #fd971f`, `MONOKAI_PURPLE #ae81ff`, v.v.), áp dụng đồng bộ cho Visuals của eframe/egui và tất cả UI components. | ✅ Đã hoàn thành |

---

## 2. Xác định Phase hiện tại theo `migration_plan_rust.md`

Theo bản lộ trình 4 Phase trong [migration_plan_rust.md](file:///d:/LONGHT/AI/MVP_AG_Rust/migration_plan_rust.md):
* **Phase 0 & 1 & 2**: **ĐÃ HOÀN THÀNH**. Động cơ media, controls, compare, sync, waveform, hotkeys và playlist đều đã hoàn tất.
* **Phase 3: Tính năng mới & Polish**: **HOÀN THÀNH TOÀN DIỆN**. Toàn bộ các yêu cầu tính năng mới, xử lý lỗi hiển thị, tối ưu hiệu năng và thiết kế UI Studio chuyên nghiệp đã được nghiệm thu và đóng gói.

---

## 3. Nhật ký triển khai (Execution Log)

- [x] Tạo và cập nhật file kế hoạch `update_bug.md`.
- [x] Sửa lỗi nhấp nháy video và lỗi waveform.
- [x] Bổ sung cờ `CREATE_NO_WINDOW` (0x08000000) triệt tiêu popup `ffprobe.exe` / `ffmpeg.exe`.
- [x] Cập nhật cơ chế Loop Once: tự động replay từ đầu/mốc A khi bấm Play/Space ở cuối video cho cả 2 player.
- [x] Bổ sung hiển thị % Zoom trên Toolbar và Status bar kèm nút reset.
- [x] Bổ sung Context Menu chuột phải trên Viewport (Reset Zoom, Fit Video Preview, Zoom In/Out).
- [x] Nâng cấp Main Timeline Canvas tràn 100% chiều ngang, Floating Playhead Badge, Time Ticks Ruler và Audio VU Meter.
- [x] Chuyển toàn bộ Dialog (Hotkeys, Metadata, Timecode) sang Native Floating OS Windows (`ctx.show_viewport_immediate`), giữ nguyên 100% hiển thị video nền.
- [x] Chuẩn hóa toàn bộ bộ Icon giao diện Monochrome Studio chuyên nghiệp.
- [x] Chạy toàn bộ test cases (`cargo test`): PASS 100%.
- [x] Biên dịch tối ưu hóa `cargo build --release` và đóng gói bản phân phối `dist/LumiePlayer-Rust-v1.0-win-x64.zip`.
- [x] Loại bỏ chế độ Overlay compare trong toàn bộ source code (`app_state.rs`, `toolbar.rs`, `compare_controls.rs`, `video_viewport.rs`, `app.rs`).
- [x] Cập nhật phím tắt mặc định Loop In/Out/Clear sang `,` `.` `/` trong `hotkey_manager.rs` và `test_services.rs`.
- [x] Cập nhật đầy đủ tài liệu `README.md` tại root và `lumie-player/README.md`.
- [x] Cấu hình `.gitignore` loại trừ các tệp nhị phân lớn, file tạm và cache.
- [x] Tạo Private Repository `MVP_AG_Rust` trên GitHub và đẩy mã nguồn lên nhánh `main`.
- [x] Thiết lập giấy phép bản quyền độc quyền lưu hành nội bộ (`LICENSE`, `README.md`, `lumie-player/README.md`, `Cargo.toml`).
- [x] Kiểm tra toàn bộ code dự án, tạo `THIRD_PARTY_LICENSES.md` ghi nhận toàn bộ giấy phép OSS (MIT, Apache-2.0, LGPL-2.1, GPL-3.0), thêm nút `ⓘ About` trên thanh navigation và hoàn thiện hộp thoại About LumiePlayer.
- [x] Triển khai hệ thống Crash Handling đa tầng (Rust Panic + Windows SEH `SetUnhandledExceptionFilter`), ghi file log độc lập `crash_YYYYMMDD_HHmmss.log`, thông báo Win32 MessageBoxW, và tự động xoay vòng tối đa 20 file log.
- [x] Loại bỏ triệt để dải màu 1px ở đáy viewport: re-encode video mẫu cắt sạch 28px color bar, làm tròn subpixel bằng `floor/ceil`, và dời `hwnd_b` off-screen `(-10000, -10000, 1, 1)` khi ẩn.
- [x] Nhúng Google Fonts (`Roboto-Medium.ttf` và `Roboto-Regular.ttf`) trực tiếp vào binary qua `include_bytes!`, hiển thị tiếng Việt hoàn hảo không còn ô vuông `□`.
- [x] Sửa 4 icon lỗi `about`, `compare`, `add file`, `remove item` về các định dạng tiêu chuẩn.
- [x] Chuyển Viewport Context Menu sang Win32 Top-level Popup (`TrackPopupMenu`), đảm bảo menu nổi 100% trên bề mặt video HWND.
- [x] Bổ sung Google Fonts Roboto (Apache License 2.0) vào `THIRD_PARTY_LICENSES.md` và bảng thông tin About Dialog.
- [x] Biên dịch release và cập nhật `dist/windows/LumiePlayer.exe`.
- [x] Đồng bộ và đẩy toàn bộ commit lên GitHub repository `longht1989/MVP_AG_Rust`.
- [x] Tích hợp `winres` compile `assets/app.ico` trực tiếp vào PE resource của `LumiePlayer.exe` và nhúng `assets/favicon.png` vào nhị phân via `include_bytes!`.
- [x] Kích hoạt `WM_SETICON` và DWM Immersive Dark Mode trên cửa sổ gốc Windows.
- [x] Khóa cứng chế độ Studio Dark (`#121214` / `#18181C`) vĩnh viễn, ngăn ngừa tự động đổi màu theo theme của Windows.
- [x] Biên dịch bản release hoàn thiện, cập nhật `dist/windows/LumiePlayer.exe` và kiểm chứng icon bằng Windows Shell API.
- [x] Tạo bộ icon đa độ phân giải cao cấp `app.ico` (7 layer kích thước: 16, 24, 32, 48, 64, 128, 256 px) và `favicon.png` (256x256), nhúng vào Windows PE resource qua `winres`, đảm bảo file `LumiePlayer.exe` luôn có icon sắc nét ở mọi chế độ xem trong Windows Explorer (Large, Medium, Small, Extra Large).
- [x] Loại bỏ thanh timeline progress bar màu trắng built-in OSD của `mpv` hiển thị đè lên video mỗi khi người dùng tua hoặc seek timeline (`osd-bar = "no"`, `osd-on-seek = "no"`, `osc = "no"`, `osd-level = "0"`).
- [x] Bổ sung tính năng Import Folder vào Playlist: quét toàn bộ video hợp lệ cấp 1, tự động sắp xếp theo thời gian sửa đổi mới nhất (Modification Time: newest first).
- [x] Triển khai Folder Watcher thời gian thực (background tokio task định kỳ 1s): tự động phát hiện file mới thêm (chèn lên đầu playlist) và file bị xóa (gỡ khỏi playlist) trong thư mục đang theo dõi.
- [x] Đảm bảo an toàn khi phát: nếu file đang phát bị xóa khỏi đĩa, ứng dụng giữ nguyên bộ đệm (buffer) của `mpv` phát tiếp không gián đoạn, chỉ gỡ file khỏi Playlist và cập nhật thông báo trạng thái.
- [x] Nâng cấp UI Playlist Panel với layout 2 tầng thoáng đãng, bổ sung nút `+ Folder`, nhãn trạng thái `📁 [Tên Folder] ● Sync` và hỗ trợ kéo thả cả thư mục vào ứng dụng.
- [x] Chạy toàn bộ test suites (`test_services`, `test_render`, `timecode`, `folder_sync`) đạt 100% PASS, biên dịch bản Release hoàn thiện và cập nhật `dist/windows/LumiePlayer.exe`.
- [x] Khắc phục triệt để lỗi icon/thumbnail của `LumiePlayer.exe` và `app.ico` trong Windows Explorer:
  - Tạo lại `app.ico` (43,476 bytes) chuẩn Windows ICO nhị phân gồm 7 layer (DIB 32-bit cho 16, 24, 32, 48, 64 và PNG cho 128, 256), khắc phục lỗi header `size=1` trước đó.
  - Cập nhật `build.rs` bổ sung `cargo:rustc-link-arg` truyền trực tiếp `resource.lib` vào MSVC linker của binary `main.rs`, ngăn linker loại bỏ (strip) resource icon tĩnh.
  - Xác thực trực tiếp qua Win32 API: `LumiePlayer.exe` đã chứa đầy đủ `RT_GROUP_ICON` và 7 `RT_ICON`, `ExtractAssociatedIcon` trích xuất đúng 100% logo LumiePlayer.
  - Gửi tín hiệu Win32 `SHChangeNotify(SHCNE_ASSOCCHANGED)` làm mới icon cache của Windows Explorer ngay lập tức.
- [x] Tạo module quản lý theme tập trung [lumie-player/src/ui/theme.rs](file:///d:/LONGHT/AI/MVP_AG_Rust/lumie-player/src/ui/theme.rs) với đầy đủ bảng màu chuẩn Monokai Pro (Dark Charcoal, Aqua Cyan, Playhead Green, String Yellow, Operator Pink, Constant Orange, Number Purple).
- [x] Triển khai hàm `setup_monokai_theme` thiết lập giao diện `Visuals` cho egui (panel, window, code background, selection, strokes, widgets inactive/hovered/active).
- [x] Đồng bộ màu Monokai cho toàn bộ các thành phần UI: Toolbar, Timeline Canvas & Playhead, Audio Waveform, Playlist Panel, Video Viewport Overlay, Compare Controls, Status Bar, và các Dialogs (About, Hotkeys, Metadata, Timecode).
- [x] Triển khai tính năng điều hướng bàn phím cho Playlist:
  - Phím `ArrowUp`: Chọn video phía trên (giới hạn ở vị trí 0), kích hoạt cờ tự động cuộn `scroll_to_selected`.
  - Phím `ArrowDown`: Chọn video phía dưới (giới hạn ở cuối danh sách), kích hoạt cờ tự động cuộn `scroll_to_selected`.
  - `res.scroll_to_me(Some(egui::Align::Center))` trong Playlist Panel tự động cuộn item được chọn vào trung tâm khung nhìn.
  - Phím `Enter`: Nạp ngay video được chọn vào Player A và hiển thị thông báo trạng thái `▶ Phát từ Playlist [X / Y]: <tên file>`.
- [x] Sửa triệt để lỗi Fullscreen không hoạt động:
  - Triển khai `toggle_fullscreen` và `exit_fullscreen` gửi trực tiếp lệnh `ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.state.is_fullscreen))` đến window engine của eframe.
  - Hỗ trợ phím tắt `F11` (`actions::TOGGLE_FULLSCREEN`) và nút bấm trên Toolbar (`⛶ Fullscreen` / `🗗 Exit Fullscreen`).
  - Hỗ trợ phím `Esc` tự động thoát Fullscreen ưu tiên trước khi đóng các popup khác.
- [x] Viết unit tests bổ sung (`test_playlist_keyboard_navigation_logic`, `test_monokai_palette_constants`), chạy `cargo test` vượt qua 100% (13/13 tests PASS).
- [x] Biên dịch tối ưu hóa `cargo build --release` và cập nhật bản thực thi `dist/windows/LumiePlayer.exe`.
- [x] Chụp ảnh màn hình kiểm thử giao diện `--screenshot` xác nhận Monokai Palette hiển thị sắc nét và hoạt động trơn tru.
