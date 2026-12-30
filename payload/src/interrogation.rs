//! The Interrogation Room: its main menu, the prisoner lists, the methods and
//! what an interrogation did to the prisoner.

use super::*;

const ROOM_PTR_OFFSET: usize = 0x07B5_8EB8;
const ROOM_VTABLE_OFFSET: usize = 0x98_D248;
const ROOM_STATE_OFFSET: usize = 0x14;
const ROOM_RESULT_OFFSET: usize = 0x2_0160;
const ROOM_CLOSED: i32 = 2;
const MENU_SELECTED_OFFSET: usize = 0x2_0164;
const MENU_AVAILABLE_OFFSET: usize = 0x2_2C50;
const PRISONERS_OFFSET: usize = 0x2_0170;
const PRISONER_COUNT_OFFSET: usize = 0x2_01A8;
const TOGETHER_OFFSET: usize = 0x2_01AC;
const DETAILS_PAGE_OFFSET: usize = 0x2_2C58;
const INTERROGATOR_OFFSET: usize = 0x2_2C60;
const METHOD_CONTROL_OFFSET: usize = 0x90;
const FIRST_LIST_OFFSET: usize = 0x8770;
const SECOND_LIST_OFFSET: usize = 0x1_4468;
const ATTEMPTS_LEFT_OFFSET: usize = 0x584_CF8F;

const STATE_MENU: i32 = 1;
const STATE_INTERROGATE: i32 = 2;
const STATE_METHODS: i32 = 3;
const STATE_SOLICIT: i32 = 4;
const STATE_EXTRACT: i32 = 5;
const STATE_CITIZEN: i32 = 6;
const STATE_PRISONER_LIST: i32 = 7;

/// Name and help text of each main menu entry.
const MENU_STRING_IDS: [(u32, u32); 6] = [
    (0x2FDB, 0x2FDC),
    (0x2FFF, 0x3000),
    (0x2FF6, 0x2FF7),
    (0x2FF2, 0x2FEF),
    (0x2FF3, 0x2FF0),
    (0x2774, 0x2FDD),
];
const INTERROGATE_TOGETHER_STRING_ID: u32 = 0x2FEE;
const METHOD_PROMPT_STRING_ID: u32 = 0x2FF4;
const SPECIAL_STRING_ID: u32 = 0x2FF5;

const METHOD_TABLE_PTR_OFFSET: usize = 0xA0_3BB0;
const METHOD_TABLE_COUNT_OFFSET: usize = 0xA0_3BB8;
const METHOD_STRIDE: usize = 0x378;
const METHOD_NAME_OFFSET: usize = 0x04;
const METHOD_NAME_STRIDE: usize = 0x34;
const METHOD_DESCRIPTION_OFFSET: usize = 0x108;
const METHOD_DESCRIPTION_STRIDE: usize = 0x7C;
const METHOD_STAT_OFFSET: usize = 0x374;
const COMMON_METHODS: i32 = 4;
const METHOD_COUNT: i32 = 5;
const CHARACTER_SPECIAL_METHOD_OFFSET: usize = 0xCA;

const MAX_TOGETHER: usize = 7;
const SETTLE_FRAMES: u64 = 3;
/// The game shows its own result message about a second after the SP drops.
const RESULT_FRAMES: u64 = 110;
const RESULT_WITHOUT_CHANGE_FRAMES: u64 = 400;

static ROOM: Mutex<Room> = Mutex::new(Room::new());

struct Room {
    root: usize,
    state: i32,
    state_frame: u64,
    focus: Option<Focus>,
    page: Option<i32>,
    result: ResultWatch,
}

impl Room {
    const fn new() -> Self {
        Self {
            root: 0,
            state: i32::MIN,
            state_frame: 0,
            focus: None,
            page: None,
            result: ResultWatch {
                last: None,
                due: None,
            },
        }
    }
}

/// What the cursor is on. `target` is the prisoner, or 0 outside a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Focus {
    selected: i32,
    count: i32,
    target: usize,
}

/// Decides when to say what an interrogation left the prisoner with.
#[derive(Default)]
pub(crate) struct ResultWatch {
    last: Option<(i32, i64)>,
    due: Option<u64>,
}

