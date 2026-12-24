use std::ffi::{CStr, CString};
use std::ptr;
use libmpv_sys::*;
use crate::utils::error::{LumieError, Result};

const SCREENSHOT_ID: u64 = 100;

pub struct MpvController {
    pub color_settings: crate::models::color_settings::ColorSettings,
    hdr_display_cache: std::sync::Mutex<Option<(std::time::Instant, Option<bool>)>>,
    handle: *mut mpv_handle,
    pub is_loaded: bool,
    pub is_paused: bool,
    pub duration: f64,
    pub time_pos: f64,
    pub fps: f64,
    pub is_ended: bool,
    pub playback_error: Option<i32>,
    pub zoom_factor: f64,
    pub pan_x: f64,
    pub pan_y: f64,
    pub screenshot_result: Option<bool>,
    pub(crate) presentation_times: Vec<f64>,
    pub(crate) restart_count: u64,
    pub(crate) seek_count: u64,
    pub current_file: String,
    pub(crate) adapter_log: Vec<String>,
}

unsafe impl Send for MpvController {}
unsafe impl Sync for MpvController {}

impl MpvController {
    pub fn new() -> Result<Self> {
        unsafe {
            let handle = mpv_create();
            if handle.is_null() {
                return Err(LumieError::Mpv(-1, "Failed to create mpv handle".to_string()));
            }

            set_str_property(handle, "keep-open", "always")?;
            set_str_property(handle, "keep-open-pause", "yes")?;
            set_str_property(handle, "hwdec", "auto-safe")?;
            set_str_property(handle, "vo", "null")?;
            set_str_property(handle, "osd-bar", "no")?;
            set_str_property(handle, "osd-on-seek", "no")?;
            set_str_property(handle, "osc", "no")?;
            set_str_property(handle, "osd-level", "0")?;

            let err = mpv_initialize(handle);
            if err < 0 {
                mpv_terminate_destroy(handle);
                return Err(LumieError::Mpv(err, "Failed to initialize mpv".to_string()));
            }

            observe_prop(handle, "time-pos", mpv_format_MPV_FORMAT_DOUBLE, 1)?;
            observe_prop(handle, "duration", mpv_format_MPV_FORMAT_DOUBLE, 2)?;
            observe_prop(handle, "pause", mpv_format_MPV_FORMAT_FLAG, 3)?;
            observe_prop(handle, "estimated-vf-fps", mpv_format_MPV_FORMAT_DOUBLE, 4)?;
            observe_prop(handle, "eof-reached", mpv_format_MPV_FORMAT_FLAG, 5)?;

            Ok(Self {
                handle,
                hdr_display_cache: Default::default(),
                color_settings: Default::default(),
                is_loaded: false,
                is_paused: true,
                duration: 0.0,
                time_pos: 0.0,
                fps: 0.0,
                is_ended: false,
                playback_error: None,
                zoom_factor: 1.0,
                pan_x: 0.0,
                pan_y: 0.0,
                screenshot_result: None,
                presentation_times: Vec::new(),
                restart_count: 0,
                seek_count: 0,
                current_file: String::new(),
                adapter_log: Vec::new(),
            })
        }
    }

