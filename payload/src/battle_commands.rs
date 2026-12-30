//! Battle menus, commands and skills.

use super::*;

pub(crate) const BATTLE_ACTOR_ABILITY_IDS_OFFSET: usize = 0xB70;

pub(crate) const BATTLE_ACTOR_ABILITY_COUNT_OFFSET: usize = 0xBB0;

pub(crate) const BATTLE_ACTOR_MAX_ABILITY_COUNT: usize = 32;

pub(crate) const BATTLE_ABILITY_EFFECT_TABLE_OFFSET: usize = 0xA7_2710;

pub(crate) const BATTLE_ABILITY_EFFECT_RECORD_STRIDE: usize = 0x3D;

pub(crate) const BATTLE_ABILITY_SP_EFFECT_OFFSET: usize = 0x28;

pub(crate) const BATTLE_ABILITY_MAX_ID: usize = 0x4007;

pub(crate) const BATTLE_FORECAST_RULE_FLAGS_OFFSET: usize = 0x4FC_CD0C;

pub(crate) const BATTLE_FORECAST_IGNORE_TARGET_SP_TRAITS_FLAG: u8 = 0x40;

pub(crate) const BATTLE_SKILL_COUNT_OFFSET: usize = 0x14C;

pub(crate) const BATTLE_SKILL_SELECTED_OFFSET: usize = 0x1D0;

pub(crate) const BATTLE_SKILL_ROWS_OFFSET: usize = 0x218;

pub(crate) const BATTLE_SKILL_ROW_STRIDE: usize = 0x20;

pub(crate) const BATTLE_SKILL_ROW_UNAVAILABLE_OFFSET: usize = 0x10;

pub(crate) const BATTLE_SKILL_ROW_VARIANT_OFFSET: usize = 0x18;

pub(crate) const BATTLE_SKILL_MAX_ENTRIES: usize = 512;

pub(crate) const BATTLE_SKILL_COST_FUNCTION_OFFSET: usize = 0x1D_7550;

pub(crate) const BATTLE_SKILL_CURSOR_SUBOBJECT_OFFSET: usize = 0x4230;

pub(crate) const BATTLE_SKILL_MANAGER_PTR_OFFSET: usize = 0x108;

pub(crate) const BATTLE_SKILL_UI_PTR_OFFSET: usize = 0x118;

pub(crate) const BATTLE_SKILL_CONTROLLER_KIND_OFFSET: usize = 0x14;

pub(crate) const BATTLE_SKILL_LIST_CONTROLLER_KIND: i32 = 1;

pub(crate) const BATTLE_SKILL_RANGE_TYPE_CONTROLLER_KIND: i32 = 2;

pub(crate) const BATTLE_SKILL_RANGE_TYPE_SELECTED_OFFSET: usize = 0x9014;

pub(crate) const BATTLE_SKILL_CASTING_RANGE_OFFSET: usize = 0x9018;

pub(crate) const BATTLE_SKILL_ATTACK_MAP_ORIENTATION_OFFSET: usize = 0x901C;

pub(crate) const BATTLE_SKILL_RANGE_TYPE_COUNT_OFFSET: usize = 0x9020;

pub(crate) const BATTLE_SKILL_MAX_RANGE_TYPES: i32 = 9;

pub(crate) const BATTLE_SKILL_MAX_CASTING_RANGE: i32 = 18;

pub(crate) const BATTLE_SKILL_HELP_BASE_OFFSET: usize = 0x0C;

pub(crate) const BATTLE_SKILL_HELP_LANGUAGE_STRIDE: usize = 0x94;

pub(crate) const BATTLE_SKILL_NAME_BASE_OFFSET: usize = 0x2F0;

pub(crate) const BATTLE_SKILL_NAME_LANGUAGE_STRIDE: usize = 0x30;

pub(crate) const BATTLE_LANGUAGE_CONTEXT_PTR_OFFSET: usize = 0x00BD_7B30;

pub(crate) const BATTLE_SKILL_TARGET_CONTROLLER_MANAGER_PTR_OFFSET: usize = 0x27810;

pub(crate) const BATTLE_SKILL_TARGET_CONTROLLER_UI_PTR_OFFSET: usize = 0x27818;

pub(crate) const BATTLE_SKILL_RESOLVED_TARGET_ROWS_OFFSET: usize = 0x13D8;

pub(crate) const BATTLE_SKILL_RESOLVED_TARGET_ROW_STRIDE: usize = 0x260;

pub(crate) const BATTLE_SKILL_RESOLVED_TARGET_COUNT_OFFSET: usize = 0x273D8;
const BATTLE_SKILL_TARGET_REASONS_OFFSET: usize = 0x08;
const BATTLE_SKILL_TARGET_RECORD_PTR_OFFSET: usize = 0x9008;

pub(crate) const BATTLE_SKILL_RESOLVED_TARGET_CAPACITY: usize = 256;

pub(crate) const BATTLE_SKILL_TARGET_CONTROLLER_READ_SIZE: usize = 0x27820;

pub(crate) type BattleSkillCostFn = unsafe extern "system" fn(usize, usize, usize, u32, i32) -> u64;

const SWITCH_WEAPON_BINDING_OFFSET: usize = 0x128;

pub(crate) static BATTLE_COMMAND_SPEECH_LAST: OnceLock<Mutex<Option<BattleCommandSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) static BATTLE_SKILL_SPEECH_LAST: OnceLock<Mutex<Option<BattleSkillSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) static BATTLE_SKILL_RANGE_TYPE_SPEECH_LAST: OnceLock<
    Mutex<Option<BattleSkillRangeTypeSpeechSnapshot>>,
