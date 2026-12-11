# Kế hoạch chi tiết: Chuyển đổi LumiePlayer từ C#/WPF sang Rust

> **Phiên bản:** 1.0 — Ngày tạo: 2026-11-19
> **Trạng thái:** Đã phê duyệt qua phỏng vấn thiết kế

---

## Mục lục

1. [Tổng quan dự án](#1-tổng-quan-dự-án)
2. [Phân tích ứng dụng hiện tại (C#/WPF)](#2-phân-tích-ứng-dụng-hiện-tại-cwpf)
3. [Kiến trúc Rust mới](#3-kiến-trúc-rust-mới)
4. [Công nghệ stack chi tiết](#4-công-nghệ-stack-chi-tiết)
5. [Ánh xạ tính năng C# → Rust](#5-ánh-xạ-tính-năng-c--rust)
6. [Tính năng mới bổ sung](#6-tính-năng-mới-bổ-sung)
7. [Cấu trúc thư mục dự án Rust](#7-cấu-trúc-thư-mục-dự-án-rust)
8. [Thiết kế module chi tiết](#8-thiết-kế-module-chi-tiết)
9. [Lộ trình phát triển 4 Phase](#9-lộ-trình-phát-triển-4-phase)
10. [Chiến lược Testing](#10-chiến-lược-testing)
11. [Rủi ro và phương án giảm thiểu](#11-rủi-ro-và-phương-án-giảm-thiểu)
12. [Phân phối & Đóng gói](#12-phân-phối--đóng-gói)
13. [Phụ lục: Ánh xạ file C# → module Rust](#13-phụ-lục-ánh-xạ-file-c--module-rust)

---

## 1. Tổng quan dự án

### 1.1 Mục tiêu

Viết lại hoàn toàn ứng dụng **LumiePlayer** — công cụ desktop Windows dành cho preview, kiểm tra frame-by-frame và so sánh hai video — từ C#/.NET 8/WPF sang **Rust thuần**, giữ nguyên toàn bộ tính năng hiện có và bổ sung tính năng mới từ master_plan.md.

### 1.2 Quyết định thiết kế đã chốt

| Hạng mục | Quyết định | Lý do |
|---|---|---|
| Tên ứng dụng | **LumiePlayer** (giữ nguyên) | Giữ thương hiệu nhất quán |
| GUI Framework | **egui/eframe** + custom OpenGL | Tối ưu tích hợp libmpv Render API, cộng đồng lớn |
| Media Engine | **libmpv-rs** + bổ sung FFI lớp mỏng | Tái sử dụng ecosystem mpv, bổ sung Render API nếu cần |
| Metadata/Waveform | **ffprobe/ffmpeg** subprocess | Giống bản C#, giảm phạm vi FFI |
| Chiến lược chuyển đổi | Viết lại Rust-idiomatic | Tận dụng trait, enum, channel, Arc/Mutex |
| Tính năng mới | Split/Wipe + Linked Zoom/Pan | Từ master_plan.md |
| Phân phối | Portable ZIP | Đơn giản, không cần installer |
| Lộ trình | 4 Phase | Prototype → Core → Compare → Polish |
| Testing | Unit + Integration test | Logic + FFI/subprocess |

### 1.3 Nền tảng mục tiêu

- **Windows 10/11 x64** (`x86_64-pc-windows-msvc`)
- ARM64 và hệ điều hành khác nằm ngoài phạm vi MVP

---

## 2. Phân tích ứng dụng hiện tại (C#/WPF)

### 2.1 Stack hiện tại

| Thành phần | Công nghệ |
|---|---|
| Ngôn ngữ | C# / .NET 8 |
| UI Framework | WPF (XAML + Code-behind) |
| Media Engine | Nickvision.MPVSharp (libmpv .NET wrapper) |
| Metadata | ffprobe subprocess (JSON output) |
| Waveform | ffmpeg subprocess (PCM s16le pipe) |
| Lưu trữ | System.Text.Json |
| Pattern | MVVM (ViewModel + RelayCommand) |

### 2.2 Danh sách file source (không tính auto-generated)

| File | Vai trò | Dòng code | Ưu tiên port |
|---|---|---|---|
| `ViewModels/MainViewModel.cs` | Logic nghiệp vụ trung tâm | ~1109 | ⭐⭐⭐ Cao |
| `Views/VideoPlayerControl.xaml.cs` | Render video + tương tác chuột | ~600 | ⭐⭐⭐ Cao |
| `Views/WaveformControl.xaml.cs` | Vẽ waveform custom | ~430 | ⭐⭐ Trung bình |
| `Services/MpvPlayer.cs` | Wrapper libmpv | ~517 | ⭐⭐⭐ Cao |
| `Services/PlaybackCoordinator.cs` | Đồng bộ 2 player | ~350 | ⭐⭐⭐ Cao |
| `Services/FfmpegService.cs` | Gọi ffprobe/ffmpeg | ~230 | ⭐⭐ Trung bình |
| `Services/HotkeyManager.cs` | Quản lý phím tắt | ~219 | ⭐⭐ Trung bình |
| `Services/WaveformService.cs` | Cache & trích xuất waveform | ~106 | ⭐⭐ Trung bình |
| `Services/SettingsService.cs` | Lưu/đọc settings JSON | ~55 | ⭐ Thấp |
| `Models/MediaMetadata.cs` | Struct metadata video | ~47 | ⭐ Thấp |
| `Models/MediaItem.cs` | Struct item playlist | ~32 | ⭐ Thấp |
| `Models/AppSettings.cs` | Struct settings | ~18 | ⭐ Thấp |
| `Models/CompareSession.cs` | Struct compare session | ~15 | ⭐ Thấp |
| `Models/HotkeyBinding.cs` | Struct hotkey | ~91 | ⭐ Thấp |
| `MainWindow.xaml.cs` | Window host chính | ~500+ | ⭐⭐⭐ Cao |
| `App.xaml.cs` | Entry point + error handler | ~49 | ⭐ Thấp |
| `Converters/BooleanToVisibilityConverter.cs` | XAML converter | ~30 | Không cần (egui không dùng) |

### 2.3 Tính năng hiện có cần bảo toàn

#### Nhóm Playback
- [x] Play / Pause / Toggle
- [x] Seek (absolute + relative, exact mode)
- [x] Tốc độ phát (0.1x – 8.0x)
- [x] Âm lượng (0–100) + Mute
- [x] Fullscreen toggle
- [x] Loop mode (Once / Loop)
- [x] A-B Loop (đặt điểm In/Out, hiển thị trên waveform)
- [x] Replay từ đầu khi kết thúc (theo loop mode)

#### Nhóm Frame-by-frame
- [x] Frame step forward / backward khi pause
- [x] Hiển thị timecode `HH:MM:SS.mmm`
- [x] Hiển thị frame index `Frame: X / Total`
- [x] Jump to Timecode / Frame (nhập `#2500` hoặc `00:01:25.500`)
- [x] Chuyển đổi Time / Timecode / Frame display mode

#### Nhóm Compare
- [x] Side by Side (2 video cạnh nhau)
- [x] Overlay (chồng hình với opacity slider 0–100%)
- [x] Quick A/B Flip (Tab key)
- [x] Offset cho Video B (±0.1s, ±0.01s, reset)
- [x] Audio routing (Audio A / Audio B / Mute)
- [x] Đồng bộ timeline Player A ↔ Player B (drift correction 60ms)
- [x] Save / Load Compare Session (JSON)

#### Nhóm Viewport
- [x] Zoom In/Out (0.25x – 5.0x, dùng mpv video-zoom)
- [x] Pan (video-pan-x, video-pan-y)
- [x] Reset to Fit

#### Nhóm Waveform
- [x] Trích xuất PCM via ffmpeg subprocess
- [x] Vẽ mirrored peak waveform
- [x] Phân vùng màu Played/Unplayed
- [x] Time ticks (thước thời gian)
- [x] Playhead + guide line + timecode nổi
- [x] Click-to-seek trên waveform
- [x] Cache disk + memory (SHA256 hash)
- [x] Ẩn/hiện toggle (phím W)

#### Nhóm Playlist
- [x] Thêm file (dialog + drag & drop)
- [x] Sắp xếp, xóa, xóa tất cả
- [x] Chuyển bài (double-click play)
- [x] Internal drag & drop (kéo vào Video A/B)
- [x] Save/Load playlist (JSON + M3U)
- [x] Khôi phục playlist lần cuối

#### Nhóm Metadata
- [x] Codec video, resolution, FPS, duration
- [x] Codec audio, sample rate, channels
- [x] Bitrate, pixel format, aspect ratio
- [x] File size, total frames

#### Nhóm Hotkey
- [x] 22 hành động tùy chỉnh phím tắt
- [x] Kiểm tra trùng phím
- [x] Khôi phục mặc định
- [x] Lưu/đọc custom hotkeys trong settings
- [x] Dialog UI cấu hình hotkey

#### Nhóm Settings
- [x] Lưu/đọc JSON (%APPDATA%/WindowsVideoPreview/)
- [x] Ghi nhớ: waveform visibility, playlist visibility, volume, playback speed, time format, loop mode, custom hotkeys, last playlist

---

## 3. Kiến trúc Rust mới

### 3.1 Sơ đồ kiến trúc tổng quan

```text
┌─────────────────────────────────────────────────────────────┐
│                    LumiePlayer (Rust)                        │
│                                                              │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │                   UI Layer (egui/eframe)                │ │
│  │  ┌────────┐ ┌────────┐ ┌──────────┐ ┌───────────────┐  │ │
│  │  │Toolbar │ │Timeline│ │ Waveform │ │  Video        │  │ │
│  │  │Panel   │ │Slider  │ │ Widget   │ │  Viewport(s)  │  │ │
│  │  └────────┘ └────────┘ └──────────┘ └───────────────┘  │ │
│  │  ┌────────┐ ┌────────┐ ┌──────────┐ ┌───────────────┐  │ │
│  │  │Playlist│ │Hotkey  │ │ Metadata │ │  Compare      │  │ │
│  │  │Panel   │ │Dialog  │ │ Dialog   │ │  Controls     │  │ │
│  │  └────────┘ └────────┘ └──────────┘ └───────────────┘  │ │
│  └─────────────────────────────────────────────────────────┘ │
│                            │                                 │
│  ┌─────────────────────────▼───────────────────────────────┐ │
│  │                   App State (AppState)                   │ │
│  │  PlaybackState, CompareState, PlaylistState,            │ │
│  │  WaveformState, HotkeyState, SettingsState              │ │
│  └─────────────────────────┬───────────────────────────────┘ │
│                            │                                 │
│  ┌────────────┬────────────┼────────────┬────────────┐      │
│  │            │            │            │            │      │
│  ▼            ▼            ▼            ▼            ▼      │
│ ┌──────┐ ┌────────┐ ┌──────────┐ ┌──────────┐ ┌────────┐  │
│ │MpvCtl│ │Playback│ │  Ffmpeg  │ │ Waveform │ │Settings│  │
│ │(FFI) │ │Coord.  │ │  Svc.    │ │  Svc.    │ │  Svc.  │  │
│ └──┬───┘ └────────┘ └──────────┘ └──────────┘ └────────┘  │
│    │                                                        │
│    ▼                                                        │
│ ┌──────────────────┐    ┌──────────────────┐               │
│ │  libmpv (DLL)    │    │ ffmpeg/ffprobe   │               │
│ │  Render API +    │    │  (subprocess)    │               │
│ │  OpenGL texture  │    │                  │               │
│ └──────────────────┘    └──────────────────┘               │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 Nguyên tắc thiết kế Rust-idiomatic

| Nguyên tắc | Áp dụng |
|---|---|
| **Ownership & Borrowing** | AppState sở hữu toàn bộ state; UI borrows immutable hoặc qua message |
| **Enum cho state machine** | `PlaybackState`, `CompareMode`, `LoopMode` dùng Rust enum |
| **Trait cho abstraction** | `MediaPlayer` trait, `Serializable` trait |
| **Channel cho async** | `crossbeam_channel` hoặc `std::sync::mpsc` cho media events |
| **Arc<Mutex<>> cho shared state** | Shared state giữa UI thread và media thread |
| **Result/Option thay exception** | Không dùng panic, mọi lỗi dùng `thiserror` |
| **Builder pattern** | Khởi tạo complex objects (MpvPlayer, AppSettings) |

---

## 4. Công nghệ stack chi tiết

### 4.1 Cargo dependencies chính

| Crate | Phiên bản | Vai trò | Thay thế C# nào |
|---|---|---|---|
| `eframe` | latest | Desktop app framework (egui + windowing) | WPF Window |
| `egui` | latest | Immediate-mode GUI | WPF XAML Controls |
| `egui_glow` | latest | OpenGL backend cho egui | WPF Rendering |
| `glow` | latest | OpenGL wrapper an toàn | Direct3D11 (mpv gpu-api) |
| `libmpv` hoặc `mpv` | latest | libmpv Rust binding | Nickvision.MPVSharp |
| `serde` + `serde_json` | latest | Serialization | System.Text.Json |
| `rfd` | latest | Native file dialog | Microsoft.Win32.OpenFileDialog |
| `directories` | latest | App data/config paths | Environment.SpecialFolder |
| `tracing` + `tracing-subscriber` | latest | Structured logging | Debug.WriteLine |
| `thiserror` + `anyhow` | latest | Error handling | Exception |
| `crossbeam-channel` | latest | Multi-producer channel | Events + Dispatcher.Invoke |
| `sha2` | latest | SHA-256 cho waveform cache | System.Security.Cryptography |
| `winit` | latest | (phụ thuộc eframe) Window management | WPF Window |

### 4.2 Native dependencies (đóng gói cùng app)

| Binary | Vai trò | Nguồn |
|---|---|---|
| `libmpv-2.dll` | Media playback engine | mpv build Windows |
| `ffmpeg.exe` | Trích xuất PCM cho waveform | FFmpeg static build |
| `ffprobe.exe` | Trích xuất metadata JSON | FFmpeg static build |

### 4.3 Build toolchain

```toml
# Cargo.toml target
[build]
target = "x86_64-pc-windows-msvc"

# Profile release tối ưu
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
strip = true
```

---

## 5. Ánh xạ tính năng C# → Rust

### 5.1 State Management

```
C# (WPF MVVM)                      Rust (egui immediate mode)
─────────────────────────────       ──────────────────────────────
MainViewModel                  →   AppState struct
  INotifyPropertyChanged       →   Trực tiếp mutate + egui repaint
  RelayCommand                 →   Closure / method call
  ObservableCollection         →   Vec<MediaItem> + dirty flag
  Dispatcher.Invoke()          →   crossbeam_channel recv in update()
  Data Binding (XAML)          →   ui.label(state.field) trực tiếp
```

### 5.2 Enum & Type mapping

```rust
// C#: public enum CompareLayoutMode { SideBySide, Overlay }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareLayout {
    SideBySide,
    Overlay,
    SplitWipe,  // MỚI: từ master_plan
}

// C#: public enum PlaybackMode { Single, Compare }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Single,
    Compare(CompareLayout),
}

// C#: public enum AudioSourceOption { AudioA, AudioB, Mute }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioSource {
    VideoA,
    VideoB,
    Mute,
}

// C#: public enum PlaybackLoopMode { NoLoop, Loop }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoopMode {
    Once,
    Loop,
}
```

---

## 6. Tính năng mới bổ sung

### 6.1 Split/Wipe Mode (từ master_plan.md)

**Mô tả:** Thanh chia (divider) có thể kéo ngang hoặc dọc, hiển thị Video A bên trái/trên và Video B bên phải/dưới của đường chia. Người dùng kéo thanh để "wipe" giữa hai video.

**Thiết kế kỹ thuật:**

```rust
pub struct SplitWipeState {
    /// Vị trí thanh chia (0.0 = toàn Video A, 1.0 = toàn Video B)
    pub split_position: f32,
    /// Hướng chia
    pub orientation: SplitOrientation,
    /// Đang kéo thanh?
    pub is_dragging: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum SplitOrientation {
    Vertical,   // A bên trái, B bên phải
    Horizontal, // A bên trên, B bên dưới
}
```

**Render flow:**
1. Render Video A texture toàn viewport
2. Dùng OpenGL scissor test hoặc stencil buffer tại vị trí `split_position`
3. Render Video B texture chỉ trong vùng scissor
4. Vẽ divider line bằng egui painter

### 6.2 Linked Zoom/Pan (từ master_plan.md)

**Mô tả:** Khi ở Compare mode, zoom/pan trên Video A tự động áp dụng cho Video B (và ngược lại).

**Thiết kế kỹ thuật:**

```rust
pub struct ViewportState {
    pub zoom_factor: f64,  // 0.25 – 5.0
    pub pan_x: f64,        // -3.0 – 3.0
    pub pan_y: f64,        // -3.0 – 3.0
    pub linked: bool,      // true khi compare mode
}

impl ViewportState {
    pub fn apply_zoom(&mut self, delta: f64, player_a: &MpvController, player_b: Option<&MpvController>) {
        self.zoom_factor = (self.zoom_factor * delta).clamp(0.25, 5.0);
        player_a.set_video_zoom(self.zoom_factor);
        if self.linked {
            if let Some(b) = player_b {
                b.set_video_zoom(self.zoom_factor);
            }
        }
    }
}
```

---

## 7. Cấu trúc thư mục dự án Rust

```
lumie-player/
├── Cargo.toml                  # Workspace root
├── Cargo.lock
├── README.md
├── LICENSE
├── build.rs                    # Build script (link libmpv, embed icon)
│
├── crates/
│   └── mpv-ffi/                # Crate riêng cho FFI bổ sung
│       ├── Cargo.toml
│       ├── build.rs
│       └── src/
│           ├── lib.rs          # Re-export
│           ├── bindings.rs     # Raw FFI bindings (Render API)
│           └── safe.rs         # Safe Rust wrappers
│
├── src/
│   ├── main.rs                 # Entry point, eframe::run_native()
│   ├── app.rs                  # LumieApp: impl eframe::App
│   │
│   ├── state/                  # Application state
│   │   ├── mod.rs
│   │   ├── app_state.rs        # Central AppState struct
│   │   ├── playback.rs         # PlaybackState
│   │   ├── compare.rs          # CompareState
│   │   ├── playlist.rs         # PlaylistState
│   │   ├── waveform.rs         # WaveformState  
│   │   ├── hotkey.rs           # HotkeyState
│   │   ├── viewport.rs         # ViewportState (zoom/pan)
│   │   └── split_wipe.rs       # SplitWipeState (MỚI)
│   │
│   ├── services/               # Business logic services
│   │   ├── mod.rs
│   │   ├── mpv_controller.rs   # MpvPlayer equivalent
│   │   ├── playback_coord.rs   # PlaybackCoordinator equivalent
│   │   ├── ffmpeg_service.rs   # FfmpegService equivalent
│   │   ├── waveform_service.rs # WaveformService equivalent
│   │   ├── hotkey_manager.rs   # HotkeyManager equivalent
│   │   └── settings_service.rs # SettingsService equivalent
│   │
│   ├── ui/                     # UI widgets (egui)
│   │   ├── mod.rs
│   │   ├── toolbar.rs          # Top toolbar (open, compare, settings)
│   │   ├── video_viewport.rs   # Video render area (OpenGL texture)
│   │   ├── timeline.rs         # Timeline slider + playhead
│   │   ├── waveform_widget.rs  # Custom waveform drawing
│   │   ├── playlist_panel.rs   # Playlist sidebar
│   │   ├── compare_controls.rs # Compare mode controls
│   │   ├── hotkey_dialog.rs    # Hotkey settings dialog
│   │   ├── metadata_dialog.rs  # Media inspector dialog
│   │   ├── timecode_dialog.rs  # Jump to timecode dialog
│   │   └── split_wipe_view.rs  # Split/Wipe viewport (MỚI)
│   │
│   ├── models/                 # Data models
│   │   ├── mod.rs
│   │   ├── media_item.rs       # MediaItem struct
│   │   ├── media_metadata.rs   # MediaMetadata struct
│   │   ├── app_settings.rs     # AppSettings struct
│   │   ├── compare_session.rs  # CompareSession struct
│   │   └── hotkey_binding.rs   # HotkeyBinding struct
│   │
│   ├── render/                 # OpenGL rendering
│   │   ├── mod.rs
│   │   ├── gl_video.rs         # OpenGL texture management cho video
│   │   ├── compositor.rs       # Compose A/B textures (overlay, split)
│   │   └── waveform_render.rs  # GL-based waveform rendering
│   │
│   └── utils/                  # Utilities
│       ├── mod.rs
│       ├── timecode.rs         # Timecode formatting/parsing
│       ├── error.rs            # Error types (thiserror)
│       └── platform.rs         # Windows-specific helpers
│
├── assets/
│   ├── app.ico                 # Application icon
│   └── favicon.png             # Favicon
│
├── tests/
│   ├── test_ffmpeg_service.rs  # Integration test ffmpeg
│   ├── test_playback_coord.rs  # Unit test coordinator logic
│   ├── test_hotkey_manager.rs  # Unit test hotkey
│   ├── test_settings.rs       # Unit test settings serialization
│   ├── test_timecode.rs       # Unit test timecode parsing
│   └── test_waveform.rs       # Integration test waveform
│
├── test_samples/               # Video test files (copy từ bản C#)
│   ├── sample_A_30fps.mp4
│   ├── sample_B_60fps.mp4
│   └── sample_C_noaudio.mkv
│
└── dist/                       # Build output cho distribution
    └── windows/
        ├── LumiePlayer.exe
        ├── libmpv-2.dll
        ├── ffmpeg.exe
        ├── ffprobe.exe
        ├── favicon.png
        └── app.ico
```

---

## 8. Thiết kế module chi tiết

### 8.1 `src/main.rs` — Entry Point

```rust
// Tương đương App.xaml.cs
fn main() -> eframe::Result<()> {
    // Setup tracing (thay thế Debug.WriteLine)
    tracing_subscriber::init();
    
    // Parse CLI args (hỗ trợ LumiePlayer.exe "fileA.mp4" "fileB.mp4")
    let args: Vec<String> = std::env::args().collect();
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("LumiePlayer")
            .with_icon(load_icon())
            .with_inner_size([1280.0, 800.0]),
        renderer: eframe::Renderer::Glow, // OpenGL backend
        ..Default::default()
    };
    
    eframe::run_native("LumiePlayer", options, Box::new(|cc| {
        Ok(Box::new(LumieApp::new(cc, args)))
    }))
}
```

### 8.2 `src/app.rs` — LumieApp

```rust
pub struct LumieApp {
    state: AppState,
    // Service handles
    mpv_a: MpvController,
    mpv_b: MpvController,
    coordinator: PlaybackCoordinator,
    ffmpeg: FfmpegService,
    waveform_svc: WaveformService,
    settings: SettingsService,
    hotkeys: HotkeyManager,
    // Channel receivers cho async events từ media thread
    event_rx: Receiver<MediaEvent>,
    // GL resources
    gl_renderer: Option<GlVideoRenderer>,
}

impl eframe::App for LumieApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // 1. Drain media events từ channel
        self.process_media_events();
        
        // 2. Process keyboard input
        self.handle_hotkeys(ctx);
        
        // 3. Render UI
        self.render_toolbar(ctx);
        self.render_video_viewport(ctx, frame);
        self.render_timeline(ctx);
        self.render_waveform(ctx);
        self.render_playlist(ctx);
        self.render_dialogs(ctx);
        
        // 4. Request repaint nếu đang play
        if self.state.playback.is_playing {
            ctx.request_repaint();
        }
    }
}
```

### 8.3 `src/services/mpv_controller.rs` — Thay thế MpvPlayer.cs

```rust
/// Quản lý một instance libmpv
/// Tương đương: Services/MpvPlayer.cs (517 dòng C#)
pub struct MpvController {
    handle: MpvHandle,  // libmpv-rs handle
    event_tx: Sender<MediaEvent>,
    // Cached state
    time_pos: Arc<AtomicF64>,
    duration: Arc<AtomicF64>,
    is_paused: Arc<AtomicBool>,
    fps: Arc<AtomicF64>,
    is_loaded: Arc<AtomicBool>,
    is_ended: Arc<AtomicBool>,
    // Viewport
    zoom_factor: f64,
    pan_x: f64,
    pan_y: f64,
    // File
    current_file: String,
}

pub enum MediaEvent {
    TimePosChanged(f64),
    DurationChanged(f64),
    PauseChanged(bool),
    FpsChanged(f64),
    FileLoaded,
    FileEnded,
    EofReached(bool),
}
```

**Ánh xạ method 1:1:**

| C# MpvPlayer | Rust MpvController | Ghi chú |
|---|---|---|
| `Initialize(IntPtr hwnd)` | `new(gl_context, event_tx)` | Dùng OpenGL thay D3D11 |
| `Load(string)` | `load(path: &Path)` | Path thay string |
| `Play()` | `play()` | |
| `Pause()` | `pause()` | |
| `TogglePause()` | `toggle_pause()` | |
| `Seek(double, bool)` | `seek(secs: f64, exact: bool)` | |
| `SeekRelative(double)` | `seek_relative(delta: f64)` | |
| `FrameStep()` | `frame_step()` | |
| `FrameBackStep()` | `frame_back_step()` | |
| `SetSpeed(double)` | `set_speed(speed: f64)` | |
| `SetVolume(double)` | `set_volume(vol: f64)` | |
| `SetMute(bool)` | `set_mute(mute: bool)` | |
| `SetLoopRange(double?, double?)` | `set_loop_range(start: Option<f64>, end: Option<f64>)` | |
| `AdjustZoom(double)` | `adjust_zoom(step: f64)` | |
| `SetPan(double, double)` | `set_pan(x: f64, y: f64)` | |
| `ResetZoom()` | `reset_zoom()` | |
| `Dispose()` | `impl Drop` | Rust RAII |

### 8.4 `src/services/playback_coord.rs` — Thay thế PlaybackCoordinator.cs

```rust
/// Điều phối 2 MpvController trên cùng timeline
/// Tương đương: Services/PlaybackCoordinator.cs (350 dòng C#)
pub struct PlaybackCoordinator {
    player_a: Arc<Mutex<MpvController>>,
    player_b: Arc<Mutex<MpvController>>,
    mode: ViewMode,
    audio_source: AudioSource,
    loop_mode: LoopMode,
    offset_seconds: f64,
    master_volume: f64,
    is_muted: bool,
    playback_speed: f64,
    loop_start: Option<f64>,
    loop_end: Option<f64>,
    // Sync timer (thay thế System.Threading.Timer)
    sync_running: Arc<AtomicBool>,
}
```

**Drift sync:** Thay thế `System.Threading.Timer` bằng dedicated sync thread:

```rust
fn start_sync_thread(/* ... */) -> JoinHandle<()> {
    std::thread::spawn(move || {
        while sync_running.load(Ordering::Relaxed) {
            // Check drift mỗi 250ms (giống C#)
            std::thread::sleep(Duration::from_millis(250));
            // ... drift correction logic (giữ nguyên từ C#)
        }
    })
}
```

### 8.5 `src/services/ffmpeg_service.rs` — Thay thế FfmpegService.cs

```rust
/// Gọi ffprobe/ffmpeg subprocess
/// Tương đương: Services/FfmpegService.cs (230 dòng C#)
pub struct FfmpegService {
    ffprobe_path: PathBuf,
    ffmpeg_path: PathBuf,
}

impl FfmpegService {
    /// Thay thế GetMetadataAsync
    pub async fn get_metadata(&self, path: &Path) -> Result<MediaMetadata> {
        let output = tokio::process::Command::new(&self.ffprobe_path)
            .args(["-v", "error", "-show_format", "-show_streams", "-of", "json"])
            .arg(path)
            .output()
            .await?;
        // Parse JSON giống logic C# hiện tại
        // ...
    }
    
    /// Thay thế ExtractAudioPeaksAsync
    pub async fn extract_audio_peaks(&self, path: &Path, sample_rate: u32) -> Result<Vec<f32>> {
        // Giống logic C#: pipe s16le, normalize, sqrt expansion
        // ...
    }
}
```

### 8.6 `src/render/gl_video.rs` — OpenGL Video Rendering

```rust
/// Render video texture từ libmpv vào egui viewport
/// ĐÂY LÀ PHẦN QUAN TRỌNG NHẤT CẦN PROTOTYPE
pub struct GlVideoRenderer {
    texture_a: GlTexture,
    texture_b: Option<GlTexture>,
    fbo_a: Framebuffer,
    fbo_b: Option<Framebuffer>,
    gl: Arc<glow::Context>,
}

impl GlVideoRenderer {
    /// Render frame mới từ libmpv Render API
    pub fn render_frame(&mut self, mpv_render_ctx: &MpvRenderContext, target: VideoTarget) {
        let (fbo, tex) = match target {
            VideoTarget::A => (&self.fbo_a, &self.texture_a),
            VideoTarget::B => {
                let fbo = self.fbo_b.as_ref().expect("FBO B not initialized");
                let tex = self.texture_b.as_ref().expect("Texture B not initialized");
                (fbo, tex)
            }
        };
        
        // 1. Bind FBO
        // 2. mpv_render_context_render() vào FBO
        // 3. egui paint callback hiển thị texture
    }
}
```

### 8.7 `src/ui/waveform_widget.rs` — Custom Waveform

```rust
/// Vẽ waveform đối xứng chuyên nghiệp
/// Tương đương: Views/WaveformControl.xaml.cs (~430 dòng C#)
pub fn render_waveform(ui: &mut egui::Ui, state: &WaveformState, playback: &PlaybackState) {
    let (response, painter) = ui.allocate_painter(
        egui::vec2(ui.available_width(), 60.0),
        egui::Sense::click_and_drag(),
    );
    
    let rect = response.rect;
    
    // 1. Vẽ background
    painter.rect_filled(rect, 0.0, Color32::from_rgb(24, 24, 27));
    
    // 2. Vẽ waveform bars (mirrored)
    let played_color = Color32::from_rgb(0x38, 0xBD, 0xF8);  // #38BDF8
    let unplayed_color = Color32::from_rgb(0x3F, 0x3F, 0x46); // #3F3F46
    
    for (i, &peak) in state.data.iter().enumerate() {
        let x = rect.left() + (i as f32 / state.data.len() as f32) * rect.width();
        let progress = playback.position / playback.duration;
        let color = if (i as f32 / state.data.len() as f32) < progress as f32 {
            played_color
        } else {
            unplayed_color
        };
        // Vẽ bar đối xứng qua trục giữa
        let half_height = peak * rect.height() / 2.0;
        let center_y = rect.center().y;
        painter.line_segment(
            [egui::pos2(x, center_y - half_height), egui::pos2(x, center_y + half_height)],
            egui::Stroke::new(1.0, color),
        );
    }
    
    // 3. Vẽ loop region (nếu có)
    // 4. Vẽ playhead + guide line
    // 5. Vẽ time ticks
    // 6. Handle click-to-seek
}
```

---

## 9. Lộ trình phát triển 4 Phase

### Phase 0: Prototype — Chứng minh khả thi (Ước lượng: 1–2 tuần)

> **Mục tiêu:** Render được 1 video từ libmpv vào egui viewport qua OpenGL.
> Đây là điểm rủi ro cao nhất cần giải quyết trước.

**Checklist:**
- [ ] Khởi tạo project Cargo workspace
- [ ] Tích hợp `eframe` + `glow` backend, hiện cửa sổ trống
- [ ] Tích hợp `libmpv-rs`, load và phát 1 video (audio only, `vo=null`)
- [ ] **Cốt lõi:** Dùng libmpv Render API + OpenGL FBO, render frame video vào texture
- [ ] Hiển thị texture video trong egui viewport qua `egui::PaintCallback`
- [ ] Test: resize cửa sổ ổn định, không crash/leak
- [ ] Test: render 2 video texture đồng thời (A + B)
- [ ] Đo hiệu năng: FPS, CPU/GPU usage trên Windows

**Tiêu chí pass/fail:**
- ✅ PASS: 2 video 1080p render mượt ≥30fps, resize không crash
- ❌ FAIL: Nếu không thể tích hợp OpenGL context giữa eframe và libmpv → đánh giá lại framework

**Deliverable:** Binary chạy được, render 2 video trong cùng cửa sổ

---

### Phase 1: Core Playback + UI Cơ bản (Ước lượng: 3–4 tuần)

> **Mục tiêu:** Ứng dụng phát video đơn với đầy đủ controls.

**Module cần hoàn thành:**

| Module | Tương đương C# | Trạng thái |
|---|---|---|
| `mpv_controller.rs` | `MpvPlayer.cs` | Port toàn bộ |
| `ffmpeg_service.rs` | `FfmpegService.cs` | Port toàn bộ |
| `settings_service.rs` | `SettingsService.cs` | Port toàn bộ |
| `app_state.rs` | `MainViewModel.cs` (phần state) | Viết mới |
| `toolbar.rs` | `MainWindow.xaml` toolbar | Viết mới |
| `video_viewport.rs` | `VideoPlayerControl.xaml.cs` | Viết mới |
| `timeline.rs` | `MainWindow.xaml` slider | Viết mới |
| `models/*` | `Models/*` | Port 1:1 |
| `timecode.rs` | `FormatTimecode()` logic | Port |
| `error.rs` | Exception handling | Viết mới |

**Checklist tính năng:**
- [ ] Play / Pause / Toggle
- [ ] Seek (click timeline slider)
- [ ] Tốc độ phát (UI control)
- [ ] Âm lượng + Mute
- [ ] Fullscreen toggle
- [ ] Frame step forward / backward
- [ ] Hiển thị timecode + frame count
- [ ] Jump to Timecode dialog
- [ ] Time / Frame display mode switch
- [ ] Metadata dialog (gọi ffprobe)
- [ ] CLI args: mở video từ command line
- [ ] Drag & drop file từ Explorer vào window
- [ ] Settings save/load (JSON)
- [ ] Crash logging (thay thế App.xaml.cs error handling)
- [ ] Application icon (app.ico, favicon.png)

**Deliverable:** LumiePlayer.exe phát được 1 video với controls đầy đủ

---

### Phase 2: Compare Mode + Waveform + Playlist (Ước lượng: 4–5 tuần)

> **Mục tiêu:** Port tất cả tính năng còn lại từ bản C#.

**Module cần hoàn thành:**

| Module | Tương đương C# | Trạng thái |
|---|---|---|
| `playback_coord.rs` | `PlaybackCoordinator.cs` | Port toàn bộ |
| `waveform_service.rs` | `WaveformService.cs` | Port toàn bộ |
| `hotkey_manager.rs` | `HotkeyManager.cs` | Port toàn bộ |
| `waveform_widget.rs` | `WaveformControl.xaml.cs` | Viết mới (egui custom paint) |
| `playlist_panel.rs` | `MainWindow.xaml` playlist | Viết mới |
| `compare_controls.rs` | Compare UI controls | Viết mới |
| `hotkey_dialog.rs` | `HotkeySettingsDialog.xaml.cs` | Viết mới |
| `metadata_dialog.rs` | `MetadataDialog.xaml.cs` | Viết mới |
| `compositor.rs` | Overlay blending | Viết mới |

**Checklist tính năng:**
- [ ] **Compare Mode:**
  - [ ] Side by Side layout (2 video cạnh nhau)
  - [ ] Overlay mode (opacity slider)
  - [ ] Quick A/B Flip (Tab key hold)
  - [ ] Offset Video B (±0.1s, ±0.01s, reset)
  - [ ] Audio routing (A / B / Mute)
  - [ ] Timeline sync + drift correction (250ms tick, 60ms threshold)
  - [ ] Save / Load compare session (JSON)
- [ ] **Waveform:**
  - [ ] Trích xuất PCM via ffmpeg subprocess
  - [ ] Vẽ mirrored waveform (played/unplayed colors)
  - [ ] Time ticks
  - [ ] Playhead + guide line
  - [ ] Click-to-seek
  - [ ] Cache (SHA256 hash, disk + memory)
  - [ ] Ẩn/hiện toggle
- [ ] **Playlist:**
  - [ ] Add files (dialog)
  - [ ] Drag & drop (từ Explorer + internal)
  - [ ] Remove / Clear
  - [ ] Double-click to play
  - [ ] Internal drag vào Video A / Video B
  - [ ] Save / Load playlist (JSON + M3U)
  - [ ] Khôi phục playlist lần cuối
- [ ] **A-B Loop:**
  - [ ] Set In / Out
  - [ ] Clear loop
  - [ ] Visual highlight trên waveform + timeline
  - [ ] Loop / Once mode
- [ ] **Hotkey:**
  - [ ] 22 hành động với phím tắt mặc định
  - [ ] Dialog cấu hình (record key, check conflict)
  - [ ] Reset to defaults
  - [ ] Save/load custom hotkeys
- [ ] **Zoom/Pan:**
  - [ ] Scroll wheel zoom (0.25x – 5.0x)
  - [ ] Middle-click drag pan
  - [ ] Reset to Fit button

**Deliverable:** Ứng dụng với đầy đủ tính năng tương đương bản C#

---

### Phase 3: Tính năng mới + Polish (Ước lượng: 2–3 tuần)

> **Mục tiêu:** Bổ sung Split/Wipe, Linked Zoom/Pan, và polish toàn bộ.

**Module cần hoàn thành:**

| Module | Trạng thái |
|---|---|
| `split_wipe.rs` (state) | Viết mới |
| `split_wipe_view.rs` (UI) | Viết mới |
| `viewport.rs` (linked zoom) | Mở rộng |
| `compositor.rs` (scissor/stencil) | Mở rộng |

**Checklist tính năng:**
- [ ] **Split/Wipe Mode:**
  - [ ] Vertical split (A trái, B phải)
  - [ ] Horizontal split (A trên, B dưới)
  - [ ] Draggable divider
  - [ ] Keyboard shortcut toggle
- [ ] **Linked Zoom/Pan:**
  - [ ] Zoom liên kết A ↔ B
  - [ ] Pan liên kết A ↔ B
  - [ ] Toggle linked/independent
- [ ] **Polish:**
  - [ ] UI theming (dark mode nhất quán)
  - [ ] Tooltips cho mọi control
  - [ ] Status bar messages
  - [ ] Performance profiling + optimization
  - [ ] Memory leak check (libmpv, OpenGL resources)
  - [ ] Edge case testing (file không tồn tại, file hỏng, video không có audio, etc.)
  - [ ] Windows 10 compatibility testing
  - [ ] High-DPI scaling

**Deliverable:** LumiePlayer Rust v1.0 — sẵn sàng phân phối

---

## 10. Chiến lược Testing

### 10.1 Unit Tests

| Test file | Module test | Nội dung |
|---|---|---|
| `test_timecode.rs` | `utils/timecode.rs` | Format/parse timecode, frame↔time conversion |
| `test_hotkey_manager.rs` | `services/hotkey_manager.rs` | Match action, serialize/deserialize chord, conflict detection |
| `test_settings.rs` | `services/settings_service.rs` | Save/load JSON, default values, migration |
| `test_playback_coord.rs` | `services/playback_coord.rs` | Loop logic, offset calculation, audio routing rules |
| `test_models.rs` | `models/*` | Serialization round-trip cho tất cả model structs |

### 10.2 Integration Tests

| Test file | Nội dung | Yêu cầu |
|---|---|---|
| `test_ffmpeg_service.rs` | Gọi ffprobe/ffmpeg thật, parse metadata/waveform | ffmpeg binary có mặt |
| `test_waveform.rs` | Trích xuất + cache waveform từ sample files | test_samples/*.mp4 |
| `test_mpv_basic.rs` | Load file, seek, query properties qua libmpv | libmpv DLL có mặt |

### 10.3 Manual Test Checklist

Dùng các file test sample có sẵn:
- `sample_A_30fps.mp4` — Video 30fps có audio
- `sample_B_60fps.mp4` — Video 60fps có audio
- `sample_C_noaudio.mkv` — Video MKV không có audio

---

## 11. Rủi ro và phương án giảm thiểu

| # | Rủi ro | Mức độ | Phương án giảm thiểu |
|---|---|---|---|
| R1 | OpenGL context sharing giữa eframe và libmpv Render API không tương thích | **Cao** | Phase 0 prototype giải quyết trước. Fallback: dùng shared memory/texture copy |
| R2 | libmpv-rs crate không hỗ trợ Render API | Trung bình | Viết FFI binding trong `crates/mpv-ffi/` |
| R3 | Hardware decoding cần texture copy (không zero-copy) | Trung bình | Chấp nhận 1 lần copy per frame, đo benchmark |
| R4 | egui immediate-mode gây CPU spike khi timeline dài / playlist lớn | Trung bình | Implement virtual scrolling, chỉ repaint khi thay đổi |
| R5 | Drift sync 2 video không đủ chính xác | Thấp | Giữ logic 250ms tick + 60ms threshold như C#, fine-tune nếu cần |
| R6 | Windows DPI scaling làm vỡ layout | Thấp | eframe hỗ trợ DPI-aware, test trên nhiều scale factor |
| R7 | libmpv DLL version mismatch | Thấp | Pin version, đóng gói DLL cùng app |

---

## 12. Phân phối & Đóng gói

### 12.1 Portable ZIP Structure

```
LumiePlayer-v1.0-win-x64.zip
├── LumiePlayer.exe          # Main binary (Rust compiled, ~5-10MB)
├── libmpv-2.dll             # libmpv runtime (~40MB)
├── ffmpeg.exe               # FFmpeg static (~90MB)
├── ffprobe.exe              # FFprobe static (~90MB)
├── favicon.png              # App icon
├── app.ico                  # Windows icon
└── runtimes/                # (nếu cần thêm DLL cho mpv)
    └── d3dcompiler_47.dll
```

### 12.2 Build script

```powershell
# build_release.ps1
cargo build --release --target x86_64-pc-windows-msvc
mkdir -Force dist\windows
Copy-Item target\x86_64-pc-windows-msvc\release\lumie_player.exe dist\windows\LumiePlayer.exe
Copy-Item bin\publish\libmpv-2.dll dist\windows\
Copy-Item bin\publish\ffmpeg.exe dist\windows\
Copy-Item bin\publish\ffprobe.exe dist\windows\
Copy-Item assets\* dist\windows\
Compress-Archive -Path dist\windows\* -DestinationPath dist\LumiePlayer-v1.0-win-x64.zip
```

---

## 13. Phụ lục: Ánh xạ file C# → module Rust

| File C# | Module Rust | Ghi chú |
|---|---|---|
| `App.xaml.cs` | `main.rs` | Entry point + error setup |
| `MainWindow.xaml` + `.cs` | `app.rs` + `ui/toolbar.rs` + `ui/timeline.rs` | Layout + event handling |
| `ViewModels/MainViewModel.cs` | `state/app_state.rs` + `state/playback.rs` + `state/compare.rs` | Tách state thành nhiều struct |
| `ViewModels/RelayCommand.cs` | *(Không cần)* | egui dùng closure trực tiếp |
| `ViewModels/ViewModelBase.cs` | *(Không cần)* | Không có INotifyPropertyChanged |
| `Services/MpvPlayer.cs` | `services/mpv_controller.rs` | FFI wrapper |
| `Services/PlaybackCoordinator.cs` | `services/playback_coord.rs` | Sync logic |
| `Services/FfmpegService.cs` | `services/ffmpeg_service.rs` | Subprocess |
| `Services/WaveformService.cs` | `services/waveform_service.rs` | Cache + extraction |
| `Services/HotkeyManager.cs` | `services/hotkey_manager.rs` | Key binding |
| `Services/SettingsService.cs` | `services/settings_service.rs` | JSON persistence |
| `Models/MediaMetadata.cs` | `models/media_metadata.rs` | Struct + serde |
| `Models/MediaItem.cs` | `models/media_item.rs` | Struct + serde |
| `Models/AppSettings.cs` | `models/app_settings.rs` | Struct + serde |
| `Models/CompareSession.cs` | `models/compare_session.rs` | Struct + serde |
| `Models/HotkeyBinding.cs` | `models/hotkey_binding.rs` | Struct |
| `Views/VideoPlayerControl.xaml.cs` | `ui/video_viewport.rs` + `render/gl_video.rs` | Custom render |
| `Views/WaveformControl.xaml.cs` | `ui/waveform_widget.rs` | Custom paint |
| `Views/HotkeySettingsDialog.xaml.cs` | `ui/hotkey_dialog.rs` | egui Window |
| `Views/MetadataDialog.xaml.cs` | `ui/metadata_dialog.rs` | egui Window |
| `Views/TimecodeJumpDialog.xaml.cs` | `ui/timecode_dialog.rs` | egui Window |
| `Converters/BooleanToVisibilityConverter.cs` | *(Không cần)* | egui dùng `if` trực tiếp |
| *(Không có)* | `ui/split_wipe_view.rs` | **MỚI** |
| *(Không có)* | `state/split_wipe.rs` | **MỚI** |
| *(Không có)* | `state/viewport.rs` (linked zoom) | **MỚI** |
| *(Không có)* | `render/compositor.rs` | **MỚI** |

---

> [!IMPORTANT]
> **Phase 0 (Prototype)** là giai đoạn quyết định sống còn của dự án.
> Nếu không thể tích hợp OpenGL context giữa eframe và libmpv Render API,
> cần đánh giá lại toàn bộ chiến lược (framework khác hoặc approach khác).
> **Không được bỏ qua Phase 0.**

---

*Kế hoạch này được tạo dựa trên:*
- *Phân tích toàn bộ codebase C#/WPF hiện tại (~3,500+ dòng code nghiệp vụ)*
- *master_plan.md (kế hoạch gốc)*
- *Phỏng vấn thiết kế 7 câu hỏi với người dùng*
