use std::backtrace::Backtrace;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Diagnostics::Debug::{
    SetUnhandledExceptionFilter, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::Threading::ExitProcess;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MB_TASKMODAL, MB_TOPMOST,
};

static CRASH_GUARD: AtomicBool = AtomicBool::new(false);

pub fn setup_crash_handler() {
    // 1. Rust Panic Hook
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // Prevent recursive crash loop
        if CRASH_GUARD.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            unsafe { ExitProcess(1) };
        }

        let backtrace = Backtrace::force_capture();
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Box<Any> unspecified panic payload".to_string()
        };

        let location = info.location().map(|loc| {
            format!("{}:{}:{}", loc.file(), loc.line(), loc.column())
        }).unwrap_or_else(|| "Unknown location".to_string());

        let thread_name = std::thread::current().name().unwrap_or("unnamed").to_string();

        let details = format!(
            "Loại sự cố:             [Rust Panic]\n\
             Thông điệp lỗi:         {}\n\
             Vị trí phát sinh:       {}\n\
             Luồng gặp lỗi:          {}",
            payload, location, thread_name
        );

        if let Some(log_path) = write_crash_log("Rust Panic", &details, &backtrace) {
            show_crash_dialog(&log_path, &payload);
        }

        default_hook(info);
        unsafe { ExitProcess(1) };
    }));

    // 2. Windows Native Structured Exception Handling (SEH)
    unsafe {
        SetUnhandledExceptionFilter(Some(seh_unhandled_exception_filter));
    }
}

unsafe extern "system" fn seh_unhandled_exception_filter(pointers: *const EXCEPTION_POINTERS) -> i32 {
    // Prevent recursive crash loop
    if CRASH_GUARD.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        unsafe { ExitProcess(1) };
    }

    let backtrace = Backtrace::force_capture();

    let mut code_hex = 0u32;
    let mut fault_addr = 0usize;
    let mut memory_violation = String::new();

    unsafe {
        if !pointers.is_null() && !(*pointers).ExceptionRecord.is_null() {
            let rec = &*(*pointers).ExceptionRecord;
            code_hex = rec.ExceptionCode as u32;
            fault_addr = rec.ExceptionAddress as usize;

            if code_hex == 0xC0000005 && rec.NumberParameters >= 2 {
                let op = rec.ExceptionInformation[0];
                let target = rec.ExceptionInformation[1];
                memory_violation = match op {
                    0 => format!("Lỗi ĐỌC bộ nhớ tại địa chỉ không hợp lệ: 0x{:016X}", target),
                    1 => format!("Lỗi GHI bộ nhớ tại địa chỉ không hợp lệ: 0x{:016X}", target),
                    8 => format!("DEP Violation (Thực thi dữ liệu trái phép) tại: 0x{:016X}", target),
                    _ => format!("Truy cập bộ nhớ bất hợp pháp tại: 0x{:016X}", target),
                };
            }
        }
    }

    let code_name = format_exception_code(code_hex);
    let thread_name = std::thread::current().name().unwrap_or("unnamed").to_string();

    let details = format!(
        "Loại sự cố:             [Windows SEH Native Exception]\n\
         Mã lỗi hệ điều hành:    {}\n\
         Địa chỉ chỉ lệnh lỗi:   0x{:016X}\n\
         Chi tiết bộ nhớ:        {}\n\
         Luồng gặp lỗi:          {}",
        code_name,
        fault_addr,
        if memory_violation.is_empty() { "Không áp dụng" } else { &memory_violation },
        thread_name
    );

    if let Some(log_path) = write_crash_log("Windows Native SEH", &details, &backtrace) {
        show_crash_dialog(&log_path, code_name);
    }

    unsafe { ExitProcess(1) };
}

pub fn format_exception_code(code: u32) -> &'static str {
    match code {
        0xC0000005 => "0xC0000005 (EXCEPTION_ACCESS_VIOLATION)",
        0xC000001D => "0xC000001D (EXCEPTION_ILLEGAL_INSTRUCTION)",
        0xC00000FD => "0xC00000FD (EXCEPTION_STACK_OVERFLOW)",
        0x80000003 => "0x80000003 (EXCEPTION_BREAKPOINT)",
        0xC0000008 => "0xC0000008 (EXCEPTION_INVALID_HANDLE)",
        0xC0000094 => "0xC0000094 (EXCEPTION_INT_DIVIDE_BY_ZERO)",
        0xC000008C => "0xC000008C (EXCEPTION_ARRAY_BOUNDS_EXCEEDED)",
        0xC0000025 => "0xC0000025 (EXCEPTION_NONCONTINUABLE_EXCEPTION)",
        _ => "0x???????? (UNKNOWN_NATIVE_EXCEPTION)",
    }
}

