//! Labels and on-demand detail text for items, characters and records.

use super::*;

pub(crate) const ITEM_DISPLAY_NAME_OFFSET: usize = 0x2B_EEC0;

pub(crate) const ITEM_MASTER_TABLE_PTR_OFFSET: usize = 0x00A0_38C8;

pub(crate) const ITEM_MASTER_TABLE_COUNT_OFFSET: usize = 0x00A0_38D0;

pub(crate) const ITEM_MASTER_RECORD_STRIDE: usize = 0x460;

pub(crate) const ITEM_MASTER_ID_OFFSET: usize = 0x48;

pub(crate) const ITEM_MASTER_NAME_BASE_OFFSET: usize = 0x59;

pub(crate) const ITEM_MASTER_NAME_LANGUAGE_STRIDE: usize = 0x40;

pub(crate) const ITEM_MASTER_DESCRIPTION_BASE_OFFSET: usize = 0x199;

pub(crate) const ITEM_MASTER_DESCRIPTION_LANGUAGE_STRIDE: usize = 0x88;

pub(crate) const ITEM_MASTER_TYPE_OFFSET: usize = 0x4E;

pub(crate) const ITEM_MASTER_RANK_CODE_OFFSET: usize = 0x446;

pub(crate) const ITEM_INSTANCE_STAT_BASE_OFFSET: usize = 0xA8;

pub(crate) const ITEM_INSTANCE_LEVEL_OFFSET: usize = 0x12C;

pub(crate) const ITEM_INSTANCE_COUNTERS_OFFSET: usize = 0x140;

pub(crate) const ITEM_INSTANCE_MOVE_OFFSET: usize = 0x149;

pub(crate) const ITEM_INSTANCE_JUMP_OFFSET: usize = 0x14A;

pub(crate) const ITEM_INSTANCE_RANK_CODE_OFFSET: usize = 0x14C;

pub(crate) const ITEM_INSTANCE_RANGE_OFFSET: usize = 0x14E;

pub(crate) const ITEM_INSTANCE_CRITICAL_OFFSET: usize = 0x14F;

pub(crate) const ITEM_INSTANCE_MIN_SIZE: usize = 0x1A2;

pub(crate) const CHARACTER_EQUIPMENT_BASE_OFFSET: usize = 0x10;

pub(crate) const CHARACTER_STATUS_STAT_BASE_OFFSET: usize = 0x2CD8;

pub(crate) const MAX_CHARACTER_MANA: u32 = 9_999_999;

pub(crate) const CHARACTER_HOSPITAL_COST_MULTIPLIER_OFFSET: usize = 0x2E32;

pub(crate) const CHARACTER_ELEMENT_RESISTANCE_OFFSET: usize = 0x2E16;

pub(crate) const CHARACTER_JUMP_OFFSET: usize = 0x2E1B;

pub(crate) const CHARACTER_MOVE_OFFSET: usize = 0x2E1D;

pub(crate) const CHARACTER_COUNTER_OFFSET: usize = 0x2E1F;

pub(crate) const CHARACTER_CRITICAL_OFFSET: usize = 0x2E23;

pub(crate) const CHARACTER_ATTACK_RANGE_OFFSET: usize = 0x2E2B;

pub(crate) const CHARACTER_WEAPON_MASTERY_BASE_OFFSET: usize = 0x2DA8;

pub(crate) const CHARACTER_WEAPON_MASTERY_STRIDE: usize = 8;

pub(crate) const CHARACTER_WEAPON_MASTERY_COUNT: usize = 10;

pub(crate) const CHARACTER_WEAPON_MASTERY_LEVEL_OFFSET: usize = 4;

pub(crate) const CHARACTER_WEAPON_MASTERY_AVAILABLE_OFFSET: usize = 6;

pub(crate) const CHARACTER_STATUS_READ_LEN: usize = CHARACTER_APTITUDE_OFFSET + 16;

pub(crate) const CHARACTER_WEAPON_RESISTANCE_FUNCTION_OFFSET: usize = 0x15_C490;

pub(crate) const CHARACTER_EFFECTIVE_MASTERY_FUNCTION_OFFSET: usize = 0x20_4A10;

pub(crate) const INNOCENT_MASTER_TABLE_PTR_OFFSET: usize = 0x00A0_3808;

pub(crate) const INNOCENT_MASTER_TABLE_COUNT_OFFSET: usize = 0x00A0_3810;

pub(crate) const INNOCENT_MASTER_RECORD_STRIDE: usize = 0x430;

pub(crate) const INNOCENT_MASTER_ID_OFFSET: usize = 0x04;

pub(crate) const INNOCENT_MASTER_NAME_BASE_OFFSET: usize = 0x0A;

pub(crate) const INNOCENT_MASTER_NAME_LANGUAGE_STRIDE: usize = 0x40;

pub(crate) const INNOCENT_MASTER_DESCRIPTION_BASE_OFFSET: usize = 0x14A;

pub(crate) const INNOCENT_MASTER_DESCRIPTION_LANGUAGE_STRIDE: usize = 0x90;

pub(crate) const HUB_INTERACTABLE_ACTIVATION_GRACE_FRAMES: u64 = 600;

pub(crate) const HOSPITAL_TREATMENT_CONTROL_OFFSET: usize = 0x80;

pub(crate) const HOSPITAL_FREE_TREATMENT_OFFSET: usize = 0x65480;

pub(crate) const CURRENT_HL_GLOBAL_OFFSET: usize = 0x04FC_D518;

pub(crate) const MAX_CURRENT_HL: i64 = 9_999_999_999_999;

pub(crate) const CHARACTER_MASTER_LOOKUP_OFFSET: usize = 0x06_1F80;

pub(crate) const CHARACTER_MASTER_DESCRIPTOR_OFFSET: usize = 0xA0_3878;

pub(crate) const CHARACTER_MASTER_TABLE_PTR_OFFSET: usize = 0xA0_3880;

pub(crate) const CHARACTER_MASTER_TABLE_COUNT_OFFSET: usize = 0xA0_3888;

pub(crate) const CHARACTER_MASTER_RECORD_STRIDE: usize = 0x38C;

pub(crate) const CHARACTER_MASTER_FAMILY_NAME_BASE_OFFSET: usize = 0xF8;

pub(crate) const CHARACTER_MASTER_FAMILY_NAME_LANGUAGE_STRIDE: usize = 0x34;

pub(crate) const CHARACTER_MASTER_TITLE_BASE_OFFSET: usize = 0x1FC;

pub(crate) const CHARACTER_MASTER_TITLE_LANGUAGE_STRIDE: usize = 0x44;

pub(crate) const CHARACTER_HELP_LOOKUP_OFFSET: usize = 0x08_FB90;

pub(crate) const CHARACTER_HELP_RECORD_STRIDE: usize = 0x594;

pub(crate) const STAGE_MASTER_LOOKUP_OFFSET: usize = 0x13_94E0;

pub(crate) const STAGE_MASTER_DESCRIPTOR_OFFSET: usize = 0xA0_3538;

