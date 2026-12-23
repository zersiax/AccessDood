pub fn voice_id_before_dialogue(mut commands: &[u8]) -> Option<u32> {
    if commands.len() > 512 {
        return None;
    }
    let mut voice = None;
    while let Some((&opcode, rest)) = commands.split_first() {
        commands = rest;
        let argument_count = match opcode {
            2 | 3 => {
                voice = None;
                0
            }
            6 => {
                let id = u32::from_le_bytes(commands.get(..4)?.try_into().ok()?);
                voice = (id > 0 && id <= i32::MAX as u32).then_some(id);
                4
            }
            0x0d => 4,
            5 | 7 | 9 | 10 => 2,
            8 => 3,
            0x0b => {
                // A child command can change dialogue/audio state.
                voice = None;
                3
            }
            4 | 0x0e | 0x18 | 0x22 | 0x2c => 5,
            0x78..=0x7c => {
                let end = commands.windows(2).position(|pair| pair == [0, 0])?;
                std::str::from_utf8(&commands[..end]).ok()?;
                voice = None;
                end + 2
            }
            _ => return None,
        };
        commands = commands.get(argument_count..)?;
    }
    voice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_current_voice_and_ignores_preload_of_next_line() {
        let commands = [
            3, 11, 0x17, 0x50, 0, 7, 2, 0, 5, 10, 0, 6, 0xbc, 0x0d, 3, 0, 13, 0xbd, 0x0d, 3, 0,
        ];
        assert_eq!(voice_id_before_dialogue(&commands), Some(200124));
        assert_eq!(voice_id_before_dialogue(&[13, 0xbd, 0x0d, 3, 0]), None);
    }

    #[test]
    fn unvoiced_unknown_and_truncated_commands_have_no_voice_evidence() {
        assert_eq!(voice_id_before_dialogue(&[3, 7, 2, 0, 5, 0xbd, 11]), None);
        assert_eq!(voice_id_before_dialogue(&[6, 1, 0, 0, 0, 3]), None);
        assert_eq!(voice_id_before_dialogue(&[6, 1, 0, 0]), None);
        assert_eq!(voice_id_before_dialogue(&[6, 0, 0, 0, 0]), None);
        assert_eq!(voice_id_before_dialogue(&[99, 6, 1, 0, 0, 0]), None);
        assert_eq!(voice_id_before_dialogue(&[5, 6, 0, 13, 1, 0, 0, 0]), None);
    }
}
