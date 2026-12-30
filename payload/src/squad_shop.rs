//! Squad Shop narration.

use super::*;

pub(crate) const SQUAD_SHOP_STATE_DISPATCH_OFFSET: usize = 0x67_D190;

pub(crate) const SQUAD_SHOP_STATE_DISPATCH_PROLOGUE: [u8; SQUAD_SHOP_STATE_DISPATCH_PATCH_LEN] = [
    0x48, 0x89, 0x5C, 0x24, 0x10, 0x55, 0x48, 0x8D, 0x6C, 0x24, 0x80, 0x48, 0x81, 0xEC, 0x80, 0x01,
    0x00, 0x00,
];

pub(crate) const SQUAD_SHOP_MAX_CHARACTERS: i32 = 512;

pub(crate) const SQUAD_GROUP_TABLE_PTR_OFFSET: usize = 0xA0_3B80;

pub(crate) const SQUAD_GROUP_TABLE_COUNT_OFFSET: usize = 0xA0_3B88;

pub(crate) const SQUAD_GROUP_NAME_BASE_OFFSET: usize = 0x04;

pub(crate) const SQUAD_GROUP_NAME_LANGUAGE_STRIDE: usize = 0x34;

pub(crate) const SQUAD_GROUP_SUMMARY_BASE_OFFSETS: [usize; 3] = [0x108, 0x20C, 0x310];

pub(crate) const SQUAD_GROUP_SUMMARY_LANGUAGE_STRIDE: usize = 0x34;

pub(crate) const SQUAD_GROUP_CAPACITY_BASE_OFFSET: usize = 0x437;

pub(crate) const SQUAD_GROUP_HELP_TABLE_PTR_OFFSET: usize = 0xA0_3B98;

pub(crate) const SQUAD_GROUP_HELP_TABLE_COUNT_OFFSET: usize = 0xA0_3BA0;

pub(crate) const SQUAD_GROUP_HELP_RECORD_STRIDE: usize = 0x298;

pub(crate) const SQUAD_GROUP_HELP_ID_OFFSET: usize = 0x00;

pub(crate) const SQUAD_GROUP_HELP_TEXT_BASE_OFFSET: usize = 0x04;

pub(crate) const SQUAD_GROUP_HELP_TEXT_LANGUAGE_STRIDE: usize = 0x84;

pub(crate) const SQUAD_RUNTIME_TABLE_OFFSET: usize = 0x0584_82F0;

pub(crate) const SQUAD_RUNTIME_RECORD_STRIDE: usize = 0xB8;

pub(crate) const SQUAD_RUNTIME_PROGRESS_OFFSET: usize = 0xA0;

pub(crate) const SQUAD_RUNTIME_PRISONER_COUNT_OFFSET: usize = 0xA4;

pub(crate) const SQUAD_PRISONER_TRIPLE_FLAG_OFFSET: usize = 0x2CD0;

pub(crate) const STATUS_PAGE_SQUAD_SELECTED_OFFSET: usize = 0x1E320;

pub(crate) const STATUS_PAGE_SQUAD_SCROLL_OFFSET: usize = 0x1E324;

pub(crate) const STATUS_PAGE_SQUAD_MEMBER_TABLE_OFFSET: usize = 0x0584_82F0;

pub(crate) const STATUS_PAGE_SQUAD_RECORD_STRIDE: usize = 0xB8;

pub(crate) const STATUS_PAGE_SQUAD_MEMBER_STRIDE: usize = 0x08;

pub(crate) const STATUS_PAGE_SQUAD_MEMBER_CAPACITY: usize = 20;

pub(crate) const STATUS_PAGE_CHARACTER_ID_LOOKUP_OFFSET: usize = 0x21_F370;

pub(crate) type FacilityStateDispatchFn = unsafe extern "system" fn(usize, u32);

pub(crate) type CharacterIdLookupFn = unsafe extern "system" fn(i64) -> usize;

pub(crate) static SQUAD_SHOP_STATE_DISPATCH_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SQUAD_SHOP_STATE_DISPATCH_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SQUAD_SHOP_STATE_DISPATCH_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static SQUAD_SHOP_STATE: AtomicI32 = AtomicI32::new(i32::MIN);