pub(crate) const STAGE_MASTER_TABLE_PTR_OFFSET: usize = 0xA0_3540;

pub(crate) const STAGE_MASTER_TABLE_COUNT_OFFSET: usize = 0xA0_3548;

pub(crate) const STAGE_MASTER_RECORD_STRIDE: usize = 0x150;

pub(crate) const STAGE_MASTER_NAME_BASE_OFFSET: usize = 0x49;

pub(crate) const STAGE_MASTER_NAME_LANGUAGE_STRIDE: usize = 0x34;

pub(crate) const SETTINGS_INACTIVE_STATE: i32 = 5;

pub(crate) const UI_OWNER_HEARTBEAT_MAX_AGE_FRAMES: u64 = 1;

pub(crate) type ItemDisplayNameFn = unsafe extern "system" fn(usize) -> usize;

pub(crate) type CharacterWeaponResistanceFn = unsafe extern "system" fn(usize, u16) -> i32;

pub(crate) type CharacterEffectiveMasteryFn = unsafe extern "system" fn(u8, usize) -> i32;

pub(crate) type CharacterHelpLookupFn = unsafe extern "system" fn(usize, i32) -> usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HospitalTreatmentCost {
    pub(crate) total: i64,
    pub(crate) missing_hp: i64,
    pub(crate) missing_sp: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HospitalTreatmentSelection {
    pub(crate) root: usize,
    pub(crate) control: usize,
    pub(crate) selected: i32,
    pub(crate) count: i32,
    pub(crate) character: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HospitalTreatmentQuote {
    pub(crate) selected_cost: i64,
    pub(crate) party_cost: i64,
    pub(crate) current_hl: i64,
    pub(crate) free_treatment: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ItemContextDetail {
    pub(crate) item_id: u32,
    pub(crate) description: Option<String>,
    pub(crate) type_code: u8,
    pub(crate) rank: Option<i16>,
    pub(crate) level: i16,
    pub(crate) rarity: u8,
    pub(crate) stats: [i64; 8],
    pub(crate) move_bonus: i8,
    pub(crate) jump_bonus: i8,
    pub(crate) attack_range: i8,
    pub(crate) counters: u8,
    pub(crate) critical: u8,
    pub(crate) innocent_slots: u8,
    pub(crate) innocents: Vec<ItemInnocentDetail>,
}

pub(crate) fn hospital_treatment_cost_values(
    current_hp: i64,
    current_sp: i64,
    max_hp: i64,
    max_sp: i64,
    level: i16,
    cost_multiplier: bool,
    minimum_cost_evility: bool,
) -> Option<HospitalTreatmentCost> {
    let missing_hp = max_hp.max(1).checked_sub(current_hp)?.max(0);
    let missing_sp = max_sp.max(1).checked_sub(current_sp)?.max(0);
    let hp_charge = if matches!(missing_hp, 1 | 2) {
        1
    } else {
        missing_hp / 3
    };
    let mut total = hp_charge.checked_add(missing_sp.checked_mul(2)?)?;
    if current_hp < 1 {
        total = i64::from(level)
            .checked_mul(30)?
            .checked_add(total.checked_mul(2)?)?;
    }
    if cost_multiplier {
        total = total.checked_mul(5)?;
    }
    if minimum_cost_evility && total > 0 {
        total = 1;
    }
    Some(HospitalTreatmentCost {
        total,
        missing_hp,
        missing_sp,
    })
}

pub(crate) unsafe fn hospital_treatment_cost(character: usize) -> Option<HospitalTreatmentCost> {
    if character < 0x10000
        || !is_readable_range(
            character,
            CHARACTER_EVILITY_LAST_INDEX_OFFSET.saturating_add(4),
        )
    {
        return None;
    }
    let current_hp = read_i64(character.checked_add(BATTLE_CHARACTER_CURRENT_HP_OFFSET)?)?;
    let current_sp = read_i64(character.checked_add(BATTLE_CHARACTER_CURRENT_SP_OFFSET)?)?;
    let max_hp = read_i64(character.checked_add(BATTLE_CHARACTER_MAX_HP_OFFSET)?)?;
    let max_sp = read_i64(character.checked_add(BATTLE_CHARACTER_MAX_SP_OFFSET)?)?;
    let level = read_i16(character.checked_add(BATTLE_CHARACTER_LEVEL_OFFSET)?)?;
    if !(1..=9_999).contains(&level)
        || [current_hp, current_sp, max_hp, max_sp]
            .into_iter()
            .any(|value| !(0..=MAX_CHARACTER_RESOURCE).contains(&value))
    {
        return None;
    }
    hospital_treatment_cost_values(
        current_hp,
        current_sp,
        max_hp,
        max_sp,
        level,
        read_u8(character.checked_add(CHARACTER_HOSPITAL_COST_MULTIPLIER_OFFSET)?)? != 0,
        character_has_hospital_minimum_cost_evility(character)?,
    )
}

pub(crate) unsafe fn read_current_hl(base: usize) -> Option<i64> {
    read_i64(base.checked_add(CURRENT_HL_GLOBAL_OFFSET)?)
        .filter(|value| (0..=MAX_CURRENT_HL).contains(value))
}

pub(crate) unsafe fn read_character_mana(character: usize) -> Option<u32> {
    if character < 0x10000 {
        return None;
    }
    read_u32(character.checked_add(CHARACTER_MANA_OFFSET)?)
        .filter(|mana| *mana <= MAX_CHARACTER_MANA)
}

pub(crate) unsafe fn hospital_treatment_selection(
    base: usize,
) -> Option<HospitalTreatmentSelection> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_HOSPITAL {
        return None;
    }
    let root = HOSPITAL_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000
        || !read_usize(root).is_some_and(|vtable| is_probable_game_vtable(vtable, base))
    {
        return None;
    }
    let control = root.checked_add(HOSPITAL_TREATMENT_CONTROL_OFFSET)?;
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if count <= 0
        || count > i32::from(CHARACTER_RECORD_MAX_COUNT)
        || selected < 0
        || selected >= count
    {
        return None;
    }
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add((selected as usize).checked_mul(MENU_WIDE_ROW_LEN)?)?;
    let character = wide_menu_row_character(base, row)?;
    Some(HospitalTreatmentSelection {
        root,
        control,
        selected,
        count,
        character,
    })
}

pub(crate) unsafe fn hospital_party_treatment_cost(
    base: usize,
    selection: &HospitalTreatmentSelection,
) -> Option<i64> {
    let mut total = 0i64;
    for index in 0..selection.count as usize {
        let row = selection
            .control
            .checked_add(MENU_ENTRY_BASE_OFFSET)?
            .checked_add(index.checked_mul(MENU_WIDE_ROW_LEN)?)?;
        let character = wide_menu_row_character(base, row)?;
        let cost = hospital_treatment_cost(character)?.total;
        total = total.saturating_add(cost).min(MAX_CURRENT_HL);
    }
    Some(total)
}

pub(crate) unsafe fn hospital_treatment_quote(
    base: usize,
    selection: &HospitalTreatmentSelection,
) -> Option<HospitalTreatmentQuote> {
    Some(HospitalTreatmentQuote {
        selected_cost: hospital_treatment_cost(selection.character)?.total,
        party_cost: hospital_party_treatment_cost(base, selection)?,
        current_hl: read_current_hl(base)?,
        free_treatment: read_u8(selection.root.checked_add(HOSPITAL_FREE_TREATMENT_OFFSET)?)? != 0,
    })
}

pub(crate) fn format_hospital_treatment_detail(quote: &HospitalTreatmentQuote) -> String {
    if quote.party_cost == 0 {
        return "No treatment needed.".to_string();
    }

    let focused_cost = if quote.selected_cost == 0 {
        Some("This unit needs no treatment".to_string())
    } else if quote.selected_cost != quote.party_cost {
        Some(format!("This unit costs {} HL", quote.selected_cost))
    } else {
        None
    };

    if quote.free_treatment {
        let treatment = if quote.selected_cost == quote.party_cost {
            format!(
                "Treatment normally costs {} HL; treatment is currently free",
                quote.party_cost
            )
        } else {
            format!(
                "Party treatment normally costs {} HL; treatment is currently free",
                quote.party_cost
            )
        };
        return match focused_cost {
            Some(focused_cost) => format!(
                "{}. {}; current HL {}.",
                focused_cost, treatment, quote.current_hl
            ),
            None => format!("{}; current HL {}.", treatment, quote.current_hl),
        };
    }

    let treatment = if quote.selected_cost == quote.party_cost {
        format!("Treatment costs {} HL", quote.party_cost)
    } else {
        format!("Party total {} HL", quote.party_cost)
    };
    let affordability = if quote.party_cost <= quote.current_hl {
        format!("{} HL remaining", quote.current_hl - quote.party_cost)
    } else {
        format!("{} HL available, insufficient", quote.current_hl)
    };
    match focused_cost {
        Some(focused_cost) => {
            format!("{}. {}; {}.", focused_cost, treatment, affordability)
        }
        None => format!("{}; {}.", treatment, affordability),
    }
}

pub(crate) fn binary_search_index_by_u32<F>(
    target: u32,
    count: usize,
    mut key_at: F,
) -> Option<usize>
where
    F: FnMut(usize) -> Option<u32>,
{
    let mut low = 0usize;
    let mut high = count;
    while low < high {
        let middle = low + (high - low) / 2;
        match key_at(middle)?.cmp(&target) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return Some(middle),
        }
    }
    None
}

pub(crate) unsafe fn item_master_record(base: usize, item_id: u32) -> Option<usize> {
    if item_id == 0 {
        return None;
    }
    let table = read_usize(base.checked_add(ITEM_MASTER_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(ITEM_MASTER_TABLE_COUNT_OFFSET)?)?;
    if table < 0x10000 || count <= 0 || count > 100_000 {
        return None;
    }
    let index = binary_search_index_by_u32(item_id, count as usize, |index| {
        let record = table.checked_add(index.checked_mul(ITEM_MASTER_RECORD_STRIDE)?)?;
        read_u32(record.checked_add(ITEM_MASTER_ID_OFFSET)?)
    })?;
    let record = table.checked_add(index.checked_mul(ITEM_MASTER_RECORD_STRIDE)?)?;
    is_readable_range(record, ITEM_MASTER_RECORD_STRIDE).then_some(record)
}

pub(crate) fn item_label_with_min_alphanumeric(label: &str, minimum: usize) -> Option<String> {
    let label = label.trim();
    if !is_useful_menu_label(label)
        || label
            .chars()
            .filter(|character| character.is_alphanumeric())
            .count()
            < minimum
    {
        return None;
    }
    Some(label.to_string())
}

pub(crate) fn choose_item_label(
    prefer_master: bool,
    display_name: Option<&str>,
    master_name: Option<&str>,
) -> Option<String> {
    let display_name = display_name.and_then(|label| item_label_with_min_alphanumeric(label, 3));
    let master_name = master_name.and_then(|label| item_label_with_min_alphanumeric(label, 2));
    if prefer_master {
        master_name.or(display_name)
    } else {
        display_name.or(master_name)
    }
}

pub(crate) unsafe fn item_instance_master_record(base: usize, record: usize) -> Option<usize> {
    if record < 0x10000 || !is_readable_range(record, ITEM_INSTANCE_MIN_SIZE) {
        return None;
    }
    let item_id = read_u32(record.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
    item_master_record(base, item_id)
}

pub(crate) unsafe fn item_master_localized_name(base: usize, master: usize) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = master
            .checked_add(ITEM_MASTER_NAME_BASE_OFFSET)?
            .checked_add(language.checked_mul(ITEM_MASTER_NAME_LANGUAGE_STRIDE)?)?;
        if let Some(label) = read_utf8_c_string(address, ITEM_MASTER_NAME_LANGUAGE_STRIDE)
            .and_then(|label| item_label_with_min_alphanumeric(&label, 2))
        {
            return Some(label);
        }
    }
    None
}

pub(crate) fn normalize_item_description(description: &str) -> Option<String> {
    let description = normalize_dialogue_message(description);
    if description.is_empty()
        || !description
            .chars()
            .any(|character| character.is_alphanumeric())
    {
        return None;
    }
    Some(description)
}

pub(crate) unsafe fn item_master_localized_description(
    base: usize,
    master: usize,
) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = master
            .checked_add(ITEM_MASTER_DESCRIPTION_BASE_OFFSET)?
            .checked_add(language.checked_mul(ITEM_MASTER_DESCRIPTION_LANGUAGE_STRIDE)?)?;
        if let Some(description) =
            read_utf8_c_string(address, ITEM_MASTER_DESCRIPTION_LANGUAGE_STRIDE)
                .and_then(|description| normalize_item_description(&description))
        {
            return Some(description);
        }
    }
    None
}

