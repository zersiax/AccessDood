//! Conversations appear letter by letter. This takes the whole line as soon as
//! its first letter shows, so it can be read without waiting for the rest.

use super::*;

const EVENT_COLUMN_OFFSET: usize = 0xA822;
const EVENT_ROW_OFFSET: usize = 0xA824;
const EVENT_SCRIPT_PTR_OFFSET: usize = 0x2_C6F0;
/// Room for three rows in every language.
const AHEAD_READ_SIZE: usize = 4096;
const FIRST_LANGUAGE_MARKER: u8 = 0x78;
const LAST_LANGUAGE_MARKER: u8 = 0x7C;
/// How long a voiced line may wait for its clip to show up as loading.
const VOICE_WAIT_FRAMES: u64 = 20;

static CURRENT_LINE_END: AtomicUsize = AtomicUsize::new(0);
static WAITING_FOR_VOICE: Mutex<Option<WaitingLine>> = Mutex::new(None);

struct WaitingLine {
    speaker: Option<String>,
    message: String,
    /// What to say when the start of the text box was read before.
    unread: Option<String>,
    until: u64,
}

fn text_length(bytes: &[u8]) -> Option<usize> {
    bytes.windows(2).position(|pair| pair == [0, 0])
}

/// The full rows of the line being typed and how far they reach into `script`.
/// `shown` holds the rows on screen, `script` is what the game types next.
fn rows_being_typed(
    shown: &[u8],
    row: usize,
    column: usize,
    script: &[u8],
    marker: u8,
) -> Option<([String; 3], usize)> {
    let shown_row = |index: usize| {
        shown
            .get(index * DIALOGUE_LINE_STRIDE..(index + 1) * DIALOGUE_LINE_STRIDE)
            .map(|bytes| bytes.split(|byte| *byte == 0).next().unwrap_or_default())
    };
    if row >= DIALOGUE_ROW_COUNT || (row == 0 && column == 0) {
        return None;
    }
    let mut rows = (0..row)
        .map(|index| shown_row(index).map(<[u8]>::to_vec))
        .collect::<Option<Vec<_>>>()?;
    let mut cursor = 0;
    if column > 0 {
        let length = text_length(script)?;
        let mut current = shown_row(row)?.get(..column)?.to_vec();
        current.extend_from_slice(&script[..length]);
        rows.push(current);
        cursor = length + 2;
    } else if !(FIRST_LANGUAGE_MARKER..=LAST_LANGUAGE_MARKER).contains(script.first()?) {
        return None;
    }
    loop {
        let language = *script.get(cursor)?;
        if !(FIRST_LANGUAGE_MARKER..=LAST_LANGUAGE_MARKER).contains(&language) {
            break;
        }
        let text = script.get(cursor + 1..)?;
        let length = text_length(text)?;
        if language == marker {
            rows.push(text[..length].to_vec());
        }
        cursor += 1 + length + 2;
    }
    if rows.len() > DIALOGUE_ROW_COUNT {
        return None;
    }
    let mut output: [String; 3] = std::array::from_fn(|_| String::new());
    for (output, row) in output.iter_mut().zip(&rows) {
        *output = normalize_dialogue_message(std::str::from_utf8(row).ok()?);
    }
    Some((output, cursor))
}

/// The complete rows of the line being typed, the row it has reached, and an
/// address unique to it.
unsafe fn event_line_ahead(base: usize) -> Option<([String; 3], usize, usize)> {
    let manager = running_event_manager(base)?;
    let column = usize::try_from(read_i16(manager.checked_add(EVENT_COLUMN_OFFSET)?)?).ok()?;
    let row = usize::try_from(read_i16(manager.checked_add(EVENT_ROW_OFFSET)?)?).ok()?;
    if row >= DIALOGUE_ROW_COUNT || (row == 0 && column == 0) {
        return None;
    }
    let marker = FIRST_LANGUAGE_MARKER + selected_game_language(base)? as u8;
    let script_address = read_usize(manager.checked_add(EVENT_SCRIPT_PTR_OFFSET)?)
        .filter(|address| *address >= 0x10000)?;
    let shown = read_bytes(running_event_dialogue(base)?, DIALOGUE_ACTIVE_READ_SIZE);
    let script = read_bytes(script_address, AHEAD_READ_SIZE);
    let (rows, length) = rows_being_typed(&shown, row, column, &script, marker)?;
    Some((rows, row, script_address.checked_add(length)?))
}

/// Copies what is readable; shorter near the end of a memory block.
unsafe fn read_bytes(address: usize, size: usize) -> Vec<u8> {
    let mut buffer = vec![0u8; size];
    let mut bytes_read = 0usize;
    ReadProcessMemory(
        GetCurrentProcess(),
        address as *const c_void,
        buffer.as_mut_ptr() as *mut c_void,
        size,
        &mut bytes_read,
    );
    buffer.truncate(bytes_read.min(size));
    buffer
}