> = OnceLock::new();

pub(crate) unsafe fn poll_battle_main_menu_speech(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_main_menu_speech();
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        reset_battle_main_menu_speech();
        return;
    }
    let manager_kind =
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN);
    if manager_kind != BATTLE_MAIN_MENU_MANAGER_KIND {
        reset_battle_main_menu_speech();
        return;
    }

    let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
    let selected =
        read_i32(ui.saturating_add(BATTLE_MAIN_MENU_SELECTED_OFFSET)).unwrap_or(i32::MIN);
    let help = read_c_string(ui.saturating_add(BATTLE_CONTEXT_HELP_OFFSET), 0x200)
        .map(|text| normalize_dialogue_message(&text))
        .unwrap_or_default();
    let Some(label) = battle_main_menu_accessible_label(selected, &help) else {
        reset_battle_main_menu_speech();
        return;
    };
    let snapshot = BattleMainMenuSpeechSnapshot {
        manager,
        selected,
        label: label.clone(),
    };
    let should_speak = {
        let Ok(mut last) = BATTLE_MAIN_MENU_SPEECH_LAST
            .get_or_init(|| Mutex::new(None))
            .lock()
        else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            false
        } else {
            *last = Some(snapshot);
            true
        }
    };
    if !should_speak {
        return;
    }

    let spoken = speak(&label, true);
    log_line(&format!(
        "battle_main_menu_speak frame={} manager=0x{:X} selected={} kind={} help={:?} speech={} message={:?}",
        frame, manager, selected, manager_kind, help, spoken, label
    ));
}

pub(crate) fn battle_command_accessible_label(selected: i32, help: &str) -> Option<&'static str> {
    let lower = help.to_ascii_lowercase();
    if lower.contains("summon your netherworld") {
        return Some("Netherworld");
    }
    if lower.contains("strong skill") || lower.contains("revenge mode") {
        return Some("Overload");
    }
    if lower.contains("selected unit's weapon") {
        return Some("Magichange");
    }
    if lower.contains("where to move") {
        return Some("Move");
    }
    if lower.contains("perform attack") {
        return Some("Attack");
    }
    if lower.contains("character's skill") {
        return Some("Special Skill");
    }
    if lower.contains("target to lift") {
        return Some("Lift");
    }
    if lower.contains("throw lifted") {
        return Some("Throw");
    }
    if lower.contains("will defend") {
        return Some("Defend");
    }
    if lower.contains("use an item") {
        return Some("Item");
    }
    if lower.contains("change character's equipment") {
        return Some("Equipment");
    }
    if lower.contains("check character's stats") {
        return Some("Status");
    }

    match selected {
        0 => Some("Move"),
        1 => Some("Attack"),
        2 => Some("Special Skill"),
        4 => Some("Defend"),
        5 => Some("Item"),
        7 => Some("Equipment"),
        8 => Some("Status"),
        _ => None,
    }
}

pub(crate) fn battle_command_availability_is_unavailable(value: Option<u8>) -> bool {
    matches!(value, Some(0))
}

pub(crate) fn format_battle_command_selection(label: &str, unavailable: bool) -> String {
    if unavailable {
        format!("{}. Unavailable.", label)
    } else {
        label.to_string()
    }
}

pub(crate) fn battle_command_target_context(
    selected: i32,
    help: &str,
    unavailable: bool,
) -> Option<BattleTargetContext> {
    ((0..=8).contains(&selected)
        && !unavailable
        && battle_command_accessible_label(selected, help) == Some("Overload"))
    .then_some(BattleTargetContext::Overload)
}

pub(crate) fn reset_battle_command_speech() {
    if let Ok(mut last) = BATTLE_COMMAND_SPEECH_LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *last = None;
    }
}

/// The Attack row: what the character attacks with, and the key that swaps in
/// the sub weapon if there is one.
pub(crate) fn format_attack_command(
    main: Option<&str>,
    sub: Option<&str>,
    key: Option<&str>,
    unavailable: bool,
) -> String {
    let mut message = match main {
        Some(main) => format!("Attack with {main}."),
        None => "Attack, no weapon.".to_string(),
    };
    if unavailable {
        message.push_str(" Unavailable.");
    }
    match (sub, key) {
        (Some(sub), Some(key)) => message.push_str(&format!(" {key} switches to {sub}.")),
        (Some(sub), None) => message.push_str(&format!(" Sub weapon {sub}.")),
        (None, _) => {}
    }
    message
}

pub(crate) fn format_weapon_switch(main: Option<&str>, unavailable: bool) -> String {
    format!(
        "Switched to {}.{}",
        main.unwrap_or("no weapon"),
        if unavailable {
            " Attack unavailable."
        } else {
            ""
        }
    )
}

/// The active character's main and sub weapon records.
unsafe fn active_unit_weapons(base: usize, manager: usize) -> Option<[usize; 2]> {
    let slot = read_i32(manager.checked_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)?)
        .and_then(|slot| usize::try_from(slot).ok())
        .filter(|slot| *slot < HUB_ACTOR_POOL_COUNT)?;
    let actor = base + HUB_ACTOR_POOL_OFFSET + slot * HUB_ACTOR_STRIDE;
    let character =
        read_usize(actor + HUB_ACTOR_CHARACTER_PTR_OFFSET).filter(|value| *value >= 0x10000)?;
    let main = character + CHARACTER_EQUIPMENT_BASE_OFFSET;
    Some([main, main + ITEM_INSTANCE_RECORD_SIZE])
}

