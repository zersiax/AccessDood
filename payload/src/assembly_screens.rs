//! Strategy Assembly screens that are followed directly: the character, bill,
//! sub class and controllable character lists, and the phases of the room.

use super::*;

const ASSEMBLY_UI_PTR_OFFSET: usize = 0x07B5_8D98;
const ASSEMBLY_UI_VTABLE_OFFSET: usize = 0x98_B528;
const ASSEMBLY_UI_FINISHED_OFFSET: usize = 0x07B5_8DBC;
const ASSEMBLY_UI_CHARACTER_CONTROL_OFFSET: usize = 0xA0;
const ASSEMBLY_UI_CHARACTERS: i32 = 1;
const ASSEMBLY_UI_BILLS: i32 = 2;
const ASSEMBLY_UI_REINCARNATION: i32 = 5;
const ASSEMBLY_UI_CHANGE_CHARACTER: i32 = 12;
const ASSEMBLY_UI_SUB_CLASS: i32 = 16;
/// A screen's lists are complete a moment after its state appears.
const ASSEMBLY_SETTLE_FRAMES: u64 = 3;
const OPINION_SETTLE_FRAMES: u64 = 15;

const CHARACTER_LIST_FILTER_ACTIVE_OFFSET: usize = 0xBCED;
const CHARACTER_LIST_FILTER_INDEXES_OFFSET: usize = 0xB8E4;
const CHARACTER_LIST_FILTERED_COUNT_OFFSET: usize = 0xBCE4;
const CHARACTER_LIST_ROW_STRIDE: usize = 0xB8;

const ASSEMBLY_CHILD_CONTROL_OFFSET: usize = 0x80;
const ASSEMBLY_CHILD_CLOSED: i32 = 2;
const SUB_CLASS_PTR_OFFSET: usize = 0x07B5_8E30;
const SUB_CLASS_VTABLE_OFFSET: usize = 0x98_B8F0;
const SUB_CLASS_RESULT_OFFSET: usize = 0x2760;
const SUB_CLASS_ROW_STRIDE: usize = 0x10;
const SUB_CLASS_ROW_CLASS_OFFSET: usize = 0x08;
const SUB_CLASS_ROW_CURRENT_OFFSET: usize = 0x0C;
const SUB_CLASS_NAME_OFFSET: usize = 0x20;
const SUB_CLASS_PROMPT_STRING_ID: u32 = 0x2D09;
const CHANGE_CHARACTER_PTR_OFFSET: usize = 0x07B5_8E28;
const CHANGE_CHARACTER_VTABLE_OFFSET: usize = 0x98_B8A0;
const CHANGE_CHARACTER_RESULT_OFFSET: usize = 0x8B48;
const CHANGE_CHARACTER_ROW_STRIDE: usize = 0x10C;
const CHANGE_CHARACTER_PROMPT_STRING_ID: u32 = 0x2CCC;

const ROOM_BILL_PTR_OFFSET: usize = 0x07B5_8E48;
const ROOM_MENU_CONTROL_OFFSET: usize = 0x19E8;
const ROOM_VOTING_STATE: i32 = 5;
const ROOM_RESULT_STATE: i32 = 7;
const ROOM_APPROVED_STATE: i32 = 8;
const ROOM_PASSED_OFFSET: usize = 0x1998;
const ROOM_YES_POWER_OFFSET: usize = 0x199C;
const ROOM_YES_COUNT_OFFSET: usize = 0x19A0;
const ROOM_NO_POWER_OFFSET: usize = 0x19A4;
const ROOM_NO_COUNT_OFFSET: usize = 0x19A8;
const ROOM_APPROVED_STRING_ID: u32 = 0x2CBB;
const ROOM_DENIED_STRING_ID: u32 = 0x2CBC;

