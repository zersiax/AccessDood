//! Recruiter workflow narration.

use super::*;

pub(crate) const RECRUITER_UI_HELP_OFFSET: usize = 0x65_0090;

pub(crate) const RECRUITER_UI_HELP_PATCH_LEN: usize = 18;

pub(crate) const RECRUITER_UI_SNAPSHOT_SIZE: usize = 0x3_0000;

pub(crate) const RECRUITER_UI_SNAPSHOT_CHUNK_SIZE: usize = 0x1000;

pub(crate) const RECRUITER_UI_MAX_LOGGED_TEXT_CHUNKS: usize = 32;

pub(crate) const RECRUITER_KEYBOARD_GLOBAL_OFFSET: usize = 0x7B_58E20;

pub(crate) const RECRUITER_KEYBOARD_TABLE_OFFSET: usize = 0xA3_1D90;

pub(crate) const RECRUITER_KEYBOARD_TABLE_STRIDE: usize = 0x174;

pub(crate) const RECRUITER_KEYBOARD_COLUMN_OFFSET: usize = 0x660;

pub(crate) const RECRUITER_KEYBOARD_ROW_OFFSET: usize = 0x664;

pub(crate) const RECRUITER_KEYBOARD_CHARACTER_PAGE_OFFSET: usize = 0x670;

pub(crate) const RECRUITER_KEYBOARD_ALTERNATE_INPUT_OFFSET: usize = 0x690;

pub(crate) const RECRUITER_NAME_OFFSET: usize = 0x2CC50;

pub(crate) const RECRUITER_BONUS_CURRENT_VALUE_DELTA: usize = 0x04;

pub(crate) const RECRUITER_COLOR_PACKED_BASE: i32 = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecruiterClassDetail {
    pub(crate) description: String,
    pub(crate) base_stats: [i16; 8],
    pub(crate) stat_aptitudes: [u8; 8],
    pub(crate) weapon_masteries: [i16; 10],
    pub(crate) elemental_resistances: [i8; 4],
    pub(crate) weapon_resistances: [i8; 8],
    pub(crate) move_range: i16,
    pub(crate) jump: i8,
    pub(crate) attack_range: i16,
    pub(crate) throw_range: u8,
    pub(crate) counters: u8,
    pub(crate) critical: u8,
    pub(crate) monster: bool,
}

pub(crate) static RECRUITER_UI_HELP_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static RECRUITER_UI_HELP_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static RECRUITER_UI_HELP_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static RECRUITER_UI_MEMORY_LAST: OnceLock<Mutex<Option<RecruiterUiMemorySnapshot>>> =
    OnceLock::new();

pub(crate) static RECRUITER_SPEECH_LAST: OnceLock<Mutex<Option<RecruiterSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) fn recruiter_ui_memory_last() -> &'static Mutex<Option<RecruiterUiMemorySnapshot>> {
    RECRUITER_UI_MEMORY_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn clear_recruiter_ui_memory_snapshot() {
    if let Ok(mut last) = recruiter_ui_memory_last().lock() {
        *last = None;
    }
}

pub(crate) fn reset_recruiter_speech() {
    let Some(state) = RECRUITER_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn recruiter_page_transition_is_valid(page: i32, next: i32) -> bool {
    matches!(
        (page, next),
        (-1, 0)
            | (0, 1)
            | (1, 2)
            | (2, 3)
            | (3, 4)
            | (4, 5)
            | (4, 6)
            | (5, 6)
            | (6, 7)
            | (7, 8)
            | (8, 9)
    )
}

pub(crate) fn recruiter_capability_label(selected: i32) -> Option<&'static str> {
    [
        "Good-for-nothing",
        "Incompetent",
        "Average",
        "Skilled",
        "Distinguished",
        "Genius",
    ]
    .get(selected as usize)
    .copied()
}

pub(crate) fn recruiter_capability_bonus_points(selected: i32) -> Option<i32> {
    [-5, 1, 3, 6, 8, 10].get(selected as usize).copied()
}

pub(crate) fn recruiter_capability_message(selected: i32) -> Option<String> {
    let label = recruiter_capability_label(selected)?;
    let points = recruiter_capability_bonus_points(selected)?;
    let effect = if points < 0 {
        let amount = points.unsigned_abs();
        let unit = if amount == 1 { "point" } else { "points" };
        let pronoun = if amount == 1 { "it" } else { "them" };
        format!(
            "{} penalty {} on the stat assignment screen; assigning {} lowers the chosen base stats.",
            amount, unit, pronoun
        )
    } else if points > 0 {
        let unit = if points == 1 { "point" } else { "points" };
        let pronoun = if points == 1 { "it" } else { "them" };
        format!(
            "{} bonus {} on the stat assignment screen; assigning {} raises the chosen base stats.",
            points, unit, pronoun
        )
    } else {
        "No bonus or penalty points on the stat assignment screen.".to_string()
    };
    Some(format!("Capability, {}. {}", label, effect))
}

pub(crate) fn recruiter_bonus_stat_label(selected: i32) -> Option<&'static str> {
    ["HP", "SP", "ATK", "DEF", "INT", "RES", "HIT", "SPD"]
        .get(selected as usize)
        .copied()
}

