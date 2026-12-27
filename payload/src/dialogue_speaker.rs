//! Names of the characters who speak in conversations and portrait scenes.
//! The game shows the speaker's portrait instead of writing the name.

use super::*;

const EVENT_PORTRAIT_OFFSET: usize = 0x2_CA90;
const CHARACTER_MASTER_PORTRAIT_OFFSET: usize = 0xDE;
/// Up to here a portrait belongs to one character; above it, whole classes
/// share one.
const LAST_UNIQUE_CHARACTER: i32 = 999;
const ACTIVATION_TO_EVENT_FRAMES: u64 = 120;

const SKIT_RECORDS_PTR_OFFSET: usize = 0x069A_0180;
const SKIT_RECORD_COUNT_OFFSET: usize = 0x069A_0128;
const SKIT_RECORD_INDEX_OFFSET: usize = 0x0699_FD70;
const SKIT_RECORD_STRIDE: usize = 0xB60;
const SKIT_MAX_RECORDS: usize = 4_096;
const SKIT_SHOW_PORTRAIT: [u8; 2] = [0x00, 0x10];
const SKIT_TEXT: u8 = 0x01;
const SKIT_HIGHLIGHT_SPEAKER: [u8; 2] = [0x0A, 0x0B];
/// Speaker numbers from here on join the ones before them.
const SKIT_JOINING_SPEAKER: i32 = 91;

static EVENT_START_FRAME: AtomicU64 = AtomicU64::new(0);
static ACTIVATED_CHARACTER: AtomicI32 = AtomicI32::new(-1);

pub(crate) fn note_dialogue_event_start(frame: u64) {
    EVENT_START_FRAME.store(frame, Ordering::SeqCst);
}

pub(crate) fn note_activated_character(character_id: Option<i32>) {
    ACTIVATED_CHARACTER.store(character_id.unwrap_or(-1), Ordering::SeqCst);
}

/// One scene command: its kind, slot, portrait and speaker number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SkitCommand {
    pub(crate) kind: u8,
    pub(crate) slot: i32,
    pub(crate) portrait: i32,
    pub(crate) speaker: i32,
}

/// The cast numbers speaking the newest line at or before `end`.
pub(crate) fn skit_speakers(
    end: usize,
    command: impl Fn(usize) -> Option<SkitCommand>,
) -> Vec<i32> {
    let Some(text) = (0..end)
        .rev()
        .find(|index| command(*index).is_some_and(|command| command.kind == SKIT_TEXT))
    else {
        return Vec::new();
    };
    let is_highlight = |index: usize| {
        command(index).filter(|command| SKIT_HIGHLIGHT_SPEAKER.contains(&command.kind))
    };
    let mut speakers = Vec::new();
    let mut next = (0..text).rev().find(|index| is_highlight(*index).is_some());
    while let Some(index) = next {
        let Some(highlight) = is_highlight(index) else {
            break;
        };
        if highlight.speaker > 0 {
            speakers.push(highlight.speaker);
        }
        if highlight.speaker < SKIT_JOINING_SPEAKER {
            break;
        }
        next = index.checked_sub(1);
    }
    speakers.reverse();

    let mut cast = Vec::new();
    for speaker in speakers {
        let portrait = (0..text).rev().find_map(|index| {
            command(index).filter(|command| {
                // Portrait 0 only hides the picture.
                SKIT_SHOW_PORTRAIT.contains(&command.kind)
                    && command.portrait != 0
                    && command.slot % 10 == speaker % 10
            })
        });
        // The last two digits are the pose, a minus sign mirrors the picture.
        if let Some(number) = portrait.map(|command| command.portrait.abs() / 100) {
            if !cast.contains(&number) {
                cast.push(number);
            }
        }
    }
    cast
}

/// The character record that carries a scene cast member's name.
pub(crate) fn skit_cast_character(number: i32) -> Option<i32> {
    Some(match number {
        1 => 10,
        2 => 40,
        3 => 50,
        4 => 60,
        5 => 70,
        6 => 100,
        7 => 500,
        8 => 120,
        9 => 140,
        10 => 160,
        11 => 180,
        12 => 2010,
        14 => 240,
        _ => return None,
    })
}

unsafe fn skit_command(records: usize, index: usize) -> Option<SkitCommand> {
    let record = records.checked_add(index.checked_mul(SKIT_RECORD_STRIDE)?)?;
    Some(SkitCommand {
        kind: read_u8(record)?,
        slot: read_i32(record.checked_add(4)?)?,
        portrait: read_i32(record.checked_add(8)?)?,
        speaker: read_i32(record.checked_add(0x1C)?)?,
    })
}

fn speakable_name(name: String) -> Option<String> {
    let name = name.trim();
    name.chars()
        .any(char::is_alphanumeric)
        .then(|| name.replace('・', " "))
}

pub(crate) unsafe fn skit_speaker_name(base: usize) -> Option<String> {
    let records = read_usize(base.checked_add(SKIT_RECORDS_PTR_OFFSET)?)?;
    let count = read_i16(base.checked_add(SKIT_RECORD_COUNT_OFFSET)?)? as u16 as usize;
    let index = usize::try_from(read_i32(base.checked_add(SKIT_RECORD_INDEX_OFFSET)?)?).ok()?;
    if records < 0x10000 || count > SKIT_MAX_RECORDS || index > count {
        return None;
    }
    let names = skit_speakers(index, |index| skit_command(records, index))
        .into_iter()
        .map(|number| {
            character_master_name(base, skit_cast_character(number)?, false)
                .and_then(speakable_name)
        })
        .collect::<Option<Vec<_>>>()?;
    (!names.is_empty()).then(|| names.join(" and "))
}

/// The speaker of the running conversation's current line.
pub(crate) unsafe fn event_speaker_name(base: usize) -> Option<String> {
    let manager = running_event_manager(base)?;
    let portrait = read_i32(manager.checked_add(EVENT_PORTRAIT_OFFSET)?)?;
    if portrait <= 0 {
        return None;
    }
    if portrait <= LAST_UNIQUE_CHARACTER {
        return character_master_name(base, portrait, false).and_then(speakable_name);
    }
    // A shared portrait only identifies the person who was just talked to.
    let started = EVENT_START_FRAME.load(Ordering::SeqCst);
    let activated = HUB_ACTIVATE_LAST_FRAME.load(Ordering::SeqCst);
    if activated == 0
        || started
            .checked_sub(activated)
            .is_none_or(|frames| frames > ACTIVATION_TO_EVENT_FRAMES)
    {
        return None;
    }
    let character = ACTIVATED_CHARACTER.load(Ordering::SeqCst);
    let record = character_master_record(base, character)?;
    if i32::from(read_i16(
        record.checked_add(CHARACTER_MASTER_PORTRAIT_OFFSET)?,
    )?) != portrait
    {
        return None;
    }
    matching_town_destination(HUB_ACTIVATE_LAST_EVENT_ID.load(Ordering::SeqCst), character)
        .map(|(_, destination)| hub_destination_accessible_name(destination).to_string())
        .or_else(|| character_master_name(base, character, false))
        .and_then(speakable_name)
}

pub(crate) fn format_spoken_line(speaker: Option<&str>, message: &str) -> String {
    match speaker {
        Some(speaker) => format!("{}: {}", speaker, message),
        None => message.to_string(),
    }
}
