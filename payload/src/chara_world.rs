//! Chara World event messages. The board itself is in `chara_board.rs`.

use super::*;

pub(crate) const CHARA_WORLD_BOARD_PTR_OFFSET: usize = 0x7B5_9DE0;
const MESSAGE_TIMER: usize = 0x7_F6CC;
const MESSAGE_TIMER_END: i32 = 0x1B;
const MESSAGE_LINES: [usize; 2] = [0x7_F6D8, 0x7_F758];
const MESSAGE_LINE_LEN: usize = 0x80;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Message {
    board: usize,
    timer: i32,
    text: String,
}

static LAST_MESSAGE: Mutex<Option<Message>> = Mutex::new(None);

fn is_new(previous: Option<&Message>, current: &Message) -> bool {
    !current.text.is_empty()
        && previous.is_none_or(|previous| {
            previous.board != current.board
                || previous.text != current.text
                || current.timer < previous.timer
        })
}

unsafe fn current_message(module: usize) -> Option<Message> {
    let board = read_usize(module.checked_add(CHARA_WORLD_BOARD_PTR_OFFSET)?)?;
    if board < 0x10000 {
        return None;
    }
    let timer = read_i32(board.checked_add(MESSAGE_TIMER)?)?;
    if !(0..=MESSAGE_TIMER_END).contains(&timer) {
        return None;
    }
    let text = MESSAGE_LINES
        .iter()
        .filter_map(|line| read_utf8_c_string(board + line, MESSAGE_LINE_LEN))
        .filter_map(|line| normalize_record_panel_text(&line))
        .collect::<Vec<_>>()
        .join(" ");
    Some(Message { board, timer, text })
}

pub(crate) unsafe fn poll_chara_world(frame: u64) {
    let current = module_base().ok().and_then(|base| current_message(base));
    let Ok(mut last) = LAST_MESSAGE.lock() else {
        return;
    };
    if let Some(current) = current
        .as_ref()
        .filter(|current| is_new(last.as_ref(), current))
    {
        let spoken = speak(&current.text, false);
        log_line(&format!(
            "chara_world frame={frame} speech={spoken} message={:?}",
            current.text
        ));
    }
    *last = current;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(timer: i32, text: &str) -> Message {
        Message {
            board: 1,
            timer,
            text: text.to_string(),
        }
    }

    #[test]
    fn each_message_is_spoken_once_even_when_repeated() {
        let first = message(0, "500 Mana gained!");
        assert!(is_new(None, &first));
        let running = message(27, "500 Mana gained!");
        assert!(!is_new(Some(&first), &running));
        assert!(!is_new(Some(&running), &running));
        assert!(is_new(Some(&running), &first));
        assert!(is_new(Some(&running), &message(27, "Time's Up")));
        assert!(!is_new(Some(&running), &message(0, "")));
    }
}