pub(crate) fn recruiter_color_label(selected: i32) -> Option<&'static str> {
    [
        "Normal Color",
        "Extra Color 1",
        "Extra Color 2",
        "Extra Color 3",
    ]
    .get(selected as usize)
    .copied()
}

pub(crate) fn recruiter_element_label(selected: i32) -> Option<&'static str> {
    ["Fire", "Wind", "Ice"].get(selected as usize).copied()
}

pub(crate) fn recruiter_class_title(class_id: i32) -> Option<&'static str> {
    usize::try_from(class_id)
        .ok()
        .and_then(|index| game_database().class_titles.get(index).map(String::as_str))
        .filter(|title| !title.is_empty())
}

pub(crate) fn recruiter_class_detail(class_id: i32) -> Option<&'static RecruiterClassDetail> {
    usize::try_from(class_id)
        .ok()
        .and_then(|index| game_database().class_details.get(index))
}

pub(crate) fn recruiter_spoken_percent(value: i16) -> String {
    if value < 0 {
        format!("minus {} percent", value.unsigned_abs())
    } else {
        format!("{} percent", value)
    }
}

pub(crate) fn recruiter_weapon_mastery_grade(value: i16) -> &'static str {
    if value <= 0 {
        return "none";
    }
    match (value / 5 + 1).min(6) {
        1 => "E",
        2 => "D",
        3 => "C",
        4 => "B",
        5 => "A",
        _ => "S",
    }
}

