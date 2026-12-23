# Benchmark GPU P0 và P1 trên Windows

## Cách chạy lại

Chạy trong thư mục `lumie-player` bằng PowerShell 7 trên desktop Windows có GPU counters tên tiếng Anh. Dùng file cục bộ dài ít nhất 10 giây. Đóng các tác vụ tải nặng, giữ nguyên kích thước cửa sổ, tránh che hoặc thu nhỏ cửa sổ trong khi đo. Không tương tác với player cho đến khi cửa sổ tự đóng.

```powershell
cargo build --release
# Tạo lại mẫu HEVC thử nghiệm trên máy có HEVC NVENC
../dist/windows/ffmpeg.exe -v error -n -f lavfi -i "testsrc2=size=3840x2160:rate=60:duration=10" -c:v hevc_nvenc -profile:v main10 -pix_fmt p010le -b:v 40M target/bench4k.mp4
./gpu-bench.ps1 -Video target/bench4k.mp4 -Runs 3
./gpu-bench.ps1 -Video target/bench4k.mp4 -VideoB ../test_samples/sample_B_60fps.mp4 -Runs 1
./gpu-bench.ps1 -Video target/bench4k.mp4 -VideoB ../test_samples/sample_B_60fps.mp4 -Split -Runs 1 -Modes auto-safe,zero
```

- Script thiết lập biến môi trường riêng cho process con. Chỉ khi `LUMIE_GPU_LOG` trỏ đến file mới thì chế độ đo mới hoạt động. Trong chế độ này, player tắt audio playback và tự đóng sau khi đo. Các tác vụ metadata và waveform của ứng dụng vẫn chạy bình thường.
- `LUMIE_GPU_MODE` chọn decoder cho cả A và B. Chế độ `zero` yêu cầu `hwdec=d3d11va` và `d3d11va-zero-copy=yes`. Tùy chọn được đọc lại từ mpv. Việc driver thực sự không sao chép dữ liệu cần kiểm tra độc lập.
- Dữ liệu nằm trong thư mục `target/gpu-*` mới của từng đợt. JSONL ghi từng player, CSV counters ghi cả process. Chạy `./gpu-report.ps1 -Folder <thư-mục-kết-quả>` để tổng hợp lại. Đối chiếu decoder thực tế, tốc độ phát, số mẫu và fallback trước khi so sánh.
- Có thể truyền `-PresentMon` kèm đường dẫn executable hỗ trợ cú pháp CLI PresentMon 1.8.0. Nếu ETW bị từ chối, xem file .err. Không dùng số dropped frames của mpv để suy ra p95 thời gian trình chiếu.

## Điều kiện đo

- Windows 10 build 19045, 24 logical processors, NVIDIA GeForce RTX 3090, driver 617.42. mpv báo 144,001 Hz. Chưa xác nhận trạng thái HDR và power plan.
- Bản release SHA-256 `880E5B376297D989E583964985C1F88FA91076449A1D095EA737B3DD6A084A03`. libmpv báo `v0.36.0-226-g998c3a16`, FFmpeg liên kết `N-111869-g7aa71ab5c`.
- Mẫu A là testsrc2 HEVC Main10 3840 × 2160 60 fps, mẫu B là H.264 1920 × 1080 60 fps. Nguồn 4K được thu nhỏ khi phát. OSD của mpv trong Single báo 968 × 577.
- Mỗi lượt khởi động process mới. Ghi 9 mốc mpv cách nhau khoảng 1 giây, bắt đầu khi các player đã phát tới ít nhất 0,2 giây. Drop là chênh lệch giữa mốc cuối và đầu, bỏ qua startup. Tốc độ phát bằng thời lượng media tiến được chia cho thời gian thực.
- CPU tính bằng chênh lệch tổng giây CPU của process chia cho giây thực giữa hai mẫu counters đầu và cuối. Giá trị 1 tương ứng tải trung bình của một logical processor. Các cột GPU là trung bình tổng utilization theo loại engine của PID, RAM là working set, VRAM là dedicated usage. Cửa sổ đo counters ngắn hơn khoảng đo mpv. Các chỉ số không bao gồm CPU của subprocess FFmpeg.
- Thay đổi thứ tự chạy giữa các vòng. Không dùng đợt chạy thử có build và test đồng thời. PresentMon 1.8.0 báo access denied khi tạo phiên ETW ở đợt thử. Không có dữ liệu presentation hoặc p95. Chưa kiểm tra trực quan mép ảnh khi zero-copy, độ chính xác khi seek và đồng bộ A/B ở cấp frame.

