use std::ptr;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, CreateSolidBrush, DeleteObject, InvalidateRect, SetWindowRgn};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct VideoHost {
    pub parent_hwnd: HWND,
    pub hwnd_a: HWND,
    pub hwnd_b: HWND,
    pub hwnd_divider: HWND,
    is_visible_a: bool,
    is_visible_b: bool,
    is_visible_divider: bool,
    last_rect_a: (i32, i32, i32, i32),
    last_rect_b: (i32, i32, i32, i32),
    last_rect_divider: (i32, i32, i32, i32),
    clip_a: Option<(i32, i32, i32, i32)>,
    clip_b: Option<(i32, i32, i32, i32)>,
}

unsafe impl Send for VideoHost {}
unsafe impl Sync for VideoHost {}

#[cfg(test)]
mod clip_tests {
    use super::*;
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::GetWindowRgnBox;

    #[test]
    fn clip_cache_tracks_successful_region_changes() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let hwnd = unsafe {
            CreateWindowExW(0, class.as_ptr(), ptr::null(), WS_POPUP,
                0, 0, 100, 100, ptr::null_mut(), ptr::null_mut(), ptr::null_mut(), ptr::null())
        };
        assert!(!hwnd.is_null());

        let mut applied = None;
        let mut bounds = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        VideoHost::update_clip(hwnd, &mut applied, Some((0, 0, 50, 100)));
        VideoHost::update_clip(hwnd, &mut applied, Some((0, 0, 50, 100)));
        let first = applied;
        VideoHost::update_clip(hwnd, &mut applied, Some((0, 0, 80, 100)));
        let changed = unsafe { GetWindowRgnBox(hwnd, &mut bounds) };
        let right = bounds.right;
        VideoHost::update_clip(hwnd, &mut applied, None);
        let cleared = unsafe { GetWindowRgnBox(hwnd, &mut bounds) };
        unsafe { DestroyWindow(hwnd) };

        assert_eq!(first, Some((0, 0, 50, 100)));
        assert_ne!(changed, 0);
        assert_eq!(right, 80);
        assert_eq!(cleared, 0);
        assert_eq!(applied, None);

        VideoHost::update_clip(ptr::null_mut(), &mut applied, Some((0, 0, 50, 100)));
        assert_eq!(applied, None);
    }
}

struct EnumParam {
    target_pid: u32,
    found_hwnd: HWND,
}

unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let param = &mut *(lparam as *mut EnumParam);
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == param.target_pid {
            let mut title = [0u16; 256];
            let len = GetWindowTextW(hwnd, title.as_mut_ptr(), 256);
            if len > 0 {
                let title_str = String::from_utf16_lossy(&title[..len as usize]);
                if title_str.contains("LumiePlayer") {
                    param.found_hwnd = hwnd;
                    return 0; // stop enumeration
                }
            }
            if param.found_hwnd.is_null() {
                param.found_hwnd = hwnd;
            }
        }
        1 // continue
    }
}

unsafe extern "system" fn video_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1, // Prevent GDI from erasing background (prevents white/black flicker)
        WM_NCHITTEST => HTTRANSPARENT as LRESULT, // Forward all mouse clicks/scroll/drags to parent egui window!
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn divider_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        // Transparent to hit-testing so egui handles cursor changes and drag-splitting cleanly
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

