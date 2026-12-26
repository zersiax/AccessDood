//! Quest records, requirements and rewards.

use super::*;

pub(crate) const QUEST_UI_BUILD_OFFSET: usize = 0x7F_D980;

pub(crate) const QUEST_UI_BUILD_PATCH_LEN: usize = 15;

pub(crate) const QUEST_MASTER_LIST_RECORDS_OFFSET: usize = 0x85C50;

pub(crate) const QUEST_STATUS_LIST_RECORDS_OFFSET: usize = 0x89C30;

pub(crate) const QUEST_MASTER_TABLE_PTR_OFFSET: usize = 0x00A0_3B50;

pub(crate) const QUEST_MASTER_TABLE_COUNT_OFFSET: usize = 0x00A0_3B58;

pub(crate) const QUEST_MASTER_RECORD_STRIDE: usize = 0x1604;

pub(crate) const QUEST_MASTER_TITLE_BASE_OFFSET: usize = 0x04;

pub(crate) const QUEST_MASTER_TITLE_LANGUAGE_STRIDE: usize = 0x34;

pub(crate) const QUEST_MASTER_CATEGORY_OFFSET: usize = 0x109;

pub(crate) const QUEST_MASTER_DESCRIPTION_BASE_OFFSET: usize = 0x13E;

pub(crate) const QUEST_MASTER_DESCRIPTION_LINE_COUNT: usize = 6;

pub(crate) const QUEST_MASTER_DESCRIPTION_LINE_STRIDE: usize =
    5 * QUEST_MASTER_DESCRIPTION_LANGUAGE_STRIDE;

pub(crate) const QUEST_MASTER_TARGET_BASE_OFFSET: usize = 0x1298;

pub(crate) const QUEST_MASTER_AMOUNT_BASE_OFFSET: usize = 0x12A4;

pub(crate) const QUEST_MASTER_EXTRA_TYPE_BASE_OFFSET: usize = 0x12B0;

pub(crate) const QUEST_MASTER_EXTRA_VALUE_BASE_OFFSET: usize = 0x12B4;

pub(crate) const QUEST_MASTER_INLINE_TARGET_BASE_OFFSET: usize = 0x12C0;

pub(crate) const QUEST_MASTER_INLINE_TARGET_STRIDE: usize =
    5 * QUEST_MASTER_INLINE_TARGET_LANGUAGE_STRIDE;

pub(crate) const QUEST_MASTER_GOAL_CAPACITY: usize = 3;

pub(crate) static QUEST_UI_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static QUEST_UI_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static QUEST_UI_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) unsafe fn quest_master_record(base: usize, quest_id: u32) -> Option<usize> {
    let table = read_usize(base.checked_add(QUEST_MASTER_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(QUEST_MASTER_TABLE_COUNT_OFFSET)?)?;
    if table < 0x10000 || count <= 0 || count > 100_000 {
        return None;
    }
    let index = binary_search_index_by_u32(quest_id, count as usize, |index| {
        let record = table.checked_add(index.checked_mul(QUEST_MASTER_RECORD_STRIDE)?)?;
        read_u32(record)
    })?;
    let record = table.checked_add(index.checked_mul(QUEST_MASTER_RECORD_STRIDE)?)?;
    is_readable_range(record, QUEST_MASTER_RECORD_STRIDE).then_some(record)
}

pub(crate) unsafe fn quest_master_title(base: usize, master: usize) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = master
            .checked_add(QUEST_MASTER_TITLE_BASE_OFFSET)?
            .checked_add(language.checked_mul(QUEST_MASTER_TITLE_LANGUAGE_STRIDE)?)?;
        if let Some(title) = read_utf8_c_string(address, QUEST_MASTER_TITLE_LANGUAGE_STRIDE)
            .and_then(|text| normalize_record_panel_text(&text))
        {
            return Some(title);
        }
    }
    None
}

