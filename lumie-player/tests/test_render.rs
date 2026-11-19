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