    pub fn apply_color(&mut self, settings: crate::models::color_settings::ColorSettings) -> Result<()> {
        if settings == self.color_settings { return Ok(()); }
        settings.validate().map_err(LumieError::InvalidOperation)?;
        if settings.hdr_output() && self.hdr_display_available() != Some(true) {
            return Err(LumieError::InvalidOperation("Enable Windows HDR on this display before selecting PQ output".into()));
        }
        let old = self.color_settings.clone();
        let rgb = self.property_text("video-params/colormatrix").as_deref() == Some("rgb");
        let apply = |this: &Self, value: &crate::models::color_settings::ColorSettings| -> Result<()> {
            this.set_str_property("target-prim", value.output_primaries())?;
            this.set_str_property("target-trc", value.output_transfer())?;
            this.set_str_property("video-output-levels", value.output_range.value())?;
            this.set_str_property("tone-mapping", value.tone_mapping.value())?;
            this.set_str_property("target-peak", &if value.target_peak == 0 { "auto".into() } else { value.target_peak.to_string() })?;
            this.set_str_property("icc-profile", &value.icc_profile)?;
            if let Some(filter) = value.filter(rgb) {
                this.command_string(&format!("vf add {}", filter))?;
            } else if this.color_settings.filter(rgb).is_some() {
                this.command_string("vf remove @lumie_color")?;
            }
            Ok(())
        };
        if let Err(error) = apply(self, &settings) {
            // Restore every property after a partially applied update.
            if settings.filter(rgb).is_some() && old.filter(rgb).is_none() {
                let _ = self.command_string("vf remove @lumie_color");
            }
            if let Err(rollback) = apply(self, &old) {
                return Err(LumieError::InvalidOperation(format!("{error}; rollback failed: {rollback}")));
            }
            return Err(error);
        }
        self.color_settings = settings;
        Ok(())
    }

    pub fn hdr_display_available(&self) -> Option<bool> {
        let mut cache = self.hdr_display_cache.lock().ok()?;
        if let Some((time, value)) = *cache {
            if time.elapsed() < std::time::Duration::from_secs(1) { return value; }
        }
        let hwnd = self.property_text("wid")?.parse::<isize>().ok()?;
        if hwnd <= 0 { return None; }
        let value = crate::utils::platform::hdr_enabled(hwnd);
        *cache = Some((std::time::Instant::now(), value));
        value
    }

    pub fn raw_handle(&self) -> *mut mpv_handle {
        self.handle
    }

    pub fn load_file(&mut self, path: &str) -> Result<()> {
        if self.color_settings.filter(false).is_some() {
            self.command_string("vf remove @lumie_color")?;
        }
        self.color_settings.reset_input();
        let normalized = path.replace('\\', "/");
        let cmd = format!("loadfile \"{}\" replace", normalized);
        self.command_string(&cmd)?;
        self.presentation_times = Vec::new();
        self.current_file = path.to_string();
        self.is_loaded = false;
        self.is_ended = false;
        self.playback_error = None;
        self.reset_zoom()?;
        Ok(())
    }

    pub fn unload(&mut self) -> Result<()> {
        self.command_string("stop")?;
        self.presentation_times = Vec::new();
        self.current_file.clear();
        self.is_paused = true;
        self.is_loaded = false;
        self.is_ended = false;
        self.playback_error = None;
        self.duration = 0.0;
        self.time_pos = 0.0;
        self.fps = 0.0;
        self.reset_zoom()
    }