pub(crate) unsafe fn quest_master_description(base: usize, master: usize) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let mut lines = Vec::new();
        for line in 0..QUEST_MASTER_DESCRIPTION_LINE_COUNT {
            let address = master
                .checked_add(QUEST_MASTER_DESCRIPTION_BASE_OFFSET)?
                .checked_add(line.checked_mul(QUEST_MASTER_DESCRIPTION_LINE_STRIDE)?)?
                .checked_add(language.checked_mul(QUEST_MASTER_DESCRIPTION_LANGUAGE_STRIDE)?)?;
            if let Some(text) =
                read_utf8_c_string(address, QUEST_MASTER_DESCRIPTION_LANGUAGE_STRIDE)
                    .and_then(|text| normalize_record_panel_text(&text))
            {
                lines.push(text);
            }
        }
        if !lines.is_empty() {
            return Some(lines.join(" "));
        }
    }
    None
}

pub(crate) unsafe fn quest_master_inline_target(
    base: usize,
    master: usize,
    goal_index: usize,
) -> Option<String> {
    if goal_index >= QUEST_MASTER_GOAL_CAPACITY {
        return None;
    }
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = master
            .checked_add(QUEST_MASTER_INLINE_TARGET_BASE_OFFSET)?
            .checked_add(goal_index.checked_mul(QUEST_MASTER_INLINE_TARGET_STRIDE)?)?
            .checked_add(language.checked_mul(QUEST_MASTER_INLINE_TARGET_LANGUAGE_STRIDE)?)?;
        if let Some(text) = read_utf8_c_string(address, QUEST_MASTER_INLINE_TARGET_LANGUAGE_STRIDE)
            .and_then(|text| normalize_record_panel_text(&text))
        {
            return Some(text);
        }
    }
    None
}

pub(crate) fn quest_detail_text(
    description: Option<String>,
    requirements: Option<String>,
) -> String {
    let mut result = String::new();
    if let Some(description) = description.filter(|description| !description.is_empty()) {
        result.push_str("Description: ");
        result.push_str(description.trim());
        if !description.ends_with(['.', '!', '?']) {
            result.push('.');
        }
    }
    if let Some(requirements) = requirements.filter(|requirements| !requirements.is_empty()) {
        if !result.is_empty() {
            result.push(' ');
        }
        result.push_str("Completion requirements: ");
        result.push_str(requirements.trim());
        if !requirements.ends_with(['.', '!', '?']) {
            result.push('.');
        }
    }
    result
}

pub(crate) fn quest_weapon_mastery_label(target: i32) -> Option<&'static str> {
    match target {
        1 => Some("Fist"),
        2 => Some("Sword"),
        3 => Some("Spear"),
        4 => Some("Bow"),
        5 => Some("Gun"),
        6 => Some("Axe"),
        7 => Some("Staff"),
        8 => Some("ATK monster weapon"),
        9 => Some("INT monster weapon"),
        10 => Some("Defense equipment"),
        _ => None,
    }
}

pub(crate) fn quest_status_label(target: i32) -> Option<&'static str> {
    match target {
        2 => Some("ATK"),
        3 => Some("DEF"),
        4 => Some("INT"),
        5 => Some("RES"),
        6 => Some("HIT"),
        7 => Some("SPD"),
        _ => None,
    }
}

pub(crate) fn quest_record_label(target: i32) -> Option<&'static str> {
    match target {
        1 => Some("Damage"),
        2 => Some("Item collection rate"),
        3 => Some("Special skill collection rate"),
        4 => Some("Mastered special skill level"),
        5 => Some("Strengthened special skill level"),
        6 => Some("Netherworld discoveries"),
        7 => Some("HL possessed"),
        8 => Some("Prisoners"),
        9 => Some("Netherworld citizens"),
        10 => Some("Netherworlds in the Netherworld Index"),
        _ => None,
    }
}

