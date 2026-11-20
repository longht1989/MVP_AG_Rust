use egui::{Color32, Context, Grid, Key, RichText, ScrollArea, ViewportBuilder, ViewportId, Window};

pub fn render_about_dialog(
    ctx: &Context,
    is_open: &mut bool,
    is_embedded: bool,
) {
    if !*is_open {
        return;
    }

    let draw_content = |ui: &mut egui::Ui, is_open: &mut bool| {
        ui.horizontal(|ui| {
            ui.heading(RichText::new("About LumiePlayer").strong().color(Color32::from_rgb(56, 189, 248)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Close [Esc]").clicked() {
                    *is_open = false;
                }
            });
        });
        ui.separator();

        // App Meta
        ui.horizontal(|ui| {
            ui.label(RichText::new("LumiePlayer").strong().size(16.0));
            ui.label(RichText::new("v0.1.0 (Native Rust Edition)").color(Color32::from_rgb(161, 161, 170)));
        });
        ui.label("Ứng dụng xem trước và so sánh video chất lượng cao theo từng frame (Frame-by-Frame).");
        ui.add_space(4.0);

        // Internal License Notice Box
        egui::Frame::NONE
            .fill(Color32::from_rgb(30, 27, 20))
            .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(234, 179, 8)))
            .inner_margin(8.0)
            .corner_radius(4.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("[!] CHỈ LƯU HÀNH NỘI BỘ (INTERNAL USE ONLY)").strong().color(Color32::from_rgb(234, 179, 8)));
                });
                ui.label(
                    RichText::new(
                        "Bản quyền (c) 2026. Mọi quyền được bảo lưu.\n\
                         Phần mềm là tài sản trí tuệ độc quyền và mật. Nghiêm cấm sao chép, trích xuất, chia sẻ ra ngoài,\n\
                         đăng tải kho lưu trữ công cộng hoặc thương mại hóa dưới mọi hình thức."
                    ).size(11.5).color(Color32::from_rgb(228, 228, 231))
                );
            });

        ui.add_space(8.0);
        ui.label(RichText::new("Thư viện & Công cụ Mã nguồn mở bên thứ ba (Third-Party Licenses):").strong());
        ui.add_space(2.0);

        ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            Grid::new("oss_licenses_grid")
                .striped(true)
                .num_columns(3)
                .spacing([16.0, 6.0])
                .show(ui, |ui| {
                    // Header
                    ui.label(RichText::new("Thành phần").strong());
                    ui.label(RichText::new("Giấy phép (License)").strong().color(Color32::from_rgb(56, 189, 248)));
                    ui.label(RichText::new("Mô tả sử dụng").strong());
                    ui.end_row();

                    // Rows
                    let licenses = [
                        ("Google Roboto Font", "Apache-2.0", "Font chữ chuẩn hiển thị tiếng Việt & giao diện UI"),
                        ("libmpv / libmpv-sys", "LGPL-2.1 / GPL-2.0+", "Nhân phát video giải mã phần cứng D3D11 (Dynamic Link)"),
                        ("FFmpeg & ffprobe", "GPL-3.0", "Trích xuất waveform & metadata (CLI Subprocess)"),
                        ("egui / eframe", "MIT OR Apache-2.0", "Khung giao diện đồ họa tức thì (Immediate GUI)"),
                        ("glow / egui_glow", "MIT / Apache / Zlib", "Trình kết xuất đồ họa OpenGL"),
                        ("tokio", "MIT", "Runtime bất đồng bộ đa luồng cho tác vụ ngầm"),
                        ("serde / serde_json", "MIT OR Apache-2.0", "Xử lý tuần tự hóa cấu hình JSON & Session"),
                        ("rfd", "MIT", "Hộp thoại chọn tệp hệ thống Native"),
                        ("image", "MIT OR Apache-2.0", "Nạp và xử lý biểu tượng hình ảnh favicon/app.ico"),
                        ("windows-sys", "MIT OR Apache-2.0", "Win32 API bindings (HWND, GDI, Clips & SEH Crash Diagnostics)"),
                        ("directories", "MIT OR Apache-2.0", "Xác định đường dẫn thư mục chuẩn hệ điều hành"),
                        ("tracing / subscriber", "MIT", "Ghi log chẩn đoán và theo dõi luồng thực thi"),
                        ("thiserror", "MIT OR Apache-2.0", "Định nghĩa cấu trúc lỗi chuẩn trong Rust"),
                        ("crossbeam-channel", "MIT OR Apache-2.0", "Kênh truyền thông điệp đa luồng"),
                        ("sha2", "MIT OR Apache-2.0", "Tính toán mã băm SHA256 cho cache waveform"),
                    ];

                    for (name, lic, desc) in licenses {
                        ui.label(RichText::new(name).strong());
                        ui.label(RichText::new(lic).color(Color32::from_rgb(56, 189, 248)));
                        ui.label(RichText::new(desc).color(Color32::from_rgb(161, 161, 170)));
                        ui.end_row();
                    }
                });
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Xem chi tiết tại LICENSE và THIRD_PARTY_LICENSES.md").size(11.0).color(Color32::from_rgb(113, 113, 122)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Đóng").clicked() {
                    *is_open = false;
                }
            });
        });
    };

    if is_embedded {
        let mut open_flag = true;
        Window::new("About LumiePlayer")
            .open(&mut open_flag)
            .default_width(650.0)
            .default_height(480.0)
            .resizable(true)
            .show(ctx, |ui| {
                draw_content(ui, is_open);
            });
        if !open_flag {
            *is_open = false;
        }
    } else {
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("about_dialog"),
            ViewportBuilder::default()
                .with_title("About LumiePlayer")
                .with_inner_size([650.0, 480.0])
                .with_min_inner_size([450.0, 320.0])
                .with_resizable(true),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                    *is_open = false;
                }

                egui::CentralPanel::default().show(ctx, |ui| {
                    draw_content(ui, is_open);
                });
            },
        );
    }
}
