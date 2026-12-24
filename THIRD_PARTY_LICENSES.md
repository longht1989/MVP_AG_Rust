# Danh mục Giấy phép Mã nguồn mở bên thứ ba (Third-Party Open Source Licenses)

Ứng dụng **LumiePlayer** được cấp phép theo [GPL-3.0-or-later](LICENSE).
Phần mềm này có sử dụng một số thư viện, khung làm việc và công cụ mã nguồn mở (Open Source Software - OSS) tuân thủ theo các điều khoản giấy phép tương ứng dưới đây.

---

## 1. Bảng tổng hợp Thư viện & Giấy phép Sử dụng

| STT | Thành phần / Thư viện | Phiên bản | Giấy phép (SPDX) | Mục đích sử dụng | Trang chủ / Mã nguồn |
|:---:|---|:---:|:---:|---|---|
| **1** | **libmpv** (`libmpv-2.dll`) | `v0.36.0-226-g998c3a16` | Cấu hình GPL mặc định của mpv. Chưa xác minh phiên bản GPL áp dụng cho toàn bộ DLL. | Nhân phát video giải mã phần cứng D3D11 | [mpv.io](https://mpv.io) / [GitHub](https://github.com/mpv-player/mpv) |
| **2** | **FFmpeg & ffprobe** | `N-118315-g4f3c9f2f03-20250116` | [GPL-3.0-or-later](https://spdx.org/licenses/GPL-3.0-or-later.html) | Công cụ CLI trích xuất waveform và metadata ngầm | [ffmpeg.org](https://ffmpeg.org) / [Git](https://git.ffmpeg.org/ffmpeg.git) |
| **3** | **libmpv-sys** | 3.1.0 | [LGPL-2.1](https://spdx.org/licenses/LGPL-2.1.html) | Rust FFI bindings kết nối C API của `libmpv` | [crates.io](https://crates.io/crates/libmpv-sys) |
| **4** | **egui** | 0.31.1 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Thư viện dựng giao diện tức thì (Immediate GUI) | [GitHub](https://github.com/emilk/egui) |
| **5** | **eframe** | 0.31.1 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Khung cửa sổ native & vòng lặp sự kiện cho egui | [GitHub](https://github.com/emilk/egui/tree/master/crates/eframe) |
| **6** | **egui_glow** | 0.31.1 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Trình kết xuất Glow / OpenGL cho egui | [GitHub](https://github.com/emilk/egui/tree/master/crates/egui_glow) |
| **7** | **glow** | 0.16.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) OR [Zlib](https://spdx.org/licenses/Zlib.html) | Giao tiếp đồ họa OpenGL siêu nhẹ | [GitHub](https://github.com/grovesNL/glow) |
| **8** | **tokio** | 1.54.1 | [MIT](https://spdx.org/licenses/MIT.html) | Runtime bất đồng bộ chạy tác vụ ngầm đa luồng | [tokio.rs](https://tokio.rs) / [GitHub](https://github.com/tokio-rs/tokio) |
| **9** | **serde** | 1.0.229 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Khung tuần tự hóa dữ liệu | [serde.rs](https://serde.rs) / [GitHub](https://github.com/serde-rs/serde) |
| **10** | **serde_json** | 1.0.154 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Đọc và ghi tệp cấu hình JSON | [GitHub](https://github.com/serde-rs/json) |
| **11** | **rfd** | 0.15.4 | [MIT](https://spdx.org/licenses/MIT.html) | Hộp thoại mở tệp Windows Native File Dialog | [GitHub](https://github.com/PolyMeilex/rfd) |
| **12** | **image** | 0.25.10 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Nạp và xử lý biểu tượng ứng dụng (favicon.png) | [GitHub](https://github.com/image-rs/image) |
| **13** | **windows-sys** | 0.59.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Win32 API bindings (quản lý HWND, GDI, Clips, SEH Crash Diagnostics, HDR display detection) | [GitHub](https://github.com/microsoft/windows-rs) |
| **14** | **directories** | 6.0.0 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Xác định đường dẫn thư mục AppData chuẩn | [GitHub](https://github.com/dirs-dev/directories-rs) |
| **15** | **tracing** & **tracing-subscriber** | 0.1 / 0.3 | [MIT](https://spdx.org/licenses/MIT.html) | Ghi log chẩn đoán và debug | [GitHub](https://github.com/tokio-rs/tracing) |
| **16** | **thiserror** | 2.0.21 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Định nghĩa cấu trúc lỗi chuẩn trong Rust | [GitHub](https://github.com/dtolnay/thiserror) |
| **17** | **crossbeam-channel** | 0.5.17 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Giao tiếp kênh đa luồng đồng bộ | [GitHub](https://github.com/crossbeam-rs/crossbeam) |
| **18** | **sha2** | 0.10.9 | [MIT](https://spdx.org/licenses/MIT.html) OR [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Tính toán mã băm SHA256 cho bộ nhớ đệm Waveform | [RustCrypto](https://github.com/RustCrypto/hashes) |
| **19** | **Google Fonts - Roboto** (`Roboto-Regular.ttf`, `Roboto-Medium.ttf`) | 2.001047 (2015) | [Apache-2.0](https://spdx.org/licenses/Apache-2.0.html) | Bộ phông chữ chuẩn hiển thị tiếng Việt & typography UI | [Google Fonts](https://fonts.google.com/specimen/Roboto) / [GitHub](https://github.com/googlefonts/roboto) |

---

## 2. Ghi chú Tuân thủ Giấy phép (License Compliance Notes)

### 2.1. Đối với các thư viện theo giấy phép Permissive (MIT / Apache 2.0 / Zlib)
- Các thư viện như `egui`, `tokio`, `serde`, `rfd`, `image`, v.v... được phát hành theo giấy phép thân thiện (Permissive Licenses).
- Được phép nhúng, biên dịch tĩnh hoặc liên kết vào ứng dụng nội bộ mà không áp đặt nghĩa vụ công khai mã nguồn của ứng dụng.

### 2.2. Đối với nhân `libmpv` (LGPL-2.1 / GPL-2.0+)
- Ứng dụng liên kết động (Dynamic Linking) với `libmpv-2.dll` thông qua Win32 C FFI binding (`libmpv-sys`).
- DLL báo phiên bản `v0.36.0-226-g998c3a16` và FFmpeg tích hợp `N-111869-g7aa71ab5c`. Cấu hình Meson báo `-Dlibmpv=true` và `-Dprefer_static=True`, đồng thời không có `-Dgpl=false`. DLL rời chỉ xác nhận cách liên kết. Hồ sơ phát hành cần xác định giấy phép của cả DLL, nguồn và cấu hình build tương ứng, gồm các thư viện được liên kết. [Giấy phép mpv](https://github.com/mpv-player/mpv/blob/master/Copyright)
- Bản văn giấy phép của crate Rust được lưu riêng tại [libmpv-sys 3.1.0](licenses/libmpv-sys-3.1.0.txt).

### 2.3. Đối với công cụ `FFmpeg` / `ffprobe` (GPL-3.0)
- [Hồ sơ runtime Windows x64 e45230e](docs/RUNTIME-e45230e.md) ghi lại hai phiên bản FFmpeg, phiên bản mpv, SHA-256 và cấu hình build. Hồ sơ này chưa bao gồm toàn bộ nguồn phụ thuộc.
- `ffmpeg.exe` và `ffprobe.exe` được giữ dưới dạng các chương trình thực thi độc lập (Standalone Executables).
- LumiePlayer không liên kết trực tiếp (no static/dynamic linking) vào mã nguồn của FFmpeg, mà chỉ gọi thông qua tiến trình con của hệ điều hành (`tokio::process::Command` CLI Subprocess) thông qua đường ống xuất nhập chuẩn (stdio pipe).
- Hai tệp thực thi báo `--enable-gpl --enable-version3` và bản build FFmpeg báo giấy phép GPL phiên bản 3 trở lên. Khi phân phối chính hai tệp này, cần có bản văn GPL và quyền truy cập mã nguồn tương ứng của bản build, gồm các thư viện liên kết và phần cấu hình, patch, script cần để dựng bản nhị phân. Liên kết tới trang chủ hoặc kho mã nguồn chung chưa xác định được bản build tương ứng. [Hướng dẫn FFmpeg](https://ffmpeg.org/legal.html) · [GPLv3, mục 6](https://opensource.org/license/gpl-3.0)

### 2.4. Đối với Google Fonts - Roboto (Apache-2.0)
- Hai tệp Roboto nhúng ghi bản quyền © 2015 Google Inc. trong metadata và chỉ định [Apache License 2.0](licenses/Apache-2.0.txt).
- Phông chữ được nhúng trực tiếp (`include_bytes!`) vào mã nhị phân ứng dụng, đảm bảo hiển thị hoàn chỉnh toàn bộ bảng mã Unicode tiếng Việt (Latin Extended-A và Latin Extended Additional) mà không cần cài đặt thêm font trên hệ điều hành của người dùng.


### 2.5. Các thành phần gián tiếp trong bản Windows
- Danh mục trên liệt kê các thành phần chính. Đồ thị phụ thuộc Windows x64 còn có `option-ext 0.2.0` (MPL-2.0) và `epaint_default_fonts 0.31.1` (MIT hoặc Apache-2.0 cho crate, cùng OFL-1.1 và Ubuntu Font Licence cho các font đi kèm).
- Trước khi phát hành công khai, cần chốt các thành phần thực tế có trong bản release, tập hợp bản văn giấy phép và thông báo bản quyền tương ứng, đồng thời đáp ứng điều khoản về mã nguồn cho thành phần áp dụng. Hai Roboto 2.001047 (2015) nhúng trong app tự khai báo Apache-2.0 trong metadata.

### 2.6. Đối chiếu runtime Windows hiện có

| Tệp | SHA-256 | Commit nguồn xác định từ binary |
|---|---|---|
| `libmpv-2.dll` | `4b80821480990e6bb996ca3771f22228c14f9eb664dcf26487a26bdcc843c959` | [mpv 998c3a16](https://github.com/mpv-player/mpv/tree/998c3a163c94748ab413fd01dc77461c7adfc5d7) và [FFmpeg tích hợp 7aa71ab5c](https://github.com/FFmpeg/FFmpeg/tree/7aa71ab5c) |
| `ffmpeg.exe` | `9828120ae3579a3741bd550bc9ceeae06d1ebee26a52b7d7dc2ecf278e4f26e5e` | [FFmpeg 4f3c9f2f03](https://github.com/FFmpeg/FFmpeg/tree/4f3c9f2f03378a08692a26532bc3146414717f8c) |
| `ffprobe.exe` | `0e4f0e7e434b5baddf28fb8fe30e43606eae5d1dbb3f6c695aef578cc697` | [FFmpeg 4f3c9f2f03](https://github.com/FFmpeg/FFmpeg/tree/4f3c9f2f03378a08692a26532bc3146414717f8c) |

Các commit trên xác định được mã nguồn upstream của mpv và FFmpeg. Gói runtime hiện chưa có các bản nguồn đã khóa phiên bản của những thư viện liên kết, patch của nhà dựng bản và toàn bộ script dựng tương ứng. Cần bổ sung các đầu vào này hoặc dựng bộ runtime thay thế có hồ sơ nguồn đầy đủ trước khi đưa ZIP lên bản phát hành.

---

*Tài liệu này ghi nhận các phụ thuộc và giấy phép của bản Windows.*