pub(crate) unsafe fn item_instance_display_name(base: usize, record: usize) -> Option<String> {
    let function_address = base.checked_add(ITEM_DISPLAY_NAME_OFFSET)?;
    if !is_readable_range(function_address, 1) {
        return None;
    }
    let display_name: ItemDisplayNameFn = std::mem::transmute(function_address);
    let address = display_name(record);
    read_utf8_c_string(address, 0x80)
        .map(|label| label.trim().to_string())
        .and_then(|label| item_label_with_min_alphanumeric(&label, 3))
}

pub(crate) unsafe fn item_instance_menu_label(
    base: usize,
    record: usize,
    prefer_master: bool,
) -> Option<(String, usize)> {
    let master = item_instance_master_record(base, record)?;
    let master_name = item_master_localized_name(base, master);
    let display_name = if prefer_master && master_name.is_some() {
        None
    } else {
        item_instance_display_name(base, record)
    };
    choose_item_label(
        prefer_master,
        display_name.as_deref(),
        master_name.as_deref(),
    )
    .map(|label| (label, master))
}

pub(crate) unsafe fn innocent_master_record(base: usize, innocent_id: u32) -> Option<usize> {
    if innocent_id == 0 {
        return None;
    }
    let table = read_usize(base.checked_add(INNOCENT_MASTER_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(INNOCENT_MASTER_TABLE_COUNT_OFFSET)?)?;
    if table < 0x10000 || count <= 0 || count > 10_000 {
        return None;
    }
    let index = binary_search_index_by_u32(innocent_id, count as usize, |index| {
        let record = table.checked_add(index.checked_mul(INNOCENT_MASTER_RECORD_STRIDE)?)?;
        read_u32(record.checked_add(INNOCENT_MASTER_ID_OFFSET)?)
    })?;
    let record = table.checked_add(index.checked_mul(INNOCENT_MASTER_RECORD_STRIDE)?)?;
    is_readable_range(record, INNOCENT_MASTER_RECORD_STRIDE).then_some(record)
}

pub(crate) unsafe fn innocent_master_localized_name(base: usize, master: usize) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = master
            .checked_add(INNOCENT_MASTER_NAME_BASE_OFFSET)?
            .checked_add(language.checked_mul(INNOCENT_MASTER_NAME_LANGUAGE_STRIDE)?)?;
        if let Some(label) = read_utf8_c_string(address, INNOCENT_MASTER_NAME_LANGUAGE_STRIDE)
            .and_then(|label| item_label_with_min_alphanumeric(&label, 2))
        {
            return Some(label);
        }
    }
    None
}

