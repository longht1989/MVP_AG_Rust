# Kế hoạch tối ưu GPU cho LumiePlayer trên Windows 10/11 x64

Mục tiêu là giảm dropped frames, độ trễ khi kéo timeline và tải CPU khi phát một hoặc hai video. Giữ độ chính xác của frame khi thả chuột, frame stepping, đồng bộ A/B và chất lượng hình ảnh. Đây là kế hoạch thử nghiệm. Chưa thay đổi cấu hình phát mặc định.

## P0 — Xác nhận pipeline thực tế

- Ghi phiên bản ứng dụng, libmpv, FFmpeg liên kết trong libmpv, Windows, GPU, driver, refresh rate và trạng thái HDR. Kiểm tra option và property mà DLL đang đóng gói hỗ trợ trước khi thử. Ghi rõ giá trị thiếu.
- Trong `app.rs`, xử lý lỗi `attach_wid` riêng cho A và B. Sau khi có frame đầu và khi decoder thay đổi, ghi `current-vo`, `hwdec-current`, `video-codec`, pixel format và adapter từ log renderer. Phân biệt cấu hình yêu cầu với backend đang chạy.
- Đo CPU, RAM, VRAM và GPU engines Video Decode, 3D, Copy theo process. Ghi chênh lệch `decoder-frame-drop-count` và `frame-drop-count` trong từng lần phát liên tục. Đo seek riêng. Hoạt động Copy đơn lẻ chưa xác định được hướng truyền dữ liệu.
- Dùng PresentMon để đo khoảng cách giữa các frame hiển thị. Phân biệt swap chain của UI và video A/B khi trace cho phép. Nếu không tách được, báo giới hạn và đo thêm từng video riêng.

## P1 — Hardware decoding và đường truyền frame

Giữ `vo=gpu`, `gpu-api=d3d11`, `gpu-context=d3d11`, `d3d11-flip=no`. Mỗi lần chỉ thay một biến.

| Cấu hình thử | Câu hỏi cần trả lời |
|---|---|
| `hwdec=auto-safe` hiện tại | Decoder nào được chọn cho từng file và từng player? |
| `hwdec=no` | CPU decode ảnh hưởng thế nào khi vẫn render bằng GPU? |
| `hwdec=d3d11va`, `d3d11va-zero-copy=no` | Decode trực tiếp có cải thiện so với baseline hay cùng đường xử lý? |
| `hwdec=d3d11va-copy` | Chi phí khi đưa frame về RAM là bao nhiêu? |
| `hwdec=d3d11va`, `d3d11va-zero-copy=yes` | Bỏ thêm bước copy nội bộ GPU có lợi ổn định không? |

Thử zero-copy trong cấu hình riêng. Kiểm tra mép phải và dưới, video có padding, resize, zoom, pan và Split/Wipe. Đối chiếu cùng frame tham chiếu và quan sát trực tiếp đầu ra trên màn hình. Nếu có lỗi ảnh hoặc driver, loại cấu hình này. Giữ software fallback cho codec/profile không được hỗ trợ.

## P2 — Rendering và presentation

- Giữ video trong Win32 child HWND của libmpv. egui/Glow dựng UI riêng. Chưa cần chia sẻ texture D3D11 với OpenGL. Giữ các ràng buộc trong [CODEX_HANDOFF.md](CODEX_HANDOFF.md).
- Nếu decode ổn nhưng GPU 3D hoặc frame pacing có vấn đề, kiểm tra riêng tác động của scaling, chuyển màu và HDR tone mapping. Dùng cùng kích thước viewport, nguồn và màn hình. Kiểm tra black/white levels, color range và chi tiết nhỏ.
- Chỉ thử `vo=gpu-next` dùng libplacebo trên D3D11 trong prototype độc lập nếu DLL hỗ trợ và có lý do đo được. Giữ nguyên renderer của bản chính. Không bật shader nâng nét hoặc upscale kiểu AI trong chế độ kiểm tra frame.
- Nếu video mượt nhưng UI tốn GPU khi pause, đo repaint và cache waveform riêng. Kiểm tra resize, minimize/restore, dialog, divider, flicker và viền 1 px.

## P3 — Seek và Dual Video

- Nếu seek là nút thắt, gộp yêu cầu khi kéo, chỉ giữ đích mới nhất. Thử `absolute+keyframes` cho preview. Khi thả chuột, hủy preview chờ xử lý và luôn gửi `absolute+exact` kể cả khi con trỏ không đổi vị trí.
- Dùng cùng mốc thời gian và offset hiện có cho A/B. Kiểm tra với GOP và FPS khác nhau vì hai keyframe gần nhất có thể lệch nhau. Nếu cần đối chiếu chính xác trong lúc kéo, dùng exact seek đã gộp yêu cầu.
- Giữ click, timecode, frame stepping và loop A/B chính xác. Đo từ thao tác đến frame đích thực tế, không lấy thời điểm gửi lệnh hoặc cập nhật playhead làm kết quả.

## Tiêu chí quyết định

1. Dùng cùng bản release, file, đoạn phát, trạng thái cache và thiết lập nguồn điện. Tách lần tạo waveform đầu tiên khỏi playback đã có cache. Chạy lặp từng cấu hình, báo trung vị và độ dao động. Đo p95 cho frame interval và seek khi đủ mẫu.
2. Bao phủ H.264, HEVC Main10, VP9 và AV1 khi có mẫu. Thử Full HD và 4K, GOP dài, Single, Side-by-Side và Split/Wipe. Ghi rõ trường hợp chưa thử và trường hợp fallback.
3. Chỉ đổi mặc định nếu cải thiện lặp lại được vượt dao động giữa các lần chạy, không phát sinh lỗi hình, sai frame, mất đồng bộ hoặc lỗi cửa sổ. Nếu auto-safe đã chọn cùng decoder và kết quả tương đương, giữ auto-safe. Kết quả RTX 3090 chỉ đại diện máy thử. Kiểm tra thêm Intel và AMD trước khi áp dụng rộng.
4. Chỉ khảo sát DXVA2, NVDEC, QSV, AMF, Media Foundation, D3D12 Video hoặc Vulkan Video khi đã xác định hạn chế cụ thể của D3D11VA. Xác minh hỗ trợ trong build hiện tại hoặc lập prototype riêng nếu phải đổi engine.

## Tài liệu

- [mpv về hardware decoding](https://mpv.io/manual/stable/#options-hwdec), [D3D11 zero-copy](https://mpv.io/manual/stable/#options-d3d11va-zero-copy) và [video output](https://mpv.io/manual/stable/#video-output-drivers)
- [PresentMon](https://github.com/GameTechDev/PresentMon) và [Microsoft Direct3D 12 Video](https://learn.microsoft.com/en-us/windows/win32/medfound/direct3d-12-video-overview)

## Kết quả P0 và P1

Xem [benchmark release và giới hạn đo](WINDOWS_GPU_BENCHMARK.md). Giữ cấu hình mặc định hiện tại.

## Kết quả P2

Xem [so sánh renderer, frame pacing và ảnh PQ](WINDOWS_GPU_P2.md). Giữ vo=gpu.

## Kết quả P3

Xem [benchmark seek và kiểm tra frame khi thả chuột](WINDOWS_GPU_P3.md).
