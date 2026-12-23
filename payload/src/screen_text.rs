//! Reads all the text on the current screen when T is pressed.

use super::*;

pub(crate) const STRING_RENDER_OFFSET: usize = 0x3F_ACE0;
pub(crate) const STRING_RENDER_PATCH_LEN: usize = 21;

const VK_T: i32 = 0x54;
const CAPTURE_FRAMES: u64 = 10;
const MAX_DRAWS: usize = 1024;
const MAX_TEXT: usize = 0x200;
/// Text drawn again this close by is a shadow or outline.
const SHADOW_DISTANCE: i32 = 6;
const ROW_HEIGHT: i32 = 12;
/// Largest gap between two lines of one wrapped paragraph.
const LINE_GAP: i32 = 34;

static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static CAPTURING: AtomicBool = AtomicBool::new(false);
static DRAWS: Mutex<Vec<Draw>> = Mutex::new(Vec::new());
static STATE: Mutex<KeyState> = Mutex::new(KeyState {
    down: false,
    requested: None,
});
static LAST_SPOKEN: Mutex<String> = Mutex::new(String::new());

struct KeyState {
    down: bool,
    requested: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Draw {
    x: i32,
    y: i32,
    text: String,
}

type StringRenderFn = unsafe extern "system" fn(
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) -> usize;

/// Joins wrapped paragraphs, so text beside them is not read between their
/// lines. A column counts as a paragraph when some line continues in lower
/// case; lists and tables start every line with a capital or a number.
fn join_paragraphs(mut draws: Vec<Draw>) -> Vec<Draw> {
    draws.sort_by_key(|draw| (draw.x, draw.y));
    let mut columns: Vec<Vec<Draw>> = Vec::new();
    for draw in draws {
        match columns.last_mut() {
            Some(column)
                if column[0].x == draw.x
                    && draw.y - column[column.len() - 1].y <= LINE_GAP
                    && draw.y - column[column.len() - 1].y > ROW_HEIGHT =>
            {
                column.push(draw)
            }
            _ => columns.push(vec![draw]),
        }
    }
    let mut output = Vec::new();
    for column in columns {
        let wrapped = column
            .iter()
            .skip(1)
            .any(|draw| draw.text.starts_with(char::is_lowercase));
        if wrapped {
            output.push(Draw {
                x: column[0].x,
                y: column[0].y,
                text: column
                    .iter()
                    .map(|draw| draw.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
            });
        } else {
            output.extend(column);
        }
    }
    output
}

/// Joins one frame of draws top to bottom, then left to right.
fn arrange(draws: &[Draw]) -> String {
    let mut unique: Vec<&Draw> = Vec::new();
    for draw in draws {
        let shadow = unique.iter().any(|seen| {
            seen.text == draw.text
                && seen.x.abs_diff(draw.x) <= SHADOW_DISTANCE as u32
                && seen.y.abs_diff(draw.y) <= SHADOW_DISTANCE as u32
        });
        if !shadow {
            unique.push(draw);
        }
    }
    let joined = join_paragraphs(unique.into_iter().cloned().collect());
    let mut unique = joined.iter().collect::<Vec<_>>();
    unique.sort_by_key(|draw| draw.y);
    let mut rows: Vec<Vec<&Draw>> = Vec::new();
    for draw in unique {
        match rows.last_mut() {
            Some(row) if draw.y.saturating_sub(row[0].y) <= ROW_HEIGHT => row.push(draw),
            _ => rows.push(vec![draw]),
        }
    }
    let mut output = String::new();
    for mut row in rows {
        row.sort_by_key(|draw| draw.x);
        for (index, draw) in row.iter().enumerate() {
            if !output.is_empty() {
                output.push_str(match output.chars().last() {
                    Some('.' | ':' | '!' | '?' | ',') => " ",
                    _ if index == 0 => ". ",
                    _ => ", ",
                });
            }
            output.push_str(&draw.text);
        }
    }
    output
}

pub(crate) fn remember_speech(text: &str) {
    if let Ok(mut last) = LAST_SPOKEN.lock() {
        last.clear();
        last.push_str(text);
    }
}

pub(crate) unsafe fn poll_screen_text(frame: u64) {
    let Ok(mut state) = STATE.lock() else {
        return;
    };
    if let Some(requested) = state.requested {
        let draws = DRAWS
            .lock()
            .map(|mut draws| std::mem::take(&mut *draws))
            .unwrap_or_default();
        if !draws.is_empty() || frame.saturating_sub(requested) >= CAPTURE_FRAMES {
            CAPTURING.store(false, Ordering::SeqCst);
            state.requested = None;
            for draw in &draws {
                log_line(&format!(
                    "screen_text frame={frame} x={} y={} text={:?}",
                    draw.x, draw.y, draw.text
                ));
            }
            let message = arrange(&draws);
            let spoken = speak(
                if message.is_empty() {
                    "No readable text on this screen."
                } else {
                    &message
                },
                true,
            );
            log_line(&format!(
                "screen_text frame={frame} draws={} speech={spoken}",
                draws.len()
            ));
        }
    }

    let down = game_has_focus() && (GetAsyncKeyState(VK_T) as u16 & 0x8000) != 0;
    let pressed = down && !state.down;
    state.down = down;
    if !pressed {
        return;
    }
    if (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0 {
        let last = LAST_SPOKEN
            .lock()
            .map(|last| last.clone())
            .unwrap_or_default();
        if !last.is_empty() {
            speak(&last, true);
        }
    } else if state.requested.is_none() {
        if let Err(error) = install_string_render_hook() {
            log_line(&format!("String render hook install failed: {error}"));
            speak("Screen reading is unavailable.", true);
            return;
        }
        if let Ok(mut draws) = DRAWS.lock() {
            draws.clear();
        }
        state.requested = Some(frame);
        CAPTURING.store(true, Ordering::SeqCst);
    }
}

fn install_string_render_hook() -> Result<(), String> {
    if TRAMPOLINE.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    unsafe {
        let target = (module_base()? + STRING_RENDER_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_string_render as *mut c_void,
            STRING_RENDER_PATCH_LEN,
        )?;
        TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn hooked_string_render(
    x: usize,
    y: usize,
    z: usize,
    colour: usize,
    text: usize,
    scale_x: usize,
    scale_y: usize,
    flags: usize,
    unused: usize,
    option: usize,
) -> usize {
    if CAPTURING.load(Ordering::Relaxed) && text >= 0x10000 {
        let line =
            read_utf8_c_string(text, MAX_TEXT).and_then(|line| normalize_record_panel_text(&line));
        if let (Some(text), Ok(mut draws)) = (line, DRAWS.try_lock()) {
            if draws.len() < MAX_DRAWS {
                draws.push(Draw {
                    x: x as i32,
                    y: y as i32,
                    text,
                });
            }
        }
    }
    let mut original = TRAMPOLINE.load(Ordering::SeqCst);
    while original == 0 {
        std::hint::spin_loop();
        original = TRAMPOLINE.load(Ordering::SeqCst);
    }
    let original: StringRenderFn = std::mem::transmute(original);
    original(
        x, y, z, colour, text, scale_x, scale_y, flags, unused, option,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(x: i32, y: i32, text: &str) -> Draw {
        Draw {
            x,
            y,
            text: text.to_string(),
        }
    }

    #[test]
    fn patch_ends_on_an_instruction_boundary() {
        let Ok(image) = std::fs::read(crate::game_text::game_dir().join("disgaea5.exe")) else {
            eprintln!("skipped: the game is not installed");
            return;
        };
        let next = STRING_RENDER_OFFSET - 0xC00 + STRING_RENDER_PATCH_LEN;
        assert_eq!(
            image[next..next + 7],
            [0x48, 0x81, 0xEC, 0xD8, 0x0B, 0x00, 0x00]
        );
    }

    #[test]
    fn text_is_read_in_reading_order() {
        let draws = [
            draw(400, 102, "99 Levels"),
            draw(50, 300, "Page 1"),
            draw(50, 100, "Max Level:"),
            draw(50, 20, "Records"),
            draw(600, 300, "Close"),
        ];
        assert_eq!(
            arrange(&draws),
            "Records. Max Level: 99 Levels. Page 1, Close"
        );
    }

    #[test]
    fn wrapped_text_is_kept_together_beside_a_list() {
        let draws = [
            draw(200, 199, "Blood Parch"),
            draw(180, 249, "Spirit Interment"),
            draw(908, 194, "A barren land where it"),
            draw(908, 220, "hardly ever rains. The"),
            draw(908, 247, "plants absorb blood to grow."),
            draw(1113, 608, "L Back"),
            draw(995, 608, "K Confirm"),
        ];
        assert_eq!(
            arrange(&draws),
            "Blood Parch, A barren land where it hardly ever rains. The plants absorb blood \
             to grow. Spirit Interment. K Confirm, L Back"
        );
        let table = [
            draw(50, 100, "Max Level:"),
            draw(400, 100, "9 Levels"),
            draw(50, 132, "Total Resets:"),
            draw(400, 132, "2 Times"),
        ];
        assert_eq!(
            arrange(&table),
            "Max Level: 9 Levels. Total Resets: 2 Times"
        );
    }

    #[test]
    fn shadows_are_dropped_but_repeated_values_are_kept() {
        let draws = [
            draw(52, 102, "10"),
            draw(50, 100, "10"),
            draw(200, 100, "10"),
        ];
        assert_eq!(arrange(&draws), "10, 10");
        assert_eq!(arrange(&[]), "");
    }
}
