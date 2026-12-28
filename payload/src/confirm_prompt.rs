//! Yes/No prompts.

use super::*;

const MANAGER_PTR_OFFSET: usize = 0xB8_28C0;
const MANAGER_TASK_RANGES: [std::ops::Range<usize>; 2] = [0..0x200, 0x208..0x408];
const POPUP_VTABLE_OFFSET: usize = 0x98_A038;
const POPUP_SIZE: usize = 0x640;
const POPUP_LINES: usize = 0x28;
const POPUP_LINE_STRIDE: usize = 0x2E8;
const POPUP_LINE_LEN: usize = 0x80;
const POPUP_MAX_LINES: usize = 2;
const POPUP_LINE_COUNT: usize = 0x5FC;
const POPUP_STATE: usize = 0x600;
const POPUP_SELECTED: usize = 0x62C;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Prompt {
    address: usize,
    question: String,
    yes: bool,
}

static LAST_PROMPT: Mutex<Option<Prompt>> = Mutex::new(None);

fn int_at(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn parse_prompt(address: usize, popup: &[u8]) -> Option<Prompt> {
    if !(0..=1).contains(&int_at(popup, POPUP_STATE)) {
        return None;
    }
    let count = usize::from(u16::from_le_bytes([
        popup[POPUP_LINE_COUNT],
        popup[POPUP_LINE_COUNT + 1],
    ]));
    if count > POPUP_MAX_LINES {
        return None;
    }
    let lines = (0..count)
        .filter_map(|line| {
            let start = POPUP_LINES + line * POPUP_LINE_STRIDE;
            let text = popup[start..start + POPUP_LINE_LEN]
                .split(|byte| *byte == 0)
                .next()?;
            normalize_record_panel_text(&String::from_utf8_lossy(text))
        })
        .collect::<Vec<_>>();
    let yes = match int_at(popup, POPUP_SELECTED) {
        0 => true,
        1 => false,
        _ => return None,
    };
    Some(Prompt {
        address,
        question: lines.join(" "),
        yes,
    })
}

fn prompt_message(previous: Option<&Prompt>, current: &Prompt) -> Option<String> {
    let answer = if current.yes { "Yes" } else { "No" };
    match previous {
        Some(previous) if previous == current => None,
        Some(previous)
            if previous.address == current.address && previous.question == current.question =>
        {
            Some(answer.to_string())
        }
        _ if current.question.is_empty() => Some(format!("Confirm. {answer}")),
        _ => Some(format!("{} {answer}", current.question)),
    }
}

unsafe fn current_prompt(module: usize) -> Option<Prompt> {
    let manager = read_usize(module.checked_add(MANAGER_PTR_OFFSET)?)?;
    let tasks = read_memory_snapshot(manager, 0x408)?;
    for range in MANAGER_TASK_RANGES {
        for slot in tasks[range].chunks_exact(8) {
            let address = usize::from_le_bytes(slot.try_into().ok()?);
            if address < 0x10000 || read_usize(address) != Some(module + POPUP_VTABLE_OFFSET) {
                continue;
            }
            let popup = read_memory_snapshot(address, POPUP_SIZE);
            if let Some(prompt) = popup.and_then(|popup| parse_prompt(address, &popup)) {
                return Some(prompt);
            }
        }
    }
    None
}

pub(crate) unsafe fn poll_confirm_prompt(frame: u64) {
    let current = module_base().ok().and_then(|base| current_prompt(base));
    let Ok(mut last) = LAST_PROMPT.lock() else {
        return;
    };
    if let Some(message) = current
        .as_ref()
        .and_then(|current| prompt_message(last.as_ref(), current))
    {
        if let (Ok(base), Some(prompt)) = (module_base(), current.as_ref()) {
            note_growth_prompt(frame, base, &prompt.question);
        }
        let spoken = speak(&message, true);
        log_line(&format!(
            "confirm_prompt frame={frame} speech={spoken} message={message:?}"
        ));
    }
    *last = current;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn popup(lines: &[&str], state: i32, selected: i32) -> Vec<u8> {
        let mut bytes = vec![0u8; POPUP_SIZE];
        for (index, line) in lines.iter().enumerate() {
            let start = POPUP_LINES + index * POPUP_LINE_STRIDE;
            bytes[start..start + line.len()].copy_from_slice(line.as_bytes());
        }
        bytes[POPUP_LINE_COUNT] = lines.len() as u8;
        bytes[POPUP_STATE..POPUP_STATE + 4].copy_from_slice(&state.to_le_bytes());
        bytes[POPUP_SELECTED..POPUP_SELECTED + 4].copy_from_slice(&selected.to_le_bytes());
        bytes
    }

    #[test]
    fn question_is_read_once_and_then_only_changed_answers() {
        let no = parse_prompt(1, &popup(&["Load this data?"], 0, 1)).unwrap();
        assert_eq!(
            prompt_message(None, &no).as_deref(),
            Some("Load this data? No")
        );
        assert_eq!(prompt_message(Some(&no), &no), None);
        let yes = parse_prompt(1, &popup(&["Load this data?"], 1, 0)).unwrap();
        assert_eq!(prompt_message(Some(&no), &yes).as_deref(), Some("Yes"));
    }

    #[test]
    fn both_lines_are_joined_and_a_new_question_is_read_in_full() {
        let first = parse_prompt(1, &popup(&["Delete this data?", "Are you sure?"], 1, 1)).unwrap();
        assert_eq!(first.question, "Delete this data? Are you sure?");
        let second = parse_prompt(1, &popup(&["Save this data?"], 0, 0)).unwrap();
        assert_eq!(
            prompt_message(Some(&first), &second).as_deref(),
            Some("Save this data? Yes")
        );
    }

    #[test]
    fn closing_or_malformed_popups_are_ignored() {
        assert_eq!(parse_prompt(1, &popup(&["Quit?"], 2, 0)), None);
        assert_eq!(parse_prompt(1, &popup(&["Quit?"], 1, -1)), None);
        let mut many = popup(&["Quit?"], 1, 0);
        many[POPUP_LINE_COUNT] = 9;
        assert_eq!(parse_prompt(1, &many), None);
    }
}