impl VideoHost {
    pub fn try_init() -> Option<Self> {
        unsafe {
            let current_pid = GetCurrentProcessId();
            let mut param = EnumParam {
                target_pid: current_pid,
                found_hwnd: ptr::null_mut(),
            };

            EnumWindows(Some(enum_windows_callback), &mut param as *mut _ as LPARAM);

            if param.found_hwnd.is_null() {
                return None;
            }

            let parent = param.found_hwnd;
            let hinstance = GetModuleHandleW(ptr::null());

            // Ensure parent window has WS_CLIPCHILDREN so parent's OpenGL context never paints over child windows!
            let parent_style = GetWindowLongW(parent, GWL_STYLE) as u32;
            if (parent_style & WS_CLIPCHILDREN) == 0 {
                SetWindowLongW(parent, GWL_STYLE, (parent_style | WS_CLIPCHILDREN) as i32);
            }

            // Force native Windows Titlebar and borders to Dark Mode
            enable_window_dark_mode(parent);

            // Bind native Windows Taskbar and Titlebar icon from embedded resource
            let hicon = LoadIconW(hinstance, 1 as *const u16);
            if !hicon.is_null() {
                SendMessageW(parent, WM_SETICON, 1, hicon as isize);
                SendMessageW(parent, WM_SETICON, 0, hicon as isize);
            }

            // Register dedicated window class for video with no background brush and transparent hit-testing
            let class_name: Vec<u16> = "LumieVideoHostClass\0".encode_utf16().collect();
            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.style = CS_HREDRAW | CS_VREDRAW;
            wc.lpfnWndProc = Some(video_wnd_proc);
            wc.hInstance = hinstance;
            wc.hbrBackground = ptr::null_mut(); // No background brush -> zero redraw erase!
            wc.lpszClassName = class_name.as_ptr();

            RegisterClassExW(&wc);

            let title_a: Vec<u16> = "LumieMpvHostA\0".encode_utf16().collect();
            let title_b: Vec<u16> = "LumieMpvHostB\0".encode_utf16().collect();

            // Style: WS_CHILD | WS_CLIPSIBLINGS, No WS_EX_TRANSPARENT (WM_NCHITTEST handles transparency without paint recursion!)
            let style = WS_CHILD | WS_CLIPSIBLINGS;

            let hwnd_a = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title_a.as_ptr(),
                style,
                0,
                0,
                100,
                100,
                parent,
                ptr::null_mut(),
                hinstance,
                ptr::null(),
            );

            let hwnd_b = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title_b.as_ptr(),
                style,
                0,
                0,
                100,
                100,
                parent,
                ptr::null_mut(),
                hinstance,
                ptr::null(),
            );

            // Register a dedicated divider with the same accent as the timeline.
            let div_class_name: Vec<u16> = "LumieDividerClass\0".encode_utf16().collect();
            let mut wc_div: WNDCLASSEXW = std::mem::zeroed();
            wc_div.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc_div.style = CS_HREDRAW | CS_VREDRAW;
            wc_div.lpfnWndProc = Some(divider_wnd_proc);
            wc_div.hInstance = hinstance;
            let accent = crate::ui::theme::MONOKAI_GREEN;
            let divider_color = u32::from_le_bytes([accent.r(), accent.g(), accent.b(), 0]);
            wc_div.hbrBackground = CreateSolidBrush(divider_color);
            wc_div.lpszClassName = div_class_name.as_ptr();
            RegisterClassExW(&wc_div);

            let title_div: Vec<u16> = "LumieCompareDivider\0".encode_utf16().collect();
            let hwnd_divider = CreateWindowExW(
                0,
                div_class_name.as_ptr(),
                title_div.as_ptr(),
                style,
                -10000,
                -10000,
                3,
                3,
                parent,
                ptr::null_mut(),
                hinstance,
                ptr::null(),
            );

            if hwnd_a.is_null() || hwnd_b.is_null() || hwnd_divider.is_null() {
                if !hwnd_a.is_null() {
                    DestroyWindow(hwnd_a);
                }
                if !hwnd_b.is_null() {
                    DestroyWindow(hwnd_b);
                }
                if !hwnd_divider.is_null() {
                    DestroyWindow(hwnd_divider);
                }
                return None;
            }

            // Park hwnd_b and hwnd_divider off-screen immediately so their swapchains/surfaces never peek through
            SetWindowPos(
                hwnd_b,
                ptr::null_mut(),
                -10000,
                -10000,
                1,
                1,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW,
            );
            ShowWindow(hwnd_divider, SW_HIDE);