static ASSEMBLY_UI_LIVE: AtomicBool = AtomicBool::new(false);
static OWNED_UI_CONTROL: AtomicUsize = AtomicUsize::new(0);
static OWNED_ROOM_CONTROL: AtomicUsize = AtomicUsize::new(0);
static ASSEMBLY_UI: Mutex<AssemblyUi> = Mutex::new(AssemblyUi::new());
static ASSEMBLY_ROOM: Mutex<AssemblyRoom> = Mutex::new(AssemblyRoom::new());

struct AssemblyUi {
    root: usize,
    state: i32,
    state_frame: u64,
    spoken: Option<i32>,
}

impl AssemblyUi {
    const fn new() -> Self {
        Self {
            root: 0,
            state: i32::MIN,
            state_frame: 0,
            spoken: None,
        }
    }
}

/// A senator's opinion when the gift list opened, and the latest one seen.
struct SenatorOpinion {
    slot: usize,
    known: i16,
    latest: i16,
    latest_frame: u64,
}

struct AssemblyRoom {
    root: usize,
    state: i32,
    previous_state: i32,
    state_frame: u64,
    settled: bool,
    spoken_item: Option<(usize, i32, usize)>,
    opinion: Option<SenatorOpinion>,
}

impl AssemblyRoom {
    const fn new() -> Self {
        Self {
            root: 0,
            state: i32::MIN,
            previous_state: i32::MIN,
            state_frame: 0,
            settled: false,
            spoken_item: None,
            opinion: None,
        }
    }
}

/// Lists read here must not be read a second time by the general menu reader.
pub(crate) fn assembly_screens_own_control(control: usize) -> bool {
    control != 0
        && (OWNED_UI_CONTROL.load(Ordering::SeqCst) == control
            || OWNED_ROOM_CONTROL.load(Ordering::SeqCst) == control)
}

fn speak_assembly(frame: u64, event: &str, message: &str, interrupt: bool) {
    let spoken = speak(message, interrupt);
    log_line(&format!(
        "assembly_screen_speak frame={} event={} interrupt={} speech={} message={:?}",
        frame, event, interrupt, spoken, message
    ));
}

unsafe fn assembly_object(base: usize, pointer: usize, vtable: usize) -> Option<usize> {
    let object = read_usize(base.checked_add(pointer)?)?;
    (object >= 0x10000 && read_usize(object)? == base.checked_add(vtable)?).then_some(object)
}

unsafe fn list_position(control: usize, maximum: i32) -> Option<(i32, i32)> {
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    strategy_assembly_list_position_is_valid(count, selected, maximum).then_some((selected, count))
}

pub(crate) fn format_assembly_row(
    prompt: Option<&str>,
    label: &str,
    selected: i32,
    count: i32,
    note: &str,
) -> String {
    let mut message = String::new();
    if let Some(prompt) = prompt {
        push_sentence(&mut message, prompt);
    }
    push_sentence(
        &mut message,
        &format!("{}, {} of {}", label, selected + 1, count),
    );
    push_sentence(&mut message, note);
    message
}

/// Appends a sentence, adding a full stop only when it has no ending yet.
pub(crate) fn push_sentence(message: &mut String, sentence: &str) {
    let sentence = sentence.trim();
    if sentence.is_empty() {
        return;
    }
    if !message.is_empty() {
        message.push(' ');
    }
    message.push_str(sentence);
    if !sentence.ends_with(['.', '!', '?']) {
        message.push('.');
    }
}

/// Cursor position, length and stored index of the row in a character list.
/// The index is meaningless when the list is empty.
pub(crate) unsafe fn wide_list_position(control: usize) -> Option<(i32, i32, i32)> {
    let mut count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    let mut index = selected;
    if read_u8(control.checked_add(CHARACTER_LIST_FILTER_ACTIVE_OFFSET)?)? != 0 {
        count = read_i32(control.checked_add(CHARACTER_LIST_FILTERED_COUNT_OFFSET)?)?;
    }
    if count == 0 {
        return Some((0, 0, 0));
    }
    if read_u8(control.checked_add(CHARACTER_LIST_FILTER_ACTIVE_OFFSET)?)? != 0 {
        if !strategy_assembly_list_position_is_valid(count, selected, 256) {
            return None;
        }
        index = read_i32(
            control.checked_add(CHARACTER_LIST_FILTER_INDEXES_OFFSET + selected as usize * 4)?,
        )?;
    }
    (strategy_assembly_list_position_is_valid(count, selected, 256) && (0..256).contains(&index))
        .then_some((selected, count, index))
}