pub(crate) fn recruiter_class_detail_message(title: &str, detail: &RecruiterClassDetail) -> String {
    const STAT_LABELS: [&str; 8] = ["HP", "SP", "ATK", "DEF", "INT", "RES", "HIT", "SPD"];
    const ELEMENT_LABELS: [(&str, usize); 4] = [("Fire", 0), ("Ice", 2), ("Wind", 1), ("Star", 3)];
    const WEAPON_LABELS: [&str; 8] = [
        "Fist", "Sword", "Spear", "Bow", "Gun", "Axe", "Staff", "Monster",
    ];

    let base_stats = STAT_LABELS
        .iter()
        .zip(detail.base_stats)
        .map(|(label, value)| format!("{} {}", label, value))
        .collect::<Vec<_>>()
        .join(", ");
    let aptitudes = STAT_LABELS
        .iter()
        .zip(detail.stat_aptitudes)
        .map(|(label, value)| format!("{} {}", label, recruiter_spoken_percent(i16::from(value))))
        .collect::<Vec<_>>()
        .join(", ");
    let elemental_resistances = ELEMENT_LABELS
        .iter()
        .map(|(label, index)| {
            format!(
                "{} {}",
                label,
                recruiter_spoken_percent(i16::from(detail.elemental_resistances[*index]))
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let weapon_resistances = WEAPON_LABELS
        .iter()
        .zip(detail.weapon_resistances)
        .map(|(label, value)| format!("{} {}", label, recruiter_spoken_percent(i16::from(value))))
        .collect::<Vec<_>>()
        .join(", ");

    let mastery_indices: &[(&str, usize)] = if detail.monster {
        &[("ATK Monster", 7), ("INT Monster", 8), ("Armor", 9)]
    } else {
        &[
            ("Fist", 0),
            ("Sword", 1),
            ("Spear", 2),
            ("Bow", 3),
            ("Gun", 4),
            ("Axe", 5),
            ("Staff", 6),
            ("Armor", 9),
        ]
    };
    let weapon_masteries = mastery_indices
        .iter()
        .map(|(label, index)| {
            format!(
                "{} {}",
                label,
                recruiter_weapon_mastery_grade(detail.weapon_masteries[*index])
            )
        })
        .collect::<Vec<_>>()
        .join(", ");

    let mut sections = vec![title.to_string()];
    if !detail.description.is_empty() {
        sections.push(detail.description.to_string());
    }
    sections.push(format!("Base stats: {}", base_stats));
    sections.push(format!("Stat aptitudes: {}", aptitudes));
    sections.push(format!(
        "Movement and combat: Move {}, Jump {}, Range {}, Throw {}, Counters {}, Critical {}",
        detail.move_range,
        detail.jump,
        detail.attack_range,
        detail.throw_range,
        detail.counters,
        recruiter_spoken_percent(i16::from(detail.critical))
    ));
    sections.push(format!("Element resistances: {}", elemental_resistances));
    sections.push(format!("Weapon resistances: {}", weapon_resistances));
    sections.push(format!("Weapon masteries: {}", weapon_masteries));
    format!(
        "{}.",
        sections
            .iter()
            .map(|section| section.trim_end_matches(['.', '!', '?']))
            .collect::<Vec<_>>()
            .join(". ")
    )
}

pub(crate) fn recruiter_class_detail_message_for_id(class_id: i32) -> Option<String> {
    Some(recruiter_class_detail_message(
        recruiter_class_title(class_id)?,
        recruiter_class_detail(class_id)?,
    ))
}

/// Class details for an id of the game's character table.
pub(crate) unsafe fn class_detail_message(module: usize, character_id: i32) -> Option<String> {
    let record = character_master_record(module, character_id)?;
    let table = read_usize(module.checked_add(CHARACTER_MASTER_TABLE_PTR_OFFSET)?)?;
    let place = record.checked_sub(table)? / CHARACTER_MASTER_RECORD_STRIDE;
    let mut message = recruiter_class_detail_message_for_id(i32::try_from(place).ok()?)?;
    if let Some(looks) = class_record_appearance(record) {
        push_sentence(&mut message, &looks);
    }
    Some(message)
}

/// Class details for a place in the game's character table.
unsafe fn class_place_detail_message(module: usize, place: i32) -> Option<String> {
    let mut message = recruiter_class_detail_message_for_id(place)?;
    if let Some(looks) =
        class_record_at(module, place).and_then(|record| class_record_appearance(record))
    {
        push_sentence(&mut message, &looks);
    }
    Some(message)
}

pub(crate) fn recruiter_packed_class_id(packed: i32) -> i32 {
    i32::from((packed as u32 & 0xFFFF) as u16)
}

pub(crate) fn recruiter_packed_color_selection(packed: i32) -> Option<i32> {
    let selected =
        i32::from(((packed as u32) >> 16) as u16).checked_sub(RECRUITER_COLOR_PACKED_BASE)?;
    (0..=3).contains(&selected).then_some(selected)
}

pub(crate) unsafe fn recruiter_list_selection(
    root: usize,
    list_offset: usize,
    maximum_count: i32,
) -> Option<(i32, i32)> {
    let list = root.checked_add(list_offset)?;
    let count = read_i32(list.checked_add(0x0C)?)?;
    if count <= 0 || count > maximum_count {
        return None;
    }
    let selected = read_i32(list.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    let mirror = read_i32(list.checked_add(RECRUITER_LIST_SELECTED_MIRROR_OFFSET)?)?;
    if selected != mirror || selected < 0 || selected >= count {
        return None;
    }
    Some((count, selected))
}

pub(crate) unsafe fn recruiter_list_label(
    root: usize,
    list_offset: usize,
    selected: i32,
) -> Option<String> {
    let selected = usize::try_from(selected).ok()?;
    let address = root
        .checked_add(list_offset)?
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add(selected.checked_mul(MENU_ENTRY_STRIDE)?)?;
    read_c_string(address, 96).filter(|label| !label.is_empty())
}

/// The chosen color, named as in the game's own list.
pub(crate) unsafe fn recruiter_color_choice(root: usize) -> Option<(i32, String)> {
    if let Some((_, selected)) = recruiter_list_selection(root, RECRUITER_COLOR_LIST_OFFSET, 16) {
        if let Some(label) = recruiter_list_label(root, RECRUITER_COLOR_LIST_OFFSET, selected) {
            return Some((selected, label));
        }
    }
    let color = read_i32(root.checked_add(RECRUITER_COLOR_OFFSET)?)
        .filter(|color| (0..4).contains(color))
        .or_else(|| {
            read_i32(root.checked_add(RECRUITER_CLASS_PACKED_ID_OFFSET)?)
                .and_then(recruiter_packed_color_selection)
        })?;
    Some((color, recruiter_color_label(color)?.to_string()))
}

pub(crate) unsafe fn recruiter_optional_page_choice(
    root: usize,
    list_offset: usize,
) -> Option<(i32, Option<String>)> {
    let (_, selected) = recruiter_list_selection(root, list_offset, 3)?;
    Some((selected, recruiter_list_label(root, list_offset, selected)))
}

pub(crate) unsafe fn recruiter_optional_page_speech(
    root: usize,
    list_offset: usize,
) -> Option<(i32, String)> {
    let (selected, inline_label) = recruiter_optional_page_choice(root, list_offset)?;
    let message = if let Some(label) = inline_label {
        format!("Personality, {}.", label)
    } else {
        format!("Element, {}.", recruiter_element_label(selected)?)
    };
    Some((selected, message))
}

pub(crate) unsafe fn recruiter_name(root: usize) -> Option<String> {
    let address = root.checked_add(RECRUITER_NAME_OFFSET)?;
    Some(
        read_c_string(address, 64)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "blank".to_string()),
    )
}

pub(crate) fn recruiter_keyboard_spoken_character(glyph: &str) -> String {
    let mut characters = glyph.chars();
    let Some(character) = characters.next() else {
        return "Blank".to_string();
    };
    if characters.next().is_some() {
        return format!("Character {}", glyph);
    }
    if character == '\u{3000}' || character == ' ' {
        return "Space".to_string();
    }

    let normalized = match character as u32 {
        0xFF01..=0xFF5E => char::from_u32(character as u32 - 0xFEE0).unwrap_or(character),
        _ => character,
    };
    if normalized.is_ascii_lowercase() {
        return format!("Lowercase {}", normalized);
    }
    if normalized.is_ascii_uppercase() {
        return format!("Uppercase {}", normalized);
    }
    if normalized.is_ascii_digit() {
        return format!("Number {}", normalized);
    }

    match normalized {
        '.' => "Period",
        ',' => "Comma",
        '-' => "Hyphen",
        '_' => "Underscore",
        '\'' => "Apostrophe",
        '"' => "Quotation mark",
        '!' => "Exclamation mark",
        '?' => "Question mark",
        ':' => "Colon",
        ';' => "Semicolon",
        '/' => "Slash",
        '\\' => "Backslash",
        '(' => "Left parenthesis",
        ')' => "Right parenthesis",
        '[' => "Left bracket",
        ']' => "Right bracket",
        '{' => "Left brace",
        '}' => "Right brace",
        '<' => "Less than",
        '>' => "Greater than",
        '+' => "Plus",
        '=' => "Equals",
        '*' => "Asterisk",
        '&' => "Ampersand",
        '@' => "At sign",
        '#' => "Number sign",
        '$' => "Dollar sign",
        '%' => "Percent sign",
        '^' => "Caret",
        '~' => "Tilde",
        '`' => "Grave accent",
        '|' => "Vertical bar",
        '\u{3001}' => "Japanese comma",
        '\u{3002}' => "Japanese period",
        '\u{30FB}' => "Middle dot",
        '\u{300C}' => "Left corner bracket",
        '\u{300D}' => "Right corner bracket",
        _ => return format!("Character {}", glyph),
    }
    .to_string()
}

pub(crate) unsafe fn recruiter_keyboard_character(
    module: usize,
    character_page: i32,
    row: i32,
    column: i32,
) -> Option<String> {
    if !(0..=99).contains(&character_page) || !(0..6).contains(&row) || !(0..15).contains(&column) {
        return None;
    }

    let mut character_index = usize::try_from(row.checked_mul(15)?.checked_add(column)?).ok()?;
    if character_page > 6 && character_page != 99 {
        character_index = character_index.checked_add(1)?;
    }
    let mut address = module
        .checked_add(RECRUITER_KEYBOARD_TABLE_OFFSET)?
        .checked_add(
            usize::try_from(character_page)
                .ok()?
                .checked_mul(RECRUITER_KEYBOARD_TABLE_STRIDE)?,
        )?;
    for _ in 0..character_index {
        let first = read_u8(address)?;
        if first == 0 {
            return None;
        }
        address = address.checked_add(shift_jis_character_width(first))?;
    }
    read_shift_jis_character(address)
}

pub(crate) unsafe fn recruiter_keyboard_focus(module: usize) -> Option<(i32, String)> {
    let keyboard = read_usize(module.checked_add(RECRUITER_KEYBOARD_GLOBAL_OFFSET)?)?;
    let update = read_usize(keyboard.checked_add(0x10)?)?;
    if keyboard < 0x10000
        || !is_readable_range(
            keyboard,
            RECRUITER_KEYBOARD_ALTERNATE_INPUT_OFFSET.checked_add(1)?,
        )
        || !game_text_range(module).contains(&update)
        || read_u8(keyboard.checked_add(RECRUITER_KEYBOARD_ALTERNATE_INPUT_OFFSET)?)? != 0
    {
        return None;
    }

    let column = read_i32(keyboard.checked_add(RECRUITER_KEYBOARD_COLUMN_OFFSET)?)?;
    let row = read_i32(keyboard.checked_add(RECRUITER_KEYBOARD_ROW_OFFSET)?)?;
    let character_page = read_i32(keyboard.checked_add(RECRUITER_KEYBOARD_CHARACTER_PAGE_OFFSET)?)?;
    let label = if row == 6 {
        match column {
            0 => "Confirm".to_string(),
            3 => "Delete".to_string(),
            _ => return None,
        }
    } else {
        let glyph = recruiter_keyboard_character(module, character_page, row, column)?;
        recruiter_keyboard_spoken_character(&glyph)
    };
    let selected = character_page
        .checked_mul(1_000)?
        .checked_add(row.checked_mul(20)?)?
        .checked_add(column)?;
    Some((selected, label))
}

pub(crate) unsafe fn recruiter_bonus_allocation(root: usize, selected: usize) -> Option<i32> {
    if selected >= 8 {
        return None;
    }
    let address = root
        .checked_add(RECRUITER_BONUS_ALLOCATION_OFFSET)?
        .checked_add(selected.checked_mul(RECRUITER_BONUS_ALLOCATION_STRIDE)?)?;
    read_i32(address).filter(|value| (-999..=999).contains(value))
}

pub(crate) unsafe fn recruiter_bonus_current_value(root: usize, selected: usize) -> Option<i32> {
    if selected >= 8 {
        return None;
    }
    let address = root
        .checked_add(RECRUITER_BONUS_ALLOCATION_OFFSET)?
        .checked_add(selected.checked_mul(RECRUITER_BONUS_ALLOCATION_STRIDE)?)?
        .checked_add(RECRUITER_BONUS_CURRENT_VALUE_DELTA)?;
    read_i32(address).filter(|value| (0..=999_999).contains(value))
}

pub(crate) fn recruiter_stat_assignment_message(
    label: &str,
    current_value: i32,
    allocated: i32,
    remaining: i32,
) -> Option<String> {
    if !(0..=999_999).contains(&current_value)
        || !(-999..=999).contains(&allocated)
        || !(-999..=999).contains(&remaining)
    {
        return None;
    }

    let penalty_mode = allocated < 0 || remaining < 0;
    let assigned = allocated.abs();
    let left = remaining.abs();
    let assigned_unit = if assigned == 1 { "point" } else { "points" };
    let remaining_unit = if left == 1 { "point" } else { "points" };
    let kind = if penalty_mode { "penalty" } else { "bonus" };
    Some(format!(
        "Stat assignment, {}. Current value, {}. {} {} {} assigned. {} {} {} remaining.",
        label, current_value, assigned, kind, assigned_unit, left, kind, remaining_unit
    ))
}

pub(crate) unsafe fn recruiter_stat_assignment_speech(root: usize) -> Option<(i32, String)> {
    let (_, selected) = recruiter_list_selection(root, RECRUITER_BONUS_LIST_OFFSET, 8)?;
    let label = recruiter_bonus_stat_label(selected)?;
    let selected_index = usize::try_from(selected).ok()?;
    let current_value = recruiter_bonus_current_value(root, selected_index)?;
    let allocated = recruiter_bonus_allocation(root, selected_index)?;
    let remaining = read_i32(root.checked_add(RECRUITER_BONUS_REMAINING_OFFSET)?)?;
    let message = recruiter_stat_assignment_message(label, current_value, allocated, remaining)?;
    Some((selected, message))
}

pub(crate) unsafe fn recruiter_level(root: usize) -> Option<i32> {
    let level = read_i32(root.checked_add(RECRUITER_LEVEL_OFFSET)?)?;
    if !(1..=9_999).contains(&level) {
        return None;
    }
    if let Some(maximum) = read_i32(root.checked_add(RECRUITER_MAX_LEVEL_OFFSET)?) {
        if (1..=9_999).contains(&maximum) && level > maximum {
            return None;
        }
    }
    Some(level)
}

pub(crate) unsafe fn recruiter_current_class_id(root: usize) -> Option<i32> {
    read_i32(root.checked_add(RECRUITER_CLASS_PACKED_ID_OFFSET)?)
        .map(recruiter_packed_class_id)
        .filter(|class_id| recruiter_class_title(*class_id).is_some())
        .or_else(|| {
            read_i32(root.checked_add(RECRUITER_CLASS_ID_OFFSET)?)
                .filter(|class_id| recruiter_class_title(*class_id).is_some())
        })
}

pub(crate) unsafe fn recruiter_summary_message(root: usize) -> Option<String> {
    let mut fields = vec!["Recruitment summary".to_string()];
    fields.push(format!("Name, {}", recruiter_name(root)?));
    if let Some(class_id) = recruiter_current_class_id(root) {
        let class = recruiter_class_title(class_id)
            .map(str::to_string)
            .unwrap_or_else(|| format!("Class {}", class_id));
        fields.push(format!("Class, {}", class));
    }

    let capability = read_i32(root.checked_add(RECRUITER_CAPABILITY_OFFSET)?)
        .filter(|selected| (0..6).contains(selected))
        .or_else(|| {
            recruiter_list_selection(root, RECRUITER_CAPABILITY_LIST_OFFSET, 6)
                .map(|(_, selected)| selected)
        });
    if let Some(label) = capability.and_then(recruiter_capability_label) {
        fields.push(format!("Capability, {}", label));
    }

    if let Some(level) = recruiter_level(root) {
        fields.push(format!("Level, {}", level));
    }

    let page4 = recruiter_optional_page_choice(root, RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET);
    let page5 = recruiter_optional_page_choice(root, RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET);
    if let Some(label) = page5
        .as_ref()
        .and_then(|(_, label)| label.as_deref())
        .or_else(|| page4.as_ref().and_then(|(_, label)| label.as_deref()))
    {
        fields.push(format!("Personality, {}", label));
    }
    let element = page4
        .as_ref()
        .filter(|(_, label)| label.is_none())
        .map(|(selected, _)| *selected);
    if let Some(selected) = element {
        let label = recruiter_element_label(selected)
            .map(str::to_string)
            .unwrap_or_else(|| format!("Option {}", selected + 1));
        fields.push(format!("Element, {}", label));
    }

    if let Some((_, label)) = recruiter_color_choice(root) {
        fields.push(format!("Color, {}", label));
    }
    let allocations = (0..8)
        .filter_map(|index| recruiter_bonus_allocation(root, index).map(|value| (index, value)))
        .collect::<Vec<_>>();
    if allocations.len() == 8 {
        let bonuses = allocations
            .iter()
            .filter(|(_, value)| *value > 0)
            .filter_map(|(index, value)| {
                recruiter_bonus_stat_label(*index as i32)
                    .map(|label| format!("{} {}", label, value))
            })
            .collect::<Vec<_>>();
        let penalties = allocations
            .iter()
            .filter(|(_, value)| *value < 0)
            .filter_map(|(index, value)| {
                recruiter_bonus_stat_label(*index as i32)
                    .map(|label| format!("{} {}", label, value.abs()))
            })
            .collect::<Vec<_>>();
        if bonuses.is_empty() && penalties.is_empty() {
            fields.push("Stat adjustments, none assigned".to_string());
        } else {
            if !bonuses.is_empty() {
                fields.push(format!("Bonus points, {}", bonuses.join(", ")));
            }
            if !penalties.is_empty() {
                fields.push(format!("Penalty points, {}", penalties.join(", ")));
            }
        }
    }
    Some(format!("{}.", fields.join(". ")))
}

pub(crate) unsafe fn recruiter_workflow_is_active(root: usize, module: usize) -> bool {
    if root < 0x10000 || !is_readable_range(root, 0x20) {
        return false;
    }
    let Some(vtable) = read_usize(root) else {
        return false;
    };
    if !is_probable_game_vtable(vtable, module)
        || root
            .checked_add(RECRUITER_WORKFLOW_ACTIVE_OFFSET)
            .and_then(|address| read_i32(address))
            != Some(0)
    {
        return false;
    }
    true
}

pub(crate) unsafe fn active_recruiter_workflow_page(root: usize, module: usize) -> Option<i32> {
    if !recruiter_workflow_is_active(root, module) {
        return None;
    }

    let page = read_i32(root.checked_add(RECRUITER_WORKFLOW_PAGE_OFFSET)?)?;
    let mirror = read_i32(root.checked_add(RECRUITER_WORKFLOW_PAGE_MIRROR_OFFSET)?)?;
    let next = read_i32(root.checked_add(RECRUITER_WORKFLOW_NEXT_PAGE_OFFSET)?)?;
    (mirror == next && recruiter_page_transition_is_valid(page, next)).then_some(page)
}

pub(crate) unsafe fn recruiter_class_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_RECRUITER {
        return None;
    }
    let root = RECRUITER_UI_ROOT.load(Ordering::SeqCst);
    if active_recruiter_workflow_page(root, module) != Some(-1) {
        return None;
    }
    let class_id = recruiter_current_class_id(root)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::RecruiterClass,
        message: class_place_detail_message(module, class_id)?,
    })
}