            Some(Self {
                parent_hwnd: parent,
                hwnd_a,
                hwnd_b,
                hwnd_divider,
                is_visible_a: false,
                is_visible_b: false,
                is_visible_divider: false,
                last_rect_a: (0, 0, 0, 0),
                last_rect_b: (-10000, -10000, 1, 1),
                last_rect_divider: (-10000, -10000, 1, 1),
                clip_a: None,
                clip_b: None,
            })
        }
    }

    pub fn set_geometry_a(&mut self, x: i32, y: i32, w: i32, h: i32, visible: bool) {
        unsafe {
            if !visible {
                if self.is_visible_a {
                    ShowWindow(self.hwnd_a, SW_HIDE);
                    self.is_visible_a = false;
                    self.last_rect_a = (0, 0, 0, 0);
                }
                return;
            }

            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS | SWP_NOREDRAW;

            if !self.is_visible_a {
                ShowWindow(self.hwnd_a, SW_SHOW);
                self.is_visible_a = true;
            }

            if self.last_rect_a != (x, y, w, h) {
                self.last_rect_a = (x, y, w, h);
                SetWindowPos(
                    self.hwnd_a,
                    ptr::null_mut(),
                    x,
                    y,
                    w.max(1),
                    h.max(1),
                    flags,
                );
            }
        }
    }

    pub fn set_geometry_b(&mut self, x: i32, y: i32, w: i32, h: i32, visible: bool) {
        unsafe {
            if !visible {
                if self.is_visible_b {
                    ShowWindow(self.hwnd_b, SW_HIDE);
                    self.is_visible_b = false;
                }
                if self.last_rect_b != (-10000, -10000, 1, 1) {
                    self.last_rect_b = (-10000, -10000, 1, 1);
                    SetWindowPos(
                        self.hwnd_b,
                        ptr::null_mut(),
                        -10000,
                        -10000,
                        1,
                        1,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS | SWP_NOREDRAW | SWP_HIDEWINDOW,
                    );
                }
                return;
            }

            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS | SWP_NOREDRAW;

            if !self.is_visible_b {
                ShowWindow(self.hwnd_b, SW_SHOW);
                self.is_visible_b = true;
            }

            if self.last_rect_b != (x, y, w, h) {
                self.last_rect_b = (x, y, w, h);
                SetWindowPos(
                    self.hwnd_b,
                    ptr::null_mut(),
                    x,
                    y,
                    w.max(1),
                    h.max(1),
                    flags,
                );
            }
        }
    }

    pub fn set_clip_region_a(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        Self::update_clip(self.hwnd_a, &mut self.clip_a, Some((x1, y1, x2, y2)));
    }

    pub fn set_clip_region_b(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        Self::update_clip(self.hwnd_b, &mut self.clip_b, Some((x1, y1, x2, y2)));
    }

    pub fn clear_clip_a(&mut self) {
        Self::update_clip(self.hwnd_a, &mut self.clip_a, None);
    }

    pub fn clear_clip_b(&mut self) {
        Self::update_clip(self.hwnd_b, &mut self.clip_b, None);
    }

    fn update_clip(
        hwnd: HWND,
        applied: &mut Option<(i32, i32, i32, i32)>,
        clip: Option<(i32, i32, i32, i32)>,
    ) {
        if *applied == clip {
            return;
        }

        unsafe {
            let region = if let Some((x1, y1, x2, y2)) = clip {
                let region = CreateRectRgn(x1, y1, x2, y2);
                if region.is_null() {
                    return;
                }
                region
            } else {
                ptr::null_mut()
            };

            // Windows owns the region only after SetWindowRgn succeeds.
            if SetWindowRgn(hwnd, region, 1) != 0 {
                *applied = clip;
            } else if !region.is_null() {
                DeleteObject(region);
            }
        }
    }

    /// Positions and brings the crisp 3px Monokai Cyan split divider child HWND on top of both video HWNDs.
    pub fn set_divider_geometry(&mut self, x: i32, y: i32, w: i32, h: i32, visible: bool) {
        unsafe {
            if !visible {
                if self.is_visible_divider {
                    ShowWindow(self.hwnd_divider, SW_HIDE);
                    self.is_visible_divider = false;
                }
                if self.last_rect_divider != (-10000, -10000, 1, 1) {
                    self.last_rect_divider = (-10000, -10000, 1, 1);
                    SetWindowPos(
                        self.hwnd_divider,
                        ptr::null_mut(),
                        -10000,
                        -10000,
                        1,
                        1,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW,
                    );
                }
                return;
            }

            let needs_show = !self.is_visible_divider;
            if needs_show {
                ShowWindow(self.hwnd_divider, SW_SHOW);
                self.is_visible_divider = true;
            }

            let target = (x, y, w.max(1), h.max(1));
            if self.last_rect_divider != target || needs_show {
                self.last_rect_divider = target;
                // HWND_TOP (null) guarantees the divider sits cleanly above hwnd_a and hwnd_b
                SetWindowPos(
                    self.hwnd_divider,
                    ptr::null_mut(),
                    target.0,
                    target.1,
                    target.2,
                    target.3,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                InvalidateRect(self.hwnd_divider, ptr::null(), 1);
            }
        }
    }

    pub fn hide_all(&mut self) {
        unsafe {
            if self.is_visible_a {
                ShowWindow(self.hwnd_a, SW_HIDE);
                self.is_visible_a = false;
            }
            if self.is_visible_b {
                ShowWindow(self.hwnd_b, SW_HIDE);
                self.is_visible_b = false;
            }
            if self.is_visible_divider {
                ShowWindow(self.hwnd_divider, SW_HIDE);
                self.is_visible_divider = false;
            }
            self.last_rect_a = (0, 0, 0, 0);
            self.last_rect_b = (0, 0, 0, 0);
            self.last_rect_divider = (-10000, -10000, 1, 1);
        }
    }
}

