# P3 — Độ trễ seek và độ chính xác sau khi thả chuột

## Kết quả

So sánh trên cùng 16 thao tác mỗi layout mà cả hai bản đều tới đúng frame. P95 theo nearest rank, với 16 mẫu bằng giá trị lớn nhất. Chưa đủ mẫu để khái quát sang máy khác.

| Layout | Trung vị trước → sau | P95 trước → sau | Số seek trung vị trên mỗi player |
|---|---:|---:|---:|
| Single | 326,4 → 184,1 ms | 548,6 → 250,0 ms | 24 → 4 |
| Side-by-Side | 501,3 → 275,6 ms | 611,5 → 364,2 ms | 24 → 1 |

Trong [96 lần kéo trước và sau](p3-seek.csv), bản cũ đạt 32/48, bản mới đạt 48/48. Bản cũ không xử lý tọa độ mới ở sự kiện thả, sai 12 frame trong toàn bộ 16 ca có dịch chuyển cuối. Các ca này bị loại ở cả hai bên trong bảng so sánh độ trễ. Tính cả 24 ca mỗi layout trên bản mới, trung vị Single là 142,5 ms và Dual là 210,1 ms.

## Phương pháp

- Windows, RTX 3090, release, D3D11VA, vo=gpu. Dùng [mẫu A HEVC Main10 4K60](WINDOWS_GPU_BENCHMARK.md) có keyframe tại 0, 4,167 và 8,333 giây. B là sample_B_60fps.mp4 H.264 1080p60. Offset +0,5 giây, tương ứng B = A − 30 frame.
- Hai lần chạy cho từng layout, mỗi lần 12 thao tác xen kẽ timeline và waveform. Benchmark đưa sự kiện vào egui qua raw_input_hook, điều khiển widget thật khi pause. Mỗi thao tác có 20 bước di chuyển, 4 bước giữ, rồi thả. Mỗi thao tác thứ ba dịch thêm 12 frame khi thả. Khoảng thời gian thực giữa các bước phụ thuộc vòng lặp UI.
- Đo từ sự kiện thả đến lần đầu mpv báo seeking=false và time-pos quy đổi theo 60 fps đúng frame yêu cầu cho tất cả player. Đọc trực tiếp từ mpv vì DLL không cung cấp video-pts. Timeout 1,2 giây. Không đo thời gian quét màn hình hoặc độ trễ thiết bị chuột.
- Kiểm tra hình riêng trong process khác. Sau kéo, so PNG window với lần chạy có thêm lệnh absolute+exact tới timestamp tham chiếu. Lấy ảnh sau tối thiểu 350 ms và khi kiểm tra vị trí hoàn tất. 12 ảnh Single lệch tối đa 1 trên thang RGB16 65535, 24 ảnh A/B Dual trùng khớp. Đây là so sánh với exact seek cùng renderer, chưa xác minh bằng decoder độc lập.
- Cấu hình cũ có cùng instrumentation, SHA-256 6875CBFEF33B34CD15081335C619DE3E7DCB7566F19AAE932873A6951F4B4E07. Bản mới A2D5C1DC0F233D0250AA1383D257FB1B5412779F32E2FFD4925DD87AB0113276.

## Hành vi

- Playhead theo vị trí chuột. Single dùng keyframe preview tối đa một lần mỗi 50 ms. Preview trên GOP dài có thể cách xa điểm thả. Khi thả, lấy tọa độ cuối và bù vị trí nắm badge rồi gửi exact seek ngay, kể cả khi đích không đổi.
- Dual dùng exact seek cho A và B theo offset để tránh hai keyframe khác thời điểm. Gộp yêu cầu tới khi con trỏ dừng 50 ms hoặc sau 200 ms kéo liên tục, chờ seek đang chạy trước khi gửi preview tiếp. Trong thao tác ngắn ở benchmark, không có preview Dual hoàn tất trước khi thả. Đổi lại, không phải chờ nhiều lần giải mã GOP cũ khi thả.
- Tạm ngưng tự sửa drift khi kéo, tránh gửi seek sửa drift khi mpv đang seek. B giữ ở biên khi ngoài thời lượng và phát lại theo A khi đích hợp lệ. Không đổi renderer hay decoder mặc định.
- Phạm vi xác nhận frame là các đích CFR đã đo khi pause. Chưa benchmark VFR, thao tác kéo khi đang phát, nhiều máy hoặc độ trễ vật lý đến màn hình.

## Chạy lại

