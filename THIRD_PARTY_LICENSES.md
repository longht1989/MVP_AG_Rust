# Danh mục Giấy phép Mã nguồn mở bên thứ ba (Third-Party Open Source Licenses)

Ứng dụng **LumiePlayer** được phát triển cho mục đích **lưu hành nội bộ** (Proprietary & Confidential - Internal Use Only). 
Phần mềm này có sử dụng một số thư viện, khung làm việc và công cụ mã nguồn mở (Open Source Software - OSS) tuân thủ theo các điều khoản giấy phép tương ứng dưới đây.

---

## 1. Bảng tổng hợp Thư viện & Giấy phép Sử dụng

| STT | Thành phần / Thư viện | Phiên bản | Giấy phép (SPDX) | Mục đích sử dụng | Trang chủ / Mã nguồn |
|:---:|---|:---:|:---:|---|---|
| **1** | **libmpv** (`libmpv-2.dll`) | 0.38+ | [LGPL-2.1-or-later](https://spdx.org/licenses/LGPL-2.1-or-later.html) / [GPL-2.0-or-later](https://spdx.org/licenses/GPL-2.0-or-later.html) | Nhân phát video giải mã phần cứng D3D11 | [mpv.io](https://mpv.io) / [GitHub](https://github.com/mpv-player/mpv) |
| **2** | **FFmpeg & ffprobe** | 7.1 (2025) | [GPL-3.0-or-later](https://spdx.org/licenses/GPL-3.0-or-later.html) | Công cụ CLI trích xuất waveform và metadata ngầm | [ffmpeg.org](https://ffmpeg.org) / [Git](https://git.ffmpeg.org/ffmpeg.git) |
| **3** | **libmpv-sys** | 3.1.0 | [LGPL-2.1](https://spdx.org/licenses/LGPL-2.1.html) | Rust FFI bindings kết nối C API của `libmpv` | [crates.io](https://crates.io/crates/libmpv-sys) |
| **4** | **egui** | 0.31.1 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Thư viện dựng giao diện tức thì (Immediate GUI) | [GitHub](https://github.com/emilk/egui) |
| **5** | **eframe** | 0.31.1 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Khung cửa sổ native & vòng lặp sự kiện cho egui | [GitHub](https://github.com/emilk/egui/tree/master/crates/eframe) |
| **6** | **egui_glow** | 0.31.1 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Trình kết xuất Glow / OpenGL cho egui | [GitHub](https://github.com/emilk/egui/tree/master/crates/egui_glow) |
| **7** | **glow** | 0.16.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) OR [Zlib](https://spdx.org/licenses/Zlib.html) | Giao tiếp đồ họa OpenGL siêu nhẹ | [GitHub](https://github.com/grovesNL/glow) |
| **8** | **tokio** | 1.54.1 | [MIT](https://spdx.org/licenses/MIT.html) | Runtime bất đồng bộ chạy tác vụ ngầm đa luồng | [tokio.rs](https://tokio.rs) / [GitHub](https://github.com/tokio-rs/tokio) |
| **9** | **serde** | 1.0.195 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Khung tuần tự hóa dữ liệu | [serde.rs](https://serde.rs) / [GitHub](https://github.com/serde-rs/serde) |
| **10** | **serde_json** | 1.0.111 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Đọc và ghi tệp cấu hình JSON | [GitHub](https://github.com/serde-rs/json) |
| **11** | **rfd** | 0.15.4 | [MIT](https://spdx.org/licenses/MIT.html) | Hộp thoại mở tệp Windows Native File Dialog | [GitHub](https://github.com/PolyMeilex/rfd) |
| **12** | **image** | 0.25.10 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Nạp và xử lý biểu tượng ứng dụng (favicon.png) | [GitHub](https://github.com/image-rs/image) |
| **13** | **windows-sys** | 0.59.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Win32 API bindings (quản lý HWND, GDI, Clips, SEH Crash Diagnostics) | [GitHub](https://github.com/microsoft/windows-rs) |
| **14** | **directories** | 6.0.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Xác định đường dẫn thư mục AppData chuẩn | [GitHub](https://github.com/dirs-dev/directories-rs) |
| **15** | **tracing** & **tracing-subscriber** | 0.1 / 0.3 | [MIT](https://spdx.org/licenses/MIT.html) | Ghi log chẩn đoán và debug | [GitHub](https://github.com/tokio-rs/tracing) |
| **16** | **thiserror** | 2.0.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Định nghĩa cấu trúc lỗi chuẩn trong Rust | [GitHub](https://github.com/dtolnay/thiserror) |
| **17** | **crossbeam-channel** | 0.5.17 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Giao tiếp kênh đa luồng đồng bộ | [GitHub](https://github.com/crossbeam-rs/crossbeam) |
| **18** | **sha2** | 0.10.9 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Tính toán mã băm SHA256 cho bộ nhớ đệm Waveform | [RustCrypto](https://github.com/RustCrypto/hashes) |
| **19** | **Google Fonts - Roboto** (`Roboto-Regular.ttf`, `Roboto-Medium.ttf`) | 3.0+ | [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Bộ phông chữ chuẩn hiển thị tiếng Việt & typography UI | [Google Fonts](https://fonts.google.com/specimen/Roboto) / [GitHub](https://github.com/googlefonts/roboto) |

---

## 2. Ghi chú Tuân thủ Giấy phép (License Compliance Notes)

### 2.1. Đối với các thư viện theo giấy phép Permissive (MIT / Apache 2.0 / Zlib)
- Các thư viện như `egui`, `tokio`, `serde`, `rfd`, `image`, v.v... được phát hành theo giấy phép thân thiện (Permissive Licenses).
- Được phép nhúng, biên dịch tĩnh hoặc liên kết vào ứng dụng nội bộ mà không áp đặt nghĩa vụ công khai mã nguồn của ứng dụng.

### 2.2. Đối với nhân `libmpv` (LGPL-2.1 / GPL-2.0+)
- Ứng dụng liên kết động (Dynamic Linking) với `libmpv-2.dll` thông qua Win32 C FFI binding (`libmpv-sys`).
- Thư viện `libmpv-2.dll` được đặt độc lập và người dùng hoàn toàn có thể cập nhật hoặc thay thế tệp DLL này mà không cần biên dịch lại mã nguồn của LumiePlayer, hoàn toàn tuân thủ điều khoản của giấy phép LGPL.

### 2.3. Đối với công cụ `FFmpeg` / `ffprobe` (GPL-3.0)
- `ffmpeg.exe` và `ffprobe.exe` được giữ dưới dạng các chương trình thực thi độc lập (Standalone Executables).
- LumiePlayer không liên kết trực tiếp (no static/dynamic linking) vào mã nguồn của FFmpeg, mà chỉ gọi thông qua tiến trình con của hệ điều hành (`tokio::process::Command` CLI Subprocess) thông qua đường ống xuất nhập chuẩn (stdio pipe).
- Cơ chế gọi tiến trình độc lập này tuân thủ đầy đủ nguyên tắc ranh giới tiến trình (Process Boundary) theo quy định của Giấy phép Công cộng GNU (GPL).

### 2.4. Đối với Google Fonts - Roboto (Apache-2.0)
- Bộ phông chữ Roboto được phát triển bởi Google LLC và Christian Robertson, cấp phép theo [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0).
- Phông chữ được nhúng trực tiếp (`include_bytes!`) vào mã nhị phân ứng dụng, đảm bảo hiển thị hoàn chỉnh toàn bộ bảng mã Unicode tiếng Việt (Latin Extended-A và Latin Extended Additional) mà không cần cài đặt thêm font trên hệ điều hành của người dùng.


---

*Tài liệu này được biên soạn và cập nhật tự động phục vụ quản trị bản quyền nội bộ.*