impl Drop for VideoHost {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd_a.is_null() {
                DestroyWindow(self.hwnd_a);
            }
            if !self.hwnd_b.is_null() {
                DestroyWindow(self.hwnd_b);
            }
            if !self.hwnd_divider.is_null() {
                DestroyWindow(self.hwnd_divider);
            }
        }
    }
}

/// Opens a command menu at a point in the parent window's client area.
pub fn show_toolbar_popup(
    parent: HWND,
    client_anchor: [i32; 2],
    entries: &[(String, bool)],
) -> Option<usize> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, MF_CHECKED, MF_STRING,
        TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_TOPALIGN, TrackPopupMenu,
    };

    let mut anchor = POINT { x: client_anchor[0], y: client_anchor[1] };
    unsafe {
        if parent.is_null() || ClientToScreen(parent, &mut anchor) == 0 {
            return None;
        }
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        for (index, (label, checked)) in entries.iter().enumerate() {
            let label: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
            let flags = MF_STRING | if *checked { MF_CHECKED } else { 0 };
            if AppendMenuW(menu, flags, index + 1, label.as_ptr()) == 0 {
                DestroyMenu(menu);
                return None;
            }
        }
        let command = TrackPopupMenu(
            menu,
            TPM_NONOTIFY | TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
            anchor.x,
            anchor.y,
            0,
            parent,
            ptr::null(),
        );
        DestroyMenu(menu);
        (command as usize).checked_sub(1).filter(|index| *index < entries.len())
    }
}

/// Displays a native Win32 popup context menu on top of the video HWNDs.
/// Because it is a top-level popup window (#32768), it floats above all child HWNDs (mpv D3D surface).
#[cfg(windows)]
pub fn show_viewport_context_menu(zoom_pct: i32) -> u32 {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, GetForegroundWindow,
        MF_GRAYED, MF_SEPARATOR, MF_STRING, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON,
        TPM_TOPALIGN, TrackPopupMenu,
    };

    unsafe {
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return 0;
        }

        let to_wide = |s: &str| -> Vec<u16> {
            s.encode_utf16().chain(std::iter::once(0)).collect()
        };

        // Header showing current zoom (grayed / disabled)
        let header = format!("Video Preview (Zoom: {}%)", zoom_pct);
        AppendMenuW(hmenu, MF_STRING | MF_GRAYED, 0, to_wide(&header).as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());

        // Actions
        AppendMenuW(hmenu, MF_STRING, 106, to_wide("Copy Current Time").as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, 101, to_wide("Reset Zoom (100%)").as_ptr());
        AppendMenuW(hmenu, MF_STRING, 102, to_wide("Fit Video to Preview").as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, 103, to_wide("Zoom In (+15%)").as_ptr());
        AppendMenuW(hmenu, MF_STRING, 104, to_wide("Zoom Out (-15%)").as_ptr());

        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, 105, to_wide("Color Settings...").as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let hwnd = GetForegroundWindow();

        let cmd = TrackPopupMenu(
            hmenu,
            TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            ptr::null(),
        );

        DestroyMenu(hmenu);
        cmd as u32
    }
}

