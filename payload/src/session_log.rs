//! One log file per game session, with a size limit.
//!
//! The current session is always `d5_accessibility_payload.log` beside the game
//! executable; the session before it is kept as `...previous.log`. If a session
//! outgrows the limit, its older part moves to `...earlier.log`.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "d5_accessibility_payload.log";
const PREVIOUS_NAME: &str = "d5_accessibility_payload.previous.log";
const EARLIER_NAME: &str = "d5_accessibility_payload.earlier.log";
const VERBOSE_MARKER: &str = "d5_accessibility_verbose.txt";
const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

pub(crate) struct SessionLog {
    directory: PathBuf,
    header: String,
    limit: u64,
    written: u64,
    file: Option<File>,
    pub(crate) verbose: bool,
}

impl SessionLog {
    pub(crate) fn start(directory: &Path, header: String) -> Self {
        Self::with_limit(directory, header, MAX_FILE_BYTES)
    }

    fn with_limit(directory: &Path, header: String, limit: u64) -> Self {
        let _ = fs::rename(directory.join(FILE_NAME), directory.join(PREVIOUS_NAME));
        let _ = fs::remove_file(directory.join(EARLIER_NAME));
        let mut log = Self {
            directory: directory.to_path_buf(),
            header,
            limit,
            written: 0,
            file: None,
            verbose: directory.join(VERBOSE_MARKER).exists(),
        };
        let _ = log.open();
        log
    }

    fn open(&mut self) -> io::Result<()> {
        self.file = None;
        let mut file = File::create(self.directory.join(FILE_NAME))?;
        writeln!(file, "{}", self.header)?;
        self.written = self.header.len() as u64 + 1;
        self.file = Some(file);
        Ok(())
    }

    pub(crate) fn line(&mut self, message: &str) {
        let line = format!("{message}\n");
        if self.file.is_some() && self.written + line.len() as u64 > self.limit {
            // Windows cannot rename a file this process still has open.
            self.file = None;
            let _ = fs::rename(
                self.directory.join(FILE_NAME),
                self.directory.join(EARLIER_NAME),
            );
            let _ = self.open();
        }
        if let Some(file) = self.file.as_mut() {
            // One unbuffered write per line, so a crash loses nothing.
            if file.write_all(line.as_bytes()).is_ok() {
                self.written += line.len() as u64;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("d5_log_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn read(directory: &Path, name: &str) -> String {
        fs::read_to_string(directory.join(name)).unwrap_or_default()
    }

    #[test]
    fn each_session_starts_fresh_and_keeps_the_previous_one() {
        let directory = temp_dir("sessions");
        for session in ["one", "two", "three"] {
            SessionLog::start(&directory, format!("header {session}")).line(session);
        }
        assert_eq!(read(&directory, FILE_NAME), "header three\nthree\n");
        assert_eq!(read(&directory, PREVIOUS_NAME), "header two\ntwo\n");
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn long_session_is_bounded_and_keeps_the_newest_lines() {
        let directory = temp_dir("limit");
        let mut log = SessionLog::with_limit(&directory, "header".into(), 100);
        for index in 0..100 {
            log.line(&format!("line {index:03}"));
        }
        drop(log);
        let current = read(&directory, FILE_NAME);
        let earlier = read(&directory, EARLIER_NAME);
        assert!(current.len() <= 100 && earlier.len() <= 100);
        assert!(current.starts_with("header\n") && earlier.starts_with("header\n"));
        assert!(current.ends_with("line 099\n"));
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn verbose_logging_needs_the_marker_file() {
        let directory = temp_dir("verbose");
        assert!(!SessionLog::start(&directory, "h".into()).verbose);
        fs::write(directory.join(VERBOSE_MARKER), "").unwrap();
        assert!(SessionLog::start(&directory, "h".into()).verbose);
        let _ = fs::remove_dir_all(&directory);
    }
}