unsafe fn weapon_identity(record: usize) -> Option<(u32, i16)> {
    Some((
        read_u32(record.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?,
        read_i16(record.checked_add(ITEM_INSTANCE_LEVEL_OFFSET)?)?,
    ))
}

unsafe fn weapon_switch_key(base: usize) -> Option<&'static str> {
    read_usize(base + KEY_BINDINGS_PTR_OFFSET)
        .filter(|bindings| *bindings >= 0x10000)
        .and_then(|bindings| read_usize(bindings + SWITCH_WEAPON_BINDING_OFFSET))
        .and_then(key_code_name)
}

pub(crate) unsafe fn poll_battle_command_speech(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_command_speech();
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        reset_battle_command_speech();
        return;
    }
    let manager_kind =
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN);
    if manager_kind != BATTLE_COMMAND_MANAGER_KIND {
        reset_battle_command_speech();
        return;
    }

    let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
    let selected = read_i32(ui.saturating_add(BATTLE_COMMAND_SELECTED_OFFSET)).unwrap_or(i32::MIN);
    if !(0..=8).contains(&selected) {
        reset_battle_command_speech();
        return;
    }
    let help = read_c_string(ui.saturating_add(BATTLE_CONTEXT_HELP_OFFSET), 0x200)
        .map(|text| normalize_dialogue_message(&text))
        .unwrap_or_default();
    let Some(label) = battle_command_accessible_label(selected, &help) else {
        return;
    };
    let unavailable = battle_command_availability_is_unavailable(read_u8(
        ui.saturating_add(BATTLE_COMMAND_AVAILABILITY_OFFSET)
            .saturating_add(selected as usize),
    ));
    let records = (label == "Attack")
        .then(|| active_unit_weapons(base, manager))
        .flatten();
    let weapons =
        records.and_then(|[main, sub]| Some([weapon_identity(main)?, weapon_identity(sub)?]));
    let snapshot = BattleCommandSpeechSnapshot {
        manager,
        selected,
        label,
        unavailable,
        weapons,
    };
    let mut switched = false;
    let should_speak = {
        let Ok(mut last) = BATTLE_COMMAND_SPEECH_LAST
            .get_or_init(|| Mutex::new(None))
            .lock()
        else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            false
        } else {
            switched = last.as_ref().is_some_and(|last| {
                last.manager == manager
                    && last.selected == selected
                    && last.weapons.is_some()
                    && weapons.is_some()
                    && last.weapons != weapons
            });
            *last = Some(snapshot);
            true
        }
    };
    if !should_speak {
        return;
    }

    let message = match records.zip(weapons) {
        Some((records, weapons)) => {
            let name = |index: usize| {
                (weapons[index].0 != 0).then(|| {
                    item_instance_menu_label(base, records[index], false)
                        .map(|(name, _)| name)
                        .unwrap_or_else(|| "unknown weapon".to_string())
                })
            };
            let main = name(0);
            if switched {
                format_weapon_switch(main.as_deref(), unavailable)
            } else {
                format_attack_command(
                    main.as_deref(),
                    name(1).as_deref(),
                    weapon_switch_key(base),
                    unavailable,
                )
            }
        }
        None => format_battle_command_selection(label, unavailable),
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_command_speak frame={} manager=0x{:X} selected={} kind={} unavailable={} help={:?} speech={} message={:?}",
        frame, manager, selected, manager_kind, unavailable, help, spoken, message
    ));
}

pub(crate) fn format_battle_skill_selection(
    name: &str,
    help: &str,
    selected: i32,
    count: i32,
    cost: u64,
    current_sp: i64,
    unavailable: bool,
) -> Option<String> {
    if selected < 0 || count <= 0 || selected >= count {
        return None;
    }
    let name = name
        .trim()
        .trim_end_matches(|character: char| matches!(character, '.' | '!' | '?'));
    if name.is_empty() {
        return None;
    }

    let mut message = format!("{}, {} of {}.", name, selected + 1, count);
    if unavailable {
        message.push_str(" Unavailable.");
    }
    message.push_str(&format!(" Costs {} SP.", cost));
    if unavailable && current_sp >= 0 && cost > current_sp as u64 {
        message.push_str(&format!(" {} SP available.", current_sp));
    }

    let normalized_help = normalize_battle_skill_help(help);
    let help = normalized_help.trim();
    let detail = help
        .split_once(':')
        .map(|(_, detail)| detail.trim())
        .unwrap_or(help);
    let detail = if detail.eq_ignore_ascii_case("Use character's skill.") {
        ""
    } else {
        detail
    };
    if !detail.is_empty() {
        message.push(' ');
        message.push_str(detail);
        if !detail.ends_with('.') && !detail.ends_with('!') && !detail.ends_with('?') {
            message.push('.');
        }
    }
    Some(message)
}

pub(crate) fn reset_battle_skill_speech() {
    if let Ok(mut last) = BATTLE_SKILL_SPEECH_LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *last = None;
    }
}

pub(crate) fn battle_skill_range_type_label(selected: i32) -> Option<&'static str> {
    match selected {
        0 => Some("Single panel"),
        1 => Some("Two panels on a diagonal"),
        2 => Some("Three panels in a line"),
        3 => Some("Four panels in a two by two square"),
        4 => Some("Five-panel cross"),
        5 => Some("Six panels in a two by three rectangle"),
        6 => Some("Seven panels in a staggered 2, 3, 2 pattern"),
        7 => Some("Eight-panel ring with the center excluded"),
        8 => Some("Nine panels in a three by three square"),
        _ => None,
    }
}