#[cfg(windows)]
unsafe fn enable_window_dark_mode(hwnd: HWND) {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    unsafe {
        let dwm_module = LoadLibraryA(b"dwmapi.dll\0".as_ptr());
        if !dwm_module.is_null() {
            let func_ptr = GetProcAddress(dwm_module, b"DwmSetWindowAttribute\0".as_ptr());
            if let Some(dwm_set_attr) = func_ptr {
                type DwmSetAttrFn = unsafe extern "system" fn(
                    HWND,
                    u32,
                    *const std::ffi::c_void,
                    u32,
                ) -> i32;
                let dwm_set_attr: DwmSetAttrFn = std::mem::transmute(dwm_set_attr);
                let dark_mode: BOOL = 1;
                // 20 = DWMWA_USE_IMMERSIVE_DARK_MODE (Windows 10 20H1+ and Windows 11)
                let _ = dwm_set_attr(hwnd, 20, &dark_mode as *const _ as *const _, std::mem::size_of::<BOOL>() as u32);
                // 19 = DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1 (Windows 10 1809 - 1909)
                let _ = dwm_set_attr(hwnd, 19, &dark_mode as *const _ as *const _, std::mem::size_of::<BOOL>() as u32);
            }
        }
    }
}

#[cfg(not(windows))]
unsafe fn enable_window_dark_mode(_hwnd: HWND) {}

pub const VIDEO_EXTENSIONS: &[&str] = &[
    ".mp4", ".mov", ".mkv", ".avi", ".webm", ".flv", ".wmv", ".ts", ".m4v", ".mpg", ".mpeg",
];

/// Builds the Windows Registry command template (`"<exe_path>" "%1"`) for Open With.
pub fn build_open_with_command(exe_path: &std::path::Path) -> String {
    format!("\"{}\" \"%1\"", exe_path.display())
}

#[derive(Debug, Clone, Default)]
pub struct OpenWithStatus {
    pub is_registered: bool,
    pub matches_current_exe: bool,
    pub exe_path_display: String,
}

#[cfg(windows)]
fn current_exe_info() -> (std::path::PathBuf, String) {
    let exe_path = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("LumiePlayer.exe"));
    let exe_name = exe_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("LumiePlayer.exe")
        .to_string();
    (exe_path, exe_name)
}

#[cfg(windows)]
fn to_wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
unsafe fn set_hkcu_value(subkey: &str, value_name: Option<&str>, reg_type: u32, data_ptr: *const u8, byte_len: u32) -> Result<(), u32> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    };

    let subkey_w = to_wide_z(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, subkey_w.as_ptr(), &mut hkey) };
    if status != 0 {
        return Err(status);
    }

    let val_w = value_name.map(to_wide_z);
    let val_ptr = val_w.as_ref().map_or(ptr::null(), |v| v.as_ptr());

    let set_status = unsafe { RegSetValueExW(hkey, val_ptr, 0, reg_type, data_ptr, byte_len) };
    unsafe { RegCloseKey(hkey); }

    if set_status != 0 {
        Err(set_status)
    } else {
        Ok(())
    }
}

#[cfg(windows)]
unsafe fn set_hkcu_sz_value(subkey: &str, value_name: Option<&str>, data: &str) -> Result<(), u32> {
    use windows_sys::Win32::System::Registry::REG_SZ;
    let data_w = to_wide_z(data);
    let byte_len = (data_w.len() * std::mem::size_of::<u16>()) as u32;
    unsafe { set_hkcu_value(subkey, value_name, REG_SZ, data_w.as_ptr() as *const u8, byte_len) }
}