pub(crate) unsafe fn innocent_master_localized_description(
    base: usize,
    master: usize,
) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = master
            .checked_add(INNOCENT_MASTER_DESCRIPTION_BASE_OFFSET)?
            .checked_add(language.checked_mul(INNOCENT_MASTER_DESCRIPTION_LANGUAGE_STRIDE)?)?;
        if let Some(description) =
            read_utf8_c_string(address, INNOCENT_MASTER_DESCRIPTION_LANGUAGE_STRIDE)
                .and_then(|description| normalize_item_description(&description))
        {
            return Some(description);
        }
    }
    None
}

pub(crate) fn item_innocent_display_value(maximum: i32, stored: i32, state: u8) -> Option<i32> {
    if maximum <= 0 || state > 2 {
        return None;
    }
    let displayed = if state == 0 {
        stored.clamp(1, (maximum / 2).max(1))
    } else {
        stored.saturating_mul(2).clamp(1, maximum)
    };
    Some(displayed)
}

pub(crate) fn item_rank_from_code(code: i16) -> Option<i16> {
    if code <= 0 {
        return None;
    }
    let rank = code % 100;
    (rank > 0).then_some(rank)
}

pub(crate) fn item_type_label(type_code: u8) -> Option<&'static str> {
    match type_code {
        0x01 => Some("Fist weapon"),
        0x02 => Some("Sword weapon"),
        0x03 => Some("Spear weapon"),
        0x04 => Some("Bow weapon"),
        0x05 => Some("Gun weapon"),
        0x06 => Some("Axe weapon"),
        0x07 => Some("Staff weapon"),
        0x08 => Some("ATK Monster weapon"),
        0x09 => Some("INT Monster weapon"),
        0x0A => Some("Armor"),
        0x0B => Some("Belt"),
        0x0C => Some("Shoes"),
        0x0D => Some("Orb"),
        0x0E => Some("Glasses"),
        0x0F => Some("Muscle"),
        0x10 => Some("Key item"),
        0x11 => Some("Secret Scroll"),
        0x13 => Some("Emblem"),
        0x14 => Some("Recovery item"),
        0x15 => Some("Stealing Hand"),
        0x16 => Some("Item World item"),
        0x1A => Some("Interrogation item"),
        0x1B => Some("Mana potion"),
        0x1C => Some("Experience potion"),
        0x1D => Some("Stat shard"),
        0x21 => Some("Curry item"),
        0x23 => Some("Chara World item"),
        0x24 => Some("Attack item"),
        _ => None,
    }
}