pub(crate) fn format_battle_skill_range_type_selection(
    selected: i32,
    count: i32,
    casting_range: i32,
    include_prompt: bool,
    include_range: bool,
) -> Option<String> {
    if count <= 0
        || count > BATTLE_SKILL_MAX_RANGE_TYPES
        || selected < 0
        || selected >= count
        || casting_range <= 0
        || casting_range > BATTLE_SKILL_MAX_CASTING_RANGE
    {
        return None;
    }
    let label = battle_skill_range_type_label(selected)?;
    let mut message = String::new();
    if include_prompt {
        message.push_str("Select range type. ");
    }
    message.push_str(&format!("{} of {}. {}.", selected + 1, count, label));
    if include_range {
        let unit = if casting_range == 1 {
            "panel"
        } else {
            "panels"
        };
        message.push_str(&format!(" Casting range {} {}.", casting_range, unit));
    }
    Some(message)
}

pub(crate) fn reset_battle_skill_range_type_speech() {
    if let Ok(mut last) = BATTLE_SKILL_RANGE_TYPE_SPEECH_LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *last = None;
    }
}

pub(crate) fn battle_number_word(value: usize, capitalized: bool) -> String {
    // Spoken geometry uses words for compact, familiar dimensions.
    let word = match value {
        0 => "zero",
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        7 => "seven",
        8 => "eight",
        9 => "nine",
        10 => "ten",
        _ => return value.to_string(),
    };
    if capitalized {
        let mut characters = word.chars();
        let first = characters.next().unwrap_or_default();
        format!("{}{}", first.to_ascii_uppercase(), characters.as_str())
    } else {
        word.to_string()
    }
}

pub(crate) fn battle_grid_step_phrase(distance: usize) -> String {
    format!(
        "{} grid {}",
        battle_number_word(distance, false),
        if distance == 1 { "step" } else { "steps" }
    )
}

pub(crate) fn battle_side_step_phrase(distance: usize) -> String {
    format!(
        "{} side {}",
        battle_number_word(distance, false),
        if distance == 1 { "step" } else { "steps" }
    )
}

pub(crate) fn input_mask_contains_named_key(mask: u64, names: &[&str]) -> bool {
    INPUT_WATCH_KEYS
        .iter()
        .enumerate()
        .any(|(index, (_vk, name))| (mask & (1u64 << index)) != 0 && names.contains(name))
}

pub(crate) unsafe fn battle_skill_cost(
    base: usize,
    skill_record: usize,
    character: usize,
    actor: usize,
    variant: u32,
) -> Option<u64> {
    if !is_readable_range(skill_record, 0x474)
        || !is_readable_range(character, BATTLE_CHARACTER_MAX_SP_OFFSET.saturating_add(8))
        || !is_readable_range(actor, HUB_ACTOR_STRIDE)
    {
        return None;
    }
    let function_address = base.checked_add(BATTLE_SKILL_COST_FUNCTION_OFFSET)?;
    let function: BattleSkillCostFn = std::mem::transmute(function_address);
    Some(function(skill_record, character, actor, variant, 1))
}

pub(crate) unsafe fn validated_battle_skill_controller(manager: usize) -> Option<usize> {
    let captured = BATTLE_SKILL_CONTROLLER.load(Ordering::SeqCst);
    let derived = BATTLE_CURSOR_ROOT
        .load(Ordering::SeqCst)
        .checked_sub(BATTLE_SKILL_CURSOR_SUBOBJECT_OFFSET)
        .unwrap_or(0);
    for controller in [captured, derived] {
        if controller < 0x10000
            || !is_readable_range(
                controller,
                BATTLE_SKILL_ROWS_OFFSET + BATTLE_SKILL_ROW_STRIDE,
            )
        {
            continue;
        }
        if read_usize(controller.saturating_add(BATTLE_SKILL_MANAGER_PTR_OFFSET)) != Some(manager)
            || read_usize(controller.saturating_add(BATTLE_SKILL_UI_PTR_OFFSET))
                != manager.checked_add(BATTLE_UI_ROOT_OFFSET)
        {
            continue;
        }
        return Some(controller);
    }
    None
}

pub(crate) fn battle_language_candidates(selected_language: usize) -> [usize; 3] {
    let mut languages = [selected_language, 1usize, 0usize];
    if languages[1] == languages[0] {
        languages[1] = usize::MAX;
    }
    if languages[2] == languages[0] || languages[2] == languages[1] {
        languages[2] = usize::MAX;
    }
    languages
}

pub(crate) unsafe fn selected_game_language(base: usize) -> Option<usize> {
    let language_context =
        read_usize(base.saturating_add(BATTLE_LANGUAGE_CONTEXT_PTR_OFFSET)).unwrap_or(0);
    read_i32(language_context.saturating_add(4))
        .filter(|language| (0..5).contains(language))
        .map(|language| language as usize)
}

pub(crate) unsafe fn battle_selected_language(base: usize) -> usize {
    selected_game_language(base).unwrap_or(1)
}

pub(crate) fn normalize_battle_skill_help(help: &str) -> String {
    normalize_dialogue_message(&help.replace("%s", " "))
}

