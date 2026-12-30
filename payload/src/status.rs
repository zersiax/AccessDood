//! Status, Evility and Characters screens.

use super::*;

pub(crate) const VK_F1: i32 = 0x70;

pub(crate) const VK_F2: i32 = 0x71;

pub(crate) const VK_F3: i32 = 0x72;

pub(crate) const CHARACTER_EVILITY_IDS_OFFSET: usize = 0x2F30;

pub(crate) const CHARACTER_EVILITY_CAPACITY: usize = 64;

pub(crate) const HOSPITAL_MINIMUM_COST_EVILITY_ID: i32 = 0x7DB;

pub(crate) const CHARACTER_MASTER_HELP_ID_OFFSET: usize = 0xDC;

pub(crate) const CHARACTERS_SCREEN_RENDER_OFFSET: usize = 0x26_2B00;

pub(crate) const CHARACTERS_SCREEN_RENDER_PATCH_LEN: usize = 14;

pub(crate) const CHARACTERS_POPUP_COUNT_OFFSET: usize = 0xBDA0;

pub(crate) const CHARACTERS_POPUP_CAPACITY_OFFSET: usize = 0xBDA4;

pub(crate) const CHARACTERS_POPUP_SELECTED_OFFSET: usize = 0xBDAC;

pub(crate) const CHARACTERS_POPUP_ACTIVE_OFFSET: usize = 0xBDC8;

pub(crate) const CHARACTERS_SCREEN_MAX_AGE_FRAMES: u64 = 4;

pub(crate) const STATUS_PAGE_UPDATE_OFFSET: usize = 0x2A_9FB0;

pub(crate) const STATUS_PAGE_UPDATE_PATCH_LEN: usize = 15;

pub(crate) const STATUS_PAGE_ACTIVE_OFFSET: usize = 0x8C;

pub(crate) const STATUS_PAGE_DESCRIPTION_OFFSET: usize = 0x1E4DD;

pub(crate) const STATUS_PAGE_DESCRIPTION_LEN: usize = 0x100;

pub(crate) const STATUS_PAGE_EVILITY_IDS_OFFSET: usize = 0x1E1F8;

pub(crate) const STATUS_PAGE_EVILITY_AUX_OFFSET: usize = 0x1E284;

pub(crate) const STATUS_PAGE_EVILITY_COUNT_OFFSET: usize = 0x1E310;

pub(crate) const STATUS_PAGE_EVILITY_SELECTED_OFFSET: usize = 0x1E314;

pub(crate) const STATUS_PAGE_EVILITY_SCROLL_OFFSET: usize = 0x1E318;

pub(crate) const STATUS_PAGE_SPECIAL_COUNT_OFFSET: usize = 0x1A104;

pub(crate) const STATUS_PAGE_SPECIAL_SELECTED_OFFSET: usize = 0x1A188;

pub(crate) const STATUS_PAGE_SPECIAL_ROWS_OFFSET: usize = 0x1A1D0;

pub(crate) const STATUS_PAGE_SPECIAL_ROW_STRIDE: usize = 0x20;

pub(crate) const STATUS_PAGE_SPECIAL_SOURCE_OFFSET: usize = 0x08;

pub(crate) const STATUS_PAGE_SPECIAL_LOOKUP_OFFSET: usize = 0x06_1FF0;

pub(crate) const STATUS_PAGE_CLASS_SELECTED_OFFSET: usize = 0x1E328;

pub(crate) const STATUS_PAGE_CLASS_SCROLL_OFFSET: usize = 0x1E32C;

pub(crate) const STATUS_PAGE_CLASS_MASTERY_OFFSET: usize = 0x1E330;

pub(crate) const STATUS_PAGE_CLASS_IDS_OFFSET: usize = 0x1E404;

pub(crate) const STATUS_PAGE_CLASS_COUNT_OFFSET: usize = 0x1E4D8;

pub(crate) const STATUS_PAGE_CLASS_VISIBLE_ROWS: i32 = 9;

pub(crate) const STATUS_PAGE_MAX_CLASS_ENTRIES: usize = 53;

/// Points towards each rank: six numbers per class.
const CHARACTER_CLASS_POINTS_OFFSET: usize = 0x30A4;
const CLASS_RANKS: i32 = 6;
const CLASS_RANK_TABLE_PTR_OFFSET: usize = 0xA0_3B38;
const CLASS_RANK_TABLE_COUNT_OFFSET: usize = 0xA0_3B40;
const CLASS_RANK_TABLE_MAX: usize = 1024;
const CLASS_RANK_STRIDE: usize = 20;

pub(crate) const STATUS_PAGE_CHARACTER_SUBCLASS_ID_OFFSET: usize = 0x35AC;

pub(crate) const STATUS_PAGE_UNIT_TITLE_ID_OFFSET: usize = 0x35C0;

pub(crate) const STATUS_PAGE_UNIT_TITLE_VARIANT_OFFSET: usize = 0x35C2;

pub(crate) const STATUS_PAGE_UNIT_TITLE_TEXT_BASE_OFFSET: usize = 0x05;

pub(crate) const STATUS_PAGE_UNIT_TITLE_TEXT_LANGUAGE_STRIDE: usize = 0x58;

pub(crate) const STATUS_PAGE_UNIT_SPECIAL_PROFILE_OFFSET: usize = 0x3098;

pub(crate) const STATUS_PAGE_UNIT_ENEMIES_DEFEATED_OFFSET: usize = 0x2E44;

pub(crate) const STATUS_PAGE_UNIT_ALLIES_DEFEATED_OFFSET: usize = 0x2E48;

pub(crate) const STATUS_PAGE_UNIT_DEFEATS_OFFSET: usize = 0x2E4A;

pub(crate) const STATUS_PAGE_UNIT_MAX_DAMAGE_OFFSET: usize = 0x2E50;

pub(crate) const STATUS_PAGE_UNIT_TOTAL_DAMAGE_OFFSET: usize = 0x2E58;

pub(crate) const STATUS_PAGE_UNIT_PROFILE_FIRST_LINE_OFFSET: usize = 0x08;

pub(crate) const STATUS_PAGE_UNIT_PROFILE_SECOND_LINE_OFFSET: usize = 0x1D4;

pub(crate) const STATUS_PAGE_UNIT_PROFILE_THIRD_LINE_OFFSET: usize = 0x3A0;

pub(crate) const STATUS_PAGE_UNIT_PROFILE_LANGUAGE_STRIDE: usize = 0x5C;

pub(crate) const STATUS_PAGE_MAX_LIST_ENTRIES: usize = 35;

pub(crate) const STATUS_PAGE_MAX_AGE_FRAMES: u64 = 4;

pub(crate) const EVILITY_RECORD_LOOKUP_OFFSET: usize = 0x08_D0F0;

pub(crate) const EVILITY_TEXT_BASE_POINTER_OFFSET: usize = 0xA0_4E40;

pub(crate) const EVILITY_RECORD_SIZE: usize = 0x60;

pub(crate) const EVILITY_RECORD_NAME_BASE_OFFSET: usize = 0x04;

pub(crate) const EVILITY_RECORD_DESCRIPTION_BASE_OFFSET: usize = 0x1C;

pub(crate) const EVILITY_RECORD_LANGUAGE_STRIDE: usize = 0x04;

pub(crate) const EVILITY_RECORD_SLOT_COST_OFFSET: usize = 0x18;

pub(crate) const EVILITY_RECORD_NUMBERS_OFFSET: usize = 0x38;

pub(crate) const EVILITY_MANAGEMENT_MAIN_MENU_STATE_OFFSET: usize = 0x14;

pub(crate) const EVILITY_MANAGEMENT_MAIN_MENU_ACTIVE_STATE: i32 = 8;

pub(crate) const EVILITY_MANAGEMENT_MAIN_MENU_CHILD_OFFSET: usize = 0xA0;

pub(crate) const EVILITY_MANAGEMENT_VTABLE_OFFSET: usize = 0x98_9BF8;

pub(crate) const EVILITY_MANAGEMENT_STATE_OFFSET: usize = 0x14;

pub(crate) const EVILITY_MANAGEMENT_MAX_STATE: i32 = 6;

pub(crate) const EVILITY_MANAGEMENT_SELECTED_OFFSET: usize = 0x80;