#[cfg(windows)]
unsafe fn set_hkcu_none_value(subkey: &str, value_name: &str) -> Result<(), u32> {
    use windows_sys::Win32::System::Registry::REG_NONE;
    unsafe { set_hkcu_value(subkey, Some(value_name), REG_NONE, ptr::null(), 0) }
}

#[cfg(windows)]
unsafe fn delete_hkcu_value(subkey: &str, value_name: &str) {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE,
    };
    let subkey_w = to_wide_z(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) } == 0 {
        let val_w = to_wide_z(value_name);
        unsafe {
            let _ = RegDeleteValueW(hkey, val_w.as_ptr());
            RegCloseKey(hkey);
        }
    }
}

#[cfg(windows)]
unsafe fn read_hkcu_default_sz(subkey: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
    };

    let subkey_w = to_wide_z(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) } != 0 {
        return None;
    }

    let mut reg_type: u32 = 0;
    let mut byte_len: u32 = 0;
    let q1 = unsafe { RegQueryValueExW(hkey, ptr::null(), ptr::null_mut(), &mut reg_type, ptr::null_mut(), &mut byte_len) };
    if q1 != 0 || reg_type != REG_SZ || byte_len < 2 {
        unsafe { RegCloseKey(hkey); }
        return None;
    }

    let mut buf = vec![0u16; (byte_len as usize + 1) / 2];
    let q2 = unsafe {
        RegQueryValueExW(
            hkey,
            ptr::null(),
            ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    unsafe { RegCloseKey(hkey); }
    if q2 != 0 {
        return None;
    }

    while buf.last() == Some(&0) {
        buf.pop();
    }
    Some(String::from_utf16_lossy(&buf))
}

pub const LUMIE_PROG_ID: &str = "LumiePlayer.Video";

#[cfg(windows)]
pub fn get_open_with_status() -> OpenWithStatus {
    let (exe_path, exe_name) = current_exe_info();
    let expected_cmd = build_open_with_command(&exe_path);
    let app_cmd_key = format!("Software\\Classes\\Applications\\{}\\shell\\open\\command", exe_name);
    let prog_cmd_key = format!("Software\\Classes\\{}\\shell\\open\\command", LUMIE_PROG_ID);
    let reg_app_cmd = unsafe { read_hkcu_default_sz(&app_cmd_key) };
    let reg_prog_cmd = unsafe { read_hkcu_default_sz(&prog_cmd_key) };

    let matches_app = reg_app_cmd.as_deref().map_or(false, |c| c.eq_ignore_ascii_case(&expected_cmd));
    let matches_prog = reg_prog_cmd.as_deref().map_or(false, |c| c.eq_ignore_ascii_case(&expected_cmd));

    OpenWithStatus {
        is_registered: reg_app_cmd.is_some() || reg_prog_cmd.is_some(),
        matches_current_exe: matches_app && matches_prog,
        exe_path_display: exe_path.display().to_string(),
    }
}

/// Registers LumiePlayer in per-user HKCU Windows "Open with" menu via ProgID, OpenWithProgids,
/// RegisteredApplications Capabilities, and Applications\<exe> (no Administrator privileges required).
#[cfg(windows)]
pub fn register_open_with() -> Result<String, String> {
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

    let (exe_path, exe_name) = current_exe_info();
    let app_root = format!("Software\\Classes\\Applications\\{}", exe_name);
    let prog_root = format!("Software\\Classes\\{}", LUMIE_PROG_ID);
    let cap_root = "Software\\LumiePlayer\\Capabilities";
    let cmd = build_open_with_command(&exe_path);
    let icon_val = format!("\"{}\",0", exe_path.display());

    unsafe {
        // 1. Register ProgID (required by Windows 10/11 OpenWithProgids enumeration)
        set_hkcu_sz_value(&prog_root, None, "LumiePlayer Video File")
            .map_err(|e| format!("Registry error ({}) tại {}", e, prog_root))?;
        set_hkcu_sz_value(&prog_root, Some("FriendlyTypeName"), "LumiePlayer Video File")
            .map_err(|e| format!("Registry error ({}) tại FriendlyTypeName", e))?;
        set_hkcu_sz_value(&format!("{}\\DefaultIcon", prog_root), None, &icon_val)
            .map_err(|e| format!("Registry error ({}) tại ProgID DefaultIcon", e))?;
        set_hkcu_sz_value(&format!("{}\\shell", prog_root), None, "open")
            .map_err(|e| format!("Registry error ({}) tại ProgID shell", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open", prog_root), None, "Open with LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại ProgID shell\\open", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open", prog_root), Some("FriendlyAppName"), "LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại ProgID FriendlyAppName", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open", prog_root), Some("Icon"), &icon_val)
            .map_err(|e| format!("Registry error ({}) tại ProgID shell Icon", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open\\command", prog_root), None, &cmd)
            .map_err(|e| format!("Registry error ({}) tại ProgID command", e))?;

        // 2. Register Default Programs Capabilities + HKCU RegisteredApplications
        set_hkcu_sz_value(cap_root, Some("ApplicationName"), "LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại Capabilities", e))?;
        set_hkcu_sz_value(cap_root, Some("ApplicationDescription"), "LumiePlayer - Video Inspection & Comparison")
            .map_err(|e| format!("Registry error ({}) tại ApplicationDescription", e))?;
        set_hkcu_sz_value("Software\\RegisteredApplications", Some("LumiePlayer"), cap_root)
            .map_err(|e| format!("Registry error ({}) tại RegisteredApplications", e))?;

        // 3. Register Applications\<exe>
        set_hkcu_sz_value(&app_root, Some("FriendlyAppName"), "LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại {}", e, app_root))?;
        set_hkcu_sz_value(&app_root, Some("ApplicationCompany"), "LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại ApplicationCompany", e))?;
        set_hkcu_sz_value(&format!("{}\\DefaultIcon", app_root), None, &icon_val)
            .map_err(|e| format!("Registry error ({}) tại DefaultIcon", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open", app_root), None, "Open with LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại shell\\open", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open", app_root), Some("FriendlyAppName"), "LumiePlayer")
            .map_err(|e| format!("Registry error ({}) tại FriendlyAppName", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open", app_root), Some("Icon"), &icon_val)
            .map_err(|e| format!("Registry error ({}) tại Icon", e))?;
        set_hkcu_sz_value(&format!("{}\\shell\\open\\command", app_root), None, &cmd)
            .map_err(|e| format!("Registry error ({}) tại command", e))?;

        // 4. Bind every video extension via OpenWithProgids (REG_NONE), FileAssociations, SupportedTypes, and OpenWithList
        let supported_key = format!("{}\\SupportedTypes", app_root);
        let file_assoc_key = format!("{}\\FileAssociations", cap_root);
        for ext in VIDEO_EXTENSIONS {
            let _ = set_hkcu_sz_value(&supported_key, Some(ext), "");
            let _ = set_hkcu_sz_value(&file_assoc_key, Some(ext), LUMIE_PROG_ID);
            let owp_key = format!("Software\\Classes\\{}\\OpenWithProgids", ext);
            let _ = set_hkcu_none_value(&owp_key, LUMIE_PROG_ID);
            let owl_key = format!("Software\\Classes\\{}\\OpenWithList\\{}", ext, exe_name);
            let _ = set_hkcu_sz_value(&owl_key, None, "");
        }

        SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, ptr::null(), ptr::null());
    }

    Ok(format!("Đã thêm {} vào menu Windows 'Open with'", exe_name))
}

/// Removes LumiePlayer entries from per-user HKCU Windows "Open with" menu.
#[cfg(windows)]
pub fn unregister_open_with() -> Result<String, String> {
    use windows_sys::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

    let (_exe_path, exe_name) = current_exe_info();
    let app_root = format!("Software\\Classes\\Applications\\{}", exe_name);
    let prog_root = format!("Software\\Classes\\{}", LUMIE_PROG_ID);

    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, to_wide_z(&app_root).as_ptr());
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, to_wide_z(&prog_root).as_ptr());
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, to_wide_z("Software\\LumiePlayer").as_ptr());
        delete_hkcu_value("Software\\RegisteredApplications", "LumiePlayer");

        for ext in VIDEO_EXTENSIONS {
            let owp_key = format!("Software\\Classes\\{}\\OpenWithProgids", ext);
            delete_hkcu_value(&owp_key, LUMIE_PROG_ID);
            let owl_key = format!("Software\\Classes\\{}\\OpenWithList\\{}", ext, exe_name);
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, to_wide_z(&owl_key).as_ptr());
        }
        SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, ptr::null(), ptr::null());
    }

    Ok(format!("Đã gỡ {} khỏi menu Windows 'Open with'", exe_name))
}