impl ResultWatch {
    /// Takes the attempts left and the prisoners' SP. True when the result is due.
    pub(crate) fn observe(&mut self, frame: u64, attempts: i32, sp: i64) -> bool {
        if let Some((last_attempts, last_sp)) = self.last {
            if sp != last_sp {
                self.due = Some(frame + RESULT_FRAMES);
            } else if attempts < last_attempts {
                self.due = Some(frame + RESULT_WITHOUT_CHANGE_FRAMES);
            }
        }
        self.last = Some((attempts, sp));
        let due = self.due.is_some_and(|due| frame >= due);
        if due {
            self.due = None;
        }
        due
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrisonerSummary {
    pub(crate) name: String,
    pub(crate) sp: i64,
    pub(crate) max_sp: i64,
}

unsafe fn live_room(base: usize) -> Option<(usize, i32)> {
    let root = read_usize(base.checked_add(ROOM_PTR_OFFSET)?)?;
    if root < 0x10000
        || read_usize(root)? != base.checked_add(ROOM_VTABLE_OFFSET)?
        || read_i32(root.checked_add(ROOM_RESULT_OFFSET)?)? == ROOM_CLOSED
    {
        return None;
    }
    Some((root, read_i32(root.checked_add(ROOM_STATE_OFFSET)?)?))
}

pub(crate) unsafe fn interrogation_room_is_open() -> bool {
    module_base()
        .ok()
        .and_then(|base| live_room(base))
        .is_some()
}

fn list_control_offset(state: i32) -> Option<usize> {
    match state {
        STATE_INTERROGATE | STATE_CITIZEN | STATE_PRISONER_LIST => Some(FIRST_LIST_OFFSET),
        STATE_SOLICIT | STATE_EXTRACT => Some(SECOND_LIST_OFFSET),
        _ => None,
    }
}

/// The question at the top of a list, and what it says when it is empty.
fn list_string_ids(state: i32) -> Option<(u32, u32)> {
    match state {
        STATE_INTERROGATE => Some((0x2FF1, 0x2FED)),
        STATE_SOLICIT => Some((0x2FF8, 0x2FFD)),
        STATE_EXTRACT => Some((0x2FE6, 0x2FE9)),
        STATE_CITIZEN => Some((0x2FEA, 0x2FED)),
        STATE_PRISONER_LIST => Some((0x3005, 0x2FED)),
        _ => None,
    }
}

/// Lists read here must not be read a second time by the general menu reader.
pub(crate) unsafe fn interrogation_owns_menu(base: usize, control: usize, label: &str) -> bool {
    let Some((root, state)) = live_room(base) else {
        return false;
    };
    if state == STATE_MENU {
        return read_i32(root.saturating_add(MENU_SELECTED_OFFSET))
            .and_then(|selected| MENU_STRING_IDS.get(usize::try_from(selected).ok()?))
            .and_then(|(name, _)| localized_ui_string_by_id(base, *name))
            .is_some_and(|name| menu_item_labels_match(label, &name));
    }
    let owned = if state == STATE_METHODS {
        Some(METHOD_CONTROL_OFFSET)
    } else {
        list_control_offset(state)
    };
    owned.is_some_and(|offset| root.checked_add(offset) == Some(control))
}

unsafe fn prisoner_summary(prisoner: usize) -> Option<PrisonerSummary> {
    let sp = read_i64(prisoner.checked_add(BATTLE_CHARACTER_CURRENT_SP_OFFSET)?)?;
    let max_sp = read_i64(prisoner.checked_add(BATTLE_CHARACTER_MAX_SP_OFFSET)?)?;
    if sp > max_sp || max_sp < 0 {
        return None;
    }
    Some(PrisonerSummary {
        name: status_page_character_name(prisoner)?,
        sp: sp.max(0),
        max_sp,
    })
}

unsafe fn chosen_prisoners(root: usize) -> Option<Vec<usize>> {
    let count = read_i32(root.checked_add(PRISONER_COUNT_OFFSET)?)?;
    let count = usize::try_from(count)
        .ok()
        .filter(|count| (1..=MAX_TOGETHER).contains(count))?;
    (0..count)
        .map(|index| {
            read_usize(root.checked_add(PRISONERS_OFFSET + index * 8)?)
                .filter(|prisoner| *prisoner >= 0x10000)
        })
        .collect()
}

unsafe fn focus(root: usize, state: i32) -> Option<Focus> {
    match state {
        STATE_MENU => Some(Focus {
            selected: read_i32(root.checked_add(MENU_SELECTED_OFFSET)?)?,
            count: MENU_STRING_IDS.len() as i32,
            target: 0,
        }),
        STATE_METHODS => {
            let control = root.checked_add(METHOD_CONTROL_OFFSET)?;
            Some(Focus {
                selected: read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?,
                count: read_i32(control.checked_add(0x0C)?)?,
                target: *chosen_prisoners(root)?.first()?,
            })
            .filter(|focus| focus.count == METHOD_COUNT)
        }
        _ => {
            let control = root.checked_add(list_control_offset(state)?)?;
            let (selected, count, index) = wide_list_position(control)?;
            let target = if count == 0 {
                0
            } else {
                read_usize(
                    control
                        .checked_add(MENU_ENTRY_BASE_OFFSET)?
                        .checked_add(index as usize * MENU_WIDE_ROW_LEN)?,
                )
                .filter(|prisoner| *prisoner >= 0x10000)?
            };
            Some(Focus {
                selected,
                count,
                target,
            })
        }
    }
    .filter(|focus| focus.count == 0 || (0..focus.count).contains(&focus.selected))
}

unsafe fn menu_message(base: usize, root: usize, focus: Focus) -> Option<String> {
    let index = usize::try_from(focus.selected).ok()?;
    let (name, help) = *MENU_STRING_IDS.get(index)?;
    let together = read_u8(root.checked_add(TOGETHER_OFFSET)?)? != 0;
    let help = if index == 0 && together {
        INTERROGATE_TOGETHER_STRING_ID
    } else {
        help
    };
    let mut note = String::new();
    if read_u8(root.checked_add(MENU_AVAILABLE_OFFSET + index)?)? == 0 {
        note.push_str("Not available.");
    }
    if let Some(help) = localized_ui_string_by_id(base, help) {
        push_sentence(&mut note, &help);
    }
    Some(format_assembly_row(
        None,
        &localized_ui_string_by_id(base, name)?,
        focus.selected,
        focus.count,
        &note,
    ))
}

pub(crate) fn prisoner_sp_note(prisoner: &PrisonerSummary) -> String {
    if prisoner.sp == 0 {
        "Already interrogated".to_string()
    } else {
        format!("SP {} of {}", prisoner.sp, prisoner.max_sp)
    }
}

unsafe fn list_message(base: usize, state: i32, focus: Focus, first: bool) -> Option<String> {
    let (prompt, empty) = list_string_ids(state)?;
    if focus.count == 0 {
        let mut message = String::new();
        push_sentence(&mut message, &localized_ui_string_by_id(base, empty)?);
        return Some(message);
    }
    let detail = character_status_detail(base, focus.target);
    let prisoner = prisoner_summary(focus.target)?;
    let mut note = String::new();
    if let Some(detail) = detail {
        push_sentence(
            &mut note,
            &match detail.class_name {
                Some(class_name) => format!("{}, level {}", class_name, detail.level),
                None => format!("Level {}", detail.level),
            },
        );
    }
    push_sentence(&mut note, &prisoner_sp_note(&prisoner));
    let prompt = first
        .then(|| localized_ui_string_by_id(base, prompt))
        .flatten();
    Some(format_assembly_row(
        prompt.as_deref(),
        &prisoner.name,
        focus.selected,
        focus.count,
        &note,
    ))
}

pub(crate) fn attempts_left_text(attempts: i32) -> String {
    match attempts {
        i32::MIN..=0 => "No interrogations left. Fight a battle to get more".to_string(),
        1 => "1 interrogation left".to_string(),
        _ => format!("{} interrogations left", attempts),
    }
}

unsafe fn attempts_left(base: usize) -> Option<i32> {
    Some(i32::from(
        read_u8(base.checked_add(ATTEMPTS_LEFT_OFFSET)?)? as i8
    ))
}

unsafe fn method_record(base: usize, root: usize, selected: i32) -> Option<usize> {
    let table = read_usize(base.checked_add(METHOD_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(METHOD_TABLE_COUNT_OFFSET)?)?;
    if table < 0x10000 || !(COMMON_METHODS..=1_000).contains(&count) || selected < 0 {
        return None;
    }
    let record = |index: i32| table.checked_add(index as usize * METHOD_STRIDE);
    if selected < COMMON_METHODS {
        return record(selected);
    }
    let interrogator = read_usize(root.checked_add(INTERROGATOR_OFFSET)?)?;
    if interrogator < 0x10000 {
        return None;
    }
    let character_id = read_i32(interrogator.checked_add(HUB_CHARACTER_ID_OFFSET)?)?;
    let master = character_master_record(base, character_id)?;
    let special = read_i16(master.checked_add(CHARACTER_SPECIAL_METHOD_OFFSET)?)? as u16 as u32;
    (0..count)
        .filter_map(record)
        .find(|record| read_u32(*record) == Some(special))
}

/// Which of the prisoner's stats a method works against.
pub(crate) fn method_stat(code: u8) -> Option<(&'static str, usize)> {
    match code {
        0 => Some(("HP", 0)),
        1 => Some(("SP", 1)),
        3 => Some(("DEF", 3)),
        5 => Some(("RES", 5)),
        _ => None,
    }
}

pub(crate) fn method_note(
    special: Option<&str>,
    stat: Option<(&str, Option<(&str, i64)>)>,
    description: Option<&str>,
) -> String {
    let mut note = String::new();
    push_sentence(&mut note, special.unwrap_or_default());
    match stat {
        Some((stat, Some((name, value)))) => {
            push_sentence(
                &mut note,
                &format!("Against {}, {} has {}", stat, name, value),
            );
        }
        Some((stat, None)) => push_sentence(&mut note, &format!("Against {}", stat)),
        None => {}
    }
    push_sentence(&mut note, description.unwrap_or_default());
    note
}

pub(crate) fn prisoners_text(prisoners: &[PrisonerSummary]) -> String {
    prisoners
        .iter()
        .map(|prisoner| {
            format!(
                "{}, SP {} of {}",
                prisoner.name, prisoner.sp, prisoner.max_sp
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

unsafe fn method_message(base: usize, root: usize, focus: Focus, first: bool) -> Option<String> {
    let pointers = chosen_prisoners(root)?;
    let prisoners = pointers
        .iter()
        .map(|prisoner| prisoner_summary(*prisoner))
        .collect::<Option<Vec<_>>>()?;
    let attempts = attempts_left(base)?;
    let record = method_record(base, root, focus.selected);
    let name = record.and_then(|record| {
        character_master_localized_field(base, record, METHOD_NAME_OFFSET, METHOD_NAME_STRIDE)
    });
    let description = record.and_then(|record| {
        character_master_localized_field(
            base,
            record,
            METHOD_DESCRIPTION_OFFSET,
            METHOD_DESCRIPTION_STRIDE,
        )
    });
    let stat = record
        .and_then(|record| read_u8(record.checked_add(METHOD_STAT_OFFSET)?))
        .and_then(method_stat);
    let value = match (stat, pointers.as_slice()) {
        (Some((_, index)), [prisoner]) => {
            read_i64(prisoner.checked_add(CHARACTER_STATUS_STAT_BASE_OFFSET + index * 8)?)
                .map(|value| (prisoners[0].name.as_str(), value))
        }
        _ => None,
    };
    let special = focus.selected >= COMMON_METHODS;
    let label = if special {
        localized_ui_string_by_id(base, SPECIAL_STRING_ID)?
    } else {
        name.clone()?
    };
    let mut note = String::new();
    if attempts <= 0 || prisoners.iter().all(|prisoner| prisoner.sp == 0) {
        note.push_str("Not available.");
    }
    push_sentence(
        &mut note,
        &method_note(
            name.as_deref().filter(|_| special),
            stat.map(|(label, _)| (label, value)),
            description.as_deref(),
        ),
    );
    let mut message = String::new();
    if first {
        if let Some(prompt) = localized_ui_string_by_id(base, METHOD_PROMPT_STRING_ID) {
            push_sentence(&mut message, &prompt);
        }
        push_sentence(&mut message, &prisoners_text(&prisoners));
        push_sentence(&mut message, &attempts_left_text(attempts));
    }
    push_sentence(
        &mut message,
        &format_assembly_row(None, &label, focus.selected, focus.count, &note),
    );
    Some(message)
}

/// What to say after an interrogation, once the game has shown its message.
pub(crate) fn result_message(prisoners: &[PrisonerSummary], attempts: i32) -> String {
    let mut message = String::new();
    push_sentence(&mut message, &prisoners_text(prisoners));
    if prisoners.iter().all(|prisoner| prisoner.sp == 0) {
        push_sentence(&mut message, "Interrogation complete");
    }
    push_sentence(&mut message, &attempts_left_text(attempts));
    message
}

fn speak_room(frame: u64, event: &str, state: i32, message: &str, interrupt: bool) {
    let spoken = speak(message, interrupt);
    log_line(&format!(
        "interrogation_speak frame={} event={} state={} interrupt={} speech={} message={:?}",
        frame, event, state, interrupt, spoken, message
    ));
}

unsafe fn poll_result(frame: u64, base: usize, room: &mut Room) -> Option<()> {
    if room.state != STATE_METHODS {
        room.result = ResultWatch::default();
        return None;
    }
    let prisoners = chosen_prisoners(room.root)?
        .into_iter()
        .map(|prisoner| prisoner_summary(prisoner))
        .collect::<Option<Vec<_>>>()?;
    let attempts = attempts_left(base)?;
    let sp = prisoners.iter().map(|prisoner| prisoner.sp).sum();
    if room.result.observe(frame, attempts, sp) {
        let message = result_message(&prisoners, attempts);
        speak_room(frame, "result", room.state, &message, false);
    }
    None
}

unsafe fn poll_details_page(frame: u64, base: usize, room: &mut Room, focus: Focus) -> Option<()> {
    list_control_offset(room.state)?;
    let page = read_i32(room.root.checked_add(DETAILS_PAGE_OFFSET)?)?;
    let previous = room.page.replace(page)?;
    if previous != page && focus.target != 0 {
        let mut message = String::new();
        push_sentence(
            &mut message,
            &details_page_message(base, focus.target, page)?,
        );
        speak_room(frame, "page", room.state, &message, true);
    }
    None
}

pub(crate) unsafe fn poll_interrogation_room(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let Ok(mut room) = ROOM.lock() else {
        return;
    };
    let Some((root, state)) = live_room(base) else {
        if room.root != 0 {
            *room = Room::new();
            log_line(&format!("interrogation_state frame={} closed", frame));
        }
        return;
    };
    if room.root != root || room.state != state {
        log_line(&format!(
            "interrogation_state frame={} root=0x{:X} previous={} state={}",
            frame, root, room.state, state
        ));
        *room = Room {
            root,
            state,
            state_frame: frame,
            ..Room::new()
        };
    }
    if frame.saturating_sub(room.state_frame) < SETTLE_FRAMES {
        return;
    }
    poll_result(frame, base, &mut room);
    let Some(focus) = focus(root, state) else {
        return;
    };
    poll_details_page(frame, base, &mut room, focus);
    if room.focus == Some(focus) {
        return;
    }
    let first = room.focus.is_none();
    let message = match state {
        STATE_MENU => menu_message(base, root, focus),
        STATE_METHODS => method_message(base, root, focus, first),
        _ => list_message(base, state, focus, first),
    };
    // Unreadable for now: try again on the next frame.
    let Some(message) = message else {
        return;
    };
    room.focus = Some(focus);
    speak_room(frame, "focus", state, &message, !first);
}

pub(crate) unsafe fn interrogation_context_detail(
    base: usize,
) -> Option<ContextDetailAnnouncement> {
    let (root, state) = live_room(base)?;
    let focus = focus(root, state)?;
    let mut message = String::new();
    match state {
        STATE_MENU => message = menu_message(base, root, focus)?,
        STATE_METHODS => {
            message = method_message(base, root, focus, true)?;
            if let [prisoner] = chosen_prisoners(root)?.as_slice() {
                let detail = character_status_detail(base, *prisoner)?;
                push_sentence(&mut message, &character_status_detail_message(&detail));
                if let Some(looks) = character_appearance(*prisoner) {
                    push_sentence(&mut message, &looks);
                }
            }
        }
        _ if focus.target == 0 => message = list_message(base, state, focus, false)?,
        _ => {
            push_sentence(
                &mut message,
                &prisoner_sp_note(&prisoner_summary(focus.target)?),
            );
            let detail = character_status_detail(base, focus.target)?;
            push_sentence(&mut message, &character_status_detail_message(&detail));
            if let Some(looks) = character_appearance(focus.target) {
                push_sentence(&mut message, &looks);
            }
        }
    }
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::Interrogation,
        message,
    })
}