unsafe fn character_list_row(root: usize) -> Option<(usize, i32, i32, String)> {
    let control = root.checked_add(ASSEMBLY_UI_CHARACTER_CONTROL_OFFSET)?;
    let (selected, count, index) = wide_list_position(control)?;
    if count == 0 {
        return None;
    }
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add(index as usize * CHARACTER_LIST_ROW_STRIDE)?;
    let label = wide_menu_row_label(row)?;
    let mana = module_base()
        .ok()
        .and_then(|base| wide_menu_row_character(base, row))
        .and_then(|character| read_character_mana(character))
        .map(|mana| format!("{} Mana", mana))
        .unwrap_or_default();
    Some((
        control,
        selected,
        count,
        format_assembly_row(None, &label, selected, count, &mana),
    ))
}

/// The sub class list, the selected row's place, the list's length and the row.
unsafe fn sub_class_selection(base: usize) -> Option<(usize, i32, i32, usize)> {
    let child = assembly_object(base, SUB_CLASS_PTR_OFFSET, SUB_CLASS_VTABLE_OFFSET)?;
    if read_i32(child.checked_add(SUB_CLASS_RESULT_OFFSET)?)? == ASSEMBLY_CHILD_CLOSED {
        return None;
    }
    let control = child.checked_add(ASSEMBLY_CHILD_CONTROL_OFFSET)?;
    let (selected, count) = list_position(control, 0x200)?;
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add(selected as usize * SUB_CLASS_ROW_STRIDE)?;
    Some((control, selected, count, row))
}

/// F12 on a class in the sub class list or while reincarnating.
pub(crate) unsafe fn assembly_class_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    let (_, state) = live_assembly_ui(module)?;
    let message = match state {
        ASSEMBLY_UI_SUB_CLASS => {
            let (.., row) = sub_class_selection(module)?;
            let class_id = read_i32(row.checked_add(SUB_CLASS_ROW_CLASS_OFFSET)?)?;
            name_sub_class_rank(
                sub_class_name(row).as_deref(),
                class_detail_message(module, class_id)?,
            )
        }
        ASSEMBLY_UI_REINCARNATION => class_detail_message(module, reincarnation_class_id(module)?)?,
        _ => return None,
    };
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::AssemblyClass,
        message,
    })
}

unsafe fn sub_class_name(row: usize) -> Option<String> {
    let record = read_usize(row).filter(|record| *record >= 0x10000)?;
    read_utf8_c_string(record.checked_add(SUB_CLASS_NAME_OFFSET)?, 0x100)
}

/// The list names the class, the details name the highest unlocked rank of it.
pub(crate) fn name_sub_class_rank(class: Option<&str>, details: String) -> String {
    match class.map(str::trim) {
        Some(class)
            if !class.is_empty()
                && details
                    .strip_prefix(class)
                    .is_none_or(|rest| !rest.starts_with('.')) =>
        {
            format!("{class}. Highest unlocked rank: {details}")
        }
        _ => details,
    }
}

unsafe fn sub_class_row(base: usize, first: bool) -> Option<(usize, i32, String)> {
    let (control, selected, count, row) = sub_class_selection(base)?;
    let label = sub_class_name(row)?;
    let current = read_i32(row.checked_add(SUB_CLASS_ROW_CURRENT_OFFSET)?)? == 1;
    let prompt = first
        .then(|| localized_ui_string_by_id(base, SUB_CLASS_PROMPT_STRING_ID))
        .flatten();
    let note = if current { "Current sub class" } else { "" };
    Some((
        control,
        selected,
        format_assembly_row(prompt.as_deref(), &label, selected, count, note),
    ))
}

