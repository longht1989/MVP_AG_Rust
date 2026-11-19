/// Format seconds as HH:MM:SS.mmm
pub fn format_timecode(seconds: f64) -> String {
    let safe_sec = if seconds.is_nan() || seconds < 0.0 { 0.0 } else { seconds };
    let total_millis = (safe_sec * 1000.0).round() as u64;

    let millis = total_millis % 1000;
    let total_secs = total_millis / 1000;
    let secs = total_secs % 60;
    let total_mins = total_secs / 60;
    let mins = total_mins % 60;
    let hours = total_mins / 60;

    format!("{:02}:{:02}:{:02}.{:03}", hours, mins, secs, millis)
}

/// Calculate frame index from position and FPS
pub fn calculate_frame(position_sec: f64, fps: f64) -> i64 {
    if fps > 0.0 && position_sec >= 0.0 {
        (position_sec * fps).floor() as i64
    } else {
        0
    }
}

/// Calculate total frames from duration and FPS
pub fn calculate_total_frames(duration_sec: f64, fps: f64) -> i64 {
    if fps > 0.0 && duration_sec > 0.0 {
        (duration_sec * fps).round() as i64
    } else {
        0
    }
}

/// Parse jump input string (supports "#1234", "00:01:25.500", "01:25.500", or raw seconds)
pub fn parse_jump_target(input: &str, current_fps: f64) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    // 1. Check frame notation #1234
    if let Some(rest) = trimmed.strip_prefix('#') {
        if let Ok(frame) = rest.parse::<i64>() {
            let fps = if current_fps > 0.0 { current_fps } else { 30.0 };
            return Some((frame as f64) / fps);
        }
    }

    // 2. Large integer > 500 without colon treated as frame index if fps is known
    if !trimmed.contains(':') && !trimmed.contains('.') {
        if let Ok(num) = trimmed.parse::<i64>() {
            if num > 500 && current_fps > 0.0 {
                return Some((num as f64) / current_fps);
            }
        }
    }

    // 3. HH:MM:SS.mmm or MM:SS.mmm
    if trimmed.contains(':') {
        let parts: Vec<&str> = trimmed.split(':').collect();
        match parts.len() {
            3 => {
                let h = parts[0].parse::<f64>().ok()?;
                let m = parts[1].parse::<f64>().ok()?;
                let s = parts[2].parse::<f64>().ok()?;
                return Some(h * 3600.0 + m * 60.0 + s);
            }
            2 => {
                let m = parts[0].parse::<f64>().ok()?;
                let s = parts[1].parse::<f64>().ok()?;
                return Some(m * 60.0 + s);
            }
            _ => {}
        }
    }

    // 4. Raw seconds
    trimmed.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_timecode() {
        assert_eq!(format_timecode(0.0), "00:00:00.000");
        assert_eq!(format_timecode(65.5), "00:01:05.500");
        assert_eq!(format_timecode(3661.123), "01:01:01.123");
    }

    #[test]
    fn test_parse_jump_target() {
        assert_eq!(parse_jump_target("#60", 30.0), Some(2.0));
        assert_eq!(parse_jump_target("00:01:00.000", 30.0), Some(60.0));
        assert_eq!(parse_jump_target("01:30", 30.0), Some(90.0));
        assert_eq!(parse_jump_target("12.5", 30.0), Some(12.5));
    }
}
