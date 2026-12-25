use super::controls::{control_button, dialog_panel};
use egui::{Color32, Context, Grid, Key, RichText, ScrollArea, ViewportBuilder, ViewportId, Window};
use crate::ui::theme::*;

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
            ui.heading(RichText::new("About LumiePlayer").strong().color(MONOKAI_GREEN));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(control_button("Close")).on_hover_text("Close [Esc]").clicked() {
                    *is_open = false;
                }
            });
        });
        ui.separator();

        // App Meta
        ui.horizontal(|ui| {
            ui.label(RichText::new("LumiePlayer").strong().size(16.0).color(MONOKAI_FG));
            ui.label(RichText::new("v0.2.3 (Native Rust Edition)").color(MONOKAI_MUTED));
        });
        ui.label("Ứng dụng xem trước và so sánh video chất lượng cao theo từng frame (Frame-by-Frame).");
        ui.add_space(4.0);

        // License notice
        egui::Frame::NONE
            .fill(Color32::from_rgb(45, 42, 35))
            .stroke(egui::Stroke::new(1.0_f32, MONOKAI_YELLOW))
            .inner_margin(8.0)
            .corner_radius(4.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("GPL-3.0-or-later").strong().color(MONOKAI_YELLOW));
                });
                ui.label(
                    RichText::new(
                        "Bản quyền (c) 2026, các tác giả LumiePlayer.\n\
                         Bạn có thể sử dụng, sửa đổi và phân phối theo GNU GPL phiên bản 3 hoặc mới hơn."
                    ).size(11.5).color(MONOKAI_FG)
                );
            });

        ui.add_space(6.0);

        // Windows Explorer "Open with" integration box
        let ow_msg_id = ui.id().with("about_open_with_msg");
        let ow_status = crate::utils::platform::get_open_with_status();
        egui::Frame::NONE
            .fill(MONOKAI_PANEL)
            .stroke(egui::Stroke::new(1.0_f32, MONOKAI_BORDER))
            .inner_margin(8.0)
            .corner_radius(4.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Tích hợp Windows 'Open with' (Chuột phải file video):").strong().color(MONOKAI_GREEN));
                    let (badge_txt, badge_col) = if ow_status.is_registered && ow_status.matches_current_exe {
                        ("Đã đăng ký", MONOKAI_GREEN)
                    } else if ow_status.is_registered {
                        ("Cần cập nhật đường dẫn", MONOKAI_YELLOW)
                    } else {
                        ("Chưa đăng ký", MONOKAI_MUTED)
                    };
                    ui.label(RichText::new(format!("[{}]", badge_txt)).strong().color(badge_col));
                });

                ui.horizontal(|ui| {
                    let register_label = if ow_status.is_registered && !ow_status.matches_current_exe {
                        "Cập nhật Windows 'Open with'"
                    } else {
                        "Thêm vào Windows 'Open with'"
                    };
                    if ui.button(RichText::new(register_label).color(MONOKAI_FG)).clicked() {
                        let res_msg = match crate::utils::platform::register_open_with() {
                            Ok(msg) => msg,
                            Err(err) => err,
                        };
                        ui.data_mut(|d| d.insert_temp(ow_msg_id, res_msg));
                    }

                    if ow_status.is_registered {
                        if ui.button(RichText::new("Gỡ khỏi 'Open with'").color(MONOKAI_PINK)).clicked() {
                            let res_msg = match crate::utils::platform::unregister_open_with() {
                                Ok(msg) => msg,
                                Err(err) => err,
                            };
                            ui.data_mut(|d| d.insert_temp(ow_msg_id, res_msg));
                        }
                    }
                });

                if let Some(feedback) = ui.data_mut(|d| d.get_temp::<String>(ow_msg_id)) {
                    ui.label(RichText::new(feedback).size(11.0).color(MONOKAI_YELLOW));
                }
            });

        ui.add_space(8.0);
        ui.label(RichText::new("Thư viện & Công cụ Mã nguồn mở bên thứ ba (Third-Party Licenses):").strong().color(MONOKAI_FG));
        ui.add_space(2.0);

        ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            Grid::new("oss_licenses_grid")
                .striped(true)
                .num_columns(3)
                .spacing([16.0, 6.0])
                .show(ui, |ui| {
                    // Header
                    ui.label(RichText::new("Thành phần").strong().color(MONOKAI_FG));
                    ui.label(RichText::new("Giấy phép (License)").strong().color(MONOKAI_GREEN));
                    ui.label(RichText::new("Mô tả sử dụng").strong().color(MONOKAI_FG));
                    ui.end_row();

                    // Rows
                    let licenses = [
                        ("Google Roboto Font", "Apache-2.0", "Font chữ chuẩn hiển thị tiếng Việt & giao diện UI"),
                        ("libmpv", "GPL (xem thông báo đi kèm)", "Nhân phát video giải mã phần cứng D3D11"),
                        ("libmpv-sys", "LGPL-2.1", "Binding Rust cho libmpv"),
                        ("FFmpeg & ffprobe", "GPL-3.0", "Trích xuất waveform & metadata (CLI Subprocess)"),
                        ("egui / eframe", "MIT OR Apache-2.0", "Khung giao diện đồ họa tức thì (Immediate GUI)"),
                        ("glow / egui_glow", "MIT / Apache / Zlib", "Trình kết xuất đồ họa OpenGL"),
                        ("tokio", "MIT", "Runtime bất đồng bộ đa luồng cho tác vụ ngầm"),
                        ("serde / serde_json", "MIT OR Apache-2.0", "Xử lý tuần tự hóa cấu hình JSON & Session"),
                        ("rfd", "MIT", "Hộp thoại chọn tệp hệ thống Native"),
                        ("image", "MIT OR Apache-2.0", "Nạp và xử lý biểu tượng hình ảnh favicon/app.ico"),
                        ("windows-sys", "MIT OR Apache-2.0", "Win32 API bindings (HWND, GDI, Clips, SEH Crash Diagnostics & HDR display detection)"),
                        ("directories", "MIT OR Apache-2.0", "Xác định đường dẫn thư mục chuẩn hệ điều hành"),
                        ("tracing / subscriber", "MIT", "Ghi log chẩn đoán và theo dõi luồng thực thi"),
                        ("thiserror", "MIT OR Apache-2.0", "Định nghĩa cấu trúc lỗi chuẩn trong Rust"),
                        ("crossbeam-channel", "MIT OR Apache-2.0", "Kênh truyền thông điệp đa luồng"),
                        ("sha2", "MIT OR Apache-2.0", "Tính toán mã băm SHA256 cho cache waveform"),
                    ];

                    for (name, lic, desc) in licenses {
                        ui.label(RichText::new(name).strong().color(MONOKAI_FG));
                        ui.label(RichText::new(lic).color(MONOKAI_GREEN));
                        ui.label(RichText::new(desc).color(MONOKAI_MUTED));
                        ui.end_row();
                    }
                });
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Xem chi tiết tại LICENSE và THIRD_PARTY_LICENSES.md").size(11.0).color(MONOKAI_MUTED));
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
            .default_width(660.0)
            .default_height(560.0)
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
                .with_inner_size([660.0, 560.0])
                .with_min_inner_size([450.0, 360.0])
                .with_resizable(true),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                    *is_open = false;
                }

                dialog_panel(ctx).show(ctx, |ui| {
                    draw_content(ui, is_open);
                });
            },
        );
    }
}