pub(crate) unsafe fn item_context_detail(
    base: usize,
    item_record: usize,
    item_master: usize,
) -> Option<ItemContextDetail> {
    if !is_readable_range(item_record, ITEM_INSTANCE_RECORD_SIZE)
        || item_instance_master_record(base, item_record)? != item_master
        || !is_readable_range(item_master, ITEM_MASTER_RECORD_STRIDE)
    {
        return None;
    }

    let item_id = read_u32(item_record.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
    let type_code = read_u8(item_record.checked_add(ITEM_INSTANCE_TYPE_OFFSET)?)?;
    if read_u8(item_master.checked_add(ITEM_MASTER_TYPE_OFFSET)?)? != type_code {
        return None;
    }
    let rank_code = read_i16(item_record.checked_add(ITEM_INSTANCE_RANK_CODE_OFFSET)?)?;
    if read_i16(item_master.checked_add(ITEM_MASTER_RANK_CODE_OFFSET)?)? != rank_code {
        return None;
    }
    let level = read_i16(item_record.checked_add(ITEM_INSTANCE_LEVEL_OFFSET)?)?;
    if !(0..=9_999).contains(&level) {
        return None;
    }

    let mut stats = [0i64; 8];
    for (index, value) in stats.iter_mut().enumerate() {
        let offset = index.checked_mul(std::mem::size_of::<i64>())?;
        *value = read_i64(
            item_record
                .checked_add(ITEM_INSTANCE_STAT_BASE_OFFSET)?
                .checked_add(offset)?,
        )?;
        if value.unsigned_abs() > 9_999_999_999 {
            return None;
        }
    }

    let innocent_slots =
        read_u8(item_record.checked_add(ITEM_INSTANCE_INNOCENT_SLOT_COUNT_OFFSET)?)?;
    if usize::from(innocent_slots) > ITEM_INSTANCE_MAX_INNOCENT_SLOTS {
        return None;
    }
    let mut innocents = Vec::new();
    for index in 0..usize::from(innocent_slots) {
        let slot = item_record
            .checked_add(ITEM_INSTANCE_INNOCENT_BASE_OFFSET)?
            .checked_add(index.checked_mul(ITEM_INSTANCE_INNOCENT_STRIDE)?)?;
        let innocent_id = read_u32(slot.checked_add(ITEM_INSTANCE_INNOCENT_ID_OFFSET)?)?;
        if innocent_id == 0 {
            continue;
        }
        let master = innocent_master_record(base, innocent_id)?;
        let maximum = read_i32(master)?;
        let stored = read_i32(slot.checked_add(ITEM_INSTANCE_INNOCENT_VALUE_OFFSET)?)?;
        let state = read_u8(slot.checked_add(ITEM_INSTANCE_INNOCENT_STATE_OFFSET)?)?;
        innocents.push(ItemInnocentDetail {
            name: innocent_master_localized_name(base, master)?,
            value: item_innocent_display_value(maximum, stored, state)?,
            subdued: state != 0,
        });
    }

    Some(ItemContextDetail {
        item_id,
        description: item_master_localized_description(base, item_master),
        type_code,
        rank: item_rank_from_code(rank_code),
        level,
        rarity: read_u8(item_record.checked_add(ITEM_INSTANCE_RARITY_OFFSET)?)?,
        stats,
        move_bonus: read_u8(item_record.checked_add(ITEM_INSTANCE_MOVE_OFFSET)?)? as i8,
        jump_bonus: read_u8(item_record.checked_add(ITEM_INSTANCE_JUMP_OFFSET)?)? as i8,
        attack_range: read_u8(item_record.checked_add(ITEM_INSTANCE_RANGE_OFFSET)?)? as i8,
        counters: read_u8(item_record.checked_add(ITEM_INSTANCE_COUNTERS_OFFSET)?)?,
        critical: read_u8(item_record.checked_add(ITEM_INSTANCE_CRITICAL_OFFSET)?)?,
        innocent_slots,
        innocents,
    })
}

pub(crate) fn item_spoken_number(value: i64) -> String {
    if value < 0 {
        format!("minus {}", value.unsigned_abs())
    } else {
        value.to_string()
    }
}

pub(crate) fn item_context_detail_message(title: &str, detail: &ItemContextDetail) -> String {
    const STAT_LABELS: [&str; 8] = ["HP", "SP", "ATK", "DEF", "INT", "RES", "HIT", "SPD"];

    let mut sections = vec![title.to_string()];
    if let Some(description) = detail.description.as_deref() {
        sections.push(description.to_string());
    }
    let type_label = item_type_label(detail.type_code)
        .map(str::to_string)
        .unwrap_or_else(|| format!("Unknown type {}", detail.type_code));
    sections.push(format!("Type: {}", type_label));
    let mut metadata = Vec::new();
    if let Some(rank) = detail.rank {
        metadata.push(format!("Rank {}", rank));
    }
    metadata.push(format!("Level {}", detail.level));
    metadata.push(format!("Rarity {}", detail.rarity));
    sections.push(metadata.join(", "));

    let stats = STAT_LABELS
        .iter()
        .zip(detail.stats)
        .filter(|(_, value)| *value != 0)
        .map(|(label, value)| format!("{} {}", label, item_spoken_number(value)))
        .collect::<Vec<_>>();
    sections.push(if stats.is_empty() {
        "Stats: none".to_string()
    } else {
        format!("Stats: {}", stats.join(", "))
    });

    let mut effects = Vec::new();
    if detail.move_bonus != 0 {
        effects.push(format!(
            "Move {}",
            item_spoken_number(i64::from(detail.move_bonus))
        ));
    }
    if detail.jump_bonus != 0 {
        effects.push(format!(
            "Jump {}",
            item_spoken_number(i64::from(detail.jump_bonus))
        ));
    }
    if detail.attack_range != 0 {
        effects.push(format!(
            "Range {}",
            item_spoken_number(i64::from(detail.attack_range))
        ));
    }
    if detail.counters != 0 {
        effects.push(format!("Counters {}", detail.counters));
    }
    if detail.critical != 0 {
        effects.push(format!("Critical {} percent", detail.critical));
    }
    if !effects.is_empty() {
        sections.push(format!("Equipment effects: {}", effects.join(", ")));
    }

    if detail.innocent_slots != 0 {
        let occupied = detail.innocents.len();
        let mut innocent_section = format!(
            "Innocents: {} of {} slots occupied",
            occupied, detail.innocent_slots
        );
        if !detail.innocents.is_empty() {
            let entries = detail
                .innocents
                .iter()
                .map(|innocent| {
                    format!(
                        "{} {}, {}",
                        innocent.name,
                        innocent.value,
                        if innocent.subdued {
                            "subdued"
                        } else {
                            "unsubdued"
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join("; ");
            innocent_section.push_str(": ");
            innocent_section.push_str(&entries);
        }
        sections.push(innocent_section);
    }

    format!(
        "{}.",
        sections
            .iter()
            .map(|section| section.trim_end_matches(['.', '!', '?']))
            .collect::<Vec<_>>()
            .join(". ")
    )
}

pub(crate) fn character_weapon_mastery_progress(
    total_points: i32,
    level: u8,
) -> Option<(i32, i32)> {
    if total_points < 0 || level > 101 || level == 101 {
        return None;
    }
    let level = i64::from(level);
    let threshold = 1_200i64
        .checked_mul(level)?
        .checked_add(300i64.checked_mul(level.checked_mul(level.checked_add(1)?)? / 2)?)?;
    let current = i64::from(total_points).checked_sub(threshold)?;
    let needed = 300i64.checked_mul(level.checked_add(5)?)?;
    if current < 0 || current > needed {
        return None;
    }
    Some((i32::try_from(current).ok()?, i32::try_from(needed).ok()?))
}

pub(crate) unsafe fn character_status_detail(
    module: usize,
    character: usize,
) -> Option<CharacterStatusDetail> {
    if character < 0x10000 || !is_readable_range(character, CHARACTER_STATUS_READ_LEN) {
        return None;
    }

    let personal_name = read_c_string(character.checked_add(BATTLE_CHARACTER_NAME_OFFSET)?, 96);
    let class_name = read_c_string(
        character.checked_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET)?,
        96,
    )
    .filter(|value| !value.is_empty());
    let name = choose_character_row_label(personal_name, class_name.clone())?;
    let class_name = class_name.filter(|value| value != &name);

    let level = read_i16(character.checked_add(BATTLE_CHARACTER_LEVEL_OFFSET)?)?;
    let current_hp = read_i64(character.checked_add(BATTLE_CHARACTER_CURRENT_HP_OFFSET)?)?;
    let current_sp = read_i64(character.checked_add(BATTLE_CHARACTER_CURRENT_SP_OFFSET)?)?;
    if !(1..=9_999).contains(&level) || current_hp < 0 || current_sp < 0 {
        return None;
    }

    let mut stats = [0i64; 8];
    for (index, value) in stats.iter_mut().enumerate() {
        *value = read_i64(
            character
                .checked_add(CHARACTER_STATUS_STAT_BASE_OFFSET)?
                .checked_add(index.checked_mul(std::mem::size_of::<i64>())?)?,
        )?;
        if *value < 0 || value.unsigned_abs() > 9_999_999_999_999_999 {
            return None;
        }
    }
    if stats[0] == 0 || stats[1] == 0 {
        return None;
    }

    let movement = [
        read_u8(character.checked_add(CHARACTER_MOVE_OFFSET)?)?,
        read_u8(character.checked_add(CHARACTER_JUMP_OFFSET)?)?,
        read_u8(character.checked_add(CHARACTER_ATTACK_RANGE_OFFSET)?)?,
        read_u8(character.checked_add(CHARACTER_THROW_OFFSET)?)?,
        read_u8(character.checked_add(CHARACTER_COUNTER_OFFSET)?)?,
        read_u8(character.checked_add(CHARACTER_CRITICAL_OFFSET)?)?,
    ];

    let mut elemental_resistances = [0i8; 4];
    for (index, resistance) in elemental_resistances.iter_mut().enumerate() {
        *resistance = read_u8(
            character
                .checked_add(CHARACTER_ELEMENT_RESISTANCE_OFFSET)?
                .checked_add(index)?,
        )? as i8;
    }

    let resistance_address = module.checked_add(CHARACTER_WEAPON_RESISTANCE_FUNCTION_OFFSET)?;
    if !is_readable_range(resistance_address, 1) {
        return None;
    }
    let weapon_resistance: CharacterWeaponResistanceFn = std::mem::transmute(resistance_address);
    let mut weapon_resistances = [0i32; 8];
    for (index, resistance) in weapon_resistances.iter_mut().enumerate() {
        *resistance = weapon_resistance(character, index as u16);
        if !(-9_999..=9_999).contains(resistance) {
            return None;
        }
    }

    let effective_mastery_address =
        module.checked_add(CHARACTER_EFFECTIVE_MASTERY_FUNCTION_OFFSET)?;
    if !is_readable_range(effective_mastery_address, 1) {
        return None;
    }
    let effective_mastery: CharacterEffectiveMasteryFn =
        std::mem::transmute(effective_mastery_address);
    let mut weapon_masteries = Vec::with_capacity(CHARACTER_WEAPON_MASTERY_COUNT);
    for index in 0..CHARACTER_WEAPON_MASTERY_COUNT {
        let entry = character
            .checked_add(CHARACTER_WEAPON_MASTERY_BASE_OFFSET)?
            .checked_add(index.checked_mul(CHARACTER_WEAPON_MASTERY_STRIDE)?)?;
        if read_u8(entry.checked_add(CHARACTER_WEAPON_MASTERY_AVAILABLE_OFFSET)?)? == 0 {
            continue;
        }
        let total_points = read_i32(entry)?;
        let level = read_u8(entry.checked_add(CHARACTER_WEAPON_MASTERY_LEVEL_OFFSET)?)?;
        if total_points < 0 || level > 101 {
            return None;
        }
        let grade = effective_mastery(index as u8, character);
        if !(-128..=127).contains(&grade) {
            return None;
        }
        weapon_masteries.push(CharacterWeaponMasteryDetail {
            weapon_index: index as u8,
            grade: grade as i16,
            level,
            progress: character_weapon_mastery_progress(total_points, level),
        });
    }

    let mut aptitudes = [0i16; 8];
    for (index, aptitude) in aptitudes.iter_mut().enumerate() {
        *aptitude = read_i16(
            character
                .checked_add(CHARACTER_APTITUDE_OFFSET)?
                .checked_add(index.checked_mul(std::mem::size_of::<i16>())?)?,
        )?;
        if !(-9_999..=9_999).contains(aptitude) {
            return None;
        }
    }

    let mut equipment = Vec::with_capacity(CHARACTER_EQUIPMENT_SLOT_COUNT);
    for index in 0..CHARACTER_EQUIPMENT_SLOT_COUNT {
        let item = character
            .checked_add(CHARACTER_EQUIPMENT_BASE_OFFSET)?
            .checked_add(index.checked_mul(ITEM_INSTANCE_RECORD_SIZE)?)?;
        let item_id = read_u32(item.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
        equipment.push(if item_id == 0 {
            None
        } else {
            Some(
                item_instance_menu_label(module, item, false)
                    .map(|(label, _)| label)
                    .unwrap_or_else(|| format!("Item {}", item_id)),
            )
        });
    }

    Some(CharacterStatusDetail {
        name,
        class_name,
        level,
        current_hp,
        current_sp,
        stats,
        movement,
        elemental_resistances,
        weapon_resistances,
        weapon_masteries,
        aptitudes,
        equipment,
    })
}

pub(crate) fn character_status_sections(detail: &CharacterStatusDetail) -> Vec<String> {
    let mut sections = character_status_stat_sections(detail);
    sections.extend(character_status_resistance_sections(detail));
    if let Some(mastery) = character_status_mastery_section(detail) {
        sections.push(mastery);
    }
    sections.push(character_status_aptitudes_section(detail));
    sections.push(character_status_equipment_section(detail));
    sections
}

pub(crate) fn character_status_stat_sections(detail: &CharacterStatusDetail) -> Vec<String> {
    const STAT_LABELS: [&str; 6] = ["ATK", "DEF", "INT", "RES", "HIT", "SPD"];

    let mut sections = Vec::with_capacity(6);
    if let Some(class_name) = detail.class_name.as_deref() {
        sections.push(format!("Class {}", class_name));
    }
    sections.push(format!("Level {}", detail.level));
    sections.push(format!("HP {} of {}", detail.current_hp, detail.stats[0]));
    sections.push(format!("SP {} of {}", detail.current_sp, detail.stats[1]));
    sections.push(format!(
        "Stats: {}",
        STAT_LABELS
            .iter()
            .zip(detail.stats[2..].iter())
            .map(|(label, value)| format!("{} {}", label, value))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    sections.push(format!(
        "Movement: move {}, jump {}, attack range {}, throw {}, counters {}, critical {} percent",
        detail.movement[0],
        detail.movement[1],
        detail.movement[2],
        detail.movement[3],
        detail.movement[4],
        detail.movement[5]
    ));
    sections
}

pub(crate) fn character_status_resistance_sections(detail: &CharacterStatusDetail) -> Vec<String> {
    const ELEMENT_LABELS: [&str; 4] = ["fire", "water", "wind", "star"];
    const WEAPON_LABELS: [&str; 8] = [
        "fist", "sword", "spear", "bow", "gun", "axe", "staff", "monster",
    ];

    let mut sections = Vec::with_capacity(2);
    sections.push(format!(
        "Element resistances: {}",
        ELEMENT_LABELS
            .iter()
            .zip(detail.elemental_resistances)
            .map(|(label, value)| {
                format!("{} {} percent", label, item_spoken_number(i64::from(value)))
            })
            .collect::<Vec<_>>()
            .join(", ")
    ));
    sections.push(format!(
        "Weapon resistances: {}",
        WEAPON_LABELS
            .iter()
            .zip(detail.weapon_resistances)
            .map(|(label, value)| {
                format!("{} {} percent", label, item_spoken_number(i64::from(value)))
            })
            .collect::<Vec<_>>()
            .join(", ")
    ));
    sections
}

pub(crate) fn character_status_mastery_section(detail: &CharacterStatusDetail) -> Option<String> {
    const MASTERY_LABELS: [&str; 10] = [
        "fist",
        "sword",
        "spear",
        "bow",
        "gun",
        "axe",
        "staff",
        "ATK monster",
        "INT monster",
        "armor",
    ];

    (!detail.weapon_masteries.is_empty()).then(|| {
        format!(
            "Weapon mastery: {}",
            detail
                .weapon_masteries
                .iter()
                .filter_map(|mastery| {
                    let label = MASTERY_LABELS.get(usize::from(mastery.weapon_index))?;
                    let mut value = format!(
                        "{} {}, level {}",
                        label,
                        recruiter_weapon_mastery_grade(mastery.grade),
                        mastery.level
                    );
                    if let Some((current, needed)) = mastery.progress {
                        value.push_str(&format!(", progress {} of {}", current, needed));
                    } else if mastery.level == 101 {
                        value.push_str(", mastered");
                    }
                    Some(value)
                })
                .collect::<Vec<_>>()
                .join("; ")
        )
    })
}

pub(crate) fn character_status_aptitudes_section(detail: &CharacterStatusDetail) -> String {
    const APTITUDE_LABELS: [&str; 8] = ["HP", "SP", "ATK", "DEF", "INT", "RES", "HIT", "SPD"];

    format!(
        "Aptitudes: {}",
        APTITUDE_LABELS
            .iter()
            .zip(detail.aptitudes)
            .map(|(label, value)| format!("{} {} percent", label, value))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub(crate) fn character_status_equipment_section(detail: &CharacterStatusDetail) -> String {
    const EQUIPMENT_LABELS: [&str; 5] =
        ["main weapon", "sub weapon", "armor 1", "armor 2", "armor 3"];

    format!(
        "Equipment: {}",
        EQUIPMENT_LABELS
            .iter()
            .zip(detail.equipment.iter())
            .map(|(slot, item)| { format!("{} {}", slot, item.as_deref().unwrap_or("none")) })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub(crate) fn character_status_detail_message(detail: &CharacterStatusDetail) -> String {
    let mut sections = vec![detail.name.clone()];
    sections.extend(character_status_sections(detail));
    format!("{}.", sections.join(". "))
}

pub(crate) fn append_character_status_detail(message: &mut String, detail: &CharacterStatusDetail) {
    for section in character_status_sections(detail) {
        message.push(' ');
        message.push_str(&section);
        message.push('.');
    }
}

pub(crate) unsafe fn item_record_menu_label(row: usize) -> Option<String> {
    let record = read_usize(row)?;
    let base = module_base().ok()?;
    item_instance_menu_label(base, record, false).map(|(label, _)| label)
}

pub(crate) unsafe fn character_master_record(base: usize, character_id: i32) -> Option<usize> {
    indexed_database_record(
        base,
        CHARACTER_MASTER_LOOKUP_OFFSET,
        CHARACTER_MASTER_DESCRIPTOR_OFFSET,
        CHARACTER_MASTER_TABLE_PTR_OFFSET,
        CHARACTER_MASTER_TABLE_COUNT_OFFSET,
        CHARACTER_MASTER_RECORD_STRIDE,
        character_id,
    )
}

pub(crate) unsafe fn character_master_localized_field(
    base: usize,
    record: usize,
    field_offset: usize,
    language_stride: usize,
) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = record
            .checked_add(field_offset)?
            .checked_add(language.checked_mul(language_stride)?)?;
        if let Some(text) = read_utf8_c_string(address, language_stride)
            .and_then(|text| normalize_record_panel_text(&text))
        {
            return Some(text);
        }
    }
    None
}

pub(crate) unsafe fn character_master_name(
    base: usize,
    character_id: i32,
    prefer_title: bool,
) -> Option<String> {
    let record = character_master_record(base, character_id)?;
    let family = character_master_localized_field(
        base,
        record,
        CHARACTER_MASTER_FAMILY_NAME_BASE_OFFSET,
        CHARACTER_MASTER_FAMILY_NAME_LANGUAGE_STRIDE,
    );
    let title = character_master_localized_field(
        base,
        record,
        CHARACTER_MASTER_TITLE_BASE_OFFSET,
        CHARACTER_MASTER_TITLE_LANGUAGE_STRIDE,
    );
    if prefer_title {
        title.or(family)
    } else {
        family.or(title)
    }
}

pub(crate) unsafe fn stage_master_name(base: usize, stage_id: i32) -> Option<String> {
    let record = indexed_database_record(
        base,
        STAGE_MASTER_LOOKUP_OFFSET,
        STAGE_MASTER_DESCRIPTOR_OFFSET,
        STAGE_MASTER_TABLE_PTR_OFFSET,
        STAGE_MASTER_TABLE_COUNT_OFFSET,
        STAGE_MASTER_RECORD_STRIDE,
        stage_id,
    )?;
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = record
            .checked_add(STAGE_MASTER_NAME_BASE_OFFSET)?
            .checked_add(language.checked_mul(STAGE_MASTER_NAME_LANGUAGE_STRIDE)?)?;
        if let Some(name) = read_utf8_c_string(address, STAGE_MASTER_NAME_LANGUAGE_STRIDE)
            .and_then(|name| normalize_record_panel_text(&name))
        {
            return Some(name);
        }
    }
    None
}

pub(crate) unsafe fn character_help_record(base: usize, id: i32) -> Option<usize> {
    if id <= 0 {
        return None;
    }
    let lookup_address = base.checked_add(CHARACTER_HELP_LOOKUP_OFFSET)?;
    if !is_readable_range(lookup_address, 1) {
        return None;
    }
    let lookup: CharacterHelpLookupFn = std::mem::transmute(lookup_address);
    let record = lookup(0, id);
    (record >= 0x10000 && is_readable_range(record, CHARACTER_HELP_RECORD_STRIDE)).then_some(record)
}

pub(crate) unsafe fn battle_item_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    let focus = battle_item_focus().lock().ok()?.as_ref().copied()?;
    let (manager, kind) = active_battle_manager(module)?;
    if manager != focus.manager || kind != BATTLE_ITEM_LIST_MANAGER_KIND {
        return None;
    }
    let selection = shop_list_selection(module, focus.control)?;
    let (label, item_master) = item_instance_menu_label(module, selection.item_record, false)?;
    if item_master != selection.item_master {
        return None;
    }
    let detail = item_context_detail(module, selection.item_record, selection.item_master)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::BattleItem,
        message: item_context_detail_message(&format!("Battle Item: {}", label), &detail),
    })
}

pub(crate) unsafe fn battle_item_list_is_active(module: usize) -> bool {
    active_battle_manager(module).is_some_and(|(_, kind)| kind == BATTLE_ITEM_LIST_MANAGER_KIND)
}

pub(crate) unsafe fn shop_item_context_detail(module: usize) -> Option<ContextDetailAnnouncement> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SHOP {
        return None;
    }
    let snapshot = build_shop_speech_snapshot(module)?;
    let detail = item_context_detail(module, snapshot.item_record, snapshot.item_master)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::ShopItem,
        message: item_context_detail_message(&snapshot.label, &detail),
    })
}

pub(crate) unsafe fn compact_control_selected_item(
    module: usize,
    control: usize,
) -> Option<(usize, usize, String)> {
    if control < 0x10000
        || !is_readable_range(control, MENU_SELECTED_FIELD_OFFSET.saturating_add(4))
    {
        return None;
    }
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if count <= 0 || count > 2_000 || selected < 0 || selected >= count {
        return None;
    }
    let trampoline = MENU_SELECTED_ROW_TRAMPOLINE.load(Ordering::SeqCst);
    if trampoline == 0 {
        return None;
    }
    let resolver: MenuSelectedRowFn = std::mem::transmute(trampoline);
    let row = resolver(control);
    if row < 0x10000 || !is_readable_range(row, MENU_COMPACT_ROW_LEN) {
        return None;
    }
    let item_record = read_usize(row)?;
    let (label, item_master) = item_instance_menu_label(module, item_record, false)?;
    Some((item_record, item_master, label))
}

pub(crate) unsafe fn current_context_detail(
    module: usize,
    frame: u64,
) -> Option<ContextDetailAnnouncement> {
    items_screen_context_detail(module, frame)
        .or_else(|| battle_item_context_detail(module))
        .or_else(|| battle_bonus_list_context_detail(module))
        .or_else(|| recruiter_class_context_detail(module))
        .or_else(|| shop_item_context_detail(module))
        .or_else(|| innocent_shop_context_detail(module))
        .or_else(|| skill_shop_context_detail(module))
        .or_else(|| assembly_class_context_detail(module))
        .or_else(|| strategy_assembly_room_action_context_detail(module))
        .or_else(|| strategy_assembly_context_detail(module))
        .or_else(|| cheat_shop_context_detail(module))
        .or_else(|| squad_shop_context_detail(module))
        .or_else(|| interrogation_context_detail(module))
        .or_else(|| equipment_item_context_detail(module))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HubQueryUiOwner {
    Settings,
    MainMenu,
}

impl HubQueryUiOwner {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::MainMenu => "main_menu",
        }
    }

    pub(crate) fn blocked_message(self) -> &'static str {
        match self {
            Self::Settings => "Settings screen active. Hub selection is unavailable.",
            Self::MainMenu => {
                "Main Menu active. Close it before using Pocket Netherworld selection."
            }
        }
    }
}