pub(crate) fn quest_class_mastery_label(target: i32) -> Option<&'static str> {
    match target {
        0x4269 => Some("Fighter"),
        0x4275 => Some("Mage"),
        0x4281 => Some("Brawler"),
        0x428D => Some("Healer"),
        0x4299 => Some("Thief"),
        0x429F => Some("Maid"),
        0x42A5 => Some("Archer"),
        0x42AB => Some("Gunner"),
        0x42B1 => Some("Ninja"),
        0x42B7 => Some("Lady Samurai"),
        0x42BD => Some("Armor Knight"),
        0x42C3 => Some("Magic Knight"),
        0x42C9 => Some("Celestial Host"),
        0x42CF => Some("Professor"),
        0x42D5 => Some("Wrestler"),
        0x42DB => Some("Pirate"),
        0x42E1 => Some("Sage"),
        0x42E7 => Some("Dark Knight"),
        _ => None,
    }
}

pub(crate) fn quest_chara_world_difficulty(target: i32) -> Option<&'static str> {
    match target {
        1 => Some("Demon"),
        2 => Some("Demon Lord"),
        3 => Some("Overlord"),
        _ => None,
    }
}

pub(crate) fn quest_rarity_requirement(value: i32) -> Option<&'static str> {
    match value {
        0 => Some("common or better"),
        1 => Some("rare or better"),
        2 => Some("legendary or better"),
        3 => Some("epic"),
        _ => None,
    }
}

pub(crate) fn quest_times_phrase(amount: i32) -> String {
    if amount == 1 {
        "1 time".to_string()
    } else {
        format!("{} times", amount)
    }
}

pub(crate) unsafe fn quest_goal_fields(master: usize, index: usize) -> Option<(i32, i32, u8, i32)> {
    if index >= QUEST_MASTER_GOAL_CAPACITY {
        return None;
    }
    let target = read_i32(
        master
            .checked_add(QUEST_MASTER_TARGET_BASE_OFFSET)?
            .checked_add(index.checked_mul(size_of::<i32>())?)?,
    )?;
    let amount = read_i32(
        master
            .checked_add(QUEST_MASTER_AMOUNT_BASE_OFFSET)?
            .checked_add(index.checked_mul(size_of::<i32>())?)?,
    )?;
    let extra_type = read_u8(
        master
            .checked_add(QUEST_MASTER_EXTRA_TYPE_BASE_OFFSET)?
            .checked_add(index)?,
    )?;
    let extra_value = read_i32(
        master
            .checked_add(QUEST_MASTER_EXTRA_VALUE_BASE_OFFSET)?
            .checked_add(index.checked_mul(size_of::<i32>())?)?,
    )?;
    Some((target, amount, extra_type, extra_value))
}

pub(crate) unsafe fn quest_item_target_name(
    base: usize,
    master: usize,
    index: usize,
    target: i32,
    extra_type: u8,
) -> String {
    if (5..=7).contains(&extra_type) {
        if let Some(name) = quest_master_inline_target(base, master, index) {
            return name;
        }
    }
    if target < 0 {
        return "any item".to_string();
    }
    u32::try_from(target)
        .ok()
        .and_then(|target| item_master_record(base, target))
        .and_then(|record| item_master_localized_name(base, record))
        .unwrap_or_else(|| format!("item {}", target))
}