pub fn resolve_crash_log_dir() -> PathBuf {
    // 1. Ưu tiên thư mục logs/crashes nằm ngay cạnh file thực thi
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let primary = exe_dir.join("logs").join("crashes");
            if fs::create_dir_all(&primary).is_ok() {
                let test_file = primary.join(".write_test");
                if fs::write(&test_file, b"test").is_ok() {
                    let _ = fs::remove_file(&test_file);
                    return primary;
                }
            }
        }
    }

    // 2. Fallback sang %APPDATA%/LumiePlayer/logs/crashes
    if let Some(proj_dirs) = directories::ProjectDirs::from("com", "Lumie", "LumiePlayer") {
        let fallback = proj_dirs.data_dir().join("logs").join("crashes");
        if fs::create_dir_all(&fallback).is_ok() {
            return fallback;
        }
    }

    // 3. Fallback cuối cùng sang Temp directory
    let temp = std::env::temp_dir().join("LumiePlayer").join("logs").join("crashes");
    let _ = fs::create_dir_all(&temp);
    temp
}

pub fn enforce_log_retention(dir: &Path, max_files: usize) {
    if let Ok(entries) = fs::read_dir(dir) {
        let mut log_files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|name| name.starts_with("crash_") && name.ends_with(".log"))
                        .unwrap_or(false)
            })
            .collect();

        // Tên tệp crash_YYYYMMDD_HHmmss.log sắp xếp theo từ điển đồng nghĩa sắp xếp theo thời gian
        log_files.sort();

        if log_files.len() > max_files {
            let files_to_delete = log_files.len() - max_files;
            for file in &log_files[..files_to_delete] {
                let _ = fs::remove_file(file);
            }
        }
    }
}

pub fn format_timestamp(now: std::time::SystemTime) -> (String, String) {
    let secs = now.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let z = (secs / 86400) as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }

    let tod = secs % 86400;
    let h = tod / 3600;
    let min = (tod % 3600) / 60;
    let s = tod % 60;

    let file_ts = format!("{:04}{:02}{:02}_{:02}{:02}{:02}", y, m, d, h, min, s);
    let display_ts = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, m, d, h, min, s);
    (file_ts, display_ts)
}

fn write_crash_log(category: &str, details: &str, backtrace: &Backtrace) -> Option<PathBuf> {
    let log_dir = resolve_crash_log_dir();
    let now = std::time::SystemTime::now();
    let (file_ts, display_ts) = format_timestamp(now);

    let log_path = log_dir.join(format!("crash_{}.log", file_ts));

    let content = format!(
        "================================================================================\n\
         \x20                   LUMIEPLAYER CRASH REPORT (BÁO CÁO SỰ CỐ)\n\
         ================================================================================\n\
         Thời gian phát sinh:    {}\n\
         Phân loại sự cố:        {}\n\
         Ứng dụng:               LumiePlayer v0.1.0 (Native Rust Edition)\n\
         Mục đích sử dụng:       LƯU HÀNH NỘI BỘ (PROPRIETARY - INTERNAL USE ONLY)\n\
         Hệ điều hành:           Windows x86_64\n\
         \n\
         --------------------------------------------------------------------------------\n\
         1. CHI TIẾT SỰ CỐ (CRASH SUMMARY)\n\
         --------------------------------------------------------------------------------\n\
         {}\n\
         \n\
         --------------------------------------------------------------------------------\n\
         2. STACK BACKTRACE (CHUỖI GỌI HÀM CHI TIẾT)\n\
         --------------------------------------------------------------------------------\n\
         {:?}\n\
         \n\
         ================================================================================\n\
         \x20                   KẾT THÚC BÁO CÁO (END OF CRASH REPORT)\n\
         ================================================================================\n",
        display_ts, category, details, backtrace
    );

    if let Ok(mut f) = File::create(&log_path) {
        let _ = f.write_all(content.as_bytes());
        let _ = f.flush();

        // Tự động duy trì tối đa 20 file gần nhất
        enforce_log_retention(&log_dir, 20);

        Some(log_path)
    } else {
        None
    }
}

fn show_crash_dialog(log_path: &Path, summary: &str) {
    let title = "LumiePlayer - Lỗi Sự Cố (Crash Report)\0";
    let message = format!(
        "Ứng dụng LumiePlayer đã gặp phải sự cố bất ngờ và phải dừng lại.\n\n\
         Mã/Thông điệp lỗi:\n{}\n\n\
         Chi tiết lỗi đã được tự động lưu vào tệp độc lập tại:\n{}\n\n\
         Vui lòng kiểm tra hoặc gửi tệp log trên cho bộ phận kỹ thuật để được hỗ trợ.\0",
        summary,
        log_path.to_string_lossy()
    );

    let wide_title: Vec<u16> = title.encode_utf16().collect();
    let wide_msg: Vec<u16> = message.encode_utf16().collect();

    unsafe {
        MessageBoxW(
            0 as HWND,
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            MB_OK | MB_ICONERROR | MB_TASKMODAL | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}