pub(crate) fn ui_owner_heartbeat_is_current(frame: u64, last_frame: u64) -> bool {
    last_frame != 0
        && last_frame <= frame
        && frame.saturating_sub(last_frame) <= UI_OWNER_HEARTBEAT_MAX_AGE_FRAMES
}

pub(crate) fn hub_query_ui_owner_from_heartbeats(
    frame: u64,
    settings_last_frame: u64,
    settings_state: i32,
    main_menu_last_frame: u64,
) -> Option<HubQueryUiOwner> {
    if settings_state != SETTINGS_INACTIVE_STATE
        && ui_owner_heartbeat_is_current(frame, settings_last_frame)
    {
        Some(HubQueryUiOwner::Settings)
    } else if ui_owner_heartbeat_is_current(frame, main_menu_last_frame) {
        Some(HubQueryUiOwner::MainMenu)
    } else {
        None
    }
}

pub(crate) fn live_hub_query_ui_owner(frame: u64) -> Option<HubQueryUiOwner> {
    hub_query_ui_owner_from_heartbeats(
        frame,
        SETTINGS_UPDATE_LAST_FRAME.load(Ordering::SeqCst),
        SETTINGS_UPDATE_STATE.load(Ordering::SeqCst),
        MAIN_MENU_STATE_DISPATCH_LAST_FRAME.load(Ordering::SeqCst),
    )
}