unsafe fn change_character_row(base: usize, first: bool) -> Option<(usize, i32, String)> {
    let child = assembly_object(
        base,
        CHANGE_CHARACTER_PTR_OFFSET,
        CHANGE_CHARACTER_VTABLE_OFFSET,
    )?;
    if read_i32(child.checked_add(CHANGE_CHARACTER_RESULT_OFFSET)?)? == ASSEMBLY_CHILD_CLOSED {
        return None;
    }
    let control = child.checked_add(ASSEMBLY_CHILD_CONTROL_OFFSET)?;
    let (selected, count) = list_position(control, 0x80)?;
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add(selected as usize * CHANGE_CHARACTER_ROW_STRIDE)?;
    let label = read_utf8_c_string(row, 0x100)?;
    let prompt = first
        .then(|| localized_ui_string_by_id(base, CHANGE_CHARACTER_PROMPT_STRING_ID))
        .flatten();
    Some((
        control,
        selected,
        format_assembly_row(prompt.as_deref(), &label, selected, count, ""),
    ))
}

/// True while the Assembly's own screens are open.
pub(crate) fn assembly_ui_is_live() -> bool {
    ASSEMBLY_UI_LIVE.load(Ordering::SeqCst)
}

/// True when `root` is the Assembly's own screen, not a related one.
pub(crate) unsafe fn assembly_ui_is_root(root: usize) -> bool {
    root >= 0x10000
        && module_base()
            .ok()
            .is_some_and(|base| read_usize(root) == base.checked_add(ASSEMBLY_UI_VTABLE_OFFSET))
}

unsafe fn live_assembly_ui(base: usize) -> Option<(usize, i32)> {
    let root = assembly_object(base, ASSEMBLY_UI_PTR_OFFSET, ASSEMBLY_UI_VTABLE_OFFSET)?;
    if read_i32(base.checked_add(ASSEMBLY_UI_FINISHED_OFFSET)?)? != 0 {
        return None;
    }
    Some((
        root,
        read_i32(root.checked_add(STRATEGY_ASSEMBLY_STATE_OFFSET)?)?,
    ))
}

/// Follows the Assembly's screens. Returns false when they aren't open, in
/// which case older, indirect detection may still be used.
pub(crate) unsafe fn poll_assembly_ui(frame: u64) -> bool {
    let Ok(base) = module_base() else {
        return false;
    };
    let Ok(mut ui) = ASSEMBLY_UI.lock() else {
        return false;
    };
    let Some((root, state)) = live_assembly_ui(base) else {
        if ASSEMBLY_UI_LIVE.swap(false, Ordering::SeqCst) {
            *ui = AssemblyUi::new();
            OWNED_UI_CONTROL.store(0, Ordering::SeqCst);
            release_live_bill_list(frame);
            log_line(&format!("assembly_ui_state frame={} closed", frame));
        }
        return false;
    };
    ASSEMBLY_UI_LIVE.store(true, Ordering::SeqCst);
    if ui.root != root || ui.state != state {
        log_line(&format!(
            "assembly_ui_state frame={} root=0x{:X} previous={} state={}",
            frame, root, ui.state, state
        ));
        *ui = AssemblyUi {
            root,
            state,
            state_frame: frame,
            spoken: None,
        };
    }

    let bills = ui.state == ASSEMBLY_UI_BILLS;
    STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(bills, Ordering::SeqCst);
    if !bills {
        release_live_bill_list(frame);
        let owner = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
        if owner != 0
            && !ui_owner_heartbeat_is_current(
                frame,
                STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst),
            )
        {
            clear_strategy_assembly_owner(frame, owner, "renderer_heartbeat_expired");
        }
    }
    if frame.saturating_sub(ui.state_frame) < ASSEMBLY_SETTLE_FRAMES {
        return true;
    }
    if ui.state == ASSEMBLY_UI_REINCARNATION {
        OWNED_UI_CONTROL.store(poll_reincarnation(base, frame), Ordering::SeqCst);
        return true;
    }
    let first = ui.spoken.is_none();
    let row = match ui.state {
        ASSEMBLY_UI_BILLS => {
            OWNED_UI_CONTROL.store(0, Ordering::SeqCst);
            capture_strategy_assembly_render_owner(
                frame,
                ui.root,
                STRATEGY_ASSEMBLY_BILL_LIST_STATE,
                "assembly_screen",
                0,
            );
            return true;
        }
        ASSEMBLY_UI_CHARACTERS => character_list_row(ui.root)
            .map(|(control, selected, _, message)| (control, selected, message)),
        ASSEMBLY_UI_SUB_CLASS => sub_class_row(base, first),
        ASSEMBLY_UI_CHANGE_CHARACTER => change_character_row(base, first),
        _ => None,
    };
    let Some((control, selected, message)) = row else {
        OWNED_UI_CONTROL.store(0, Ordering::SeqCst);
        return true;
    };
    OWNED_UI_CONTROL.store(control, Ordering::SeqCst);
    if ui.spoken != Some(selected) {
        ui.spoken = Some(selected);
        // The first row waits for the clerk's line to finish.
        speak_assembly(frame, &format!("list_{}", ui.state), &message, !first);
    }
    true
}