pub(crate) unsafe fn battle_skill_name(base: usize, skill_record: usize) -> Option<String> {
    if !is_readable_range(skill_record, 0x474) {
        return None;
    }
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = skill_record
            .saturating_add(BATTLE_SKILL_NAME_BASE_OFFSET)
            .saturating_add(language.saturating_mul(BATTLE_SKILL_NAME_LANGUAGE_STRIDE));
        if let Some(name) = read_utf8_c_string(address, BATTLE_SKILL_NAME_LANGUAGE_STRIDE)
            .map(|name| normalize_dialogue_message(&name))
            .filter(|name| !name.is_empty())
        {
            return Some(name);
        }
    }
    None
}

pub(crate) unsafe fn battle_skill_help(base: usize, skill_record: usize) -> Option<String> {
    if !is_readable_range(skill_record, 0x474) {
        return None;
    }
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let address = skill_record
            .saturating_add(BATTLE_SKILL_HELP_BASE_OFFSET)
            .saturating_add(language.saturating_mul(BATTLE_SKILL_HELP_LANGUAGE_STRIDE));
        if let Some(help) = read_utf8_c_string(address, BATTLE_SKILL_HELP_LANGUAGE_STRIDE)
            .map(|help| normalize_battle_skill_help(&help))
            .filter(|help| !help.is_empty())
        {
            return Some(help);
        }
    }
    None
}

pub(crate) unsafe fn battle_skill_record_by_id(base: usize, skill_id: i32) -> Option<usize> {
    if skill_id <= 0 {
        return None;
    }
    let count = read_i32(base.checked_add(STATUS_PAGE_SPECIAL_TABLE_COUNT_OFFSET)?)?;
    let table = read_usize(base.checked_add(STATUS_PAGE_SPECIAL_TABLE_PTR_OFFSET)?)?;
    if count <= 0 || count > 100_000 || table < 0x10000 {
        return None;
    }

    let mut low = 0i32;
    let mut high = count - 1;
    while low <= high {
        let middle = low + (high - low) / 2;
        let record = table.checked_add(
            usize::try_from(middle)
                .ok()?
                .checked_mul(STATUS_PAGE_SPECIAL_RECORD_STRIDE)?,
        )?;
        let candidate = read_i32(record)?;
        match candidate.cmp(&skill_id) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle - 1,
            std::cmp::Ordering::Equal => {
                return is_readable_range(record, STATUS_PAGE_SPECIAL_RECORD_STRIDE)
                    .then_some(record);
            }
        }
    }
    None
}

pub(crate) unsafe fn battle_actor_abilities_force_sp(base: usize, slot: i16) -> bool {
    if slot < 0 || slot as usize >= HUB_ACTOR_POOL_COUNT {
        return false;
    }
    if read_u8(base.saturating_add(BATTLE_FORECAST_RULE_FLAGS_OFFSET))
        .is_some_and(|flags| flags & BATTLE_FORECAST_IGNORE_TARGET_SP_TRAITS_FLAG != 0)
    {
        return false;
    }
    let actor = base
        .saturating_add(HUB_ACTOR_POOL_OFFSET)
        .saturating_add(slot as usize * HUB_ACTOR_STRIDE);
    let count = read_i16(actor.saturating_add(BATTLE_ACTOR_ABILITY_COUNT_OFFSET)).unwrap_or(0);
    if count <= 0 || count as usize > BATTLE_ACTOR_MAX_ABILITY_COUNT {
        return false;
    }
    for index in 0..count as usize {
        let ability_id = read_i16(
            actor
                .saturating_add(BATTLE_ACTOR_ABILITY_IDS_OFFSET)
                .saturating_add(index * 2),
        )
        .unwrap_or(-1);
        if ability_id < 0 || ability_id as usize >= BATTLE_ABILITY_MAX_ID {
            continue;
        }
        let effect = base
            .saturating_add(BATTLE_ABILITY_EFFECT_TABLE_OFFSET)
            .saturating_add(ability_id as usize * BATTLE_ABILITY_EFFECT_RECORD_STRIDE)
            .saturating_add(BATTLE_ABILITY_SP_EFFECT_OFFSET);
        if read_u8(effect).unwrap_or(0) != 0 {
            return true;
        }
    }
    false
}

pub(crate) unsafe fn battle_skill_ui_help(ui: usize) -> String {
    let category = read_c_string(ui.saturating_add(BATTLE_CONTEXT_HELP_OFFSET), 0x200)
        .map(|text| normalize_battle_skill_help(&text))
        .unwrap_or_default();
    let detail = if category.trim_end().ends_with(':') {
        read_c_string(
            ui.saturating_add(BATTLE_CONTEXT_HELP_OFFSET)
                .saturating_add(8),
            0x1F8,
        )
        .map(|text| normalize_battle_skill_help(&text))
        .unwrap_or_default()
    } else {
        String::new()
    };
    match (category.is_empty(), detail.is_empty()) {
        (true, true) => String::new(),
        (true, false) => detail,
        (false, true) => category,
        (false, false) => format!("{} {}", category, detail),
    }
}