pub(crate) const EVILITY_MANAGEMENT_SCROLL_OFFSET: usize = 0x84;

pub(crate) const EVILITY_MANAGEMENT_PACKED_IDS_OFFSET: usize = 0xA4;

pub(crate) const EVILITY_MANAGEMENT_FILTER_OFFSET: usize = 0xABD8;

pub(crate) const EVILITY_MANAGEMENT_FIRST_GROUP_COUNT_OFFSET: usize = 0x10B3;

pub(crate) const EVILITY_MANAGEMENT_TOTAL_COUNT_OFFSET: usize = 0x10B6;

pub(crate) const EVILITY_MANAGEMENT_GROUP_COUNTS_OFFSET: usize = 0x10B7;

pub(crate) const EVILITY_MANAGEMENT_FILTER_COUNT: i32 = 5;

pub(crate) const EVILITY_MANAGEMENT_VISIBLE_ROWS: i32 = 6;

pub(crate) const EVILITY_MANAGEMENT_PACKED_ID_CAPACITY: usize = 25;

pub(crate) type EvilityRecordLookupFn = unsafe extern "system" fn(usize, u32) -> usize;

pub(crate) type StatusSpecialLookupFn = unsafe extern "system" fn(usize, i32) -> i32;

pub(crate) type StatusPageUpdateFn = unsafe extern "system" fn(usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StatusPageUnitInfoDetail {
    pub(crate) profile: Option<String>,
    pub(crate) title: Option<String>,
    pub(crate) enemies_defeated: i32,
    pub(crate) allies_defeated: i16,
    pub(crate) defeats: i16,
    pub(crate) max_damage: i64,
    pub(crate) total_damage: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StatusPageDetailSection {
    Stats,
    Resistances,
    Mastery,
}

pub(crate) static CHARACTERS_SCREEN_RENDER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static CHARACTERS_SCREEN_RENDER_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static CHARACTERS_SCREEN_RENDER_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static CHARACTERS_SCREEN_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static CHARACTERS_SCREEN_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static CHARACTERS_POPUP_SPEECH_LAST: OnceLock<
    Mutex<Option<CharactersPopupSpeechSnapshot>>,
> = OnceLock::new();

pub(crate) static STATUS_PAGE_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static STATUS_PAGE_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STATUS_PAGE_UPDATE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static STATUS_PAGE_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STATUS_PAGE_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static STATUS_PAGE_SECONDARY_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STATUS_PAGE_SECONDARY_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static STATUS_PAGE_SPEECH_LAST: OnceLock<Mutex<Option<StatusPageSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) static STATUS_PAGE_DETAIL_BUFFER: OnceLock<Mutex<Option<StatusPageDetailBuffer>>> =
    OnceLock::new();

pub(crate) static EVILITY_MANAGEMENT_SPEECH_LAST: OnceLock<
    Mutex<Option<EvilityManagementSpeechSnapshot>>,
> = OnceLock::new();

pub(crate) unsafe fn character_has_hospital_minimum_cost_evility(character: usize) -> Option<bool> {
    let last_index = read_i32(character.checked_add(CHARACTER_EVILITY_LAST_INDEX_OFFSET)?)?;
    if last_index == -1 {
        return Some(false);
    }
    if last_index < 0 || last_index as usize >= CHARACTER_EVILITY_CAPACITY {
        return None;
    }

    let mut low = 0i32;
    let mut high = last_index;
    while low <= high {
        let middle = low + (high - low) / 2;
        let evility_id = read_i32(
            character
                .checked_add(CHARACTER_EVILITY_IDS_OFFSET)?
                .checked_add((middle as usize).checked_mul(std::mem::size_of::<i32>())?)?,
        )?;
        match evility_id.cmp(&HOSPITAL_MINIMUM_COST_EVILITY_ID) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle - 1,
            std::cmp::Ordering::Equal => return Some(true),
        }
    }
    Some(false)
}

pub(crate) fn status_page_detail_prompt(detail: &CharacterStatusDetail) -> String {
    format!(
        "{}. Status. Press F1 for stats, movement, and equipment. Press F2 for resistances and aptitudes. Press F3 for weapon mastery.",
        detail.name
    )
}

pub(crate) fn status_page_detail_section_message(
    detail: &CharacterStatusDetail,
    section: StatusPageDetailSection,
) -> String {
    let mut sections = vec![detail.name.clone()];
    match section {
        StatusPageDetailSection::Stats => {
            sections.extend(character_status_stat_sections(detail));
            sections.push(character_status_equipment_section(detail));
        }
        StatusPageDetailSection::Resistances => {
            sections.extend(character_status_resistance_sections(detail));
            sections.push(character_status_aptitudes_section(detail));
        }
        StatusPageDetailSection::Mastery => sections.push(
            character_status_mastery_section(detail)
                .unwrap_or_else(|| "No weapon mastery entries".to_string()),
        ),
    }
    status_page_sections_message(sections)
}

pub(crate) fn status_page_detail_messages(detail: &CharacterStatusDetail) -> [String; 3] {
    [
        status_page_detail_section_message(detail, StatusPageDetailSection::Stats),
        status_page_detail_section_message(detail, StatusPageDetailSection::Resistances),
        status_page_detail_section_message(detail, StatusPageDetailSection::Mastery),
    ]
}

pub(crate) fn status_page_detail_section_index(section: StatusPageDetailSection) -> usize {
    match section {
        StatusPageDetailSection::Stats => 0,
        StatusPageDetailSection::Resistances => 1,
        StatusPageDetailSection::Mastery => 2,
    }
}

pub(crate) fn status_page_detail_section_key(section: StatusPageDetailSection) -> &'static str {
    match section {
        StatusPageDetailSection::Stats => "F1",
        StatusPageDetailSection::Resistances => "F2",
        StatusPageDetailSection::Mastery => "F3",
    }
}