fn release_live_bill_list(frame: u64) {
    if STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst) == STRATEGY_ASSEMBLY_BILL_LIST_STATE {
        let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
        if root != 0 {
            clear_strategy_assembly_owner(frame, root, "assembly_screen_changed");
        }
        STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(false, Ordering::SeqCst);
    }
}

unsafe fn room_actor(base: usize, slot: usize) -> Option<usize> {
    base.checked_add(HUB_ACTOR_POOL_OFFSET)?
        .checked_add(slot.checked_mul(HUB_ACTOR_STRIDE)?)
}

unsafe fn room_bill_name(base: usize) -> Option<String> {
    let record = read_usize(base.checked_add(ROOM_BILL_PTR_OFFSET)?)?;
    if record < 0x10000 {
        return None;
    }
    strategy_assembly_wish_name(base, record)
}

pub(crate) fn format_assembly_room_greeting(bill: Option<&str>, viewpoints: &[i16]) -> String {
    let yes = viewpoints.iter().filter(|value| **value >= 5).count();
    let no = viewpoints.iter().filter(|value| **value <= -5).count();
    let mut message = "Assembly room.".to_string();
    if let Some(bill) = bill {
        push_sentence(&mut message, &format!("Bill: {}", bill));
    }
    push_sentence(
        &mut message,
        &format!(
            "{} senators: {} leaning yes, {} leaning no, {} undecided",
            viewpoints.len(),
            yes,
            no,
            viewpoints.len() - yes - no
        ),
    );
    message.push_str(
        " F11 goes through the senators, F12 opens the gift list for the chosen one, I opens the vote menu.",
    );
    message
}

