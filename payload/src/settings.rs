//! Choices that are remembered between game starts, in a small text file
//! beside the game executable.

use std::fs;
use std::io;
use std::path::Path;

const FILE_NAME: &str = "d5_accessibility_settings.txt";
const VOICED_SUBTITLES: &str = "voiced_subtitles";
const SKILL_DESCRIPTIONS: &str = "skill_descriptions";

fn read(directory: &Path) -> String {
    fs::read_to_string(directory.join(FILE_NAME)).unwrap_or_default()
}

fn choice<'a>(text: &'a str, wanted: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim() == wanted)
        .map(|(_, value)| value.trim())
}

/// Changes one choice and keeps the others.
fn save(directory: &Path, name: &str, enabled: bool) -> io::Result<()> {
    let old = read(directory);
    let mut text = String::new();
    for known in [VOICED_SUBTITLES, SKILL_DESCRIPTIONS] {
        let value = if known == name {
            Some(if enabled { "on" } else { "off" })
        } else {
            choice(&old, known)
        };
        if let Some(value) = value {
            text.push_str(&format!("{known}={value}\n"));
        }
    }
    fs::write(directory.join(FILE_NAME), text)
}

/// Whether voiced dialogue is read. On unless the file clearly says off.
pub(crate) fn load_voiced_subtitles(directory: &Path) -> bool {
    !choice(&read(directory), VOICED_SUBTITLES)
        .is_some_and(|value| value.eq_ignore_ascii_case("off"))
}

pub(crate) fn save_voiced_subtitles(directory: &Path, enabled: bool) -> io::Result<()> {
    save(directory, VOICED_SUBTITLES, enabled)
}

/// Whether skills are read with what they look like. Off unless the file
/// clearly says on.
pub(crate) fn load_skill_descriptions(directory: &Path) -> bool {
    choice(&read(directory), SKILL_DESCRIPTIONS)
        .is_some_and(|value| value.eq_ignore_ascii_case("on"))
}

pub(crate) fn save_skill_descriptions(directory: &Path, enabled: bool) -> io::Result<()> {
    save(directory, SKILL_DESCRIPTIONS, enabled)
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

    #[test]
    fn each_choice_is_kept_when_the_other_changes() {
        let directory =
            std::env::temp_dir().join(format!("accessdood-choices-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        assert!(!load_skill_descriptions(&directory));
        save_voiced_subtitles(&directory, false).unwrap();
        save_skill_descriptions(&directory, true).unwrap();
        assert!(load_skill_descriptions(&directory));
        assert!(!load_voiced_subtitles(&directory));
        save_voiced_subtitles(&directory, true).unwrap();
        assert!(load_skill_descriptions(&directory));
        save_skill_descriptions(&directory, false).unwrap();
        assert!(!load_skill_descriptions(&directory));
        assert!(load_voiced_subtitles(&directory));
        fs::remove_dir_all(&directory).unwrap();
    }
}