pub(crate) static SQUAD_SHOP_SPEECH_LAST: OnceLock<Mutex<Option<SquadShopSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) fn squad_shop_speech_last() -> &'static Mutex<Option<SquadShopSpeechSnapshot>> {
    SQUAD_SHOP_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_squad_shop_speech() {
    let Some(state) = SQUAD_SHOP_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn squad_current_level_from_thresholds(
    progress: u32,
    max_level: u8,
    thresholds: &[u32],
) -> u8 {
    let mut level = 1u8;
    for candidate in 2..=max_level {
        let Some(threshold) = thresholds.get(candidate.saturating_sub(2) as usize) else {
            break;
        };
        if *threshold > progress {
            break;
        }
        level = candidate;
    }
    level
}

pub(crate) fn squad_prisoner_contribution(
    base_strength: i16,
    bonus_strength: i32,
    tripled: bool,
) -> Option<u32> {
    let contribution = i64::from(base_strength).checked_add(i64::from(bonus_strength))?;
    let contribution = if tripled {
        contribution.checked_mul(3)?
    } else {
        contribution
    };
    u32::try_from(contribution).ok()
}

pub(crate) unsafe fn squad_group_master_record(base: usize, squad_id: u32) -> Option<usize> {
    let count = read_i32(base.checked_add(SQUAD_GROUP_TABLE_COUNT_OFFSET)?)?;
    if count <= 0
        || count > 100_000
        || squad_id >= SQUAD_SHOP_MAX_SQUADS as u32
        || squad_id >= count as u32
    {
        return None;
    }
    let table = read_usize(base.checked_add(SQUAD_GROUP_TABLE_PTR_OFFSET)?)?;
    let record = table.checked_add((squad_id as usize).checked_mul(SQUAD_GROUP_RECORD_STRIDE)?)?;
    if table < 0x10000
        || !is_readable_range(record, SQUAD_GROUP_RECORD_STRIDE)
        || read_u32(record.checked_add(SQUAD_GROUP_ID_OFFSET)?)? == 0
    {
        return None;
    }
    Some(record)
}

pub(crate) unsafe fn squad_group_localized_text(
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

pub(crate) unsafe fn squad_group_name(base: usize, record: usize) -> Option<String> {
    squad_group_localized_text(
        base,
        record,
        SQUAD_GROUP_NAME_BASE_OFFSET,
        SQUAD_GROUP_NAME_LANGUAGE_STRIDE,
    )
}

pub(crate) unsafe fn squad_group_summary(base: usize, record: usize) -> String {
    SQUAD_GROUP_SUMMARY_BASE_OFFSETS
        .iter()
        .filter_map(|offset| {
            squad_group_localized_text(base, record, *offset, SQUAD_GROUP_SUMMARY_LANGUAGE_STRIDE)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) unsafe fn squad_group_help_record(base: usize, help_id: u32) -> Option<usize> {
    let table = read_usize(base.checked_add(SQUAD_GROUP_HELP_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(SQUAD_GROUP_HELP_TABLE_COUNT_OFFSET)?)?;
    if table < 0x10000 || count <= 0 || count > 100_000 {
        return None;
    }
    let index = binary_search_index_by_u32(help_id, count as usize, |index| {
        let record = table.checked_add(index.checked_mul(SQUAD_GROUP_HELP_RECORD_STRIDE)?)?;
        read_u32(record.checked_add(SQUAD_GROUP_HELP_ID_OFFSET)?)
    })?;
    let record = table.checked_add(index.checked_mul(SQUAD_GROUP_HELP_RECORD_STRIDE)?)?;
    is_readable_range(record, SQUAD_GROUP_HELP_RECORD_STRIDE).then_some(record)
}

pub(crate) unsafe fn squad_group_level_effect(
    base: usize,
    group_id: u32,
    level: u8,
) -> Option<String> {
    let help_id = group_id.checked_mul(10)?.checked_add(u32::from(level))?;
    let record = squad_group_help_record(base, help_id)?;
    squad_group_localized_text(
        base,
        record,
        SQUAD_GROUP_HELP_TEXT_BASE_OFFSET,
        SQUAD_GROUP_HELP_TEXT_LANGUAGE_STRIDE,
    )
}

pub(crate) unsafe fn squad_runtime_record(base: usize, squad_id: u32) -> Option<usize> {
    if squad_id >= SQUAD_SHOP_MAX_SQUADS as u32 {
        return None;
    }
    let record = base
        .checked_add(SQUAD_RUNTIME_TABLE_OFFSET)?
        .checked_add((squad_id as usize).checked_mul(SQUAD_RUNTIME_RECORD_STRIDE)?)?;
    is_readable_range(record, SQUAD_RUNTIME_RECORD_STRIDE).then_some(record)
}

pub(crate) unsafe fn squad_runtime_member_character(
    base: usize,
    squad_id: u32,
    slot: usize,
) -> Option<usize> {
    if slot >= STATUS_PAGE_SQUAD_MEMBER_CAPACITY {
        return None;
    }
    let runtime = squad_runtime_record(base, squad_id)?;
    let character_id =
        read_i32(runtime.checked_add(slot.checked_mul(STATUS_PAGE_SQUAD_MEMBER_STRIDE)?)?)?;
    if character_id <= 0 {
        return None;
    }
    let lookup_address = base.checked_add(STATUS_PAGE_CHARACTER_ID_LOOKUP_OFFSET)?;
    if !is_readable_range(lookup_address, 1) {
        return None;
    }
    let lookup: CharacterIdLookupFn = std::mem::transmute(lookup_address);
    let character = lookup(i64::from(character_id));
    (character >= 0x10000
        && is_readable_range(
            character,
            BATTLE_CHARACTER_CLASS_NAME_OFFSET.saturating_add(96),
        ))
    .then_some(character)
}

pub(crate) unsafe fn squad_runtime_member_names(base: usize, squad_id: u32) -> Option<Vec<String>> {
    squad_runtime_record(base, squad_id)?;
    let mut names = Vec::new();
    for slot in 0..STATUS_PAGE_SQUAD_MEMBER_CAPACITY {
        let Some(character) = squad_runtime_member_character(base, squad_id, slot) else {
            continue;
        };
        if let Some(name) = status_page_character_name(character) {
            names.push(name);
        }
    }
    Some(names)
}

pub(crate) unsafe fn squad_shop_selected_squad_id(
    _base: usize,
    root: usize,
    state: i32,
) -> Option<(i32, u32)> {
    let count = read_i32(root.checked_add(SQUAD_SHOP_COUNT_OFFSET)?)?;
    if count <= 0 || count > SQUAD_SHOP_MAX_SQUADS {
        return None;
    }
    let position = if state == SQUAD_SHOP_LIST_STATE {
        let selected = read_i32(root.checked_add(SQUAD_SHOP_LIST_SELECTED_OFFSET)?)?;
        let scroll = read_i32(root.checked_add(SQUAD_SHOP_LIST_SCROLL_OFFSET)?)?;
        if !(0..4).contains(&selected) || scroll < 0 {
            return None;
        }
        selected.checked_add(scroll)?
    } else if matches!(state, SQUAD_SHOP_MEMBER_STATE | SQUAD_SHOP_STRENGTHEN_STATE) {
        read_i32(root.checked_add(SQUAD_SHOP_SELECTED_SQUAD_OFFSET)?)?
    } else {
        return None;
    };
    if position < 0 || position >= count {
        return None;
    }
    let squad_id = read_u32(
        root.checked_add(SQUAD_SHOP_ID_ARRAY_OFFSET)?
            .checked_add((position as usize).checked_mul(4)?)?,
    )?;
    (squad_id < SQUAD_SHOP_MAX_SQUADS as u32).then_some((position, squad_id))
}

pub(crate) unsafe fn squad_shop_selected_member_slot(root: usize) -> Option<usize> {
    let column = read_i32(root.checked_add(SQUAD_SHOP_MEMBER_COLUMN_OFFSET)?)?;
    let row = read_i32(root.checked_add(SQUAD_SHOP_MEMBER_ROW_OFFSET)?)?;
    if !(0..7).contains(&column) || !(0..3).contains(&row) {
        return None;
    }
    let slot = (row as usize)
        .checked_mul(7)?
        .checked_add(column as usize)?;
    (slot < STATUS_PAGE_SQUAD_MEMBER_CAPACITY).then_some(slot)
}

pub(crate) unsafe fn squad_shop_character_list_selection(
    base: usize,
    root: usize,
    control_offset: usize,
    count_offset: usize,
    selected_offset: usize,
    rows_offset: usize,
    row_stride: usize,
) -> Option<(usize, i32, Option<i32>, Option<usize>)> {
    let control = root.checked_add(control_offset)?;
    if !read_usize(control).is_some_and(|vtable| is_probable_game_vtable(vtable, base)) {
        return None;
    }
    let count = read_i32(root.checked_add(count_offset)?)?;
    if count < 0 || count > SQUAD_SHOP_MAX_CHARACTERS {
        return None;
    }
    if count == 0 {
        return Some((control, count, None, None));
    }
    let selected = read_i32(root.checked_add(selected_offset)?)?;
    if selected < 0 || selected >= count {
        return None;
    }
    let row = root
        .checked_add(rows_offset)?
        .checked_add((selected as usize).checked_mul(row_stride)?)?;
    let character = read_usize(row)?;
    if character < 0x10000
        || !is_readable_range(
            character,
            BATTLE_CHARACTER_CLASS_NAME_OFFSET.saturating_add(96),
        )
    {
        return None;
    }
    Some((control, count, Some(selected), Some(character)))
}

pub(crate) unsafe fn build_squad_shop_speech_snapshot(
    base: usize,
) -> Option<SquadShopSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SQUAD_SHOP {
        return None;
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if !ui_owner_heartbeat_is_current(frame, SQUAD_SHOP_LAST_FRAME.load(Ordering::SeqCst)) {
        return None;
    }
    let root = SQUAD_SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000
        || !read_usize(root).is_some_and(|vtable| is_probable_game_vtable(vtable, base))
    {
        return None;
    }
    let state = read_i32(root.checked_add(SQUAD_SHOP_STATE_OFFSET)?)?;
    if !matches!(
        state,
        SQUAD_SHOP_LIST_STATE | SQUAD_SHOP_MEMBER_STATE | SQUAD_SHOP_STRENGTHEN_STATE
    ) {
        return None;
    }
    let squad_count = read_i32(root.checked_add(SQUAD_SHOP_COUNT_OFFSET)?)?;
    let (squad_position, squad_id) = squad_shop_selected_squad_id(base, root, state)?;
    let master_record = squad_group_master_record(base, squad_id)?;
    let group_id = read_u32(master_record.checked_add(SQUAD_GROUP_ID_OFFSET)?)?;
    if group_id == 0 || group_id > 100_000 {
        return None;
    }
    let name = squad_group_name(base, master_record)?;
    let summary = squad_group_summary(base, master_record);
    let max_level = read_u8(master_record.checked_add(SQUAD_GROUP_MAX_LEVEL_OFFSET)?)?;
    if !(1..=9).contains(&max_level) {
        return None;
    }
    let mut thresholds = Vec::with_capacity(max_level.saturating_sub(1) as usize);
    for level in 2..=max_level {
        thresholds.push(read_u32(
            master_record
                .checked_add(SQUAD_GROUP_LEVEL_THRESHOLD_OFFSET)?
                .checked_add((level.saturating_sub(2) as usize).checked_mul(4)?)?,
        )?);
    }
    if !thresholds.windows(2).all(|pair| pair[0] <= pair[1]) {
        return None;
    }
    let runtime = squad_runtime_record(base, squad_id)?;
    let progress = read_u32(runtime.checked_add(SQUAD_RUNTIME_PROGRESS_OFFSET)?)?;
    let contributed_prisoners =
        read_i32(runtime.checked_add(SQUAD_RUNTIME_PRISONER_COUNT_OFFSET)?)?;
    if !(0..=9_999).contains(&contributed_prisoners) {
        return None;
    }
    let current_level = squad_current_level_from_thresholds(progress, max_level, &thresholds);
    let current_threshold = if current_level == 1 {
        0
    } else {
        thresholds[current_level.saturating_sub(2) as usize]
    };
    let next_threshold =
        (current_level < max_level).then(|| thresholds[current_level.saturating_sub(1) as usize]);
    let current_capacity = read_u8(
        master_record
            .checked_add(SQUAD_GROUP_CAPACITY_BASE_OFFSET)?
            .checked_add(current_level as usize)?,
    )?;
    let max_capacity = read_u8(
        master_record
            .checked_add(SQUAD_GROUP_CAPACITY_BASE_OFFSET)?
            .checked_add(max_level as usize)?,
    )?;
    if current_capacity == 0
        || current_capacity as usize > STATUS_PAGE_SQUAD_MEMBER_CAPACITY
        || max_capacity < current_capacity
        || max_capacity as usize > STATUS_PAGE_SQUAD_MEMBER_CAPACITY
    {
        return None;
    }
    let member_names = squad_runtime_member_names(base, squad_id)?;
    let current_effect =
        squad_group_level_effect(base, group_id, current_level).unwrap_or_default();
    let level_effects = (1..=max_level)
        .filter_map(|level| {
            squad_group_level_effect(base, group_id, level)
                .map(|effect| format!("Level {}: {}", level, effect))
        })
        .collect::<Vec<_>>();
    let detail_page =
        read_i32(root.checked_add(SQUAD_SHOP_MEMBER_DETAIL_PAGE_OFFSET)?).unwrap_or(-1);

    let mut snapshot = SquadShopSpeechSnapshot {
        root,
        state,
        view: SquadShopViewKind::SquadList,
        squad_position,
        squad_count,
        squad_id,
        group_id,
        master_record,
        name,
        summary,
        current_level,
        max_level,
        progress,
        contributed_prisoners: contributed_prisoners as u32,
        current_threshold,
        next_threshold,
        current_capacity,
        max_capacity,
        member_names,
        selected_slot: None,
        selected: None,
        count: None,
        character: None,
        character_name: None,
        prisoner_contribution: None,
        prisoner_tripled: false,
        current_effect,
        level_effects,
        detail_page,
    };

    if state == SQUAD_SHOP_LIST_STATE {
        return Some(snapshot);
    }
    if state == SQUAD_SHOP_MEMBER_STATE {
        if read_u8(root.checked_add(SQUAD_SHOP_EFFECT_LIST_ACTIVE_OFFSET)?)? != 0 {
            snapshot.view = SquadShopViewKind::LevelEffects;
            return Some(snapshot);
        }
        let slot = squad_shop_selected_member_slot(root)?;
        if slot >= max_capacity as usize {
            return None;
        }
        snapshot.selected_slot = Some(slot);
        if read_u8(root.checked_add(SQUAD_SHOP_MEMBER_CANDIDATE_ACTIVE_OFFSET)?)? != 0 {
            snapshot.view = SquadShopViewKind::CharacterCandidates;
            let (_, count, selected, character) = squad_shop_character_list_selection(
                base,
                root,
                SQUAD_SHOP_CHARACTER_CONTROL_OFFSET,
                SQUAD_SHOP_CHARACTER_COUNT_OFFSET,
                SQUAD_SHOP_CHARACTER_SELECTED_OFFSET,
                SQUAD_SHOP_CHARACTER_ROWS_OFFSET,
                SQUAD_SHOP_CHARACTER_ROW_STRIDE,
            )?;
            snapshot.count = Some(count);
            snapshot.selected = selected;
            snapshot.character = character;
            snapshot.character_name =
                character.and_then(|character| status_page_character_name(character));
        } else {
            snapshot.view = SquadShopViewKind::MemberSlot;
            snapshot.character = squad_runtime_member_character(base, squad_id, slot);
            snapshot.character_name = snapshot
                .character
                .and_then(|character| status_page_character_name(character));
        }
        return Some(snapshot);
    }

    snapshot.view = SquadShopViewKind::Strengthen;
    let (_, count, selected, character) = squad_shop_character_list_selection(
        base,
        root,
        SQUAD_SHOP_PRISONER_CONTROL_OFFSET,
        SQUAD_SHOP_PRISONER_COUNT_OFFSET,
        SQUAD_SHOP_PRISONER_SELECTED_OFFSET,
        SQUAD_SHOP_PRISONER_ROWS_OFFSET,
        SQUAD_SHOP_PRISONER_ROW_STRIDE,
    )?;
    snapshot.count = Some(count);
    snapshot.selected = selected;
    snapshot.character = character;
    snapshot.character_name = character.and_then(|character| status_page_character_name(character));
    if let Some(character) = character {
        let base_strength = read_i16(character.checked_add(SQUAD_PRISONER_BASE_STRENGTH_OFFSET)?)?;
        let bonus_strength =
            read_i32(character.checked_add(SQUAD_PRISONER_BONUS_STRENGTH_OFFSET)?)?;
        let tripled = read_i64(character.checked_add(SQUAD_PRISONER_TRIPLE_FLAG_OFFSET)?)? < 1;
        snapshot.prisoner_contribution =
            squad_prisoner_contribution(base_strength, bonus_strength, tripled);
        snapshot.prisoner_tripled = tripled;
    }
    Some(snapshot)
}

pub(crate) fn append_squad_shop_level_progress(
    message: &mut String,
    snapshot: &SquadShopSpeechSnapshot,
) {
    if let Some(next_threshold) = snapshot.next_threshold {
        let gained = snapshot.progress.saturating_sub(snapshot.current_threshold);
        let required = next_threshold.saturating_sub(snapshot.current_threshold);
        message.push_str(&format!(
            " Squad strength {} of {} toward level {}.",
            gained,
            required,
            snapshot.current_level + 1
        ));
    } else {
        message.push_str(" Maximum squad strength reached.");
    }
}

pub(crate) fn append_squad_shop_effect(message: &mut String, prefix: &str, effect: &str) {
    if effect.is_empty() {
        return;
    }
    message.push_str(&format!(" {}: {}", prefix, effect));
    if !effect.ends_with(['.', '!', '?']) {
        message.push('.');
    }
}

pub(crate) fn squad_shop_view_name(view: SquadShopViewKind) -> &'static str {
    match view {
        SquadShopViewKind::SquadList => "squad_list",
        SquadShopViewKind::MemberSlot => "member_slot",
        SquadShopViewKind::CharacterCandidates => "character_candidates",
        SquadShopViewKind::LevelEffects => "level_effects",
        SquadShopViewKind::Strengthen => "strengthen",
    }
}

pub(crate) fn squad_shop_level_effect_text(
    snapshot: &SquadShopSpeechSnapshot,
    level: u8,
) -> Option<&str> {
    let expected = format!("Level {}", level);
    snapshot.level_effects.iter().find_map(|effect| {
        let (label, text) = effect.split_once(": ")?;
        (label == expected).then_some(text)
    })
}

pub(crate) fn format_squad_shop_speech(
    previous: Option<&SquadShopSpeechSnapshot>,
    current: &SquadShopSpeechSnapshot,
) -> String {
    let same_character_focus = previous.is_some_and(|previous| {
        previous.root == current.root
            && previous.view == current.view
            && previous.squad_id == current.squad_id
            && previous.selected_slot == current.selected_slot
            && previous.selected == current.selected
            && previous.character == current.character
    });
    if same_character_focus
        && previous.is_some_and(|previous| previous.detail_page != current.detail_page)
        && (0..5).contains(&current.detail_page)
    {
        return format!("Character detail page {} of 5.", current.detail_page + 1);
    }

    match current.view {
        SquadShopViewKind::SquadList => {
            let mut message = format!(
                "{}, squad {} of {}. Level {} of {}. {} of {} member slots filled.",
                current.name,
                current.squad_position + 1,
                current.squad_count,
                current.current_level,
                current.max_level,
                current.member_names.len(),
                current.current_capacity
            );
            append_record_panel_description(&mut message, &current.summary);
            append_squad_shop_effect(&mut message, "Current effect", &current.current_effect);
            message
        }
        SquadShopViewKind::MemberSlot => {
            let slot = current.selected_slot.unwrap_or(0);
            if slot >= current.current_capacity as usize {
                return format!(
                    "Locked member slot {} of {}. {} currently has {} unlocked slots.",
                    slot + 1,
                    current.max_capacity,
                    current.name,
                    current.current_capacity
                );
            }
            let role = if slot == 0 { "Squad leader, " } else { "" };
            let mut message = if let Some(character_name) = current.character_name.as_deref() {
                format!(
                    "{}. {}slot {} of {} in {}.",
                    character_name,
                    role,
                    slot + 1,
                    current.max_capacity,
                    current.name
                )
            } else {
                format!(
                    "Empty {}slot {} of {} in {}.",
                    role.to_ascii_lowercase(),
                    slot + 1,
                    current.max_capacity,
                    current.name
                )
            };
            if current.character.is_some() && (0..5).contains(&current.detail_page) {
                message.push_str(&format!(
                    " Character detail page {} of 5.",
                    current.detail_page + 1
                ));
            }
            message
        }
        SquadShopViewKind::CharacterCandidates => {
            let count = current.count.unwrap_or(0);
            if count == 0 {
                return format!("No characters are available to assign to {}.", current.name);
            }
            let selected = current.selected.unwrap_or(0);
            let slot = current.selected_slot.unwrap_or(0);
            let character_name = current.character_name.as_deref().unwrap_or("Character");
            let mut message = format!(
                "{}, candidate {} of {}. Assign to {}, slot {}.",
                character_name,
                selected + 1,
                count,
                current.name,
                slot + 1
            );
            if (0..5).contains(&current.detail_page) {
                message.push_str(&format!(
                    " Character detail page {} of 5.",
                    current.detail_page + 1
                ));
            }
            message
        }
        SquadShopViewKind::LevelEffects => {
            let mut message = format!(
                "{} squad effects. Current level {} of {}.",
                current.name, current.current_level, current.max_level
            );
            append_squad_shop_effect(&mut message, "Current effect", &current.current_effect);
            if current.current_level < current.max_level {
                if let Some(next) = squad_shop_level_effect_text(current, current.current_level + 1)
                {
                    append_squad_shop_effect(&mut message, "Next level", next);
                }
            }
            message.push_str(" Press F12 to read all level effects.");
            message
        }
        SquadShopViewKind::Strengthen => {
            let count = current.count.unwrap_or(0);
            if count == 0 {
                let mut message = format!(
                    "No prisoners are available to strengthen {}. Level {} of {}.",
                    current.name, current.current_level, current.max_level
                );
                append_squad_shop_level_progress(&mut message, current);
                return message;
            }
            let character_name = current.character_name.as_deref().unwrap_or("Prisoner");
            let selected = current.selected.unwrap_or(0);
            let mut message = format!(
                "{}, prisoner {} of {}.",
                character_name,
                selected + 1,
                count
            );
            if let Some(contribution) = current.prisoner_contribution {
                message.push_str(&format!(
                    " Adds {} squad strength to {}.",
                    contribution, current.name
                ));
            }
            message.push_str(&format!(
                " Level {} of {}.",
                current.current_level, current.max_level
            ));
            append_squad_shop_level_progress(&mut message, current);
            message
        }
    }
}

pub(crate) fn format_squad_shop_context_detail(snapshot: &SquadShopSpeechSnapshot) -> String {
    let mut message = format_squad_shop_speech(None, snapshot);
    if snapshot.view == SquadShopViewKind::LevelEffects {
        let instruction = " Press F12 to read all level effects.";
        if message.ends_with(instruction) {
            message.truncate(message.len().saturating_sub(instruction.len()));
        }
    }
    if snapshot.view != SquadShopViewKind::Strengthen {
        append_squad_shop_level_progress(&mut message, snapshot);
    }
    message.push_str(&format!(
        " Prisoners contributed: {}.",
        snapshot.contributed_prisoners
    ));
    if snapshot.view == SquadShopViewKind::LevelEffects {
        if !snapshot.level_effects.is_empty() {
            message.push_str(" All level effects. ");
            message.push_str(&snapshot.level_effects.join(". "));
            if !message.ends_with(['.', '!', '?']) {
                message.push('.');
            }
        }
    } else {
        if snapshot.member_names.is_empty() {
            message.push_str(" Members: none.");
        } else {
            message.push_str(" Members: ");
            message.push_str(&snapshot.member_names.join(", "));
            message.push('.');
        }
        if snapshot.current_level < snapshot.max_level {
            if let Some(next) = squad_shop_level_effect_text(snapshot, snapshot.current_level + 1) {
                append_squad_shop_effect(&mut message, "Next level effect", next);
            }
        }
    }
    message
}

pub(crate) unsafe fn poll_squad_shop_speech(frame: u64, suppress_speech: bool) {
    if frame % FACILITY_INNER_SPEECH_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SQUAD_SHOP {
        reset_squad_shop_speech();
        return;
    }
    if suppress_speech || !facility_inner_input_is_recent(frame) {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let Some(snapshot) = build_squad_shop_speech_snapshot(base) else {
        let root = SQUAD_SHOP_UI_ROOT.load(Ordering::SeqCst);
        if !matches!(
            read_i32(root.saturating_add(SQUAD_SHOP_STATE_OFFSET)),
            Some(SQUAD_SHOP_LIST_STATE | SQUAD_SHOP_MEMBER_STATE | SQUAD_SHOP_STRENGTHEN_STATE)
        ) {
            reset_squad_shop_speech();
        }
        return;
    };
    let message = {
        let Ok(mut last) = squad_shop_speech_last().lock() else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            return;
        }
        let message = format_squad_shop_speech(last.as_ref(), &snapshot);
        *last = Some(snapshot.clone());
        message
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "squad_shop_speak frame={} root=0x{:X} state={} view={} squad_position={} squad_count={} squad_id={} group_id={} master=0x{:X} level={}/{} progress={} contributed_prisoners={} current_threshold={} next_threshold={:?} capacity={}/{} members={} slot={:?} selected={:?} count={:?} character=0x{:X} contribution={:?} tripled={} detail_page={} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.state,
        squad_shop_view_name(snapshot.view),
        snapshot.squad_position,
        snapshot.squad_count,
        snapshot.squad_id,
        snapshot.group_id,
        snapshot.master_record,
        snapshot.current_level,
        snapshot.max_level,
        snapshot.progress,
        snapshot.contributed_prisoners,
        snapshot.current_threshold,
        snapshot.next_threshold,
        snapshot.current_capacity,
        snapshot.max_capacity,
        snapshot.member_names.len(),
        snapshot.selected_slot,
        snapshot.selected,
        snapshot.count,
        snapshot.character.unwrap_or(0),
        snapshot.prisoner_contribution,
        snapshot.prisoner_tripled,
        snapshot.detail_page,
        spoken,
        message
    ));
}

pub(crate) unsafe fn squad_shop_context_detail(module: usize) -> Option<ContextDetailAnnouncement> {
    let snapshot = build_squad_shop_speech_snapshot(module)?;
    let mut message = format_squad_shop_context_detail(&snapshot);
    if let Some(detail) = snapshot
        .character
        .and_then(|character| character_status_detail(module, character))
    {
        append_character_status_detail(&mut message, &detail);
    }
    if let Some(looks) = snapshot
        .character
        .and_then(|character| character_appearance(character))
    {
        push_sentence(&mut message, &looks);
    }
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::SquadShop,
        message,
    })
}

pub(crate) fn install_squad_shop_state_dispatch_hook() -> Result<(), String> {
    if SQUAD_SHOP_STATE_DISPATCH_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + SQUAD_SHOP_STATE_DISPATCH_OFFSET) as *mut u8;
        let actual = read_byte_block::<SQUAD_SHOP_STATE_DISPATCH_PATCH_LEN>(target as usize)
            .ok_or_else(|| "Squad Shop ownership prologue is unreadable".to_string())?;
        if actual != SQUAD_SHOP_STATE_DISPATCH_PROLOGUE {
            return Err("Squad Shop ownership prologue did not match".to_string());
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_squad_shop_state_dispatch as *mut c_void,
            SQUAD_SHOP_STATE_DISPATCH_PATCH_LEN,
        )?;
        SQUAD_SHOP_STATE_DISPATCH_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SQUAD_SHOP_STATE_DISPATCH_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Squad Shop ownership hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_squad_shop_state_dispatch(root: usize, phase: u32) {
    let call = SQUAD_SHOP_STATE_DISPATCH_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = SQUAD_SHOP_STATE_DISPATCH_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityStateDispatchFn = std::mem::transmute(original);
        original_fn(root, phase);
    }

    if root >= 0x10000 {
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        let state = read_i32(root.saturating_add(SQUAD_SHOP_STATE_OFFSET)).unwrap_or(i32::MIN);
        let previous_root = SQUAD_SHOP_UI_ROOT.load(Ordering::SeqCst);
        let previous_state = SQUAD_SHOP_STATE.swap(state, Ordering::SeqCst);
        let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
        SQUAD_SHOP_LAST_FRAME.store(frame, Ordering::SeqCst);
        set_facility_ui_context(FACILITY_SQUAD_SHOP, root);
        if previous_state != state {
            reset_squad_shop_speech();
        }
        if previous_root != root
            || previous_state != state
            || previous_kind != FACILITY_SQUAD_SHOP
            || call <= 3
        {
            log_line(&format!(
                "squad_shop_owner_transition call={} frame={} root=0x{:X} state={} phase={}",
                call, frame, root, state, phase
            ));
        }
    }
}