fn whole_message(rows: &[String; 3]) -> Option<String> {
    let message = normalize_dialogue_message(
        &rows
            .iter()
            .filter(|row| !row.is_empty())
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" "),
    );
    message
        .chars()
        .any(char::is_alphanumeric)
        .then_some(message)
}

pub(crate) fn forget_line_ahead() {
    CURRENT_LINE_END.store(0, Ordering::SeqCst);
}

/// Handles the line the game is typing. False when none is being typed.
pub(crate) unsafe fn poll_line_ahead(frame: u64) -> bool {
    finish_waiting_line(frame);
    let Some((base, address)) = module_base()
        .ok()
        .and_then(|base| Some((base, running_event_dialogue(base)?)))
    else {
        return false;
    };
    let Some((rows, row, end)) = event_line_ahead(base) else {
        return false;
    };
    let Some(message) = whole_message(&rows) else {
        return false;
    };
    let previous_end = CURRENT_LINE_END.swap(end, Ordering::SeqCst);
    if previous_end == end {
        return true;
    }
    let Ok(mut state) = active_dialogue_state().lock() else {
        return true;
    };
    let unread = (previous_end != 0)
        .then(|| added_rows(&rows, row, &state.last_announced_message))
        .flatten();
    note_line_ahead(&mut state, address, frame, rows, &message);
    drop(state);
    let speaker = event_speaker_name(base);
    announce_line(speaker, message, unread, frame);
    true
}

/// Some text boxes pause after a row and then go on below it. Gives the rows
/// that were added, when the ones above them are what was read last.
fn added_rows(rows: &[String; 3], row: usize, last_read: &str) -> Option<String> {
    let mut start = rows.clone();
    start[row..].fill(String::new());
    let mut added = rows.clone();
    added[..row].fill(String::new());
    (whole_message(&start)? == last_read)
        .then(|| whole_message(&added))
        .flatten()
}

fn queue_line(speaker: Option<String>, message: String, unread: Option<String>, voiced: bool) {
    match unread {
        Some(unread) => queue_continued_line(unread, voiced),
        None => queue_speaker_line(speaker, message, voiced),
    }
}

/// Records the line as read, so the finished text isn't read again.
fn note_line_ahead(
    state: &mut ActiveDialogueState,
    address: usize,
    frame: u64,
    rows: [String; 3],
    message: &str,
) {
    *state = ActiveDialogueState::empty();
    update_active_dialogue_state(state, address, frame, rows);
    state.announced_generation = state.generation;
    state.last_announced_hash = hash_text(message);
    state.last_announced_message = message.to_string();
}

unsafe fn announce_line(
    speaker: Option<String>,
    message: String,
    mut unread: Option<String>,
    frame: u64,
) {
    let voiced = dialogue_has_matching_voice(&message);
    let muting = subtitle_speech_state()
        .lock()
        .is_ok_and(|state| !state.enabled);
    if let Ok(mut waiting) = WAITING_FOR_VOICE.lock() {
        if waiting.take().is_some() {
            // The start of the text box hasn't been read after all.
            unread = None;
        }
        if muting && !voiced && !dialogue_voice_ids(&message).is_empty() {
            *waiting = Some(WaitingLine {
                speaker,
                message,
                unread,
                until: frame.saturating_add(VOICE_WAIT_FRAMES),
            });
            return;
        }
    }
    queue_line(speaker, message, unread, voiced);
}