pub(crate) unsafe fn poll_battle_skill_speech(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_skill_speech();
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000
        || read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET))
            != Some(BATTLE_SKILL_LIST_MANAGER_KIND)
    {
        reset_battle_skill_speech();
        return;
    }

    let Some(controller) = validated_battle_skill_controller(manager) else {
        reset_battle_skill_speech();
        return;
    };
    if read_i32(controller.saturating_add(BATTLE_SKILL_CONTROLLER_KIND_OFFSET))
        != Some(BATTLE_SKILL_LIST_CONTROLLER_KIND)
    {
        reset_battle_skill_speech();
        return;
    }
    let count = read_i32(controller.saturating_add(BATTLE_SKILL_COUNT_OFFSET)).unwrap_or(-1);
    let selected = read_i32(controller.saturating_add(BATTLE_SKILL_SELECTED_OFFSET)).unwrap_or(-1);
    if count <= 0 || count as usize > BATTLE_SKILL_MAX_ENTRIES || selected < 0 || selected >= count
    {
        reset_battle_skill_speech();
        return;
    }
    let Some(row_offset) = (selected as usize)
        .checked_mul(BATTLE_SKILL_ROW_STRIDE)
        .and_then(|offset| BATTLE_SKILL_ROWS_OFFSET.checked_add(offset))
    else {
        reset_battle_skill_speech();
        return;
    };
    let row = controller.saturating_add(row_offset);
    let skill_record = read_usize(row).unwrap_or(0);
    let unavailable = read_u8(row.saturating_add(BATTLE_SKILL_ROW_UNAVAILABLE_OFFSET))
        .map(|value| value != 0)
        .unwrap_or(true);
    let variant = read_u32(row.saturating_add(BATTLE_SKILL_ROW_VARIANT_OFFSET)).unwrap_or(u32::MAX);

    let active_unit =
        read_i32(manager.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)).unwrap_or(-1);
    if active_unit < 0 || active_unit as usize >= HUB_ACTOR_POOL_COUNT {
        reset_battle_skill_speech();
        return;
    }
    let actor = base
        .saturating_add(HUB_ACTOR_POOL_OFFSET)
        .saturating_add((active_unit as usize).saturating_mul(HUB_ACTOR_STRIDE));
    let character = read_usize(actor.saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)).unwrap_or(0);
    let Some(cost) = battle_skill_cost(base, skill_record, character, actor, variant) else {
        reset_battle_skill_speech();
        return;
    };
    let Some(current_sp) = read_i64(character.saturating_add(BATTLE_CHARACTER_CURRENT_SP_OFFSET))
    else {
        reset_battle_skill_speech();
        return;
    };
    let Some(name) = battle_skill_name(base, skill_record) else {
        reset_battle_skill_speech();
        return;
    };

    let ui = read_usize(controller.saturating_add(BATTLE_SKILL_UI_PTR_OFFSET)).unwrap_or(0);
    let record_help = battle_skill_help(base, skill_record);
    let ui_help = battle_skill_ui_help(ui);
    let help = match record_help {
        Some(help) if help.trim_end().ends_with(':') && !ui_help.trim_end().ends_with(':') => {
            ui_help
        }
        Some(help) => help,
        None => ui_help,
    };
    if help.trim_end().ends_with(':') {
        return;
    }
    let Some(mut message) =
        format_battle_skill_selection(&name, &help, selected, count, cost, current_sp, unavailable)
    else {
        return;
    };
    let snapshot = BattleSkillSpeechSnapshot {
        manager,
        controller,
        selected,
        count,
        skill_record,
        unavailable,
        cost,
        current_sp,
        name: name.clone(),
        help: help.clone(),
    };
    let should_speak = {
        let Ok(mut last) = BATTLE_SKILL_SPEECH_LAST
            .get_or_init(|| Mutex::new(None))
            .lock()
        else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            false
        } else {
            *last = Some(snapshot);
            true
        }
    };
    if !should_speak {
        return;
    }

    let skill_id = read_i32(skill_record).unwrap_or(i32::MIN);
    if let Some(note) = battle_tower_skill_note(base, manager, active_unit, skill_id, unavailable) {
        message.push(' ');
        message.push_str(&note);
    }
    push_skill_look(&mut message, skill_record);
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_skill_speak frame={} manager=0x{:X} controller=0x{:X} active_unit={} selected={} count={} skill_record=0x{:X} skill_id={} variant={} unavailable={} cost={} current_sp={} name={:?} help={:?} speech={} message={:?}",
        frame,
        manager,
        controller,
        active_unit,
        selected,
        count,
        skill_record,
        skill_id,
        variant,
        unavailable,
        cost,
        current_sp,
        name,
        help,
        spoken,
        message
    ));
}

pub(crate) unsafe fn poll_battle_skill_range_type_speech(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_skill_range_type_speech();
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000
        || read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET))
            != Some(BATTLE_SKILL_LIST_MANAGER_KIND)
    {
        reset_battle_skill_range_type_speech();
        return;
    }

    let Some(controller) = validated_battle_skill_controller(manager) else {
        reset_battle_skill_range_type_speech();
        return;
    };
    if read_i32(controller.saturating_add(BATTLE_SKILL_CONTROLLER_KIND_OFFSET))
        != Some(BATTLE_SKILL_RANGE_TYPE_CONTROLLER_KIND)
    {
        reset_battle_skill_range_type_speech();
        return;
    }

    let selected =
        read_i32(manager.saturating_add(BATTLE_SKILL_RANGE_TYPE_SELECTED_OFFSET)).unwrap_or(-1);
    let count =
        read_i32(manager.saturating_add(BATTLE_SKILL_RANGE_TYPE_COUNT_OFFSET)).unwrap_or(-1);
    let casting_range =
        read_i32(manager.saturating_add(BATTLE_SKILL_CASTING_RANGE_OFFSET)).unwrap_or(-1);
    if count <= 0
        || count > BATTLE_SKILL_MAX_RANGE_TYPES
        || selected < 0
        || selected >= count
        || casting_range <= 0
        || casting_range > BATTLE_SKILL_MAX_CASTING_RANGE
    {
        reset_battle_skill_range_type_speech();
        return;
    }

    let snapshot = BattleSkillRangeTypeSpeechSnapshot {
        manager,
        controller,
        selected,
        count,
        casting_range,
    };
    let (include_prompt, include_range) = {
        let Ok(mut last) = BATTLE_SKILL_RANGE_TYPE_SPEECH_LAST
            .get_or_init(|| Mutex::new(None))
            .lock()
        else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            return;
        }
        let same_context = last.as_ref().is_some_and(|previous| {
            previous.manager == manager && previous.controller == controller
        });
        let range_changed = last
            .as_ref()
            .is_some_and(|previous| previous.casting_range != casting_range);
        *last = Some(snapshot);
        (!same_context, !same_context || range_changed)
    };
    let Some(message) = format_battle_skill_range_type_selection(
        selected,
        count,
        casting_range,
        include_prompt,
        include_range,
    ) else {
        return;
    };

    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_skill_range_type_speak frame={} manager=0x{:X} controller=0x{:X} selected={} count={} casting_range={} speech={} message={:?}",
        frame, manager, controller, selected, count, casting_range, spoken, message
    ));
}

