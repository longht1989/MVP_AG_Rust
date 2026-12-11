use lumie_player::services::MpvController;
use libmpv_sys::*;
use std::ffi::CString;
use std::ptr;
use std::os::raw::c_void;

extern "C" fn dummy_get_proc_address(_ctx: *mut c_void, _name: *const i8) -> *mut c_void {
    ptr::null_mut()
}

#[test]
fn test_render_context_init() {
    let mpv = MpvController::new().unwrap();
    let api_type = CString::new("opengl").unwrap();
    let init_params = mpv_opengl_init_params {
        get_proc_address: Some(dummy_get_proc_address),
        get_proc_address_ctx: ptr::null_mut(),
        extra_exts: ptr::null(),
    };

    let params: [mpv_render_param; 3] = [
        mpv_render_param {
            type_: mpv_render_param_type_MPV_RENDER_PARAM_API_TYPE,
            data: api_type.as_ptr() as *mut _,
        },
        mpv_render_param {
            type_: mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
            data: &init_params as *const _ as *mut _,
        },
        mpv_render_param {
            type_: mpv_render_param_type_MPV_RENDER_PARAM_INVALID,
            data: ptr::null_mut(),
        },
    ];

    let mut ctx: *mut mpv_render_context = ptr::null_mut();
    unsafe {
        let err = mpv_render_context_create(&mut ctx, mpv.raw_handle(), params.as_ptr() as *mut _);
        println!("mpv_render_context_create result: {}", err);
        // Returns error because dummy_get_proc_address returns null, but proves API compiles and runs!
    }
}

#[test]
fn active_video_viewport_leaves_painting_to_native_windows() {
    use egui::{Context, Id, Pos2, RawInput, Rect, Shape, Ui, UiBuilder, vec2};
    use lumie_player::state::split_wipe::SplitOrientation;
    use lumie_player::ui::render_video_viewport;

    let bounds = Rect::from_min_size(Pos2::ZERO, vec2(640.0, 360.0));
    for has_visible_video in [false, true] {
        let ctx = Context::default();
        let input = RawInput { screen_rect: Some(bounds), ..Default::default() };
        let output = ctx.run(input, |ctx| {
            let mut ui = Ui::new(ctx.clone(), Id::new("video"), UiBuilder::new().max_rect(bounds));
            let (rect, _) = render_video_viewport(
                &mut ui, has_visible_video, false, &mut 0.5, SplitOrientation::Vertical, 1.0,
            );
            assert_eq!(rect, bounds);
        });
        let paints_viewport = output.shapes.iter().any(|shape| !matches!(shape.shape, Shape::Noop));
        assert_eq!(paints_viewport, !has_visible_video);
    }
}

#[test]
fn playlist_reveals_a_selection_outside_the_visible_rows() {
    use egui::{Context, Pos2, RawInput, Rect, Shape, vec2};
    use lumie_player::{models::MediaItem, ui::render_playlist_panel};

    let template = MediaItem::new("fixture.mp4");
    let playlist: Vec<_> = (0..500)
        .map(|index| MediaItem {
            file_name: format!("clip-{index:03}.mp4"),
            ..template.clone()
        })
        .collect();
    let ctx = Context::default();
    for (index, scroll_to_selection) in [(0, false), (400, true)] {
        let screen_rect = Rect::from_min_size(Pos2::ZERO, vec2(320.0, 305.0));
        let input = RawInput { screen_rect: Some(screen_rect), ..Default::default() };
        let mut selection = Some(index);
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                render_playlist_panel(ui, &playlist, &mut selection, None, true, scroll_to_selection, Default::default());
            });
        });
        let visible_names: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text().contains("clip-") => Some(text.galley.text()),
            _ => None,
        }).collect();
        let selected_name = &playlist[index].file_name;
        assert!(visible_names.iter().any(|name| name.contains(selected_name)));
        assert!(visible_names.len() < 25);
    }
}
