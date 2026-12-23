# P2 — So sánh gpu và gpu-next trên D3D11

Giữ `vo=gpu`. Trên RTX 3090, hai renderer đều dùng D3D11VA và không có bằng chứng nhất quán rằng gpu-next cải thiện hiệu năng hoặc nhịp hiển thị. Chỉ bật gpu-next trong tiến trình benchmark. Cả hai chạy với `gpu-context=d3d11`, `d3d11-flip=no`, `hwdec=auto-safe`, zero-copy tắt. Kiểm tra `current-vo` ở từng mốc. Bản release thử có SHA-256 `AFBCDA68CD0765098A88C99BB13FEFC1B3F1B2D22900A25D3A011EB511DDC098`.

## Tải phát video

Dùng [cách đo và nguồn P0/P1](WINDOWS_GPU_BENCHMARK.md). Mỗi lượt 8 giây, tắt playback audio. Trong mỗi vòng đổi thứ tự renderer. Các giá trị là trung vị, CPU theo số logical processor tương đương, drop cộng hai player khi phát Dual.

| Trường hợp | Lượt mỗi renderer | Renderer | CPU | GPU 3D % | RAM MiB | VRAM MiB | Drop |
|---|---:|---|---:|---:|---:|---:|---:|
| [4K60 HEVC Main10](p2-single.csv) | 3 | gpu | 1,035 | 20,65 | 239 | 625 | 0 |
| Single | 3 | gpu-next | 1,043 | 20,53 | 243 | 630 | 0 |
| [Side-by-Side 4K60 + H.264 1080p60](p2-side.csv) | 2 | gpu | 1,063 | 22,66 | 296 | 715 | 0 |
| Side-by-Side | 2 | gpu-next | 1,069 | 22,20 | 295 | 716 | 0 |

## Nhịp hiển thị

[Chi tiết sáu lượt](p2-cadence.csv). Chạy riêng H.264 1080p60 trong cửa sổ trên màn hình báo 144,001 Hz. Ô giữa video có 8 mức xám tuần hoàn, đổi mỗi frame. Lấy mẫu một điểm trên desktop bằng GetPixel trong 5,5 giây. Thời điểm lấy mẫu dùng Stopwatch. Bỏ khoảng đầu chưa đủ frame, tính p95 theo nearest rank của các khoảng giữa hai lần đổi mức.

| Renderer | Trung bình từng lượt (ms) | p95 từng lượt (ms) | Đứt chuỗi |
|---|---|---|---:|
| gpu | 16,688 / 16,675 / 16,656 | 21,960 / 21,024 / 21,566 | 0 |
| gpu-next | 16,671 / 16,684 / 16,657 | 21,117 / 20,967 / 21,924 | 0 |

Mỗi lượt ghi 748–792 mẫu và 328–329 khoảng. Phép đo chịu sai số lấy mẫu, lịch chạy của Windows và tần số quét. Không thể suy ra độ trễ DXGI Present hoặc thời gian quét vật lý từ các số này. Không sử dụng lượt thử thêm DwmFlush vì tần suất lấy mẫu giảm và có bỏ sót marker. PresentMon từng bị từ chối quyền ETW trên máy này.

## Chất lượng hình ảnh

Sau khi đo, tạm dừng, seek chính xác đến giây thứ 4 rồi dùng mpv screenshot-to-file ở chế độ window. Ảnh renderer trước compositor, không đo màu đầu ra của màn hình. Các ảnh PNG 968 × 577 của nguồn HEVC 4K60 SDR có SHA-256 lặp lại giống nhau trong ba lượt của từng renderer. Kiểm tra trực quan hai ảnh testsrc2 không thấy sai bố cục, viền hoặc lệch màu rõ rệt. So sánh RGB 16 bit giữa hai ảnh cho PSNR 92,46 dB, chênh lệch kênh cực đại 420/65535. Đây là mức tương đồng giữa hai renderer, không phải độ chính xác tuyệt đối so với nguồn.

Thử thêm hai nguồn HEVC lossless 10 bit 640 × 360, 24 fps, 16 bậc xám từ Y=64 đến 940, chroma 512. Cả hai renderer nhận đúng metadata PQ/BT.2020 trên mẫu HDR. Sau khi quy đổi kênh R về mức 8 bit tại tâm mỗi bậc, SDR BT.709 cho cùng dãy từ 0 đến 255 với bước 17. Chênh lệch cực đại trên ảnh SDR 16 bit là 1/65535. Trên PQ, chênh lệch cực đại là 9784/65535, PSNR giữa hai ảnh là 22,01 dB.

![Thang PQ, hàng trên gpu, hàng dưới gpu-next](p2-pq.png)

| Renderer | Mức đầu ra theo thứ tự từ tối đến sáng |
|---|---|
| gpu | 0, 8, 18, 31, 49, 72, 101, 135, 168, 196, 219, 236, 247, 253, 255, 255 |
| gpu-next | 0, 7, 16, 26, 39, 55, 75, 99, 130, 162, 190, 212, 228, 240, 249, 255 |

gpu-next cho vùng trung gian tối hơn và tách được hai bậc sáng cuối ở độ sâu 8 bit của phép so sánh. Ảnh trên được cắt ở cùng tọa độ và ghép theo chiều dọc. Chưa xác nhận Windows HDR, độ sáng mục tiêu hoặc đo với màn hình tham chiếu. Không thể dùng hai ảnh để xếp hạng độ chính xác HDR. Chưa thử GPU khác, độ phân giải trình chiếu 4K toàn màn hình hoặc stress test thay đổi kích thước và cửa sổ.

[Split/Wipe](p2-split.csv) chạy một lượt mỗi renderer. GPU 3D trung bình là 23,79% với gpu và 22,43% với gpu-next. Bộ đếm drop A/B không tăng. Một lượt chưa đủ kết luận hiệu năng.

## Chạy lại từ lumie-player bằng PowerShell 7

Dùng mẫu 4K tạo theo P0/P1. Giữ cửa sổ hiển thị, không di chuyển hoặc để cửa sổ khác che marker. Script cadence tạo video thử riêng và chỉ lấy mẫu tại tâm viewport A. Kết quả nằm trong target/gpu-* và target/pace-*.

```powershell
cargo build --release
./gpu-bench.ps1 -Video target/bench4k.mp4 -Modes auto-safe -Renderers gpu-next,gpu -Runs 3 -Capture
./gpu-bench.ps1 -Video target/bench4k.mp4 -VideoB ../test_samples/sample_B_60fps.mp4 -Modes auto-safe -Renderers gpu,gpu-next -Runs 2
./gpu-bench.ps1 -Video target/bench4k.mp4 -VideoB ../test_samples/sample_B_60fps.mp4 -Modes auto-safe -Renderers gpu-next,gpu -Runs 1 -Split
./gpu-cadence.ps1 -Runs 3
foreach ($test in 'sdr','pq') {
    $tags = if ($test -eq 'pq') {'colorprim=bt2020:transfer=smpte2084:colormatrix=bt2020nc:max-cll=1000,400'} else {'colorprim=bt709:transfer=bt709:colormatrix=bt709'}
    ../dist/windows/ffmpeg.exe -v error -n -f lavfi -i "nullsrc=s=640x360:r=24:d=10,format=yuv420p10le,geq=lum='64+floor(X/40)*58.4':cb=512:cr=512" -c:v libx265 -preset ultrafast -x265-params "log-level=error:lossless=1:$tags" "target/steps-$test.mp4"
    ./gpu-bench.ps1 -Video "target/steps-$test.mp4" -Modes auto-safe -Renderers gpu,gpu-next -Runs 1 -Capture
}
```