Trong lumie-player, dùng PowerShell 7, tạo target/bench4k.mp4 như P0/P1. Giữ cửa sổ hoạt động, không thao tác trong lúc chạy. Benchmark dùng biến môi trường riêng theo process và tự đóng. Dữ liệu nằm tại target/seek-*.

```powershell
cargo build --release
./seek-bench.ps1 -Runs 2
./seek-bench.ps1 -VerifyFrames
# Chỉ dùng nếu còn target/release/seek-baseline.exe đã gắn instrumentation trước P3
./seek-bench.ps1 -Baseline -Runs 2
```

## P3 mở rộng — VFR và kéo timeline khi đang phát

Lần thả chuột chọn frame phủ mốc thời gian đích theo PTS. Dual Video áp dụng offset cho B trước khi chọn frame. Khi thả, LumiePlayer tạm dừng các player đang tham gia, seek chính xác và đợi cả hai sẵn sàng trước khi phát tiếp nếu trước đó đang phát. Với MP4 H.264/HEVC nhỏ có dấu hiệu VFR và timeline bắt đầu ở 0, ffprobe đọc packet PTS nền để tìm trực tiếp đích. Khi chưa có chỉ mục, LumiePlayer kiểm tra PTS sau seek và lùi một frame nếu vượt đích.

### Dual VFR khi đang phát

Windows 10 build 19045, RTX 3090, driver 617.42, D3D11VA. A và B là hai nguồn H.264 1080p có lần lượt 390 và 450 frame trong 10 giây. A đổi giữa 60, 30 và 20 fps. B đổi giữa 30 và 60 fps. Hai nguồn có GOP khác nhau. B được đặt trễ 0,5 giây so với A trong hệ tọa độ timeline, tức đích của B bằng đích của A trừ 0,5 giây.

| Chỉ số | P3 cũ (12 lượt kéo) | P3 mới (36 lượt kéo qua 3 lần chạy) |
|---|---:|---:|
| Cả A và B đúng frame tại mốc quan sát đầu tiên sau seek | 0/12 | 36/36 |
| Trung vị từ thả đến mốc quan sát | 128,52 ms | 107,71 ms |
| Trung vị độ lệch PTS sau khi trừ offset | 16,67 ms | 0,00 ms |
| P95 độ lệch PTS sau khi trừ offset | 133,33 ms | 33,33 ms |
| Độ lệch PTS lớn nhất sau khi trừ offset | 183,33 ms | 50,00 ms |

- So ảnh window với mã nhị phân của frame được chọn bằng best-effort PTS từ ffprobe. Bản mới khớp 72/72 ảnh A/B. Ở bản cũ, player phát tiếp riêng sau khi seek. Kết quả 0/12 được tính ở mốc đầu tiên khi đợi cả A và B, nên không ghi nhận các frame đích có thể đã xuất hiện riêng trước mốc này.
- Đo độ lệch bằng giá trị tuyệt đối của PTS A trừ offset trừ PTS B, lấy năm mẫu cách nhau khoảng 100 ms sau mốc sẵn sàng. P95 tính theo nearest rank. Đây là chênh lệch PTS của hai frame đang hiển thị tại lúc đọc. Đo này bao gồm chênh lệch do nhịp frame VFR khác nhau.
- [Benchmark trước/sau theo từng ca](p3-vfr-playback.csv) gồm 60 lượt mỗi phiên bản. Bản mới đạt 60/60 ca với Dual VFR, VFR + CFR, Single VFR và Dual CFR. Mẫu Dual CFR xác minh qua thuộc tính time-pos của mpv. [Ba lần đo Dual VFR của bản mới](p3-vfr-dual.csv) gồm lượt Dual VFR trong bảng chung và hai lần lặp.
- Video thử không có audio. Phép đo xác nhận kết quả trên các fixture và offset kể trên. Latency kết thúc khi mpv báo sẵn sàng, trước khi lấy ảnh. Chưa đo thời gian quét vật lý của màn hình hoặc độ lệch trên playback dài.
- SHA-256 bản P3 cũ có instrumentation là 83791805890E72E72ADE677721FA980B0308B06ED21D341AC7021084EBFE2D81. SHA-256 release mới là E7FAA19BB9B118A932C8C54AD8D8EA5703040927EEDE81F375B1F14014BCE34F.

Từ thư mục lumie-player, dùng PowerShell 7. Khi chạy toàn bộ ca, tạo thêm target/bench4k.mp4 theo phần benchmark ban đầu.

```powershell
cargo build --release
./seek-fixtures.ps1
./seek-playback.ps1 -Cases vfr2-playing-dual
./seek-playback-report.ps1 -Folder <duong-dan-target-scrub>
```