pub(crate) unsafe fn log_hub_query_ui_state(frame: u64, key: &str, battle: bool) {
    let settings_root = SETTINGS_UPDATE_ROOT.load(Ordering::SeqCst);
    let settings_state = SETTINGS_UPDATE_STATE.load(Ordering::SeqCst);
    let settings_frame = SETTINGS_UPDATE_LAST_FRAME.load(Ordering::SeqCst);
    let main_menu_root = MAIN_MENU_STATE_DISPATCH_ROOT.load(Ordering::SeqCst);
    let main_menu_state = MAIN_MENU_STATE_DISPATCH_STATE.load(Ordering::SeqCst);
    let main_menu_frame = MAIN_MENU_STATE_DISPATCH_LAST_FRAME.load(Ordering::SeqCst);
    let owner = live_hub_query_ui_owner(frame);
    let snapshot_valid = module_base()
        .ok()
        .is_some_and(|module| build_settings_speech_snapshot(module).is_some());
    log_line(&format!(
        "hub_query_ui_state frame={} key={} battle={} owner={} facility={} settings_root=0x{:X} settings_state={} settings_last_frame={} settings_age={} settings_snapshot_valid={} main_menu_root=0x{:X} main_menu_state={} main_menu_last_frame={} main_menu_age={} main_menu_selected={}",
        frame,
        key,
        battle,
        owner.map(HubQueryUiOwner::label).unwrap_or("none"),
        facility_kind_name(FACILITY_UI_KIND.load(Ordering::SeqCst)),
        settings_root,
        settings_state,
        settings_frame,
        frame.saturating_sub(settings_frame),
        snapshot_valid,
        main_menu_root,
        main_menu_state,
        main_menu_frame,
        frame.saturating_sub(main_menu_frame),
        MAIN_MENU_CURRENT_SELECTED.load(Ordering::SeqCst),
    ));
}

