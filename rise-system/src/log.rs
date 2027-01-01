//! The files that say what went wrong, and how long things took.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// How large a log may get, in bytes. It then keeps its newest lines, up to half of this.
const MOST: u64 = 512 * 1024;

/// Adds a line to a log, after the time of day.
pub fn append(file: &Path, message: &str) -> io::Result<()> {
    // One write, so that lines that come at the same time stay whole.
    let line = format!("[{}] {message}\n", now());
    let mut log = OpenOptions::new().create(true).append(true).open(file)?;
    log.write_all(line.as_bytes())?;
    if log.metadata()?.len() > MOST {
        drop(log);
        shorten(file)?;
    }
    Ok(())
}

fn shorten(file: &Path) -> io::Result<()> {
    let mut log = File::open(file)?;
    log.seek(SeekFrom::End(-(MOST as i64 / 2)))?;
    let mut newest = Vec::new();
    log.read_to_end(&mut newest)?;
    drop(log);
    // The first line is most likely cut off.
    let start = newest.iter().position(|&byte| byte == b'\n');
    std::fs::write(file, &newest[start.map_or(0, |at| at + 1)..])
}

/// The time here, as `18:05:09.123`.
#[cfg(windows)]
fn now() -> String {
    // SAFETY: It only gives the time.
    let time = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let (hour, minute, second) = (time.wHour, time.wMinute, time.wSecond);
    format!(
        "{hour:02}:{minute:02}:{second:02}.{:03}",
        time.wMilliseconds
    )
}

#[cfg(unix)]
fn now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let since = since.unwrap_or_default();
    let seconds = libc::time_t::try_from(since.as_secs()).unwrap_or(0);
    // SAFETY: Both are valid for the call, and all zeros is a valid time.
    let time = unsafe {
        let mut time: libc::tm = std::mem::zeroed();
        libc::localtime_r(&seconds, &mut time);
        time
    };
    let (hour, minute, second) = (time.tm_hour, time.tm_min, time.tm_sec);
    format!(
        "{hour:02}:{minute:02}:{second:02}.{:03}",
        since.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_that_grows_too_large_keeps_its_newest_lines() {
        let file = std::env::temp_dir().join(format!("rise-long-log-{}.log", std::process::id()));
        std::fs::write(&file, "an old line\n".repeat(MOST as usize / 12)).expect("written");
        append(&file, "the newest").expect("written");
        let text = std::fs::read_to_string(&file).expect("read");
        let _ = std::fs::remove_file(&file);
        assert!(text.len() as u64 <= MOST / 2);
        assert!(text.starts_with("an old line\n"));
        assert!(text.ends_with("the newest\n"));
    }

    #[test]
    fn a_log_grows_by_lines_with_the_time() {
        let file = std::env::temp_dir().join(format!("rise-log-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&file);
        append(&file, "first").expect("written");
        append(&file, "second").expect("written");
        let text = std::fs::read_to_string(&file).expect("read");
        let _ = std::fs::remove_file(&file);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(&lines[1]["[18:05:09.123] ".len()..], "second");
        assert_eq!(
            (&lines[0][..1], &lines[0][3..4], &lines[0][9..10]),
            ("[", ":", ".")
        );
    }
}
