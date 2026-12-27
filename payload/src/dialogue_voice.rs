/// Reads the script commands from `start` up to the text rows at `end`.
/// Returns the voice clip played for that text and where the text really
/// starts: the last command's numbers can look like the start of a text row,
/// so `end` may be a few bytes early.
pub fn voice_before_dialogue(bytes: &[u8], start: usize, end: usize) -> (Option<u32>, usize) {
    read_commands(bytes, start, end).unwrap_or((None, end))
}

fn read_commands(bytes: &[u8], mut cursor: usize, end: usize) -> Option<(Option<u32>, usize)> {
    let mut voice = None;
    while cursor < end || (cursor > end && *bytes.get(cursor)? != 0x78) {
        let opcode = *bytes.get(cursor)?;
        cursor += 1;
        let argument_count = match opcode {
            6 => {
                let id = bytes.get(cursor..cursor + 4)?;
                let id = u32::from_le_bytes(id.try_into().ok()?);
                voice = clip_speaks_the_line(id).then_some(id);
                4
            }
            // A new page, choice list or script: an earlier voice is over.
            2 | 3 | 0xfd..=0xff => {
                voice = None;
                0
            }
            0x0b | 0x0c | 0x65 => {
                voice = None;
                3
            }
            0x14 => {
                voice = None;
                1
            }
            0x0d => 4,
            5 | 7 | 9 | 0x0a => 2,
            8 | 0x1e | 0x64 | 0x6e..=0x73 => 3,
            4 | 0x0e | 0x18 | 0x22 | 0x2c => 5,
            0x28 | 0x32 | 0xc9 => 1,
            0x78..=0x7c => {
                let text = bytes.get(cursor..end)?;
                let length = text.windows(2).position(|pair| pair == [0, 0])?;
                std::str::from_utf8(&text[..length]).ok()?;
                voice = None;
                length + 2
            }
            _ => return None,
        };
        cursor += argument_count;
    }
    Some((voice, cursor))
}

/// Many lines without voice acting still play a clip: silence, or a short
/// reaction such as a laugh. Those lines must be read.
fn clip_speaks_the_line(clip: u32) -> bool {
    const SILENCE: u32 = 100_000;
    const FIRST_REACTION: u32 = 10_000_000;
    clip > 0 && clip < FIRST_REACTION && clip != SILENCE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(commands: &[u8]) -> Option<u32> {
        voice_before_dialogue(commands, 0, commands.len()).0
    }

    #[test]
    fn plays_current_voice_and_ignores_preload_of_next_line() {
        let commands = [
            3, 11, 0x17, 0x50, 0, 7, 2, 0, 5, 10, 0, 6, 0xbc, 0x0d, 3, 0, 13, 0xbd, 0x0d, 3, 0,
        ];
        assert_eq!(voice(&commands), Some(200124));
        assert_eq!(voice(&[13, 0xbd, 0x0d, 3, 0]), None);
    }

    #[test]
    fn effects_before_a_line_do_not_hide_its_voice() {
        let commands = [
            3, 0x28, 1, 0x6e, 0x5c, 0xa1, 7, 11, 0x17, 0x27, 0, 0x6e, 0x34, 0xa1, 7, 7, 2, 0, 5,
            0x28, 0, 6, 0xb2, 0x86, 1, 0, 13, 0xb3, 0x86, 1, 0,
        ];
        assert_eq!(voice(&commands), Some(100018));
        assert_eq!(voice(&[6, 1, 0, 0, 0, 0x28, 1]), Some(1));
        assert_eq!(voice(&[6, 1, 0, 0, 0, 0x65, 0, 0, 0]), None);
        assert_eq!(voice(&[6, 1, 0, 0, 0, 0xff]), None);
    }

    #[test]
    fn numbers_that_look_like_text_are_read_as_numbers() {
        // The preloaded clip's number starts with 0x78, like a text row.
        let bytes = [
            6, 0x77, 0x0d, 3, 0, 13, 0x78, 0x0d, 3, 0, 0x78, b'a', 0, 0, 0x79,
        ];
        assert_eq!(voice_before_dialogue(&bytes, 0, 6), (Some(200055), 10));
        assert_eq!(voice_before_dialogue(&bytes, 0, 10), (Some(200055), 10));
        assert_eq!(voice_before_dialogue(&bytes[..9], 0, 6), (None, 6));
    }

    #[test]
    fn unvoiced_unknown_and_truncated_commands_have_no_voice_evidence() {
        assert_eq!(voice(&[3, 7, 2, 0, 5, 0xbd, 11]), None);
        assert_eq!(voice(&[6, 1, 0, 0, 0, 3]), None);
        assert_eq!(voice(&[6, 1, 0, 0]), None);
        assert_eq!(voice(&[6, 0, 0, 0, 0]), None);
        assert_eq!(voice(&[99, 6, 1, 0, 0, 0]), None);
        assert_eq!(voice(&[5, 6, 0, 13, 1, 0, 0, 0]), None);
    }

    #[test]
    fn silent_and_reaction_clips_do_not_count_as_voice() {
        let play = |clip: u32| {
            let mut commands = vec![6];
            commands.extend(clip.to_le_bytes());
            voice(&commands)
        };
        assert_eq!(play(100_000), None);
        assert_eq!(play(10_010_002), None);
        assert_eq!(play(142_140_001), None);
        assert_eq!(play(100_001), Some(100_001));
        assert_eq!(play(9_200_136), Some(9_200_136));
    }
}
