use std::ptr;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct VideoHost {
    pub parent_hwnd: HWND,
    pub hwnd_a: HWND,
    pub hwnd_b: HWND,
    is_visible_a: bool,
    is_visible_b: bool,
    last_rect_a: (i32, i32, i32, i32),
    last_rect_b: (i32, i32, i32, i32),
}

unsafe impl Send for VideoHost {}
unsafe impl Sync for VideoHost {}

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

            if hwnd_a.is_null() || hwnd_b.is_null() {
                if !hwnd_a.is_null() {
                    DestroyWindow(hwnd_a);
                }
                if !hwnd_b.is_null() {
                    DestroyWindow(hwnd_b);
                }
                return None;
            }

            // Park hwnd_b off-screen immediately so its swapchain never peeks through
            SetWindowPos(
                hwnd_b,
                ptr::null_mut(),
                -10000,
                -10000,
                1,
                1,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW,
            );

            Some(Self {
                parent_hwnd: parent,
                hwnd_a,
                hwnd_b,
                is_visible_a: false,
                is_visible_b: false,
                last_rect_a: (0, 0, 0, 0),
                last_rect_b: (-10000, -10000, 1, 1),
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
        unsafe {
            let rgn = CreateRectRgn(x1, y1, x2, y2);
            SetWindowRgn(self.hwnd_a, rgn, 1);
        }
    }

    pub fn set_clip_region_b(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        unsafe {
            let rgn = CreateRectRgn(x1, y1, x2, y2);
            SetWindowRgn(self.hwnd_b, rgn, 1);
        }
    }

    pub fn clear_clip_a(&mut self) {
        unsafe {
            SetWindowRgn(self.hwnd_a, ptr::null_mut(), 1);
        }
    }

    pub fn clear_clip_b(&mut self) {
        unsafe {
            SetWindowRgn(self.hwnd_b, ptr::null_mut(), 1);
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
            self.last_rect_a = (0, 0, 0, 0);
            self.last_rect_b = (0, 0, 0, 0);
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
        }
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
        AppendMenuW(hmenu, MF_STRING, 101, to_wide("Reset Zoom (100%)").as_ptr());
        AppendMenuW(hmenu, MF_STRING, 102, to_wide("Fit Video to Preview").as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, 103, to_wide("Zoom In (+15%)").as_ptr());
        AppendMenuW(hmenu, MF_STRING, 104, to_wide("Zoom Out (-15%)").as_ptr());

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