pub(crate) unsafe fn validated_battle_skill_target_controller(manager: usize) -> Option<usize> {
    let controller = BATTLE_CURSOR_ROOT.load(Ordering::SeqCst);
    if controller < 0x10000
        || !is_readable_range(controller, BATTLE_SKILL_TARGET_CONTROLLER_READ_SIZE)
    {
        return None;
    }
    let owner = ptr::read_unaligned(
        controller.saturating_add(BATTLE_SKILL_TARGET_CONTROLLER_MANAGER_PTR_OFFSET)
            as *const usize,
    );
    let ui = ptr::read_unaligned(
        controller.saturating_add(BATTLE_SKILL_TARGET_CONTROLLER_UI_PTR_OFFSET) as *const usize,
    );
    if owner != manager || Some(ui) != manager.checked_add(BATTLE_UI_ROOT_OFFSET) {
        return None;
    }
    Some(controller)
}

pub(crate) unsafe fn battle_skill_resolved_target_slots(manager: usize) -> Option<Vec<i16>> {
    let controller = validated_battle_skill_target_controller(manager)?;
    let count = ptr::read_unaligned(
        controller.saturating_add(BATTLE_SKILL_RESOLVED_TARGET_COUNT_OFFSET) as *const i16,
    );
    if count < 0 || count as usize > BATTLE_SKILL_RESOLVED_TARGET_CAPACITY {
        return None;
    }

    let mut slots = Vec::with_capacity(count as usize);
    for index in 0..count as usize {
        let row = controller
            .checked_add(BATTLE_SKILL_RESOLVED_TARGET_ROWS_OFFSET)?
            .checked_add(index.checked_mul(BATTLE_SKILL_RESOLVED_TARGET_ROW_STRIDE)?)?;
        let slot = ptr::read_unaligned(row as *const i16);
        if slot < 0 || slot as usize >= HUB_ACTOR_POOL_COUNT {
            return None;
        }
        slots.push(slot);
    }
    // Target order is not meaningful to speech and can change while the game
    // rebuilds its rows. A stable set avoids duplicate announcements.
    slots.sort_unstable();
    slots.dedup();
    Some(slots)
}

/// What the game currently makes of the tile a skill is aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleSkillAim {
    /// ID of the game's own message about it.
    Message(u32),
    /// The skill works here although nobody is targeted.
    Accepted,
    /// Nothing to add to the units that are targeted.
    Quiet,
}

/// Skills that act on a tile or on the user, so they need nobody there.
fn battle_skill_needs_no_target(skill_id: i32) -> bool {
    matches!(
        skill_id,
        920 | 955 | 957 | 959 | 1901 | 1906 | 11091..=11095
    )
}

/// The status text on screen is only replaced by the next message, so it still
/// says "Out of range" after moving to a tile that is fine. The reasons behind
/// it are always current.
pub(crate) fn battle_skill_aim(reasons: u32, targets: usize, skill_id: i32) -> BattleSkillAim {
    /// Messages for the lowest thirteen reasons, which only count while nobody
    /// is targeted.
    const FAILURES: [u32; 13] = [
        0x2E98, 0x2E99, 0x2E9A, 0x2E9B, 0x2E9C, 0x2E9D, 0x2E9E, 0x2E9F, 0x2EA0, 0x2EA2, 0x2EA1,
        0x2EA2, 0x2EA4,
    ];
    if targets == 0 {
        if let Some(message) = FAILURES.get(reasons.trailing_zeros() as usize) {
            return BattleSkillAim::Message(*message);
        }
    }
    for (bit, message) in [(13, 0x2F03), (14, 0x2EA3), (15, 0x2F05)] {
        if reasons & (1 << bit) != 0 {
            return BattleSkillAim::Message(message);
        }
    }
    match targets {
        0 if reasons == 0 && battle_skill_needs_no_target(skill_id) => BattleSkillAim::Accepted,
        0 => BattleSkillAim::Message(0x2EA2),
        _ => BattleSkillAim::Quiet,
    }
}

const BATTLE_OUT_OF_RANGE_STRING_ID: u32 = 0x2E98;
const BATTLE_SKILL_RANGE_SHAPE_OFFSET: usize = 0x9010;
const BATTLE_SKILL_STRAIGHT_LINES: i32 = 1;
const BATTLE_ACTIVE_ACTOR_OFFSET: usize = 0xB8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OutOfRangeReason {
    OwnTile,
    Beyond(String),
}