    pub fn play(&mut self) -> Result<()> {
        self.set_bool_property("pause", false)?;
        self.is_paused = false;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<()> {
        self.set_bool_property("pause", true)?;
        self.is_paused = true;
        Ok(())
    }

    pub fn toggle_pause(&mut self) -> Result<()> {
        if self.is_paused {
            self.play()
        } else {
            self.pause()
        }
    }

    pub fn seek(&mut self, seconds: f64, exact: bool) -> Result<()> {
        self.seek_absolute(seconds, if exact { "absolute+exact" } else { "absolute" })
    }

    pub(crate) fn preview_keyframe(&mut self, seconds: f64) -> Result<()> {
        self.seek_absolute(seconds, "absolute+keyframes")
    }

    fn seek_absolute(&mut self, seconds: f64, flag: &str) -> Result<()> {
        let cmd = format!("seek {:.9} {}", seconds.max(0.0), flag);
        self.command_string(&cmd)?;
        self.seek_count += 1;
        self.time_pos = seconds.max(0.0);
        self.is_ended = false;
        Ok(())
    }

    pub fn seek_relative(&mut self, delta: f64) -> Result<()> {
        let cmd = format!("seek {:.3} relative+exact", delta);
        let _ = self.command_string(&cmd);
        self.is_ended = false;
        Ok(())
    }

    pub fn frame_step(&mut self) -> Result<()> {
        self.pause()?;
        self.command_string("frame-step")?;
        self.is_ended = false;
        if let Ok(pos) = self.get_double_property("time-pos") {
            self.time_pos = pos;
        }
        Ok(())
    }

    pub fn frame_back_step(&mut self) -> Result<()> {
        self.pause()?;
        self.command_string("frame-back-step")?;
        self.is_ended = false;
        if let Ok(pos) = self.get_double_property("time-pos") {
            self.time_pos = pos;
        }
        Ok(())
    }

    pub fn set_speed(&mut self, speed: f64) -> Result<()> {
        self.set_double_property("speed", speed.clamp(0.1, 8.0))
    }

    pub fn set_volume(&mut self, volume: f64) -> Result<()> {
        self.set_double_property("volume", volume.clamp(0.0, 100.0))
    }

    pub fn set_mute(&mut self, mute: bool) -> Result<()> {
        self.set_bool_property("mute", mute)
    }

    pub fn set_loop_range(&mut self, start: Option<f64>, end: Option<f64>) -> Result<()> {
        match start {
            Some(s) => self.set_str_property("ab-loop-a", &format!("{:.3}", s))?,
            None => self.set_str_property("ab-loop-a", "no")?,
        }
        match end {
            Some(e) => self.set_str_property("ab-loop-b", &format!("{:.3}", e))?,
            None => self.set_str_property("ab-loop-b", "no")?,
        }
        Ok(())
    }

    pub fn adjust_zoom(&mut self, step_multiplier: f64) -> Result<()> {
        let new_factor = (self.zoom_factor * step_multiplier).clamp(0.25, 5.0);
        self.set_zoom_factor(new_factor)
    }

    pub fn set_zoom_factor(&mut self, factor: f64) -> Result<()> {
        let clamped = factor.clamp(0.25, 5.0);
        self.zoom_factor = (clamped * 1000.0).round() / 1000.0;
        let log2_zoom = self.zoom_factor.log2();
        self.set_str_property("video-zoom", &format!("{:.3}", log2_zoom))
    }

    pub fn set_pan(&mut self, x: f64, y: f64) -> Result<()> {
        self.pan_x = x.clamp(-3.0, 3.0);
        self.pan_y = y.clamp(-3.0, 3.0);
        self.set_str_property("video-pan-x", &format!("{:.3}", self.pan_x))?;
        self.set_str_property("video-pan-y", &format!("{:.3}", self.pan_y))?;
        Ok(())
    }

    pub fn reset_zoom(&mut self) -> Result<()> {
        self.zoom_factor = 1.0;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
        self.set_str_property("video-zoom", "0")?;
        self.set_str_property("video-pan-x", "0")?;
        self.set_str_property("video-pan-y", "0")?;
        Ok(())
    }

    /// mpv copies the arguments before returning and reports completion via poll_events.
    pub fn save_frame(&mut self, path: &std::path::Path) -> Result<()> {
        let path = path.to_str().and_then(|s| CString::new(s).ok())
            .ok_or_else(|| LumieError::InvalidOperation("Invalid screenshot path".into()))?;
        let mut args = [
            c"screenshot-to-file".as_ptr(),
            path.as_ptr(),
            c"video".as_ptr(),
            ptr::null(),
        ];
        self.screenshot_result = None;
        let err = unsafe { mpv_command_async(self.handle, SCREENSHOT_ID, args.as_mut_ptr()) };
        if err < 0 {
            return Err(LumieError::Mpv(err, "Cannot capture video frame".into()));
        }
        Ok(())
    }

    pub fn command_string(&self, cmd: &str) -> Result<()> {
        let c_cmd = CString::new(cmd).map_err(|_| LumieError::InvalidOperation("Invalid command string".to_string()))?;
        unsafe {
            let err = mpv_command_string(self.handle, c_cmd.as_ptr());
            if err < 0 {
                return Err(LumieError::Mpv(err, format!("mpv command '{}' failed", cmd)));
            }
        }
        Ok(())
    }

    pub fn set_str_property(&self, name: &str, val: &str) -> Result<()> {
        unsafe {
            set_str_property(self.handle, name, val)
        }
    }

    pub fn set_bool_property(&self, name: &str, val: bool) -> Result<()> {
        let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
        let mut flag: i32 = if val { 1 } else { 0 };
        unsafe {
            let err = mpv_set_property(self.handle, c_name.as_ptr(), mpv_format_MPV_FORMAT_FLAG, &mut flag as *mut _ as *mut _);
            if err < 0 {
                return Err(LumieError::Mpv(err, format!("Failed to set property '{}'", name)));
            }
        }
        Ok(())
    }

    pub fn set_int_property(&self, name: &str, mut val: i64) -> Result<()> {
        let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
        unsafe {
            let err = mpv_set_property(self.handle, c_name.as_ptr(), mpv_format_MPV_FORMAT_INT64, &mut val as *mut _ as *mut _);
            if err < 0 {
                return Err(LumieError::Mpv(err, format!("Failed to set property '{}'", name)));
            }
        }
        Ok(())
    }

    pub fn attach_wid(&mut self, hwnd: isize) -> Result<()> {
        self.set_str_property("vo", "gpu")?;
        self.set_str_property("gpu-api", "d3d11")?;
        self.set_str_property("gpu-context", "d3d11")?;
        self.set_str_property("d3d11-flip", "no")?;
        self.set_str_property("osd-bar", "no")?;
        self.set_str_property("osd-on-seek", "no")?;
        self.set_str_property("osc", "no")?;
        self.set_str_property("osd-level", "0")?;
        self.set_int_property("wid", hwnd as i64)?;
        Ok(())
    }

    pub fn set_double_property(&self, name: &str, mut val: f64) -> Result<()> {
        let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
        unsafe {
            let err = mpv_set_property(self.handle, c_name.as_ptr(), mpv_format_MPV_FORMAT_DOUBLE, &mut val as *mut _ as *mut _);
            if err < 0 {
                return Err(LumieError::Mpv(err, format!("Failed to set property '{}'", name)));
            }
        }
        Ok(())
    }

    pub(crate) fn property_text(&self, name: &str) -> Option<String> {
        let key = CString::new(name).ok()?;
        unsafe {
            let value = mpv_get_property_string(self.handle, key.as_ptr());
            if value.is_null() {
                return None;
            }
            let text = CStr::from_ptr(value).to_string_lossy().into_owned();
            mpv_free(value.cast());
            Some(text)
        }
    }

    pub fn get_double_property(&self, name: &str) -> Result<f64> {
        let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
        let mut val: f64 = 0.0;
        unsafe {
            let err = mpv_get_property(self.handle, c_name.as_ptr(), mpv_format_MPV_FORMAT_DOUBLE, &mut val as *mut _ as *mut _);
            if err < 0 {
                return Err(LumieError::Mpv(err, format!("Failed to get property '{}'", name)));
            }
        }
        Ok(val)
    }

    pub fn get_bool_property(&self, name: &str) -> Result<bool> {
        let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
        let mut val: i32 = 0;
        unsafe {
            let err = mpv_get_property(self.handle, c_name.as_ptr(), mpv_format_MPV_FORMAT_FLAG, &mut val as *mut _ as *mut _);
            if err < 0 {
                return Err(LumieError::Mpv(err, format!("Failed to get property '{}'", name)));
            }
        }
        Ok(val != 0)
    }

    pub fn poll_events(&mut self) {
        unsafe {
            loop {
                let event_ptr = mpv_wait_event(self.handle, 0.0);
                if event_ptr.is_null() {
                    break;
                }
                let event = &*event_ptr;
                if event.event_id == mpv_event_id_MPV_EVENT_NONE {
                    break;
                }

                if event.event_id == mpv_event_id_MPV_EVENT_LOG_MESSAGE && !event.data.is_null() {
                    let msg = &*event.data.cast::<mpv_event_log_message>();
                    let line = CStr::from_ptr(msg.text).to_string_lossy();
                    let lower = line.to_ascii_lowercase();
                    if self.adapter_log.len() < 8 && ["adapter", "vendor id", "device name", "renderer:", "nvidia geforce", "amd radeon", "intel(r)"]
                        .iter().any(|key| lower.contains(key)) && !line.contains(['/', '\\']) {
                        self.adapter_log.push(line.trim().to_owned());
                    }
                    continue;
                }
                // A stop can leave queued media observations behind, including EOF.
                if self.current_file.is_empty() && event.event_id != mpv_event_id_MPV_EVENT_COMMAND_REPLY {
                    continue;
                }
                match event.event_id {
                    mpv_event_id_MPV_EVENT_COMMAND_REPLY if event.reply_userdata == SCREENSHOT_ID => {
                        self.screenshot_result = Some(event.error >= 0);
                    }
                    mpv_event_id_MPV_EVENT_PLAYBACK_RESTART => self.restart_count += 1,
                    mpv_event_id_MPV_EVENT_FILE_LOADED => {
                        self.is_loaded = true;
                        // After stop, mpv may retain its pause setting without a change event.
                        self.is_paused = self.get_bool_property("pause").unwrap_or(self.is_paused);
                        self.is_ended = false;
                        self.playback_error = None;
                        if let Ok(dur) = self.get_double_property("duration") {
                            self.duration = dur;
                        }
                        if let Ok(fps) = self.get_double_property("estimated-vf-fps") {
                            if fps > 0.0 {
                                self.fps = fps;
                            }
                        }
                    }
                    mpv_event_id_MPV_EVENT_END_FILE => {
                        self.is_ended = true;
                        if let Some(end) = (event.data as *const mpv_event_end_file).as_ref()
                            && end.reason == mpv_end_file_reason_MPV_END_FILE_REASON_ERROR as i32
                        {
                            self.is_loaded = false;
                            self.playback_error = Some(end.error);
                        }
                    }
                    mpv_event_id_MPV_EVENT_PROPERTY_CHANGE => {
                        let prop = &*(event.data as *mut mpv_event_property);
                        let name = CStr::from_ptr(prop.name).to_string_lossy();
                        match name.as_ref() {
                            "time-pos" => {
                                if prop.format == mpv_format_MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                                    self.time_pos = *(prop.data as *const f64);
                                }
                            }
                            "duration" => {
                                if prop.format == mpv_format_MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                                    self.duration = *(prop.data as *const f64);
                                }
                            }
                            "pause" => {
                                if prop.format == mpv_format_MPV_FORMAT_FLAG && !prop.data.is_null() {
                                    self.is_paused = *(prop.data as *const i32) != 0;
                                }
                            }
                            "estimated-vf-fps" => {
                                if prop.format == mpv_format_MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                                    let fps = *(prop.data as *const f64);
                                    if fps > 0.0 {
                                        self.fps = fps;
                                    }
                                }
                            }
                            "eof-reached" => {
                                if prop.format == mpv_format_MPV_FORMAT_FLAG && !prop.data.is_null() {
                                    self.is_ended = *(prop.data as *const i32) != 0;
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

impl Drop for MpvController {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                let _ = self.command_string("stop");
                mpv_terminate_destroy(self.handle);
                self.handle = ptr::null_mut();
            }
        }
    }
}

unsafe fn set_str_property(handle: *mut mpv_handle, name: &str, val: &str) -> Result<()> {
    let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
    let c_val = CString::new(val).map_err(|_| LumieError::InvalidOperation("Invalid property value".to_string()))?;
    unsafe {
        let err = mpv_set_property_string(handle, c_name.as_ptr(), c_val.as_ptr());
        if err < 0 {
            return Err(LumieError::Mpv(err, format!("Failed to set property '{}' to '{}'", name, val)));
        }
    }
    Ok(())
}

unsafe fn observe_prop(handle: *mut mpv_handle, name: &str, format: mpv_format, id: u64) -> Result<()> {
    let c_name = CString::new(name).map_err(|_| LumieError::InvalidOperation("Invalid property name".to_string()))?;
    unsafe {
        let err = mpv_observe_property(handle, id, c_name.as_ptr(), format);
        if err < 0 {
            return Err(LumieError::Mpv(err, format!("Failed to observe property '{}'", name)));
        }
    }
    Ok(())
}