## Single — HEVC Main10 4K60

Trung vị của ba lượt cho mỗi chế độ, mỗi lượt có 7 mẫu counters. Cột drop cộng chênh lệch `frame-drop-count` của ba lượt. `decoder-frame-drop-count` không tăng trong các lượt này. Xem [kết quả từng lượt](gpu-single.csv).

| Chế độ | CPU trung vị (min–max) | Video Decode % | GPU 3D % | RAM MiB | VRAM MiB | Drop |
|---|---:|---:|---:|---:|---:|---:|
| auto-safe | 1,01 (0,99–1,01) | 26,76 | 20,04 | 239 | 625 | 0 |
| d3d11va | 0,99 (0,98–1,03) | 29,59 | 20,41 | 241 | 625 | 0 |
| d3d11va + zero-copy | 0,99 (0,99–1,04) | 31,72 | 20,29 | 240 | 601 | 0 |
| d3d11va-copy | 1,57 (1,56–1,58) | 21,55 | 36,17 | 421 | 589 | 0 |
| no | 2,56 (2,48–2,62) | 0 | 22,20 | 1046 | 64 | 1 |

Giữ `auto-safe`. Cả ba lượt đều chọn `d3d11va` với surface D3D11/P010. CPU của chế độ ép D3D11VA nằm trong vùng dao động tương tự. Zero-copy tiết kiệm khoảng 24 MiB VRAM trung vị nhưng chưa thể hiện lợi ích rõ về CPU hay drop. Chế độ copy về RAM tăng tải CPU, 3D và RAM so với auto-safe. Không dùng riêng tỷ lệ Video Decode để xếp hạng vì xung GPU và mức điện năng chưa được cố định.

## Dual Video

Mỗi cấu hình dưới đây chỉ đo một lượt. Cột drop là mức tăng bộ đếm frame-drop-count của A và B trong khoảng đo.

| Layout và nguồn | Chế độ | CPU | GPU 3D % | VRAM MiB | Drop A/B |
|---|---|---:|---:|---:|---:|
| Side-by-Side HEVC + H.264 | auto-safe | 1,085 | 22,92 | 715 | 0/0 |
| Side-by-Side HEVC + H.264 | d3d11va | 1,074 | 24,37 | 715 | 0/0 |
| Side-by-Side HEVC + H.264 | zero | 1,059 | 17,73 | 688 | 0/0 |
| Side-by-Side HEVC + H.264 | d3d11va-copy | 1,758 | 37,67 | 683 | 0/0 |
| Side-by-Side HEVC + H.264 | no | 2,203 | 24,24 | 83 | 3/2 |
| Split/Wipe HEVC + H.264 | auto-safe | 1,053 | 22,40 | 718 | 0/0 |
| Split/Wipe HEVC + H.264 | zero | 1,033 | 18,00 | 691 | 0/0 |
| Side-by-Side AV1 + VP9 | auto-safe | 1,023 | 18,35 | 159 | 0/0 |
| Side-by-Side AV1 + VP9 | d3d11va | 1,022 | 16,01 | 159 | 0/0 |
| Side-by-Side AV1 + VP9 | zero | 0,999 | 15,73 | 153 | 0/0 |

Cả hai player dùng D3D11VA khi chọn auto-safe trên các mẫu đã đo. Zero-copy có tải GPU 3D thấp hơn ở các lượt Dual này. Cần đo lặp và kiểm tra artifact trước khi cân nhắc thay đổi. Chưa thử GPU khác hoặc các profile không hỗ trợ hardware decode. Dữ liệu chi tiết nằm trong [Side-by-Side](gpu-side.csv), [Split/Wipe](gpu-split.csv) và [AV1 + VP9](gpu-av1-vp9.csv).

Lệnh bổ sung để kiểm tra AV1 và VP9 1080p30 trên cùng máy thử.

```powershell
../dist/windows/ffmpeg.exe -v error -n -f lavfi -i "testsrc2=size=1920x1080:rate=30:duration=10" -an -c:v libsvtav1 -preset 12 -crf 35 target/bench-av1.mp4 -an -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -row-mt 1 -threads 8 -b:v 4M target/bench-vp9.webm
./gpu-bench.ps1 -Video target/bench-av1.mp4 -VideoB target/bench-vp9.webm -Runs 1 -Modes auto-safe,d3d11va,zero
```