unsafe fn room_greeting(base: usize, root: usize) -> Option<String> {
    let (slots, player_index) = strategy_assembly_room_roster(root).ok()?;
    let viewpoints = slots
        .iter()
        .enumerate()
        .filter(|(index, _)| *index as i32 != player_index)
        .filter_map(|(_, slot)| {
            let actor = room_actor(base, *slot as usize)?;
            strategy_assembly_room_actor_viewpoint(base, actor).map(|(value, _)| value)
        })
        .collect::<Vec<_>>();
    (!viewpoints.is_empty())
        .then(|| format_assembly_room_greeting(room_bill_name(base).as_deref(), &viewpoints))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct AssemblyVoteResult {
    pub(crate) passed: bool,
    pub(crate) yes_power: i32,
    pub(crate) yes_count: i32,
    pub(crate) no_power: i32,
    pub(crate) no_count: i32,
}

pub(crate) fn format_assembly_vote_result(result: AssemblyVoteResult, outcome: &str) -> String {
    let senators = |count: i32| {
        if count == 1 {
            "1 senator".to_string()
        } else {
            format!("{} senators", count)
        }
    };
    let mut message = String::new();
    push_sentence(&mut message, outcome);
    push_sentence(
        &mut message,
        &format!(
            "Yes: {} votes from {}. No: {} votes from {}",
            result.yes_power,
            senators(result.yes_count),
            result.no_power,
            senators(result.no_count)
        ),
    );
    message
}

unsafe fn room_outcome(base: usize, passed: bool) -> String {
    let (id, fallback) = if passed {
        (ROOM_APPROVED_STRING_ID, "[%s] has been approved!")
    } else {
        (ROOM_DENIED_STRING_ID, "[%s] has been denied...")
    };
    let template = localized_ui_string_by_id(base, id).unwrap_or_else(|| fallback.to_string());
    let bill = room_bill_name(base).unwrap_or_else(|| "The bill".to_string());
    template
        .replace("%s", &bill)
        .replace(['[', ']'], "")
        .trim()
        .to_string()
}

unsafe fn room_vote_result(root: usize) -> Option<AssemblyVoteResult> {
    let number = |offset: usize| {
        read_i32(root.checked_add(offset)?).filter(|value| (0..=1_000_000).contains(value))
    };
    Some(AssemblyVoteResult {
        passed: read_u8(root.checked_add(ROOM_PASSED_OFFSET)?)? != 0,
        yes_power: number(ROOM_YES_POWER_OFFSET)?,
        yes_count: number(ROOM_YES_COUNT_OFFSET)?,
        no_power: number(ROOM_NO_POWER_OFFSET)?,
        no_count: number(ROOM_NO_COUNT_OFFSET)?,
    })
}

unsafe fn announce_room_phase(frame: u64, base: usize, room: &AssemblyRoom) {
    match room.state {
        STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE if room.previous_state <= 0 => {
            if let Some(message) = room_greeting(base, room.root) {
                speak_assembly(frame, "room_entered", &message, false);
            }
        }
        ROOM_VOTING_STATE => speak_assembly(frame, "voting", "The senators are voting.", true),
        ROOM_RESULT_STATE => {
            if let Some(result) = room_vote_result(room.root) {
                let message =
                    format_assembly_vote_result(result, &room_outcome(base, result.passed));
                speak_assembly(frame, "vote_result", &message, true);
            }
        }
        // After a battle the bill passes without another count.
        ROOM_APPROVED_STATE if room.previous_state != ROOM_RESULT_STATE => {
            speak_assembly(frame, "approved", &room_outcome(base, true), false);
        }
        _ => {}
    }
}

pub(crate) fn format_assembly_gift_result(name: &str, viewpoint: i16, label: &str) -> String {
    format!(
        "{} is now {}, about {} percent yes.",
        name,
        label.trim().trim_end_matches('.'),
        strategy_assembly_room_base_yes_chance(viewpoint)
    )
}

unsafe fn poll_gift_result(
    frame: u64,
    base: usize,
    room: &mut AssemblyRoom,
    target: Option<usize>,
) {
    if room.state == STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE {
        if let Some(slot) = target.filter(|slot| {
            room.opinion
                .as_ref()
                .is_none_or(|opinion| opinion.slot != *slot)
        }) {
            room.opinion = room_actor(base, slot)
                .and_then(|actor| strategy_assembly_room_actor_viewpoint(base, actor))
                .map(|(value, _)| SenatorOpinion {
                    slot,
                    known: value,
                    latest: value,
                    latest_frame: frame,
                });
        }
    } else if room.state >= STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE {
        room.opinion = None;
    }
    let Some(opinion) = room.opinion.as_mut() else {
        return;
    };
    let Some(actor) = room_actor(base, opinion.slot) else {
        return;
    };
    let Some((viewpoint, label)) = strategy_assembly_room_actor_viewpoint(base, actor) else {
        return;
    };
    if viewpoint != opinion.latest {
        opinion.latest = viewpoint;
        opinion.latest_frame = frame;
    }
    if viewpoint == opinion.known
        || frame.saturating_sub(opinion.latest_frame) < OPINION_SETTLE_FRAMES
    {
        return;
    }
    opinion.known = viewpoint;
    let name = read_usize(actor.saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET))
        .filter(|character| *character >= 0x10000)
        .and_then(|character| {
            read_utf8_c_string(character.checked_add(BATTLE_CHARACTER_NAME_OFFSET)?, 96)
        })
        .unwrap_or_else(|| "The senator".to_string());
    speak_assembly(
        frame,
        "gift_result",
        &format_assembly_gift_result(&name, viewpoint, &label),
        false,
    );
}