#[cfg(not(windows))]
pub fn get_open_with_status() -> OpenWithStatus {
    OpenWithStatus::default()
}

#[cfg(not(windows))]
pub fn register_open_with() -> Result<String, String> {
    Err("Windows Registry is only supported on Windows".to_string())
}

#[cfg(not(windows))]
pub fn unregister_open_with() -> Result<String, String> {
    Err("Windows Registry is only supported on Windows".to_string())
}



/// Reports HDR state for the monitor hosting a video HWND.
/// Unknown state fails closed for explicit HDR output.
#[cfg(windows)]
pub fn hdr_enabled(hwnd: isize) -> Option<bool> {
    use windows_sys::Win32::Devices::Display::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    unsafe {
        let monitor = MonitorFromWindow(hwnd as _, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFOEXW = std::mem::zeroed();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(monitor, &mut info.monitorInfo) == 0 { return None; }
        // Retry if display configuration changes between sizing and querying.
        for _ in 0..3 {
            let (mut path_count, mut mode_count) = (0, 0);
            if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) != 0 { return None; }
            let mut paths = vec![std::mem::zeroed::<DISPLAYCONFIG_PATH_INFO>(); path_count as usize];
            let mut modes = vec![std::mem::zeroed::<DISPLAYCONFIG_MODE_INFO>(); mode_count as usize];
            let error = QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut path_count, paths.as_mut_ptr(), &mut mode_count, modes.as_mut_ptr(), std::ptr::null_mut());
            if error == 122 { continue; }
            if error != 0 { return None; }
            let mut matched = false;
            for path in paths.iter().take(path_count as usize) {
                let mut name: DISPLAYCONFIG_SOURCE_DEVICE_NAME = std::mem::zeroed();
                name.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, size: std::mem::size_of_val(&name) as u32, adapterId: path.sourceInfo.adapterId, id: path.sourceInfo.id };
                if DisplayConfigGetDeviceInfo(&mut name.header) != 0 || name.viewGdiDeviceName != info.szDevice { continue; }
                matched = true;
                // windows-sys 0.59 predates this SDK structure. Layout follows wingdi.h.
                #[repr(C)]
                struct AdvancedColorInfo2 {
                    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
                    flags: u32,
                    encoding: i32,
                    bits_per_channel: u32,
                    active_mode: i32,
                }
                let mut color2: AdvancedColorInfo2 = std::mem::zeroed();
                color2.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: 15, size: std::mem::size_of_val(&color2) as u32, adapterId: path.targetInfo.adapterId, id: path.targetInfo.id };
                if DisplayConfigGetDeviceInfo(&mut color2.header) == 0 {
                    if color2.active_mode != 2 { return Some(false); }
                    continue;
                }
                let mut color: DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO = std::mem::zeroed();
                color.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, size: std::mem::size_of_val(&color) as u32, adapterId: path.targetInfo.adapterId, id: path.targetInfo.id };
                if DisplayConfigGetDeviceInfo(&mut color.header) != 0 { return None; }
                // Legacy API conflates HDR with WCG. Reject WCG-only and policy-disabled modes.
                if color.Anonymous.value & 0b1111 != 0b0011 { return Some(false); }
            }
            return if matched { Some(true) } else { None };
        }
        None
    }
}
