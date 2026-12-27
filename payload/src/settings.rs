//! Choices that are remembered between game starts, in a small text file
//! beside the game executable.

use std::fs;
use std::io;
use std::path::Path;

const FILE_NAME: &str = "d5_accessibility_settings.txt";
const VOICED_SUBTITLES: &str = "voiced_subtitles";

/// Whether voiced dialogue is read. On unless the file clearly says off.
pub(crate) fn load_voiced_subtitles(directory: &Path) -> bool {
    let text = fs::read_to_string(directory.join(FILE_NAME)).unwrap_or_default();
    !text.lines().any(|line| {
        line.split_once('=').is_some_and(|(name, value)| {
            name.trim() == VOICED_SUBTITLES && value.trim().eq_ignore_ascii_case("off")
        })
    })
}

pub(crate) fn save_voiced_subtitles(directory: &Path, enabled: bool) -> io::Result<()> {
    let value = if enabled { "on" } else { "off" };
    fs::write(
        directory.join(FILE_NAME),
        format!("{VOICED_SUBTITLES}={value}\n"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voiced_subtitle_choice_survives_a_restart() {
        let directory =
            std::env::temp_dir().join(format!("accessdood-settings-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        assert!(load_voiced_subtitles(&directory));
        save_voiced_subtitles(&directory, false).unwrap();
        assert!(!load_voiced_subtitles(&directory));
        save_voiced_subtitles(&directory, true).unwrap();
        assert!(load_voiced_subtitles(&directory));
        fs::write(directory.join(FILE_NAME), "nonsense\r\n").unwrap();
        assert!(load_voiced_subtitles(&directory));
        fs::write(directory.join(FILE_NAME), "voiced_subtitles = Off\r\n").unwrap();
        assert!(!load_voiced_subtitles(&directory));
        fs::remove_dir_all(&directory).unwrap();
        assert!(save_voiced_subtitles(&directory, true).is_err());
    }
}