/// Selected position, row count, item and item definition of the gift list.
unsafe fn gift_list_selection(base: usize, control: usize) -> Option<(i32, i32, usize, usize)> {
    if let Some(selection) = shop_list_selection(base, control) {
        return Some((
            selection.selected,
            selection.count,
            selection.item_record,
            selection.item_master,
        ));
    }
    let (selected, count) = list_position(control, 2_000)?;
    let (item, master, _) = compact_control_selected_item(base, control)?;
    Some((selected, count, item, master))
}

unsafe fn poll_gift_list(frame: u64, base: usize, room: &mut AssemblyRoom, target: Option<usize>) {
    let Some(slot) = target else {
        return;
    };
    let Some(control) = room
        .root
        .checked_add(STRATEGY_ASSEMBLY_ROOM_BRIBE_CONTROL_OFFSET)
    else {
        return;
    };
    let Some((selected, count, item, master)) = gift_list_selection(base, control) else {
        return;
    };
    OWNED_ROOM_CONTROL.store(control, Ordering::SeqCst);
    let key = (slot, selected, item);
    if room.spoken_item == Some(key) {
        return;
    }
    let first = room.spoken_item.is_none();
    room.spoken_item = Some(key);
    let label = item_instance_menu_label(base, item, false)
        .map(|(label, _)| label)
        .unwrap_or_else(|| {
            log_line(&format!(
                "assembly_gift_name_missing frame={} selected={} item=0x{:X} item_id={:?}",
                frame,
                selected,
                item,
                read_u32(item.saturating_add(ITEM_INSTANCE_ID_OFFSET))
            ));
            "Unnamed item".to_string()
        });
    let mut message = format_assembly_row(None, &label, selected, count, "");
    if let Some(detail) = strategy_assembly_bribe_item_detail(base, room.root, slot, item) {
        push_sentence(&mut message, &detail);
    }
    if let Some(description) = item_master_localized_description(base, master) {
        push_sentence(&mut message, &description);
    }
    // The first row waits for "Opening bribe items" to finish.
    speak_assembly(frame, "gift_row", &message, !first);
}

pub(crate) unsafe fn poll_assembly_room(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let Ok(mut room) = ASSEMBLY_ROOM.lock() else {
        return;
    };
    let Some((root, state, target)) = strategy_assembly_room_runtime(base) else {
        *room = AssemblyRoom::new();
        OWNED_ROOM_CONTROL.store(0, Ordering::SeqCst);
        return;
    };
    if room.root != root {
        *room = AssemblyRoom::new();
        room.root = root;
    }
    if room.state != state {
        log_line(&format!(
            "assembly_room_state frame={} root=0x{:X} previous={} state={}",
            frame, root, room.state, state
        ));
        room.previous_state = room.state;
        room.state = state;
        room.state_frame = frame;
        room.settled = false;
        room.spoken_item = None;
        OWNED_ROOM_CONTROL.store(0, Ordering::SeqCst);
    }
    poll_gift_result(frame, base, &mut room, target);
    if matches!(
        state,
        STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE | STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE
    ) {
        OWNED_ROOM_CONTROL.store(
            root.saturating_add(ROOM_MENU_CONTROL_OFFSET),
            Ordering::SeqCst,
        );
    }
    if frame.saturating_sub(room.state_frame) < ASSEMBLY_SETTLE_FRAMES {
        return;
    }
    if !room.settled {
        room.settled = true;
        announce_room_phase(frame, base, &room);
    }
    if state == STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE {
        poll_gift_list(frame, base, &mut room, target);
    }
}