pub(crate) unsafe fn quest_kill_requirements(
    base: usize,
    master: usize,
    category: u8,
) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, extra_type, extra_value) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let mut goal = if target < 0 {
            format!("Defeat {} enemies", amount)
        } else {
            let name = character_master_name(base, target, category == 1)
                .unwrap_or_else(|| format!("target {}", target));
            format!("Defeat {} {}", name, quest_times_phrase(amount))
        };
        if extra_type == 1 && extra_value > 0 {
            goal.push_str(&format!(", level {} or higher", extra_value));
        } else if extra_type == 2 && extra_value > 0 {
            let stage = stage_master_name(base, extra_value)
                .unwrap_or_else(|| format!("stage {}", extra_value));
            goal.push_str(&format!(", on {}", stage));
        }
        goals.push(goal);
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_item_requirements(base: usize, master: usize) -> Option<String> {
    let mut entries = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, extra_type, extra_value) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let name = quest_item_target_name(base, master, index, target, extra_type);
        entries.push((name, amount, extra_type, extra_value, target > 10_000));
    }
    if entries.is_empty() {
        return None;
    }

    if entries.len() > 1
        && entries.iter().all(|entry| entry.2 == 8)
        && entries.iter().all(|entry| entry.1 == entries[0].1)
    {
        let names = entries
            .iter()
            .map(|entry| entry.0.as_str())
            .collect::<Vec<_>>()
            .join(" or ");
        return Some(format!("Collect {} of either {}", entries[0].1, names));
    }

    Some(
        entries
            .into_iter()
            .map(|(name, amount, extra_type, extra_value, carnage)| {
                let mut goal = format!("Collect {} {}", amount, name);
                if matches!(extra_type, 3 | 6) {
                    if let Some(rarity) = quest_rarity_requirement(extra_value) {
                        goal.push_str(&format!(", rarity {}", rarity));
                    }
                } else if extra_type == 4 && extra_value > 0 {
                    goal.push_str(&format!(", level {} or higher", extra_value));
                }
                if carnage {
                    goal.push_str(", Carnage item");
                }
                goal
            })
            .collect::<Vec<_>>()
            .join("; "),
    )
}