/// Why a tile is out of range, going by how far the skill reaches and whether
/// it only works in straight lines.
pub(crate) fn out_of_range_reason(
    range: i32,
    straight_lines: bool,
    from: (i32, i32),
    to: (i32, i32),
) -> Option<OutOfRangeReason> {
    let (across, along) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
    if across + along == 0 {
        return Some(OutOfRangeReason::OwnTile);
    }
    let mut details = Vec::new();
    match across + along - range {
        1 => details.push("1 tile too far".to_string()),
        excess if excess > 1 => details.push(format!("{excess} tiles too far")),
        _ => {}
    }
    if straight_lines && across != 0 && along != 0 {
        details.push("straight lines only".to_string());
    }
    (!details.is_empty()).then(|| OutOfRangeReason::Beyond(details.join(", ")))
}

/// How far the aimed skill reaches, and whether only in straight lines.
unsafe fn battle_skill_reach(manager: usize) -> Option<(i32, bool)> {
    let range = read_i32(manager.checked_add(BATTLE_SKILL_CASTING_RANGE_OFFSET)?)?;
    let shape = read_i32(manager.checked_add(BATTLE_SKILL_RANGE_SHAPE_OFFSET)?)?;
    (1..=BATTLE_SKILL_MAX_CASTING_RANGE)
        .contains(&range)
        .then_some((range, shape == BATTLE_SKILL_STRAIGHT_LINES))
}

unsafe fn battle_out_of_range_reason(base: usize, manager: usize) -> Option<OutOfRangeReason> {
    let (range, straight_lines) = battle_skill_reach(manager)?;
    let slot = usize::try_from(read_i32(manager.checked_add(BATTLE_ACTIVE_ACTOR_OFFSET)?)?)
        .ok()
        .filter(|slot| *slot < HUB_ACTOR_POOL_COUNT)?;
    let position = base + HUB_ACTOR_POOL_OFFSET + slot * HUB_ACTOR_STRIDE + 8;
    let caster = battle_world_tile(
        read_f32_scalar_at(position)?,
        read_f32_scalar_at(position + 8)?,
    );
    out_of_range_reason(
        range,
        straight_lines,
        caster,
        read_battle_cursor_tile(base)?,
    )
}

/// "Range 4, straight lines only", said once when aiming starts.
pub(crate) fn format_skill_reach(range: i32, straight_lines: bool) -> String {
    let lines = if straight_lines {
        ", straight lines only"
    } else {
        ""
    };
    format!("Range {range}{lines}")
}

pub(crate) unsafe fn battle_skill_reach_text(manager: usize) -> Option<String> {
    battle_skill_reach(manager)
        .map(|(range, straight_lines)| format_skill_reach(range, straight_lines))
}

/// The current status of the aimed tile, or `None` if only the text on screen
/// can tell.
pub(crate) unsafe fn battle_skill_target_status(base: usize, manager: usize) -> Option<String> {
    let targets = battle_skill_resolved_target_slots(manager)?.len();
    let controller = validated_battle_skill_target_controller(manager)?;
    let reasons = read_u32(controller.checked_add(BATTLE_SKILL_TARGET_REASONS_OFFSET)?)?;
    let skill = read_usize(manager.checked_add(BATTLE_SKILL_TARGET_RECORD_PTR_OFFSET)?)?;
    let skill_id = read_i32(skill)?;
    match battle_skill_aim(reasons, targets, skill_id) {
        BattleSkillAim::Message(id) => {
            let text = normalize_dialogue_message(&localized_ui_string_by_id(base, id)?);
            let reason = (id == BATTLE_OUT_OF_RANGE_STRING_ID)
                .then(|| battle_out_of_range_reason(base, manager))
                .flatten();
            Some(match reason {
                Some(OutOfRangeReason::OwnTile) => "Can't be used on your own tile.".to_string(),
                Some(OutOfRangeReason::Beyond(detail)) => {
                    format!("{}, {detail}.", text.trim_end_matches('.'))
                }
                None => text,
            })
        }
        BattleSkillAim::Accepted => Some("In range.".to_string()),
        BattleSkillAim::Quiet => Some(String::new()),
    }
}

pub(crate) unsafe fn battle_skill_target_speech_snapshot(
    manager: usize,
) -> BattleSkillTargetSpeechSnapshot {
    let attack_map_id = read_i32(manager.saturating_add(BATTLE_SKILL_RANGE_TYPE_SELECTED_OFFSET))
        .filter(|id| *id > 0 && *id <= u16::MAX as i32)
        .map(|id| id as u32);
    let orientation = read_i32(manager.saturating_add(BATTLE_SKILL_ATTACK_MAP_ORIENTATION_OFFSET))
        .filter(|orientation| (0..=3).contains(orientation))
        .map(|orientation| orientation as u8);
    BattleSkillTargetSpeechSnapshot {
        attack_map_id,
        orientation,
        resolved_target_slots: battle_skill_resolved_target_slots(manager),
    }
}

pub(crate) fn is_battle_targeting_manager_kind(manager_kind: i32) -> bool {
    matches!(
        manager_kind,
        BATTLE_MOVE_TARGET_MANAGER_KIND
            | BATTLE_ACTION_TARGET_MANAGER_KIND
            | BATTLE_SKILL_TARGET_MANAGER_KIND
            | BATTLE_LIFT_TARGET_MANAGER_KIND
            | BATTLE_THROW_TARGET_MANAGER_KIND
    )
}