pub(crate) fn facility_context_blocks_hub_activation(
    kind: usize,
    settings_owner_live: bool,
    recent_explicit_hub_selection: bool,
) -> bool {
    if kind == FACILITY_NONE {
        false
    } else if kind == FACILITY_SETTINGS {
        settings_owner_live
    } else if recent_explicit_hub_selection {
        false
    } else {
        true
    }
}

pub(crate) fn explicit_hub_selection_is_recent(frame: u64) -> bool {
    menu_control_frame_is_recent(
        frame,
        HUB_INTERACTABLE_LAST_EXPLICIT_FRAME.load(Ordering::SeqCst),
        HUB_INTERACTABLE_ACTIVATION_GRACE_FRAMES,
    )
}

pub(crate) unsafe fn announce_context_detail(frame: u64) -> bool {
    let facility_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    let module = module_base().ok();
    let announcement = module.and_then(|module| current_context_detail(module, frame));
    if let Some(announcement) = announcement {
        let spoken = speak(&announcement.message, true);
        log_line(&format!(
            "context_detail_query frame={} provider={} speech={} message={:?}",
            frame,
            context_detail_provider_name(announcement.provider),
            spoken,
            announcement.message
        ));
        return true;
    }

    let settings_owner_live = live_hub_query_ui_owner(frame) == Some(HubQueryUiOwner::Settings);
    let recent_explicit_hub_selection = explicit_hub_selection_is_recent(frame);
    if !facility_context_blocks_hub_activation(
        facility_kind,
        settings_owner_live,
        recent_explicit_hub_selection,
    ) {
        if facility_kind != FACILITY_NONE {
            let reason = if facility_kind == FACILITY_SETTINGS {
                "inactive_settings_owner"
            } else {
                "recent_hub_selection"
            };
            log_line(&format!(
                "context_detail_query frame={} provider=none context={} action=clear_and_fall_through reason={}",
                frame,
                facility_kind_name(facility_kind),
                reason
            ));
            clear_facility_ui_context();
        }
        return false;
    }
    let message = "No additional details are available for this selection yet.";
    let spoken = speak(message, true);
    log_line(&format!(
        "context_detail_query frame={} provider=none context={} speech={} message={:?}",
        frame,
        facility_kind_name(facility_kind),
        spoken,
        message
    ));
    true
}