unsafe fn finish_waiting_line(frame: u64) {
    let Ok(mut waiting) = WAITING_FOR_VOICE.lock() else {
        return;
    };
    let Some(line) = waiting.as_ref() else {
        return;
    };
    let voiced = dialogue_has_matching_voice(&line.message);
    if !voiced && frame < line.until {
        return;
    }
    if !voiced {
        log_unconfirmed_voice(&line.message);
    }
    if let Some(line) = waiting.take() {
        queue_line(line.speaker, line.message, line.unread, voiced);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: u8 = 0x79;

    fn screen(rows: &[&str]) -> Vec<u8> {
        let mut bytes = vec![0u8; DIALOGUE_ACTIVE_READ_SIZE];
        for (index, row) in rows.iter().enumerate() {
            let start = index * DIALOGUE_LINE_STRIDE;
            bytes[start..start + row.len()].copy_from_slice(row.as_bytes());
        }
        bytes
    }

    fn message(shown: &[&str], row: usize, column: usize, script: &[u8]) -> Option<String> {
        rows_being_typed(&screen(shown), row, column, script, ENGLISH)
            .and_then(|(rows, _)| whole_message(&rows))
    }

    #[test]
    fn a_line_is_whole_from_its_first_letter_to_its_last() {
        let full = b"I'll need to discipline you until you\0\0zje vais\0\0xoshioki\0\0ylearn how to obey.\0\0zordres\0\0\x03\x0b";
        let expected = "I'll need to discipline you until you learn how to obey.";
        let end = full.len() - 2;
        for typed in 1..=37 {
            // The second row still holds the previous line.
            let first = std::str::from_utf8(&full[..typed]).unwrap();
            let shown = screen(&[first, "but it looks like I'll have to face you."]);
            let (rows, length) =
                rows_being_typed(&shown, 0, typed, &full[typed..], ENGLISH).unwrap();
            assert_eq!(whole_message(&rows).as_deref(), Some(expected));
            assert_eq!(typed + length, end);
        }
        // Between the rows, and inside the second one.
        let row = "I'll need to discipline you until you";
        assert_eq!(
            message(&[row], 1, 0, &full[39..]).as_deref(),
            Some(expected)
        );
        assert_eq!(
            message(&[row, "learn"], 1, 5, b" how to obey.\0\0\x03").as_deref(),
            Some(expected)
        );
    }

    #[test]
    fn markup_is_dropped_and_short_lines_are_kept() {
        assert_eq!(message(&["N"], 0, 1, b"o!\0\0\x03").as_deref(), Some("No!"));
        assert_eq!(
            message(
                &["Did"],
                0,
                3,
                "</s></a>, <c緑>Etna</c>?\0\0\x03".as_bytes()
            )
            .as_deref(),
            Some("Did, Etna?")
        );
        assert_eq!(message(&["."], 0, 1, b"..\0\0\x03"), None);
    }

    #[test]
    fn nothing_is_guessed_when_no_line_is_being_typed() {
        // Waiting for a key press, before the first letter, and cut-off text.
        assert_eq!(message(&["Finished."], 1, 0, b"\x03\x0b"), None);
        assert_eq!(message(&["Old text"], 0, 0, b"yNew text\0\0\x03"), None);
        assert_eq!(message(&["Cut"], 0, 3, b" off"), None);
        assert_eq!(message(&["Cut"], 0, 3, b" off\0\0"), None);
        assert_eq!(message(&["a", "b", "c"], 3, 0, b"yMore\0\0\x03"), None);
    }

    #[test]
    fn the_finished_line_is_not_read_a_second_time() {
        let rows = ["Whatever it takes,", "I'll win.", ""].map(str::to_string);
        let mut state = ActiveDialogueState::empty();
        note_line_ahead(
            &mut state,
            0x10000,
            10,
            rows.clone(),
            "Whatever it takes, I'll win.",
        );
        for frame in 11..80 {
            update_active_dialogue_state(&mut state, 0x10000, frame, rows.clone());
            assert_eq!(take_stable_dialogue_announcement(&mut state, frame), None);
        }
    }

    #[test]
    fn only_the_added_part_of_a_text_box_is_read() {
        let rows = [
            "How is it, meow? This is the Item World.",
            "The Item World is the place to go",
            "to enhance your items, meow.",
        ]
        .map(str::to_string);
        let start = "How is it, meow? This is the Item World.";
        assert_eq!(
            added_rows(&rows, 1, start).as_deref(),
            Some("The Item World is the place to go to enhance your items, meow.")
        );
        // A new text box, or one whose start wasn't what was read last.
        assert_eq!(added_rows(&rows, 0, start), None);
        assert_eq!(added_rows(&rows, 1, "Something else."), None);
    }

    #[test]
    fn numbered_tutorial_pages_from_the_game_are_whole() {
        let bytes = match crate::game_text::read_game_file("Script/talk.dat") {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("skipped: {error}");
                return;
            }
        };
        let numbered = b"y1. You or your allies take damage.\0\0";
        let start = bytes
            .windows(numbered.len())
            .position(|window| window == numbered)
            .unwrap();
        let mut cursor = start;
        let mut pages = Vec::new();
        while pages.len() < 12 {
            // Skip to the first English row of the next page.
            while bytes[cursor] != ENGLISH || !bytes[cursor + 1].is_ascii_graphic() {
                cursor += 1;
            }
            let first = &bytes[cursor + 1..cursor + 2];
            let shown = screen(&[std::str::from_utf8(first).unwrap()]);
            let script = &bytes[cursor + 2..cursor + 2 + AHEAD_READ_SIZE];
            let (rows, length) = rows_being_typed(&shown, 0, 1, script, ENGLISH).unwrap();
            pages.push(whole_message(&rows).unwrap());
            cursor += 2 + length;
        }
        assert_eq!(
            pages,
            [
                "1. You or your allies take damage.",
                "2. Your allies are defeated.",
                "3. You defeat an enemy that is in Revenge Mode.",
                "So having enemies in Revenge Mode is a good chance for us to fill up our Revenge Gauge and enter Revenge Mode, dood!",
                "Now you're catching on. That's right.",
                "So when you're in Revenge Mode, you get the following benefits.",
                "1. Your critical rate becomes 100％.",
                "2. The SP cost for all skills becomes 1.",
                "3. Reduce damage taken by 25％.",
                "Wow! You can attack all you want, dood!",
                "But, if the enemy can benefit from this too, shouldn't we be careful so that they won't enter Revenge Mode, dood?",
                "Not necessarily. As I mentioned before, if you defeat an enemy in Revenge Mode, your Revenge Gauge will increase.",
            ]
        );
    }
}