pub(crate) fn recruiter_message_category(message: &str) -> &str {
    message
        .split_once(", ")
        .map(|(category, _)| category)
        .or_else(|| message.split_once(". ").map(|(category, _)| category))
        .unwrap_or(message)
}

pub(crate) fn recruiter_changed_value_message(page: i32, message: &str) -> String {
    if page == 7 {
        return message.to_string();
    }
    if page == 8 {
        let trimmed = message.trim_end_matches(['.', '!', '?']);
        return trimmed
            .rsplit_once(". ")
            .map(|(_, choice)| format!("{}.", choice))
            .unwrap_or_else(|| message.to_string());
    }
    message
        .split_once(", ")
        .map(|(_, value)| value.to_string())
        .unwrap_or_else(|| message.to_string())
}

pub(crate) fn recruiter_speech_message(
    previous: Option<&RecruiterSpeechSnapshot>,
    current: &RecruiterSpeechSnapshot,
) -> String {
    let same_prompt = previous.is_some_and(|previous| {
        previous.root == current.root
            && previous.page == current.page
            && recruiter_message_category(&previous.message)
                == recruiter_message_category(&current.message)
    });
    if same_prompt {
        recruiter_changed_value_message(current.page, &current.message)
    } else {
        current.message.clone()
    }
}