pub(crate) unsafe fn status_page_squad_members(
    module: usize,
    character: usize,
) -> Option<Vec<usize>> {
    let squad_id = read_u8(character.checked_add(STATUS_PAGE_SQUAD_ID_OFFSET)?)? as usize;
    if squad_id >= 25 {
        return Some(Vec::new());
    }
    let lookup_address = module.checked_add(STATUS_PAGE_CHARACTER_ID_LOOKUP_OFFSET)?;
    if !is_readable_range(lookup_address, 1) {
        return None;
    }
    let lookup: CharacterIdLookupFn = std::mem::transmute(lookup_address);
    let table = module
        .checked_add(STATUS_PAGE_SQUAD_MEMBER_TABLE_OFFSET)?
        .checked_add(squad_id.checked_mul(STATUS_PAGE_SQUAD_RECORD_STRIDE)?)?;
    if !is_readable_range(table, STATUS_PAGE_SQUAD_RECORD_STRIDE) {
        return None;
    }
    let mut members = Vec::new();
    for slot in 0..STATUS_PAGE_SQUAD_MEMBER_CAPACITY {
        let entry = table.checked_add(slot.checked_mul(STATUS_PAGE_SQUAD_MEMBER_STRIDE)?)?;
        let id = read_i32(entry)?;
        if id <= 0 {
            continue;
        }
        let record = lookup(i64::from(id));
        if record >= 0x10000
            && is_readable_range(
                record,
                BATTLE_CHARACTER_CLASS_NAME_OFFSET.saturating_add(96),
            )
        {
            members.push(record);
        }
    }
    Some(members)
}

pub(crate) unsafe fn status_page_squad_index(
    module: usize,
    root: usize,
    character: usize,
) -> Option<i32> {
    let members = status_page_squad_members(module, character)?;
    if members.is_empty() {
        return Some(-1);
    }
    let selected = read_i32(root.checked_add(STATUS_PAGE_SQUAD_SELECTED_OFFSET)?)?;
    let scroll = read_i32(root.checked_add(STATUS_PAGE_SQUAD_SCROLL_OFFSET)?)?;
    let index = selected.checked_add(scroll)?;
    (selected >= 0 && selected < 8 && scroll >= 0 && index >= 0 && index < members.len() as i32)
        .then_some(index)
}