pub(crate) fn install_characters_screen_render_hook() -> Result<(), String> {
    if CHARACTERS_SCREEN_RENDER_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + CHARACTERS_SCREEN_RENDER_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "Characters screen renderer",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x6C, 0x24, 0x18, 0x56, 0x57, 0x41, 0x54,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_characters_screen_render as *mut c_void,
            CHARACTERS_SCREEN_RENDER_PATCH_LEN,
        )?;
        CHARACTERS_SCREEN_RENDER_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        CHARACTERS_SCREEN_RENDER_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Characters screen renderer hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_characters_screen_render(root: usize) {
    let original = CHARACTERS_SCREEN_RENDER_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let call = CHARACTERS_SCREEN_RENDER_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let previous = CHARACTERS_SCREEN_ROOT.swap(root, Ordering::SeqCst);
    CHARACTERS_SCREEN_LAST_FRAME.store(PRESENT_FRAMES.load(Ordering::SeqCst), Ordering::SeqCst);
    if call <= 3 || previous != root {
        log_line(&format!(
            "Characters screen captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn install_status_page_update_hook() -> Result<(), String> {
    if STATUS_PAGE_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + STATUS_PAGE_UPDATE_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "detailed character status dispatcher",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xEC,
                0x20,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_status_page_update as *mut c_void,
            STATUS_PAGE_UPDATE_PATCH_LEN,
        )?;
        STATUS_PAGE_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        STATUS_PAGE_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "detailed character status dispatcher hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_status_page_update(root: usize) {
    let original = STATUS_PAGE_UPDATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: StatusPageUpdateFn = std::mem::transmute(original);
        original_fn(root);
    }
    let call = STATUS_PAGE_UPDATE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let primary = STATUS_PAGE_ROOT.load(Ordering::SeqCst);
    let secondary = STATUS_PAGE_SECONDARY_ROOT.load(Ordering::SeqCst);
    let observed_new_root = if root == primary {
        STATUS_PAGE_LAST_FRAME.store(frame, Ordering::SeqCst);
        false
    } else if root == secondary {
        STATUS_PAGE_SECONDARY_LAST_FRAME.store(frame, Ordering::SeqCst);
        false
    } else {
        let primary_frame = STATUS_PAGE_LAST_FRAME.load(Ordering::SeqCst);
        let secondary_frame = STATUS_PAGE_SECONDARY_LAST_FRAME.load(Ordering::SeqCst);
        if primary == 0 || frame.saturating_sub(primary_frame) > STATUS_PAGE_MAX_AGE_FRAMES {
            STATUS_PAGE_ROOT.store(root, Ordering::SeqCst);
            STATUS_PAGE_LAST_FRAME.store(frame, Ordering::SeqCst);
        } else if secondary == 0
            || frame.saturating_sub(secondary_frame) > STATUS_PAGE_MAX_AGE_FRAMES
        {
            STATUS_PAGE_SECONDARY_ROOT.store(root, Ordering::SeqCst);
            STATUS_PAGE_SECONDARY_LAST_FRAME.store(frame, Ordering::SeqCst);
        } else if primary_frame <= secondary_frame {
            STATUS_PAGE_ROOT.store(root, Ordering::SeqCst);
            STATUS_PAGE_LAST_FRAME.store(frame, Ordering::SeqCst);
        } else {
            STATUS_PAGE_SECONDARY_ROOT.store(root, Ordering::SeqCst);
            STATUS_PAGE_SECONDARY_LAST_FRAME.store(frame, Ordering::SeqCst);
        }
        true
    };
    if call <= 3 || observed_new_root {
        log_line(&format!(
            "detailed_status_screen candidate call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn characters_popup_speech_last() -> &'static Mutex<Option<CharactersPopupSpeechSnapshot>>
{
    CHARACTERS_POPUP_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn status_page_speech_last() -> &'static Mutex<Option<StatusPageSpeechSnapshot>> {
    STATUS_PAGE_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn status_page_detail_buffer() -> &'static Mutex<Option<StatusPageDetailBuffer>> {
    STATUS_PAGE_DETAIL_BUFFER.get_or_init(|| Mutex::new(None))
}

pub(crate) fn evility_management_speech_last(
) -> &'static Mutex<Option<EvilityManagementSpeechSnapshot>> {
    EVILITY_MANAGEMENT_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn characters_popup_entry(selected: i32) -> Option<(&'static str, &'static str)> {
    match selected {
        0 => Some(("Equipment", "Change equipment.")),
        1 => Some(("Evility", "Change your character's Evilities.")),
        2 => Some(("Status", "View detailed character status.")),
        _ => None,
    }
}

pub(crate) fn characters_popup_message(selected: i32, count: i32) -> Option<String> {
    let (label, help) = characters_popup_entry(selected)?;
    Some(format!(
        "{}, {} of {}. {}",
        label,
        selected.saturating_add(1),
        count,
        help
    ))
}

pub(crate) unsafe fn active_characters_screen_root(frame: u64) -> Option<usize> {
    let last_frame = CHARACTERS_SCREEN_LAST_FRAME.load(Ordering::SeqCst);
    if last_frame == 0 || frame.saturating_sub(last_frame) > CHARACTERS_SCREEN_MAX_AGE_FRAMES {
        return None;
    }
    let root = CHARACTERS_SCREEN_ROOT.load(Ordering::SeqCst);
    (root >= 0x10000 && read_usize(root).is_some()).then_some(root)
}

pub(crate) fn poll_characters_popup_speech(frame: u64) {
    let snapshot = unsafe {
        let Some(root) = active_characters_screen_root(frame) else {
            if let Ok(mut last) = characters_popup_speech_last().lock() {
                *last = None;
            }
            return;
        };
        let active = read_i32(root.saturating_add(CHARACTERS_POPUP_ACTIVE_OFFSET));
        let count = read_i32(root.saturating_add(CHARACTERS_POPUP_COUNT_OFFSET));
        let capacity = read_i32(root.saturating_add(CHARACTERS_POPUP_CAPACITY_OFFSET));
        let selected = read_i32(root.saturating_add(CHARACTERS_POPUP_SELECTED_OFFSET));
        if active != Some(1)
            || count != Some(3)
            || capacity.filter(|value| *value >= 3).is_none()
            || selected.filter(|value| (0..3).contains(value)).is_none()
        {
            if let Ok(mut last) = characters_popup_speech_last().lock() {
                *last = None;
            }
            return;
        }
        CharactersPopupSpeechSnapshot {
            root,
            selected: selected.unwrap_or_default(),
        }
    };

    let changed = if let Ok(mut last) = characters_popup_speech_last().lock() {
        let changed = last.as_ref() != Some(&snapshot);
        *last = Some(snapshot.clone());
        changed
    } else {
        false
    };
    if !changed {
        return;
    }

    let Some(message) = characters_popup_message(snapshot.selected, 3) else {
        return;
    };
    if let Ok(mut pending) = pending_main_menu_speech().lock() {
        *pending = None;
    }
    let spoken = speak(&message, true);
    log_line(&format!(
        "Characters popup speech frame={} root=0x{:X} selected={} speech={} message={:?}",
        frame, snapshot.root, snapshot.selected, spoken, message
    ));
}

pub(crate) fn status_page_tab_label(tab: i32) -> &'static str {
    match tab {
        0 => "Status",
        1 => "Evilities",
        2 => "Specials",
        3 => "Squad Info",
        4 => "Class",
        5 => "Unit Info",
        _ => "Unknown",
    }
}

pub(crate) unsafe fn active_status_page_root(frame: u64) -> Option<usize> {
    let candidates = [
        (
            STATUS_PAGE_ROOT.load(Ordering::SeqCst),
            STATUS_PAGE_LAST_FRAME.load(Ordering::SeqCst),
        ),
        (
            STATUS_PAGE_SECONDARY_ROOT.load(Ordering::SeqCst),
            STATUS_PAGE_SECONDARY_LAST_FRAME.load(Ordering::SeqCst),
        ),
    ];
    for (root, last_frame) in candidates {
        if last_frame == 0
            || frame.saturating_sub(last_frame) > STATUS_PAGE_MAX_AGE_FRAMES
            || root < 0x10000
            || read_u8(root.saturating_add(STATUS_PAGE_ACTIVE_OFFSET)) != Some(0)
            || !read_i32(root.saturating_add(STATUS_PAGE_TAB_OFFSET))
                .map(|tab| (0..=5).contains(&tab))
                .unwrap_or(false)
            || read_usize(root.saturating_add(STATUS_PAGE_CHARACTER_POINTER_OFFSET))
                .filter(|character| *character >= 0x10000)
                .is_none()
        {
            continue;
        }
        return Some(root);
    }
    None
}

pub(crate) unsafe fn status_page_character_name(character: usize) -> Option<String> {
    choose_character_row_label(
        read_c_string(character.checked_add(BATTLE_CHARACTER_NAME_OFFSET)?, 96),
        read_c_string(
            character.checked_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET)?,
            96,
        ),
    )
}

pub(crate) fn status_page_sections_message(sections: Vec<String>) -> String {
    format!(
        "{}.",
        sections
            .iter()
            .map(|section| section.trim().trim_end_matches(['.', '!', '?']))
            .filter(|section| !section.is_empty())
            .collect::<Vec<_>>()
            .join(". ")
    )
}

pub(crate) unsafe fn status_page_description(root: usize) -> Option<String> {
    read_utf8_c_string(
        root.checked_add(STATUS_PAGE_DESCRIPTION_OFFSET)?,
        STATUS_PAGE_DESCRIPTION_LEN,
    )
    .map(|description| normalize_dialogue_message(&description))
    .filter(|description| !description.is_empty())
}

pub(crate) unsafe fn evility_record(module: usize, evility_id: u32) -> Option<usize> {
    if evility_id == 0 {
        return None;
    }
    let lookup_address = module.checked_add(EVILITY_RECORD_LOOKUP_OFFSET)?;
    if !is_readable_range(lookup_address, 1) {
        return None;
    }
    let lookup: EvilityRecordLookupFn = std::mem::transmute(lookup_address);
    let record = lookup(0, evility_id);
    (record >= 0x10000 && is_readable_range(record, EVILITY_RECORD_SIZE)).then_some(record)
}

pub(crate) unsafe fn evility_record_text(
    module: usize,
    record: usize,
    field_base_offset: usize,
    max_len: usize,
) -> Option<String> {
    let text_base = read_usize(module.checked_add(EVILITY_TEXT_BASE_POINTER_OFFSET)?)?;
    if text_base < 0x10000 {
        return None;
    }
    for language in battle_language_candidates(battle_selected_language(module)) {
        if language >= 5 {
            continue;
        }
        let offset = read_u32(
            record
                .checked_add(field_base_offset)?
                .checked_add(language.checked_mul(EVILITY_RECORD_LANGUAGE_STRIDE)?)?,
        )?;
        let Some(address) = text_base.checked_add(offset as usize) else {
            continue;
        };
        if let Some(text) = read_utf8_c_string(address, max_len)
            .map(|text| normalize_dialogue_message(&text))
            .filter(|text| !text.is_empty())
        {
            return Some(text);
        }
    }
    None
}

pub(crate) unsafe fn evility_record_name(module: usize, evility_id: u32) -> Option<String> {
    let record = evility_record(module, evility_id)?;
    evility_record_text(
        module,
        record,
        EVILITY_RECORD_NAME_BASE_OFFSET,
        STATUS_PAGE_DESCRIPTION_LEN,
    )
}

pub(crate) unsafe fn evility_record_description(module: usize, evility_id: u32) -> Option<String> {
    let record = evility_record(module, evility_id)?;
    evility_record_text(
        module,
        record,
        EVILITY_RECORD_DESCRIPTION_BASE_OFFSET,
        STATUS_PAGE_DESCRIPTION_LEN,
    )
    .and_then(|template| {
        let mut numbers = [0; 2];
        for (index, number) in numbers.iter_mut().enumerate() {
            *number = read_i32(record + EVILITY_RECORD_NUMBERS_OFFSET + index * 4)?;
        }
        fill_evility_description(&template, numbers)
    })
}

/// Puts an Evility's numbers in its description. Text with any other
/// placeholder is left out rather than read wrongly.
pub(crate) fn fill_evility_description(template: &str, numbers: [i32; 2]) -> Option<String> {
    let mut numbers = numbers.into_iter();
    let mut parts = template.split("%d");
    let mut description = parts.next()?.to_string();
    for part in parts {
        description.push_str(&numbers.next()?.to_string());
        description.push_str(part);
    }
    (!description.contains('%')).then(|| description.replace('％', "%"))
}

pub(crate) unsafe fn evility_record_slot_cost(module: usize, evility_id: u32) -> Option<i32> {
    let record = evility_record(module, evility_id)?;
    read_i32(record.checked_add(EVILITY_RECORD_SLOT_COST_OFFSET)?)
        .filter(|cost| (1..=99).contains(cost))
}

pub(crate) fn evility_management_mapped_index<F>(
    global_index: i32,
    first_group_count: u8,
    group_counts: [u8; 2],
    mut slot_cost_at: F,
) -> Option<usize>
where
    F: FnMut(usize) -> Option<i32>,
{
    let global_index = usize::try_from(global_index).ok()?;
    let first_group_count = first_group_count as usize;
    if global_index < first_group_count {
        return (global_index < EVILITY_MANAGEMENT_PACKED_ID_CAPACITY).then_some(global_index);
    }

    let target = global_index.checked_sub(first_group_count)?;
    let mut logical_index = 0usize;
    let mut packed_index = 0usize;
    for group_count in group_counts {
        for _ in 0..group_count {
            if logical_index == target {
                let mapped = first_group_count.checked_add(packed_index)?;
                return (mapped < EVILITY_MANAGEMENT_PACKED_ID_CAPACITY).then_some(mapped);
            }
            let mapped = first_group_count.checked_add(packed_index)?;
            if mapped >= EVILITY_MANAGEMENT_PACKED_ID_CAPACITY {
                return None;
            }
            let slot_cost = slot_cost_at(mapped).unwrap_or(1).max(1) as usize;
            packed_index = packed_index.checked_add(slot_cost)?;
            logical_index = logical_index.checked_add(1)?;
        }
    }
    None
}

pub(crate) unsafe fn evility_management_packed_id(root: usize, index: usize) -> Option<u32> {
    if index >= EVILITY_MANAGEMENT_PACKED_ID_CAPACITY {
        return None;
    }
    let offset = index.checked_mul(4)?;
    let id = read_i32(
        root.checked_add(EVILITY_MANAGEMENT_PACKED_IDS_OFFSET)?
            .checked_add(offset)?,
    )?;
    (id > 0 && id != 9999).then_some(id as u32)
}

pub(crate) unsafe fn active_evility_management_root() -> Option<usize> {
    let module = module_base().ok()?;
    let main_menu = MAIN_MENU_PTR.load(Ordering::SeqCst);
    if main_menu < 0x10000
        || read_i32(main_menu.checked_add(EVILITY_MANAGEMENT_MAIN_MENU_STATE_OFFSET)?)
            != Some(EVILITY_MANAGEMENT_MAIN_MENU_ACTIVE_STATE)
    {
        return None;
    }
    let root = read_usize(main_menu.checked_add(EVILITY_MANAGEMENT_MAIN_MENU_CHILD_OFFSET)?)?;
    let state = read_i32(root.checked_add(EVILITY_MANAGEMENT_STATE_OFFSET)?)?;
    if root < 0x10000
        || read_usize(root) != module.checked_add(EVILITY_MANAGEMENT_VTABLE_OFFSET)
        || !(0..=EVILITY_MANAGEMENT_MAX_STATE).contains(&state)
        || read_usize(root.checked_add(EVILITY_MANAGEMENT_CHARACTER_POINTER_OFFSET)?)
            .filter(|character| *character >= 0x10000)
            .is_none()
    {
        return None;
    }
    Some(root)
}

pub(crate) unsafe fn evility_management_selected_row(
    module: usize,
    root: usize,
) -> Option<(i32, i32, u32)> {
    let count = read_u8(root.checked_add(EVILITY_MANAGEMENT_TOTAL_COUNT_OFFSET)?)? as i32;
    if count == 0 {
        return Some((-1, 0, 0));
    }
    let selected = read_i32(root.checked_add(EVILITY_MANAGEMENT_SELECTED_OFFSET)?)?;
    let scroll = read_i32(root.checked_add(EVILITY_MANAGEMENT_SCROLL_OFFSET)?)?;
    let index = selected.checked_add(scroll)?;
    if selected < 0
        || selected >= EVILITY_MANAGEMENT_VISIBLE_ROWS
        || scroll < 0
        || index < 0
        || index >= count
    {
        return None;
    }

    let first_group_count =
        read_u8(root.checked_add(EVILITY_MANAGEMENT_FIRST_GROUP_COUNT_OFFSET)?)?;
    let group_counts = [
        read_u8(root.checked_add(EVILITY_MANAGEMENT_GROUP_COUNTS_OFFSET)?)?,
        read_u8(root.checked_add(EVILITY_MANAGEMENT_GROUP_COUNTS_OFFSET + 1)?)?,
    ];
    if first_group_count as i32 + group_counts[0] as i32 + group_counts[1] as i32 != count {
        return None;
    }

    let mapped =
        evility_management_mapped_index(index, first_group_count, group_counts, |packed_index| {
            let id = evility_management_packed_id(root, packed_index)?;
            Some(evility_record_slot_cost(module, id).unwrap_or(1))
        })?;
    let id = evility_management_packed_id(root, mapped)?;
    Some((index, count, id))
}

pub(crate) unsafe fn status_page_evility_index(root: usize) -> Option<i32> {
    let count = read_i32(root.checked_add(STATUS_PAGE_EVILITY_COUNT_OFFSET)?)?;
    if count == 0 {
        return Some(-1);
    }
    if count < 0 || count as usize > STATUS_PAGE_MAX_LIST_ENTRIES {
        return None;
    }
    let selected = read_i32(root.checked_add(STATUS_PAGE_EVILITY_SELECTED_OFFSET)?)?;
    let scroll = read_i32(root.checked_add(STATUS_PAGE_EVILITY_SCROLL_OFFSET)?)?;
    let index = scroll.checked_add(selected)?;
    (selected >= 0 && selected < 7 && scroll >= 0 && index >= 0 && index < count).then_some(index)
}

pub(crate) unsafe fn status_page_selected_evility(root: usize) -> Option<(i32, i32, u32, i32)> {
    let count = read_i32(root.checked_add(STATUS_PAGE_EVILITY_COUNT_OFFSET)?)?;
    if count <= 0 || count as usize > STATUS_PAGE_MAX_LIST_ENTRIES {
        return None;
    }
    let index = status_page_evility_index(root)?;
    if index < 0 {
        return None;
    }
    let entry_offset = usize::try_from(index).ok()?.checked_mul(4)?;
    let id = read_i32(
        root.checked_add(STATUS_PAGE_EVILITY_IDS_OFFSET)?
            .checked_add(entry_offset)?,
    )?;
    if id <= 0 {
        return None;
    }
    let auxiliary = read_i32(
        root.checked_add(STATUS_PAGE_EVILITY_AUX_OFFSET)?
            .checked_add(entry_offset)?,
    )
    .unwrap_or_default();
    Some((index, count, id as u32, auxiliary))
}

pub(crate) unsafe fn status_page_evility_message(
    module: usize,
    root: usize,
    character_name: &str,
    include_context: bool,
) -> Option<String> {
    let count = read_i32(root.checked_add(STATUS_PAGE_EVILITY_COUNT_OFFSET)?)?;
    if count < 0 || count as usize > STATUS_PAGE_MAX_LIST_ENTRIES {
        return None;
    }

    let mut sections = Vec::new();
    if include_context {
        sections.push(character_name.to_string());
        sections.push("Evilities".to_string());
    }
    if count == 0 {
        sections.push("None equipped".to_string());
        return Some(status_page_sections_message(sections));
    }

    let (index, _, evility_id, auxiliary) = status_page_selected_evility(root)?;
    let record = evility_record(module, evility_id);
    let name = record
        .and_then(|record| {
            evility_record_text(
                module,
                record,
                EVILITY_RECORD_NAME_BASE_OFFSET,
                STATUS_PAGE_DESCRIPTION_LEN,
            )
        })
        .unwrap_or_else(|| format!("Evility {}", evility_id));
    let mut row = format!("{}, {} of {}", name, index.saturating_add(1), count);
    if auxiliary != 0x14 {
        if let Some(cost) = record
            .and_then(|record| read_i32(record.saturating_add(EVILITY_RECORD_SLOT_COST_OFFSET)))
            .filter(|cost| (1..=99).contains(cost))
        {
            row.push_str(&format!(", slot cost {}", cost));
        }
    }
    sections.push(row);

    if let Some(description) = status_page_description(root) {
        sections.push(description);
    }
    Some(status_page_sections_message(sections))
}

pub(crate) unsafe fn status_page_special_index(root: usize) -> Option<i32> {
    let count = read_i32(root.checked_add(STATUS_PAGE_SPECIAL_COUNT_OFFSET)?)?;
    if count == 0 {
        return Some(-1);
    }
    if count < 0 || count as usize > STATUS_PAGE_MAX_LIST_ENTRIES {
        return None;
    }
    let selected = read_i32(root.checked_add(STATUS_PAGE_SPECIAL_SELECTED_OFFSET)?)?;
    (selected >= 0 && selected < count).then_some(selected)
}

pub(crate) unsafe fn skill_master_record_from_source(
    module: usize,
    source: usize,
) -> Option<(u32, usize)> {
    if source < 0x10000 || !is_readable_range(source, 8) {
        return None;
    }
    let skill_id = read_i32(source.checked_add(4)?)?;
    if skill_id <= 0 {
        return None;
    }
    let lookup_address = module.checked_add(STATUS_PAGE_SPECIAL_LOOKUP_OFFSET)?;
    if !is_readable_range(lookup_address, 1) {
        return None;
    }
    let lookup: StatusSpecialLookupFn = std::mem::transmute(lookup_address);
    let record_index = lookup(source, skill_id);
    let record_count = read_i32(module.checked_add(STATUS_PAGE_SPECIAL_TABLE_COUNT_OFFSET)?)?;
    if record_count <= 0
        || record_count > 100_000
        || record_index < 0
        || record_index >= record_count
    {
        return None;
    }
    let table = read_usize(module.checked_add(STATUS_PAGE_SPECIAL_TABLE_PTR_OFFSET)?)?;
    let record = table.checked_add(
        usize::try_from(record_index)
            .ok()?
            .checked_mul(STATUS_PAGE_SPECIAL_RECORD_STRIDE)?,
    )?;
    is_readable_range(record, STATUS_PAGE_SPECIAL_RECORD_STRIDE)
        .then_some((skill_id as u32, record))
}

pub(crate) unsafe fn status_page_selected_special(
    module: usize,
    root: usize,
) -> Option<(i32, i32, usize)> {
    let count = read_i32(root.checked_add(STATUS_PAGE_SPECIAL_COUNT_OFFSET)?)?;
    if count <= 0 || count as usize > STATUS_PAGE_MAX_LIST_ENTRIES {
        return None;
    }
    let index = status_page_special_index(root)?;
    if index < 0 {
        return None;
    }
    let row = root
        .checked_add(STATUS_PAGE_SPECIAL_ROWS_OFFSET)?
        .checked_add(
            usize::try_from(index)
                .ok()?
                .checked_mul(STATUS_PAGE_SPECIAL_ROW_STRIDE)?,
        )?;
    let source = read_usize(row.checked_add(STATUS_PAGE_SPECIAL_SOURCE_OFFSET)?)?;
    let (_, record) = skill_master_record_from_source(module, source)?;
    Some((index, count, record))
}

/// What the focused skill on the Specials page looks like, for F12.
pub(crate) unsafe fn status_page_special_look(module: usize, root: usize) -> Option<String> {
    if read_i32(root.checked_add(STATUS_PAGE_TAB_OFFSET)?)? != 2 {
        return None;
    }
    let (_, _, record) = status_page_selected_special(module, root)?;
    let name = battle_skill_name(module, record)?;
    Some(match skill_record_look(record) {
        Some(look) => format!("{name}. {look}"),
        None => format!("There is no description of how {name} looks."),
    })
}

pub(crate) unsafe fn status_page_special_message(
    module: usize,
    root: usize,
    character_name: &str,
    include_context: bool,
) -> Option<String> {
    let count = read_i32(root.checked_add(STATUS_PAGE_SPECIAL_COUNT_OFFSET)?)?;
    if count < 0 || count as usize > STATUS_PAGE_MAX_LIST_ENTRIES {
        return None;
    }
    let mut sections = Vec::new();
    if include_context {
        sections.push(character_name.to_string());
        sections.push("Specials".to_string());
    }
    if count == 0 {
        sections.push("None learned".to_string());
        return Some(status_page_sections_message(sections));
    }
    let (index, _, record) = status_page_selected_special(module, root)?;
    let name = battle_skill_name(module, record)
        .unwrap_or_else(|| format!("Special {}", index.saturating_add(1)));
    sections.push(format!(
        "{}, {} of {}",
        name,
        index.saturating_add(1),
        count
    ));
    if let Some(help) = battle_skill_help(module, record) {
        sections.push(help);
    }
    Some(status_page_sections_message(sections))
}

pub(crate) unsafe fn status_page_squad_message(
    module: usize,
    root: usize,
    character: usize,
    character_name: &str,
    include_context: bool,
) -> Option<String> {
    let members = status_page_squad_members(module, character)?;
    let mut sections = Vec::new();
    if include_context {
        sections.push(character_name.to_string());
        sections.push("Squad Info".to_string());
    }
    if members.is_empty() {
        sections.push("No squad assigned".to_string());
        return Some(status_page_sections_message(sections));
    }
    let index = status_page_squad_index(module, root, character)?;
    if index < 0 {
        return None;
    }
    let member = members.get(index as usize).copied()?;
    let label =
        status_page_character_name(member).unwrap_or_else(|| format!("Member {}", index + 1));
    sections.push(format!("{}, {} of {}", label, index + 1, members.len()));
    Some(status_page_sections_message(sections))
}

pub(crate) unsafe fn status_page_class_index(root: usize) -> Option<i32> {
    let count = read_i32(root.checked_add(STATUS_PAGE_CLASS_COUNT_OFFSET)?)?;
    if count == 0 {
        return Some(-1);
    }
    if count < 0 || count as usize > STATUS_PAGE_MAX_CLASS_ENTRIES {
        return None;
    }
    let selected = read_i32(root.checked_add(STATUS_PAGE_CLASS_SELECTED_OFFSET)?)?;
    let scroll = read_i32(root.checked_add(STATUS_PAGE_CLASS_SCROLL_OFFSET)?)?;
    let index = selected.checked_add(scroll)?;
    (selected >= 0
        && selected < STATUS_PAGE_CLASS_VISIBLE_ROWS
        && scroll >= 0
        && index >= 0
        && index < count)
        .then_some(index)
}

pub(crate) unsafe fn status_page_selected_class(root: usize) -> Option<(i32, i32, i32, i32)> {
    let count = read_i32(root.checked_add(STATUS_PAGE_CLASS_COUNT_OFFSET)?)?;
    if count <= 0 || count as usize > STATUS_PAGE_MAX_CLASS_ENTRIES {
        return None;
    }
    let index = status_page_class_index(root)?;
    if index < 0 {
        return None;
    }
    let offset = usize::try_from(index).ok()?.checked_mul(size_of::<i32>())?;
    let class_id = read_i32(
        root.checked_add(STATUS_PAGE_CLASS_IDS_OFFSET)?
            .checked_add(offset)?,
    )?;
    let mastery = read_i32(
        root.checked_add(STATUS_PAGE_CLASS_MASTERY_OFFSET)?
            .checked_add(offset)?,
    )?;
    (class_id > 0).then_some((index, count, class_id, mastery))
}

/// Where a character keeps the points of a class, counted in classes.
pub(crate) fn class_points_place(class_id: i32) -> Option<usize> {
    let place = match class_id / 10 {
        group @ 101..=123 => group - 101,
        group @ 124..=126 => group - 124 + 44,
        group @ 201..=221 => group - 201 + 23,
        _ => return None,
    };
    usize::try_from(place).ok()
}

/// How full the next rank is, never quite 100 percent.
pub(crate) fn class_rank_percent(points: u32, needed: u32) -> Option<u32> {
    let percent = u64::from(points)
        .checked_mul(100)?
        .checked_div(u64::from(needed))?;
    u32::try_from(percent.min(99)).ok()
}

unsafe fn class_rank_progress(
    module: usize,
    character: usize,
    class_id: i32,
    mastery: i32,
) -> Option<u32> {
    if !(0..CLASS_RANKS).contains(&mastery) {
        return None;
    }
    let rank_id = u32::try_from(class_id / 10 * 10 + mastery).ok()?;
    let table = read_usize(module.checked_add(CLASS_RANK_TABLE_PTR_OFFSET)?)?;
    let count = usize::try_from(read_i32(
        module.checked_add(CLASS_RANK_TABLE_COUNT_OFFSET)?,
    )?)
    .ok()
    .filter(|count| *count <= CLASS_RANK_TABLE_MAX)?;
    let record = (0..count)
        .filter_map(|index| table.checked_add(index * CLASS_RANK_STRIDE))
        .find(|record| read_u32(*record) == Some(rank_id))?;
    let needed = read_u32(record.checked_add(4)?)?;
    let slot = class_points_place(class_id)? * CLASS_RANKS as usize + mastery as usize;
    let points = read_u32(
        character
            .checked_add(CHARACTER_CLASS_POINTS_OFFSET)?
            .checked_add(slot * size_of::<u32>())?,
    )?;
    class_rank_percent(points, needed)
}

pub(crate) fn status_page_class_mastery_text(mastery: i32, percent: Option<u32>) -> String {
    let text = match mastery {
        i32::MIN..=-1 => "Mastery unavailable".to_string(),
        0 => "No mastery ranks".to_string(),
        1..=5 => format!("Mastery rank {} of 6", mastery),
        _ => "Mastered, rank 6 of 6".to_string(),
    };
    match percent {
        Some(percent) if (0..CLASS_RANKS).contains(&mastery) => {
            format!("{text}, {percent} percent towards rank {}", mastery + 1)
        }
        _ => text,
    }
}

pub(crate) unsafe fn status_page_class_message(
    module: usize,
    root: usize,
    character: usize,
    character_name: &str,
    include_context: bool,
) -> Option<String> {
    let count = read_i32(root.checked_add(STATUS_PAGE_CLASS_COUNT_OFFSET)?)?;
    if count < 0 || count as usize > STATUS_PAGE_MAX_CLASS_ENTRIES {
        return None;
    }
    let mut sections = Vec::new();
    if include_context {
        sections.push(character_name.to_string());
        sections.push("Class".to_string());
    }
    if count == 0 {
        sections.push("No class proficiency entries".to_string());
        return Some(status_page_sections_message(sections));
    }
    let (index, _, class_id, mastery) = status_page_selected_class(root)?;
    let name = character_master_name(module, class_id, true)
        .unwrap_or_else(|| format!("Class {}", index.saturating_add(1)));
    sections.push(format!(
        "{}, {} of {}",
        name,
        index.saturating_add(1),
        count
    ));
    let percent = class_rank_progress(module, character, class_id, mastery);
    sections.push(status_page_class_mastery_text(mastery, percent));
    if read_i16(character.checked_add(STATUS_PAGE_CHARACTER_SUBCLASS_ID_OFFSET)?)
        .filter(|subclass_id| *subclass_id > 0)
        .is_some_and(|subclass_id| i32::from(subclass_id) / 10 == class_id / 10)
    {
        sections.push("Current subclass".to_string());
    }
    Some(status_page_sections_message(sections))
}

pub(crate) unsafe fn status_page_unit_profile_field(
    module: usize,
    record: usize,
    field_offset: usize,
) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(module)) {
        if language >= 5 {
            continue;
        }
        let address = record
            .checked_add(field_offset)?
            .checked_add(language.checked_mul(STATUS_PAGE_UNIT_PROFILE_LANGUAGE_STRIDE)?)?;
        if let Some(text) = read_utf8_c_string(address, STATUS_PAGE_UNIT_PROFILE_LANGUAGE_STRIDE)
            .and_then(|text| normalize_record_panel_text(&text))
        {
            return Some(text);
        }
    }
    None
}

pub(crate) unsafe fn status_page_unit_profile_record(
    module: usize,
    character: usize,
) -> Option<(usize, i32, u16)> {
    let character_id = read_i32(character.checked_add(HUB_CHARACTER_ID_OFFSET)?)?;
    let special = read_i16(character.checked_add(STATUS_PAGE_UNIT_SPECIAL_PROFILE_OFFSET)?)? as u16;
    let help_id = match special {
        0x83 => 0x1380,
        0x84 => 0x1381,
        0x85 | 0x86 => 0x137E,
        _ => {
            let master = character_master_record(module, character_id)?;
            i32::from(read_i16(
                master.checked_add(CHARACTER_MASTER_HELP_ID_OFFSET)?,
            )?)
        }
    };
    let record = character_help_record(module, help_id)?;
    Some((record, character_id, special))
}

pub(crate) unsafe fn status_page_unit_profile(module: usize, record: usize) -> Option<String> {
    let lines = [
        status_page_unit_profile_field(module, record, STATUS_PAGE_UNIT_PROFILE_FIRST_LINE_OFFSET),
        status_page_unit_profile_field(module, record, STATUS_PAGE_UNIT_PROFILE_SECOND_LINE_OFFSET),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    (!lines.is_empty()).then(|| lines.join(" "))
}

pub(crate) unsafe fn status_page_unit_custom_title(
    module: usize,
    character: usize,
) -> Option<String> {
    let title_id = read_i16(character.checked_add(STATUS_PAGE_UNIT_TITLE_ID_OFFSET)?)?;
    let variant = read_u8(character.checked_add(STATUS_PAGE_UNIT_TITLE_VARIANT_OFFSET)?)?;
    let table = read_usize(module.checked_add(STRINGLIST_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(module.checked_add(STRINGLIST_TABLE_COUNT_OFFSET)?)?;
    if title_id < 0 || table < 0x10000 || count <= 0 || count > 100_000 {
        return None;
    }
    for index in 0..count as usize {
        let record = table.checked_add(index.checked_mul(STRINGLIST_RECORD_STRIDE)?)?;
        if read_i32(record) != Some(i32::from(title_id))
            || read_u8(record.checked_add(4)?) != Some(variant)
        {
            continue;
        }
        for language in battle_language_candidates(battle_selected_language(module)) {
            if language >= 5 {
                continue;
            }
            let address = record
                .checked_add(STATUS_PAGE_UNIT_TITLE_TEXT_BASE_OFFSET)?
                .checked_add(language.checked_mul(STATUS_PAGE_UNIT_TITLE_TEXT_LANGUAGE_STRIDE)?)?;
            if let Some(title) =
                read_utf8_c_string(address, STATUS_PAGE_UNIT_TITLE_TEXT_LANGUAGE_STRIDE)
                    .and_then(|title| normalize_record_panel_text(&title))
            {
                return Some(title);
            }
        }
        return None;
    }
    None
}

pub(crate) unsafe fn status_page_unit_info_detail(
    module: usize,
    character: usize,
) -> Option<StatusPageUnitInfoDetail> {
    let profile_record = status_page_unit_profile_record(module, character);
    let profile =
        profile_record.and_then(|(record, _, _)| status_page_unit_profile(module, record));
    let title = profile_record
        .and_then(|(record, character_id, special)| {
            if character_id < 1_000 || character_id == 0x99C || (0x83..=0x86).contains(&special) {
                status_page_unit_profile_field(
                    module,
                    record,
                    STATUS_PAGE_UNIT_PROFILE_THIRD_LINE_OFFSET,
                )
            } else {
                status_page_unit_custom_title(module, character)
            }
        })
        .or_else(|| status_page_unit_custom_title(module, character));
    let enemies_defeated =
        read_i32(character.checked_add(STATUS_PAGE_UNIT_ENEMIES_DEFEATED_OFFSET)?)?;
    let allies_defeated =
        read_i16(character.checked_add(STATUS_PAGE_UNIT_ALLIES_DEFEATED_OFFSET)?)?;
    let defeats = read_i16(character.checked_add(STATUS_PAGE_UNIT_DEFEATS_OFFSET)?)?;
    let max_damage = read_i64(character.checked_add(STATUS_PAGE_UNIT_MAX_DAMAGE_OFFSET)?)?;
    let total_damage = read_i64(character.checked_add(STATUS_PAGE_UNIT_TOTAL_DAMAGE_OFFSET)?)?;
    if enemies_defeated < 0
        || allies_defeated < 0
        || defeats < 0
        || max_damage < 0
        || total_damage < 0
        || max_damage > MAX_CHARACTER_RESOURCE
        || total_damage > MAX_CHARACTER_RESOURCE
    {
        return None;
    }
    Some(StatusPageUnitInfoDetail {
        profile,
        title,
        enemies_defeated,
        allies_defeated,
        defeats,
        max_damage,
        total_damage,
    })
}

pub(crate) fn status_page_unit_info_message(
    character_name: &str,
    class_name: Option<&str>,
    level: Option<i16>,
    detail: &StatusPageUnitInfoDetail,
) -> String {
    let mut sections = vec![character_name.to_string(), "Unit Info".to_string()];
    if let Some(profile) = detail.profile.as_deref() {
        sections.push(profile.to_string());
    }
    if let Some(title) = detail.title.as_deref() {
        sections.push(format!("Title {}", title));
    }
    if let Some(class_name) = class_name {
        sections.push(format!("Class {}", class_name));
    }
    if let Some(level) = level {
        sections.push(format!("Level {}", level));
    }
    sections.push(format!(
        "Battle record: enemies defeated {}, allies defeated {}, times defeated {}, max damage {}, total damage {}",
        detail.enemies_defeated,
        detail.allies_defeated,
        detail.defeats,
        detail.max_damage,
        detail.total_damage
    ));
    status_page_sections_message(sections)
}

pub(crate) unsafe fn status_page_unit_message(
    module: usize,
    character: usize,
    character_name: &str,
) -> Option<String> {
    let detail = status_page_unit_info_detail(module, character)?;
    let class_name = read_c_string(
        character.checked_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET)?,
        96,
    )
    .filter(|class_name| is_useful_menu_label(class_name));
    let level = read_i16(character.checked_add(BATTLE_CHARACTER_LEVEL_OFFSET)?)
        .filter(|level| (1..=9_999).contains(level));
    let mut message =
        status_page_unit_info_message(character_name, class_name.as_deref(), level, &detail);
    if let Some(looks) = character_appearance(character) {
        push_sentence(&mut message, &looks);
    }
    Some(message)
}

pub(crate) unsafe fn status_page_message(
    module: usize,
    root: usize,
    character: usize,
    tab: i32,
    include_context: bool,
    status_detail: Option<&CharacterStatusDetail>,
) -> Option<String> {
    let name = status_page_character_name(character).unwrap_or_else(|| "Character".to_string());
    match tab {
        0 => Some(
            status_detail
                .map(status_page_detail_prompt)
                .unwrap_or_else(|| format!("{}. Status. Detailed sections unavailable.", name)),
        ),
        1 => status_page_evility_message(module, root, &name, include_context),
        2 => status_page_special_message(module, root, &name, include_context),
        3 => status_page_squad_message(module, root, character, &name, include_context),
        4 => status_page_class_message(module, root, character, &name, include_context),
        5 => status_page_unit_message(module, character, &name).or_else(|| {
            Some(status_page_sections_message(vec![
                name,
                "Unit Info".to_string(),
                "Detailed unit information unavailable".to_string(),
            ]))
        }),
        _ => None,
    }
}

pub(crate) fn poll_status_page_speech(frame: u64) {
    let result = unsafe {
        let Some(root) = active_status_page_root(frame) else {
            if let Ok(mut last) = status_page_speech_last().lock() {
                *last = None;
            }
            if let Ok(mut buffer) = status_page_detail_buffer().lock() {
                *buffer = None;
            }
            return;
        };
        let Some(character) = read_usize(root.saturating_add(STATUS_PAGE_CHARACTER_POINTER_OFFSET))
        else {
            return;
        };
        let Some(tab) = read_i32(root.saturating_add(STATUS_PAGE_TAB_OFFSET)) else {
            return;
        };
        let Some(module) = module_base().ok() else {
            return;
        };
        let focused_index = match tab {
            1 => status_page_evility_index(root),
            2 => status_page_special_index(root),
            3 => status_page_squad_index(module, root, character),
            4 => status_page_class_index(root),
            _ => None,
        };
        let snapshot = StatusPageSpeechSnapshot {
            root,
            character,
            tab,
            focused_index,
        };

        let (context_changed, focused_row_changed) = if let Ok(mut last) =
            status_page_speech_last().lock()
        {
            let context_changed = last
                .as_ref()
                .map(|previous| {
                    previous.root != root || previous.character != character || previous.tab != tab
                })
                .unwrap_or(true);
            let focused_row_changed = matches!(tab, 1..=4)
                && last
                    .as_ref()
                    .map(|previous| previous.focused_index != focused_index)
                    .unwrap_or(false);
            *last = Some(snapshot);
            (context_changed, focused_row_changed)
        } else {
            return;
        };
        if !context_changed && !focused_row_changed {
            return;
        }
        let status_detail = if tab == 0 {
            character_status_detail(module, character)
        } else {
            None
        };
        if let Ok(mut buffer) = status_page_detail_buffer().lock() {
            *buffer = status_detail.as_ref().map(|detail| StatusPageDetailBuffer {
                root,
                character,
                messages: status_page_detail_messages(detail),
            });
        } else {
            return;
        }
        let message = status_page_message(
            module,
            root,
            character,
            tab,
            context_changed,
            status_detail.as_ref(),
        );
        message.map(|message| (root, character, tab, context_changed, message))
    };

    let Some((root, character, tab, context_changed, message)) = result else {
        return;
    };
    if let Ok(mut pending) = pending_main_menu_speech().lock() {
        *pending = None;
    }
    let spoken = speak(&message, true);
    log_line(&format!(
        "detailed_status_screen speech frame={} root=0x{:X} character=0x{:X} tab={} tab_label={:?} context_changed={} speech={} message={:?}",
        frame,
        root,
        character,
        tab,
        status_page_tab_label(tab),
        context_changed,
        spoken,
        message
    ));
}

pub(crate) fn poll_status_page_detail_hotkeys(frame: u64) {
    let result = unsafe {
        let Some(root) = active_status_page_root(frame) else {
            return;
        };
        if read_i32(root.saturating_add(STATUS_PAGE_TAB_OFFSET)) != Some(0) {
            return;
        }
        let section = if function_key_pressed(VK_F1) {
            StatusPageDetailSection::Stats
        } else if function_key_pressed(VK_F2) {
            StatusPageDetailSection::Resistances
        } else if function_key_pressed(VK_F3) {
            StatusPageDetailSection::Mastery
        } else {
            return;
        };
        let Some(character) = read_usize(root.saturating_add(STATUS_PAGE_CHARACTER_POINTER_OFFSET))
        else {
            return;
        };
        let message = status_page_detail_buffer()
            .lock()
            .ok()
            .and_then(|buffer| {
                buffer
                    .as_ref()
                    .filter(|buffer| buffer.root == root && buffer.character == character)
                    .map(|buffer| {
                        buffer.messages[status_page_detail_section_index(section)].clone()
                    })
            })
            .unwrap_or_else(|| "Status details are unavailable.".to_string());
        (root, character, section, message)
    };

    let (root, character, section, message) = result;
    let spoken = speak(&message, true);
    log_line(&format!(
        "detailed_status_query frame={} key={} root=0x{:X} character=0x{:X} speech={} message={:?}",
        frame,
        status_page_detail_section_key(section),
        root,
        character,
        spoken,
        message
    ));
}

pub(crate) unsafe fn evility_management_message(
    module: usize,
    snapshot: &EvilityManagementSpeechSnapshot,
    include_context: bool,
    include_filter: bool,
) -> Option<String> {
    let mut sections = Vec::new();
    if include_context {
        sections.push(
            status_page_character_name(snapshot.character)
                .unwrap_or_else(|| "Character".to_string()),
        );
        sections.push("Evilities".to_string());
    }
    if include_filter {
        sections.push(format!(
            "Filter {} of {}",
            snapshot.filter.saturating_add(1),
            EVILITY_MANAGEMENT_FILTER_COUNT
        ));
    }
    if snapshot.count == 0 {
        sections.push("No Evilities in this filter".to_string());
        return Some(status_page_sections_message(sections));
    }

    let name = evility_record_name(module, snapshot.evility_id)
        .unwrap_or_else(|| format!("Evility {}", snapshot.evility_id));
    let mut row = format!(
        "{}, {} of {}",
        name,
        snapshot.index.saturating_add(1),
        snapshot.count
    );
    if let Some(cost) = evility_record_slot_cost(module, snapshot.evility_id) {
        row.push_str(&format!(", slot cost {}", cost));
    }
    sections.push(row);
    if let Some(description) = evility_record_description(module, snapshot.evility_id) {
        sections.push(description);
    }
    Some(status_page_sections_message(sections))
}

pub(crate) fn poll_evility_management_speech(frame: u64) {
    let result = unsafe {
        let Some(root) = active_evility_management_root() else {
            if let Ok(mut last) = evility_management_speech_last().lock() {
                *last = None;
            }
            return;
        };
        let Some(module) = module_base().ok() else {
            return;
        };
        let Some(character) =
            read_usize(root.saturating_add(EVILITY_MANAGEMENT_CHARACTER_POINTER_OFFSET))
        else {
            return;
        };
        let Some(filter) = read_i32(root.saturating_add(EVILITY_MANAGEMENT_FILTER_OFFSET))
            .filter(|filter| (0..EVILITY_MANAGEMENT_FILTER_COUNT).contains(filter))
        else {
            return;
        };
        let Some((index, count, evility_id)) = evility_management_selected_row(module, root) else {
            return;
        };
        let snapshot = EvilityManagementSpeechSnapshot {
            root,
            character,
            filter,
            index,
            count,
            evility_id,
        };

        let (changed, context_changed, filter_changed) =
            if let Ok(mut last) = evility_management_speech_last().lock() {
                let changed = last.as_ref() != Some(&snapshot);
                let context_changed = last
                    .as_ref()
                    .map(|previous| previous.root != root || previous.character != character)
                    .unwrap_or(true);
                let filter_changed = context_changed
                    || last
                        .as_ref()
                        .map(|previous| previous.filter != filter)
                        .unwrap_or(true);
                *last = Some(snapshot.clone());
                (changed, context_changed, filter_changed)
            } else {
                return;
            };
        if !changed {
            return;
        }
        let Some(message) =
            evility_management_message(module, &snapshot, context_changed, filter_changed)
        else {
            return;
        };
        Some((snapshot, context_changed, filter_changed, message))
    };

    let Some((snapshot, context_changed, filter_changed, message)) = result else {
        return;
    };
    if let Ok(mut pending) = pending_main_menu_speech().lock() {
        *pending = None;
    }
    let spoken = speak(&message, true);
    log_line(&format!(
        "evility_management_speech frame={} root=0x{:X} character=0x{:X} filter={} index={} count={} id={} context_changed={} filter_changed={} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.character,
        snapshot.filter,
        snapshot.index,
        snapshot.count,
        snapshot.evility_id,
        context_changed,
        filter_changed,
        spoken,
        message
    ));
}

pub(crate) unsafe fn capture_status_page_input_snapshot(frame: u64, reason: &str) {
    let Some(root) = active_status_page_root(frame) else {
        return;
    };
    let character =
        read_usize(root.saturating_add(STATUS_PAGE_CHARACTER_POINTER_OFFSET)).unwrap_or(0);
    let tab = read_i32(root.saturating_add(STATUS_PAGE_TAB_OFFSET)).unwrap_or(i32::MIN);
    let character_name = status_page_character_name(character).unwrap_or_default();
    let description = status_page_description(root).unwrap_or_default();

    log_line(&format!(
        "detailed_status_probe frame={} key={} root=0x{:X} character=0x{:X} name={:?} tab={} tab_label={:?} description={:?}",
        frame,
        reason,
        root,
        character,
        character_name,
        tab,
        status_page_tab_label(tab),
        description
    ));

    if tab == 1 {
        let count = read_i32(root.saturating_add(STATUS_PAGE_EVILITY_COUNT_OFFSET)).unwrap_or(-1);
        let selected =
            read_i32(root.saturating_add(STATUS_PAGE_EVILITY_SELECTED_OFFSET)).unwrap_or(-1);
        let scroll = read_i32(root.saturating_add(STATUS_PAGE_EVILITY_SCROLL_OFFSET)).unwrap_or(-1);
        let mut entries = Vec::new();
        if (0..=STATUS_PAGE_MAX_LIST_ENTRIES as i32).contains(&count) {
            for index in 0..count as usize {
                let offset = index.saturating_mul(4);
                let id = read_i32(root.saturating_add(STATUS_PAGE_EVILITY_IDS_OFFSET + offset))
                    .unwrap_or_default();
                let auxiliary =
                    read_i32(root.saturating_add(STATUS_PAGE_EVILITY_AUX_OFFSET + offset))
                        .unwrap_or_default();
                let name = (id > 0)
                    .then(|| evility_record_name(module_base().ok()?, id as u32))
                    .flatten()
                    .unwrap_or_default();
                entries.push(format!(
                    "{}:id=0x{:X},aux=0x{:X},name={:?}",
                    index, id, auxiliary, name
                ));
            }
        }
        log_line(&format!(
            "detailed_status_evilities frame={} key={} count={} selected={} scroll={} entries=[{}]",
            frame,
            reason,
            count,
            selected,
            scroll,
            entries.join("; ")
        ));
    } else if tab == 2 {
        let count = read_i32(root.saturating_add(STATUS_PAGE_SPECIAL_COUNT_OFFSET)).unwrap_or(-1);
        let selected =
            read_i32(root.saturating_add(STATUS_PAGE_SPECIAL_SELECTED_OFFSET)).unwrap_or(-1);
        let mut rows = Vec::new();
        if (0..=STATUS_PAGE_MAX_LIST_ENTRIES as i32).contains(&count) {
            for index in 0..count as usize {
                let row = root.saturating_add(
                    STATUS_PAGE_SPECIAL_ROWS_OFFSET
                        .saturating_add(index.saturating_mul(STATUS_PAGE_SPECIAL_ROW_STRIDE)),
                );
                let raw = read_memory_snapshot(row, STATUS_PAGE_SPECIAL_ROW_STRIDE)
                    .map(|bytes| format_hex_bytes(&bytes))
                    .unwrap_or_else(|| "<unreadable>".to_string());
                let source = read_usize(row.saturating_add(8)).unwrap_or(0);
                rows.push(format!(
                    "{}:row=0x{:X},source=0x{:X},raw={}",
                    index, row, source, raw
                ));
            }
        }
        log_line(&format!(
            "detailed_status_specials frame={} key={} count={} selected={} rows=[{}]",
            frame,
            reason,
            count,
            selected,
            rows.join("; ")
        ));
    }
}