pub(crate) unsafe fn build_recruiter_speech_snapshot(
    root: usize,
    page: i32,
    module: usize,
) -> Option<RecruiterSpeechSnapshot> {
    let (selected, message) = match page {
        -1 => {
            let packed = read_i32(root.checked_add(RECRUITER_CLASS_PACKED_ID_OFFSET)?)?;
            let class_id = recruiter_packed_class_id(packed);
            let selected = read_i32(root.checked_add(RECRUITER_CLASS_SELECTED_OFFSET)?)?;
            let title = recruiter_class_title(class_id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("Class {}", class_id));
            (selected, format!("Class, {}.", title))
        }
        0 => {
            let name = recruiter_name(root)?;
            if let Some((selected, key)) = recruiter_keyboard_focus(module) {
                (selected, format!("Keyboard, {}. Name, {}.", key, name))
            } else {
                (-1, format!("Name, {}.", name))
            }
        }
        1 => {
            let (_, selected) =
                recruiter_list_selection(root, RECRUITER_CAPABILITY_LIST_OFFSET, 6)?;
            (selected, recruiter_capability_message(selected)?)
        }
        2 => recruiter_stat_assignment_speech(root)?,
        3 => {
            let level = recruiter_level(root)?;
            (level, format!("Level, {}.", level))
        }
        4 => recruiter_optional_page_speech(root, RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET)?,
        5 => {
            let (selected, label) =
                recruiter_optional_page_choice(root, RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET)?;
            (selected, format!("Personality, {}.", label?))
        }
        6 => {
            let (selected, label) = recruiter_color_choice(root)?;
            let mut message = format!("Color, {}.", label);
            if let Some(looks) = recruiter_current_class_id(root)
                .and_then(|place| class_record_at(module, place))
                .and_then(|record| class_color_choice_look(record, selected))
            {
                push_sentence(&mut message, looks);
            }
            (selected, message)
        }
        7 => (-1, recruiter_summary_message(root)?),
        8 => {
            let selected = match read_u8(root.checked_add(RECRUITER_CONFIRM_YES_OFFSET)?)? {
                0 => 0,
                1 => 1,
                _ => return None,
            };
            let choice = if selected == 1 { "Yes" } else { "No" };
            (
                selected,
                format!(
                    "Confirm recruitment for {}. {}.",
                    recruiter_name(root)?,
                    choice
                ),
            )
        }
        _ => return None,
    };
    Some(RecruiterSpeechSnapshot {
        root,
        page,
        selected,
        message,
    })
}