pub(crate) unsafe fn quest_stage_requirements(base: usize, master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, extra_type, extra_value) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let stage = if target < 0 {
            "any stage".to_string()
        } else {
            stage_master_name(base, target).unwrap_or_else(|| format!("stage {}", target))
        };
        let mut goal = format!("Clear {} {}", stage, quest_times_phrase(amount));
        if extra_type == 9 {
            goal.push_str(", Carnage difficulty");
        } else if extra_type == 10 && extra_value > 0 {
            goal.push_str(&format!(", within {} turns", extra_value));
        }
        goals.push(goal);
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_race_level_requirements(base: usize, master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, _, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let name = if target == 240 {
            "Asagi".to_string()
        } else {
            character_master_name(base, target, false).unwrap_or_else(|| format!("race {}", target))
        };
        goals.push(format!("Raise {} to level {} or higher", name, amount));
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_weapon_mastery_requirements(master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, _, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let label = quest_weapon_mastery_label(target)
            .map(str::to_string)
            .unwrap_or_else(|| format!("mastery {}", target));
        goals.push(format!("Reach {} mastery level {}", label, amount));
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_status_requirements(master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, _, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let label = quest_status_label(target)
            .map(str::to_string)
            .unwrap_or_else(|| format!("status {}", target));
        goals.push(format!("Reach {} {}", label, amount));
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_record_requirements(master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, extra_type, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let label = quest_record_label(target)
            .map(str::to_string)
            .unwrap_or_else(|| format!("record category {}", target));
        let goal = match target {
            1 => format!("Deal {} damage", amount),
            2 | 3 => format!("Reach {} {} percent", label, amount),
            4 | 5 => format!("Reach {} {}", label, amount),
            6 if extra_type == 11 => format!("Reach {} rank {} or better", label, amount),
            7 => format!("Possess {} HL", amount),
            _ => format!("Reach {} {}", label, amount),
        };
        goals.push(goal);
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_class_mastery_requirements(master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, _, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount < 0 {
            continue;
        }
        let label = quest_class_mastery_label(target)
            .map(str::to_string)
            .unwrap_or_else(|| format!("class {}", target));
        goals.push(format!(
            "Reach {} class rank {} or better",
            label,
            amount.saturating_add(1)
        ));
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_chara_world_requirements(master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, _, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let difficulty = quest_chara_world_difficulty(target)
            .map(str::to_string)
            .unwrap_or_else(|| format!("difficulty {}", target));
        goals.push(format!(
            "Clear Chara World on {} difficulty {}",
            difficulty,
            quest_times_phrase(amount)
        ));
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_inline_requirements(base: usize, master: usize) -> Option<String> {
    let mut goals = Vec::new();
    for index in 0..QUEST_MASTER_GOAL_CAPACITY {
        let (target, amount, _, _) = quest_goal_fields(master, index)?;
        if target == 0 {
            break;
        }
        if amount <= 0 {
            continue;
        }
        let label = quest_master_inline_target(base, master, index)
            .unwrap_or_else(|| "the listed condition".to_string());
        goals.push(format!("Complete {} {}", label, quest_times_phrase(amount)));
    }
    (!goals.is_empty()).then(|| goals.join("; "))
}

pub(crate) unsafe fn quest_master_requirements(base: usize, master: usize) -> Option<String> {
    let category = read_u8(master.checked_add(QUEST_MASTER_CATEGORY_OFFSET)?)?;
    match category {
        0 | 1 => quest_kill_requirements(base, master, category),
        2 | 3 => quest_item_requirements(base, master),
        4 => quest_stage_requirements(base, master),
        6 => quest_race_level_requirements(base, master),
        7 => quest_weapon_mastery_requirements(master),
        8 => quest_status_requirements(master),
        10 => quest_record_requirements(master),
        11 => quest_class_mastery_requirements(master),
        12 => quest_chara_world_requirements(master),
        13 => quest_inline_requirements(base, master),
        _ => Some("Complete the listed quest goal".to_string()),
    }
}

pub(crate) unsafe fn build_quest_speech_snapshot(base: usize) -> Option<RecordPanelSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_QUEST
        || !facility_common_record_panel_is_active(base)
    {
        return None;
    }
    let root = QUEST_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000 {
        return None;
    }
    let mode = read_i32(root.checked_add(QUEST_TOP_LEVEL_SELECTED_OFFSET)?)?;
    let (kind, count_offset, selected_offset, records_offset, maximum_count) = match mode {
        0 => (
            RecordPanelKind::QuestAccept,
            QUEST_MASTER_LIST_COUNT_OFFSET,
            QUEST_MASTER_LIST_SELECTED_OFFSET,
            QUEST_MASTER_LIST_RECORDS_OFFSET,
            1_020,
        ),
        1 => (
            RecordPanelKind::QuestReview,
            QUEST_STATUS_LIST_COUNT_OFFSET,
            QUEST_STATUS_LIST_SELECTED_OFFSET,
            QUEST_STATUS_LIST_RECORDS_OFFSET,
            10,
        ),
        _ => return None,
    };
    let count = read_i32(root.checked_add(count_offset)?)?;
    let selected = read_i32(root.checked_add(selected_offset)?)?;
    if count <= 0 || count > maximum_count || selected < 0 || selected >= count {
        return None;
    }
    let source_record = read_usize(
        root.checked_add(records_offset)?
            .checked_add((selected as usize).checked_mul(size_of::<usize>())?)?,
    )?;
    if source_record < 0x10000 || !is_readable_range(source_record, 4) {
        return None;
    }
    let quest_id = read_u32(source_record)?;
    let catalog_record = quest_master_record(base, quest_id)?;
    let label = quest_master_title(base, catalog_record)?;
    let description = quest_detail_text(
        quest_master_description(base, catalog_record),
        quest_master_requirements(base, catalog_record),
    );

    Some(RecordPanelSpeechSnapshot {
        kind,
        root,
        context: mode,
        context_count: 2,
        control: root.checked_add(0x98)?,
        selected,
        count,
        source_record,
        catalog_record,
        record_id: i32::try_from(quest_id).ok()?,
        label,
        description,
        setting_id: None,
        value: None,
        value_text: None,
    })
}

pub(crate) fn install_quest_ui_build_hook() -> Result<(), String> {
    if QUEST_UI_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + QUEST_UI_BUILD_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "quest UI build",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x6C, 0x24, 0x18, 0x48, 0x89, 0x74, 0x24,
                0x20,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_quest_ui_build as *mut c_void,
            QUEST_UI_BUILD_PATCH_LEN,
        )?;
        QUEST_UI_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        QUEST_UI_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "quest UI build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_quest_ui_build(root: usize) {
    let call = QUEST_UI_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = QUEST_UI_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = QUEST_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_QUEST, root);
    if previous_root != root || previous_kind != FACILITY_QUEST || call <= 3 {
        log_line(&format!(
            "quest_ui_build captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}