pub(crate) unsafe fn poll_recruiter_speech(frame: u64) {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_RECRUITER {
        reset_recruiter_speech();
        return;
    }
    let root = RECRUITER_UI_ROOT.load(Ordering::SeqCst);
    let Ok(module) = module_base() else {
        return;
    };
    if !recruiter_workflow_is_active(root, module) {
        reset_recruiter_speech();
        return;
    }
    let Some(page) = active_recruiter_workflow_page(root, module) else {
        return;
    };
    let Some(snapshot) = build_recruiter_speech_snapshot(root, page, module) else {
        return;
    };

    let message = {
        let Ok(mut last) = RECRUITER_SPEECH_LAST
            .get_or_init(|| Mutex::new(None))
            .lock()
        else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            None
        } else {
            let message = recruiter_speech_message(last.as_ref(), &snapshot);
            *last = Some(snapshot.clone());
            Some(message)
        }
    };
    let Some(message) = message else {
        return;
    };

    let spoken = speak(&message, true);
    log_line(&format!(
        "recruiter_speak frame={} root=0x{:X} page={} selected={} speech={} message={:?} full_message={:?}",
        frame,
        snapshot.root,
        snapshot.page,
        snapshot.selected,
        spoken,
        message,
        snapshot.message
    ));
}

pub(crate) fn install_recruiter_ui_help_hook() -> Result<(), String> {
    if RECRUITER_UI_HELP_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + RECRUITER_UI_HELP_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_recruiter_ui_help as *mut c_void,
            RECRUITER_UI_HELP_PATCH_LEN,
        )?;
        RECRUITER_UI_HELP_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        RECRUITER_UI_HELP_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "recruiter UI help hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_recruiter_ui_help(root: usize) {
    let call = RECRUITER_UI_HELP_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = RECRUITER_UI_HELP_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = RECRUITER_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_RECRUITER, root);
    if previous_root != root || previous_kind != FACILITY_RECRUITER || call <= 3 {
        log_line(&format!(
            "recruiter_ui_help captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn recruiter_ui_word_diff_score(old: i32, new: i32) -> u8 {
    let old_tiny = (-1..=64).contains(&old);
    let new_tiny = (-1..=64).contains(&new);
    let old_small = (-4096..=4096).contains(&old);
    let new_small = (-4096..=4096).contains(&new);
    let delta = (new as i64 - old as i64).unsigned_abs();
    if old_tiny && new_tiny && delta <= 16 {
        0
    } else if old_small && new_small && delta <= 16 {
        1
    } else if old_tiny && new_tiny {
        2
    } else if old_small && new_small {
        3
    } else {
        4
    }
}

pub(crate) fn recruiter_ui_pointer_like(value: u64) -> bool {
    (0x1_0000_0000..=0x0000_7FFF_FFFF_FFFF).contains(&value) && value & 0x7 == 0
}

pub(crate) fn diff_recruiter_ui_memory(previous: &[u8], current: &[u8]) -> RecruiterUiMemoryDiff {
    let compared_len = previous.len().min(current.len());
    let mut result = RecruiterUiMemoryDiff::default();

    for offset in (0..compared_len.saturating_sub(3)).step_by(4) {
        let Some(old) = snapshot_i32(previous, offset) else {
            continue;
        };
        let Some(new) = snapshot_i32(current, offset) else {
            continue;
        };
        if old == new {
            continue;
        }
        result.changed_words += 1;
        result.word_diffs.push(RecruiterUiWordDiff {
            score: recruiter_ui_word_diff_score(old, new),
            offset,
            old,
            new,
        });
    }
    result
        .word_diffs
        .sort_by_key(|diff| (diff.score, diff.offset));

    for (index, (old, new)) in previous
        .chunks(RECRUITER_UI_SNAPSHOT_CHUNK_SIZE)
        .zip(current.chunks(RECRUITER_UI_SNAPSHOT_CHUNK_SIZE))
        .enumerate()
    {
        if old != new {
            result
                .changed_chunks
                .push(index * RECRUITER_UI_SNAPSHOT_CHUNK_SIZE);
        }
    }

    for offset in (0..compared_len.saturating_sub(7)).step_by(8) {
        let Some(old) = snapshot_u64(previous, offset) else {
            continue;
        };
        let Some(new) = snapshot_u64(current, offset) else {
            continue;
        };
        if old != new && (recruiter_ui_pointer_like(old) || recruiter_ui_pointer_like(new)) {
            result
                .pointer_diffs
                .push(RecruiterUiPointerDiff { offset, old, new });
        }
    }

    result
}

pub(crate) fn summarize_recruiter_changed_chunk_text(
    previous: &[u8],
    current: &[u8],
    changed_chunks: &[usize],
) -> Vec<String> {
    changed_chunks
        .iter()
        .take(RECRUITER_UI_MAX_LOGGED_TEXT_CHUNKS)
        .filter_map(|offset| {
            let old_end = offset
                .saturating_add(RECRUITER_UI_SNAPSHOT_CHUNK_SIZE)
                .min(previous.len());
            let new_end = offset
                .saturating_add(RECRUITER_UI_SNAPSHOT_CHUNK_SIZE)
                .min(current.len());
            let old = previous.get(*offset..old_end)?;
            let new = current.get(*offset..new_end)?;
            let old_summary = summarize_snapshot_ascii(old, *offset, 3, 64);
            let new_summary = summarize_snapshot_ascii(new, *offset, 3, 64);
            if old_summary == "<no ascii runs>" && new_summary == "<no ascii runs>" {
                return None;
            }
            if old_summary == new_summary {
                Some(format!("+0x{:X}:ascii=[{}]", offset, new_summary))
            } else {
                Some(format!(
                    "+0x{:X}:old=[{}] new=[{}]",
                    offset, old_summary, new_summary
                ))
            }
        })
        .collect()
}

pub(crate) unsafe fn capture_recruiter_ui_input_snapshot(frame: u64, reason: &str) {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_RECRUITER {
        return;
    }
    let root = RECRUITER_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    if active_recruiter_workflow_page(root, base).is_none() {
        clear_recruiter_ui_memory_snapshot();
        return;
    }
    let common = build_facility_probe_snapshot(base, FACILITY_RECRUITER);
    let Some(bytes) = read_memory_snapshot(root, RECRUITER_UI_SNAPSHOT_SIZE) else {
        log_line(&format!(
            "recruiter_ui_input frame={} key={} root=0x{:X} read_failed size=0x{:X}",
            frame, reason, root, RECRUITER_UI_SNAPSHOT_SIZE
        ));
        return;
    };

    let full_hash = snapshot_bytes_hash(&bytes);
    let mut snapshot_kind = "baseline";
    let mut diff = RecruiterUiMemoryDiff::default();
    let mut text_summaries = Vec::new();
    if let Ok(mut last) = recruiter_ui_memory_last().lock() {
        if let Some(previous) = last.as_ref().filter(|previous| previous.root == root) {
            snapshot_kind = "diff";
            diff = diff_recruiter_ui_memory(&previous.bytes, &bytes);
            text_summaries = summarize_recruiter_changed_chunk_text(
                &previous.bytes,
                &bytes,
                &diff.changed_chunks,
            );
        }
        *last = Some(RecruiterUiMemorySnapshot {
            root,
            bytes: bytes.clone(),
        });
    }

    let common_root = common
        .as_ref()
        .map(|snapshot| snapshot.common_root)
        .unwrap_or(0);
    let list_count = common
        .as_ref()
        .map(|snapshot| snapshot.list_count)
        .unwrap_or(-1);
    let label_count = common
        .as_ref()
        .map(|snapshot| snapshot.label_count)
        .unwrap_or(-1);
    let selected = common
        .as_ref()
        .map(|snapshot| snapshot.selected)
        .unwrap_or(i32::MIN);
    let labels = common
        .as_ref()
        .map(|snapshot| {
            snapshot
                .labels
                .iter()
                .enumerate()
                .map(|(index, label)| format!("{}:{:?}", index, label))
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    let chunks = diff
        .changed_chunks
        .iter()
        .map(|offset| format!("+0x{:X}", offset))
        .collect::<Vec<_>>()
        .join(",");
    log_line(&format!(
        "recruiter_ui_input frame={} key={} root=0x{:X} common=0x{:X} list_count={} label_count={} selected={} labels=[{}] snapshot={} size=0x{:X} hash=0x{:016X} changed_words={} changed_chunks={} chunks=[{}]",
        frame,
        reason,
        root,
        common_root,
        list_count,
        label_count,
        selected,
        labels,
        snapshot_kind,
        RECRUITER_UI_SNAPSHOT_SIZE,
        full_hash,
        diff.changed_words,
        diff.changed_chunks.len(),
        chunks
    ));

    if !diff.word_diffs.is_empty() {
        let word_diffs = diff
            .word_diffs
            .iter()
            .take(RECRUITER_UI_MAX_LOGGED_WORD_DIFFS)
            .map(|diff| {
                format!(
                    "+0x{:X}:{}>{}:rank{}",
                    diff.offset, diff.old, diff.new, diff.score
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        log_line(&format!(
            "recruiter_ui_words frame={} key={} root=0x{:X} prioritized=[{}]{}",
            frame,
            reason,
            root,
            word_diffs,
            if diff.word_diffs.len() > RECRUITER_UI_MAX_LOGGED_WORD_DIFFS {
                " truncated"
            } else {
                ""
            }
        ));
    }

    if !diff.pointer_diffs.is_empty() {
        let pointer_diffs = diff
            .pointer_diffs
            .iter()
            .take(RECRUITER_UI_MAX_LOGGED_POINTER_DIFFS)
            .map(|diff| format!("+0x{:X}:0x{:X}>0x{:X}", diff.offset, diff.old, diff.new))
            .collect::<Vec<_>>()
            .join(",");
        log_line(&format!(
            "recruiter_ui_pointers frame={} key={} root=0x{:X} aligned=[{}]{}",
            frame,
            reason,
            root,
            pointer_diffs,
            if diff.pointer_diffs.len() > RECRUITER_UI_MAX_LOGGED_POINTER_DIFFS {
                " truncated"
            } else {
                ""
            }
        ));
    }

    if snapshot_kind == "diff" {
        log_line(&format!(
            "recruiter_ui_text frame={} key={} root=0x{:X} summaries=[{}]",
            frame,
            reason,
            root,
            text_summaries.join(" ; ")
        ));
    }
}
