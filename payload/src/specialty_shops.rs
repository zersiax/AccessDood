//! Innocent, Skill and Cheat Shop narration.

use super::*;

pub(crate) const INNOCENT_SHOP_UI_BUILD_OFFSET: usize = 0x6B_CB40;

pub(crate) const INNOCENT_SHOP_UI_BUILD_PATCH_LEN: usize = 15;

pub(crate) const INNOCENT_SHOP_MANAGE_STATE: i32 = 2;

pub(crate) const INNOCENT_SHOP_MANAGER_MIN_SIZE: usize = 0x2A29C;

pub(crate) const SKILL_SHOP_UI_BUILD_OFFSET: usize = 0x7D_B980;

pub(crate) const SKILL_SHOP_UI_BUILD_PATCH_LEN: usize = 15;

pub(crate) const SKILL_SHOP_CHARACTER_POINTER_OFFSET: usize = 0x1B840;

pub(crate) const SKILL_SHOP_STRENGTHEN_ROWS_OFFSET: usize = 0xBE58;

pub(crate) const SKILL_SHOP_STRENGTHEN_ROW_STRIDE: usize = 0x20;

pub(crate) const SKILL_SHOP_STRENGTHEN_SOURCE_OFFSET: usize = 0x08;

pub(crate) const SKILL_SHOP_ENHANCEMENT_CONTROL_OFFSET: usize = 0x13150;

pub(crate) const SKILL_SHOP_ENHANCEMENT_COUNT_OFFSET: usize = 0x1315C;

pub(crate) const SKILL_SHOP_ENHANCEMENT_SELECTED_OFFSET: usize = 0x131E0;

pub(crate) const SKILL_SHOP_ENHANCEMENT_MENU_ACTIVE_OFFSET: usize = 0x1B854;

pub(crate) const SKILL_SHOP_ENHANCEMENT_TRANSITION_ACTIVE_OFFSET: usize = 0x1B855;

pub(crate) const SKILL_SHOP_POWER_LEVEL_OFFSET: usize = 0x0A;

pub(crate) const SKILL_SHOP_AREA_LEVEL_OFFSET: usize = 0x0B;

pub(crate) const SKILL_SHOP_MASTER_AREA_COST_CLASS_OFFSET: usize = 0x3F6;

pub(crate) const SKILL_SHOP_MASTER_POWER_COSTS_OFFSET: usize = 0x3F8;

pub(crate) const SKILL_SHOP_MAX_POWER_LEVEL: u8 = 9;

pub(crate) const SKILL_SHOP_MAX_AREA_LEVEL: u8 = 8;

pub(crate) const SKILL_SHOP_AREA_COST_CLASS_3: [u32; 8] =
    [80, 320, 1_280, 5_120, 20_480, 81_920, 327_680, 1_310_720];

pub(crate) const SKILL_SHOP_AREA_COST_CLASS_4_OR_6: [u32; 8] =
    [20, 40, 80, 160, 320, 640, 1_280, 2_560];

pub(crate) const SKILL_SHOP_AREA_COST_DEFAULT: [u32; 8] =
    [80, 160, 320, 640, 1_280, 2_560, 5_120, 10_240];

pub(crate) const SKILL_SHOP_EVILITY_ROWS_OFFSET: usize = 0xFF48;

pub(crate) const SKILL_SHOP_EVILITY_ROW_STRIDE: usize = 0x10;

pub(crate) const SKILL_SHOP_MAX_ROWS: i32 = 512;

pub(crate) const CHEAT_SHOP_ADJUST_RENDER_OFFSET: usize = 0x7A_AAE0;

pub(crate) const CHEAT_SHOP_ADJUST_RENDER_PROLOGUE: [u8; CHEAT_SHOP_ADJUST_RENDER_PATCH_LEN] = [
    0x48, 0x8B, 0xC4, 0x48, 0x89, 0x58, 0x10, 0x48, 0x89, 0x70, 0x18, 0x48, 0x89, 0x78, 0x20,
];

pub(crate) const CHEAT_SHOP_ADJUST_STATE: i32 = 1;

pub(crate) const CHEAT_SHOP_RECORD_LABEL_OFFSET: usize = 0x20;

pub(crate) const CHEAT_SHOP_RECORD_HELP_OFFSET: usize = 0x120;

pub(crate) const CHEAT_SHOP_RECORD_TEXT_CAPACITY: usize = 0x100;

pub(crate) const CHEAT_SHOP_VALUE_TABLE_OFFSET: usize = 0x0557_4B02;

pub(crate) const CHEAT_SHOP_VALUE_COUNT: usize = 24;

pub(crate) static INNOCENT_SHOP_UI_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static INNOCENT_SHOP_UI_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static INNOCENT_SHOP_UI_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static INNOCENT_SHOP_SPEECH_LAST: OnceLock<Mutex<Option<InnocentShopSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) static SKILL_SHOP_UI_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SKILL_SHOP_UI_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SKILL_SHOP_UI_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static SKILL_SHOP_SPEECH_LAST: OnceLock<Mutex<Option<SkillShopSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) static CHEAT_SHOP_ADJUST_RENDER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static CHEAT_SHOP_ADJUST_RENDER_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static CHEAT_SHOP_ADJUST_RENDER_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static CHEAT_SHOP_STATE: AtomicI32 = AtomicI32::new(i32::MIN);

pub(crate) static CHEAT_SHOP_SPEECH_LAST: OnceLock<Mutex<Option<CheatShopSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) unsafe fn is_active_skill_shop_enhancement_control(control: usize) -> bool {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SKILL_SHOP {
        return false;
    }
    let root = SKILL_SHOP_UI_ROOT.load(Ordering::SeqCst);
    root >= 0x10000
        && read_i32(root.saturating_add(SKILL_SHOP_STATE_OFFSET))
            == Some(SKILL_SHOP_STRENGTHEN_STATE)
        && read_u8(root.saturating_add(SKILL_SHOP_ENHANCEMENT_MENU_ACTIVE_OFFSET))
            .is_some_and(|active| active != 0)
        && root.checked_add(SKILL_SHOP_ENHANCEMENT_CONTROL_OFFSET) == Some(control)
}

pub(crate) fn innocent_shop_speech_last() -> &'static Mutex<Option<InnocentShopSpeechSnapshot>> {
    INNOCENT_SHOP_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_innocent_shop_speech() {
    let Some(state) = INNOCENT_SHOP_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn skill_shop_speech_last() -> &'static Mutex<Option<SkillShopSpeechSnapshot>> {
    SKILL_SHOP_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_skill_shop_speech() {
    let Some(state) = SKILL_SHOP_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn cheat_shop_speech_last() -> &'static Mutex<Option<CheatShopSpeechSnapshot>> {
    CHEAT_SHOP_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_cheat_shop_speech() {
    let Some(state) = CHEAT_SHOP_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn innocent_shop_slot_speech(snapshot: &InnocentShopSpeechSnapshot) -> String {
    if snapshot.slot_count == 0 {
        return "No Innocent slots.".to_string();
    }
    let position = format!(
        "slot {} of {}",
        snapshot.slot_selected + 1,
        snapshot.slot_count
    );
    if snapshot.innocent_id == 0 {
        return format!("Empty Innocent {}.", position);
    }
    let name = snapshot.innocent_name.as_deref().unwrap_or("Innocent");
    let value = snapshot
        .innocent_value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "unknown value".to_string());
    let status = if snapshot.subdued == Some(true) {
        "subdued"
    } else {
        "not subdued"
    };
    let summary = format!("{} {}, {}, {}.", name, value, status, position);
    snapshot
        .innocent_description
        .as_deref()
        .map(str::trim)
        .filter(|description| !description.is_empty())
        .map_or(summary.clone(), |description| {
            format!("{} {}", summary, description)
        })
}

pub(crate) fn innocent_shop_speech_changed(
    previous: &InnocentShopSpeechSnapshot,
    current: &InnocentShopSpeechSnapshot,
) -> bool {
    previous.root != current.root
        || previous.manager != current.manager
        || previous.item_selected != current.item_selected
        || previous.item_count != current.item_count
        || previous.item_record != current.item_record
        || previous.item_label != current.item_label
        || previous.browsing != current.browsing
        || previous.innocents != current.innocents
        || previous.selection_stage != current.selection_stage
        || previous.slot_selected != current.slot_selected
        || previous.slot_count != current.slot_count
        || previous.innocent_id != current.innocent_id
        || previous.innocent_name != current.innocent_name
        || previous.innocent_value != current.innocent_value
        || previous.subdued != current.subdued
        || previous.innocent_description != current.innocent_description
}

pub(crate) fn format_innocent_shop_speech(
    previous: Option<&InnocentShopSpeechSnapshot>,
    current: &InnocentShopSpeechSnapshot,
) -> String {
    if current.browsing {
        return format!(
            "{}. {} {} of {}.",
            current.item_label,
            format_item_innocents(current.slot_count, current.innocents.as_deref()),
            current.item_selected + 1,
            current.item_count
        );
    }
    let slot = innocent_shop_slot_speech(current);
    if previous
        .is_some_and(|previous| previous.browsing && previous.item_record == current.item_record)
    {
        return format!("Choose an Innocent slot. {}", slot);
    }
    if current.selection_stage == 1 {
        if let Some(previous) = previous.filter(|previous| previous.selection_stage == 0) {
            return format!(
                "Source selected: {} Destination: {} Move up or down to a destination slot, then confirm to move or swap; cancel to stop.",
                innocent_shop_slot_speech(previous),
                slot
            );
        }
        return format!("Destination: {} Confirm to move or swap.", slot);
    }
    if previous.is_some_and(|previous| previous.selection_stage == 1) {
        return format!("Move selection ended. {}", slot);
    }
    let item_changed = previous.is_none_or(|previous| {
        previous.root != current.root
            || previous.manager != current.manager
            || previous.item_record != current.item_record
            || previous.item_selected != current.item_selected
            || previous.item_count != current.item_count
    });
    if item_changed {
        format!(
            "{}, {} of {}. {}",
            current.item_label,
            current.item_selected + 1,
            current.item_count,
            slot
        )
    } else {
        slot
    }
}

pub(crate) fn innocent_shop_committed_item_matches(
    committed_item: usize,
    selected_item: usize,
) -> bool {
    committed_item == 0 || committed_item == selected_item
}

pub(crate) unsafe fn build_innocent_shop_speech_snapshot(
    base: usize,
) -> Option<InnocentShopSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_INNOCENT_SHOP {
        return None;
    }
    let root = INNOCENT_SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000
        || !read_usize(root).is_some_and(|vtable| is_probable_game_vtable(vtable, base))
        || read_i32(root.checked_add(INNOCENT_SHOP_STATE_OFFSET)?)? != INNOCENT_SHOP_MANAGE_STATE
    {
        return None;
    }
    let manager = read_usize(base.checked_add(INNOCENT_SHOP_MANAGER_PTR_OFFSET)?)?;
    if manager < 0x10000 || !is_readable_range(manager, INNOCENT_SHOP_MANAGER_MIN_SIZE) {
        return None;
    }
    let browsing = innocent_shop_is_browsing(manager)?;
    let control = manager.checked_add(INNOCENT_SHOP_ITEM_CONTROL_OFFSET)?;
    let selection = shop_list_selection(base, control)?;
    let committed_item = read_usize(manager.checked_add(INNOCENT_SHOP_SELECTED_ITEM_OFFSET)?)?;
    // While browsing, the item opened last stays committed.
    if !browsing && !innocent_shop_committed_item_matches(committed_item, selection.item_record) {
        return None;
    }
    let (item_label, item_master) = item_instance_menu_label(base, selection.item_record, false)?;
    if item_master != selection.item_master {
        return None;
    }
    let selection_stage = read_i32(manager.checked_add(INNOCENT_SHOP_SELECTION_STAGE_OFFSET)?)?;
    if !(0..=1).contains(&selection_stage) {
        return None;
    }
    let slot_count = i32::from(read_u8(
        selection
            .item_record
            .checked_add(ITEM_INSTANCE_INNOCENT_SLOT_COUNT_OFFSET)?,
    )?);
    if !(0..=ITEM_INSTANCE_MAX_INNOCENT_SLOTS as i32).contains(&slot_count) {
        return None;
    }

    let (slot_selected, innocent_id, innocent_name, innocent_value, subdued, innocent_description) =
        if slot_count == 0 || browsing {
            (-1, 0, None, None, None, None)
        } else {
            let slot_selected = read_i32(manager.checked_add(INNOCENT_SHOP_SELECTED_SLOT_OFFSET)?)?;
            if slot_selected < 0 || slot_selected >= slot_count {
                return None;
            }
            let slot = selection
                .item_record
                .checked_add(ITEM_INSTANCE_INNOCENT_BASE_OFFSET)?
                .checked_add(
                    (slot_selected as usize).checked_mul(ITEM_INSTANCE_INNOCENT_STRIDE)?,
                )?;
            let innocent_id = read_u32(slot.checked_add(ITEM_INSTANCE_INNOCENT_ID_OFFSET)?)?;
            if innocent_id == 0 {
                (slot_selected, 0, None, None, None, None)
            } else {
                let master = innocent_master_record(base, innocent_id)?;
                let maximum = read_i32(master)?;
                let stored = read_i32(slot.checked_add(ITEM_INSTANCE_INNOCENT_VALUE_OFFSET)?)?;
                let state = read_u8(slot.checked_add(ITEM_INSTANCE_INNOCENT_STATE_OFFSET)?)?;
                (
                    slot_selected,
                    innocent_id,
                    Some(innocent_master_localized_name(base, master)?),
                    Some(item_innocent_display_value(maximum, stored, state)?),
                    Some(state != 0),
                    innocent_master_localized_description(base, master),
                )
            }
        };

    Some(InnocentShopSpeechSnapshot {
        root,
        manager,
        control,
        item_selected: selection.selected,
        item_count: selection.count,
        physical_index: selection.physical_index,
        item_record: selection.item_record,
        item_master,
        item_label,
        browsing,
        innocents: item_context_detail(base, selection.item_record, item_master)
            .map(|detail| detail.innocents),
        selection_stage,
        slot_selected,
        slot_count,
        innocent_id,
        innocent_name,
        innocent_value,
        subdued,
        innocent_description,
    })
}

pub(crate) unsafe fn poll_innocent_shop_speech(frame: u64, suppress_speech: bool) {
    if frame % FACILITY_INNER_SPEECH_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_INNOCENT_SHOP {
        reset_innocent_shop_speech();
        return;
    }
    if suppress_speech {
        return;
    }
    if !facility_inner_input_is_recent(frame) {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    if poll_innocent_warehouse(frame, base) {
        reset_innocent_shop_speech();
        return;
    }
    let Some(snapshot) = build_innocent_shop_speech_snapshot(base) else {
        let root = INNOCENT_SHOP_UI_ROOT.load(Ordering::SeqCst);
        if read_i32(root.saturating_add(INNOCENT_SHOP_STATE_OFFSET))
            != Some(INNOCENT_SHOP_MANAGE_STATE)
        {
            reset_innocent_shop_speech();
        }
        return;
    };
    let message = {
        let Ok(mut last) = innocent_shop_speech_last().lock() else {
            return;
        };
        if last
            .as_ref()
            .is_some_and(|previous| !innocent_shop_speech_changed(previous, &snapshot))
        {
            return;
        }
        let message = format_innocent_shop_speech(last.as_ref(), &snapshot);
        *last = Some(snapshot.clone());
        message
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "innocent_shop_speak frame={} root=0x{:X} manager=0x{:X} control=0x{:X} item_selected={} item_count={} physical={} item=0x{:X} stage={} slot_selected={} slot_count={} innocent_id={} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.manager,
        snapshot.control,
        snapshot.item_selected,
        snapshot.item_count,
        snapshot.physical_index,
        snapshot.item_record,
        snapshot.selection_stage,
        snapshot.slot_selected,
        snapshot.slot_count,
        snapshot.innocent_id,
        spoken,
        message
    ));
}

pub(crate) fn skill_shop_kind_label(kind: SkillShopListKind) -> &'static str {
    match kind {
        SkillShopListKind::StrengthenSkill => "Strengthen Skill",
        SkillShopListKind::LearnEvility => "Learn Evility",
        SkillShopListKind::ConvertEvility => "Convert Evility",
    }
}

pub(crate) fn skill_shop_area_enhancement_cost(
    cost_class: u8,
    master_code: u32,
    current_level: u8,
) -> Option<u32> {
    let index = usize::from(current_level);
    if index >= usize::from(SKILL_SHOP_MAX_AREA_LEVEL) {
        return None;
    }
    let costs = if cost_class == 3 {
        &SKILL_SHOP_AREA_COST_CLASS_3
    } else if cost_class == 4 || cost_class == 6 || master_code == 0x5DB {
        &SKILL_SHOP_AREA_COST_CLASS_4_OR_6
    } else {
        &SKILL_SHOP_AREA_COST_DEFAULT
    };
    costs.get(index).copied()
}

pub(crate) unsafe fn skill_shop_next_power_cost(master: usize, current_level: u8) -> Option<u32> {
    if current_level >= SKILL_SHOP_MAX_POWER_LEVEL {
        return None;
    }
    let offset = usize::from(current_level).checked_mul(std::mem::size_of::<u32>())?;
    read_u32(
        master
            .checked_add(SKILL_SHOP_MASTER_POWER_COSTS_OFFSET)?
            .checked_add(offset)?,
    )
    .filter(|cost| *cost > 0)
}

pub(crate) unsafe fn skill_shop_enhancement_menu_snapshot(
    base: usize,
    root: usize,
) -> Option<SkillShopEnhancementMenuSnapshot> {
    let control = root.checked_add(SKILL_SHOP_ENHANCEMENT_CONTROL_OFFSET)?;
    let count = read_i32(root.checked_add(SKILL_SHOP_ENHANCEMENT_COUNT_OFFSET)?)?;
    let selected = read_i32(root.checked_add(SKILL_SHOP_ENHANCEMENT_SELECTED_OFFSET)?)?;
    if read_u8(root.checked_add(SKILL_SHOP_ENHANCEMENT_MENU_ACTIVE_OFFSET)?)? == 0
        || !(2..=3).contains(&count)
        || selected < 0
        || selected >= count
        || !read_usize(control).is_some_and(|vtable| is_probable_game_vtable(vtable, base))
    {
        return None;
    }
    let fallback = match selected {
        0 => "Strengthen Power",
        1 => "Weaken Power",
        2 => "Increase Area",
        _ => return None,
    };
    let label = read_standard_menu_items(control, count)
        .ok()
        .and_then(|items| {
            items
                .into_iter()
                .find(|item| item.index == selected as u32)
                .map(|item| item.label)
        })
        .unwrap_or_else(|| fallback.to_string());
    Some(SkillShopEnhancementMenuSnapshot {
        control,
        selected,
        count,
        label,
    })
}

pub(crate) unsafe fn skill_shop_enhancement_detail(
    base: usize,
    root: usize,
    character: usize,
    source: usize,
    master: usize,
) -> Option<SkillShopEnhancementDetail> {
    let power_level = read_u8(source.checked_add(SKILL_SHOP_POWER_LEVEL_OFFSET)?)?;
    let area_level = read_u8(source.checked_add(SKILL_SHOP_AREA_LEVEL_OFFSET)?)?;
    if power_level > SKILL_SHOP_MAX_POWER_LEVEL || area_level > SKILL_SHOP_MAX_AREA_LEVEL {
        return None;
    }
    let area_cost_class = read_u8(master.checked_add(SKILL_SHOP_MASTER_AREA_COST_CLASS_OFFSET)?)?;
    Some(SkillShopEnhancementDetail {
        power_level,
        area_level,
        next_power_cost: skill_shop_next_power_cost(master, power_level),
        next_area_cost: skill_shop_area_enhancement_cost(
            area_cost_class,
            read_u32(master)?,
            area_level,
        ),
        current_mana: read_character_mana(character)?,
        sp_cost: [
            skill_shop_sp_cost(base, master, source, power_level),
            (power_level < SKILL_SHOP_MAX_POWER_LEVEL)
                .then(|| skill_shop_sp_cost(base, master, source, power_level + 1))
                .flatten(),
            power_level
                .checked_sub(1)
                .and_then(|level| skill_shop_sp_cost(base, master, source, level)),
        ],
        shape: skill_shop_shape(base, master),
        menu: skill_shop_enhancement_menu_snapshot(base, root),
    })
}

pub(crate) fn append_skill_shop_cost(message: &mut String, cost: u32, available_mana: u32) {
    message.push_str(&format!(
        " Costs {} Mana. {} Mana available.",
        cost, available_mana
    ));
    if cost > available_mana {
        message.push_str(" Insufficient Mana.");
    }
}

fn append_sp_cost_change(message: &mut String, now: Option<i64>, then: Option<i64>) {
    if let (Some(now), Some(then)) = (now, then) {
        message.push_str(&format!(" SP cost {} to {}.", now, then));
    }
}

pub(crate) fn format_skill_shop_evility(
    context_changed: bool,
    current: &SkillShopSpeechSnapshot,
    detail: &SkillShopEvilityDetail,
) -> String {
    let mut message = String::new();
    if context_changed {
        push_sentence(
            &mut message,
            &format!("{}, {} Mana", current.character_name, detail.current_mana),
        );
        push_sentence(&mut message, skill_shop_kind_label(current.kind));
    }
    push_sentence(&mut message, &current.label);
    if current.kind == SkillShopListKind::ConvertEvility {
        push_sentence(&mut message, &format!("Gives {} Mana", detail.mana));
    } else if detail.mana > detail.current_mana {
        push_sentence(
            &mut message,
            &format!("Costs {} Mana, not enough Mana", detail.mana),
        );
    } else {
        push_sentence(&mut message, &format!("Costs {} Mana", detail.mana));
    }
    if let Some(cost) = detail.slot_cost {
        push_sentence(&mut message, &format!("Slot cost {}", cost));
    }
    push_sentence(&mut message, &current.description);
    push_sentence(
        &mut message,
        &format!("{} of {}", current.selected + 1, current.count),
    );
    message
}

pub(crate) fn skill_shop_enhancement_status(detail: &SkillShopEnhancementDetail) -> String {
    let mut status = detail.sp_cost[0]
        .map(|cost| format!("Costs {} SP. ", cost))
        .unwrap_or_default();
    status.push_str(&format!("Power enhancement +{}.", detail.power_level));
    if let Some(cost) = detail.next_power_cost {
        status.push_str(&format!(" Next Power enhancement costs {} Mana.", cost));
    } else {
        status.push_str(" Maximum Power enhancement.");
    }
    if detail.area_level > 0 {
        status.push_str(&format!(" Area enhancement +{}.", detail.area_level));
    }
    if let Some(shape) = &detail.shape {
        status.push_str(&format!(" {shape}."));
    }
    status
}

pub(crate) fn format_skill_shop_enhancement_menu(
    context_changed: bool,
    current: &SkillShopSpeechSnapshot,
    detail: &SkillShopEnhancementDetail,
    menu: &SkillShopEnhancementMenuSnapshot,
) -> String {
    let mut message = if context_changed {
        format!(
            "{}. {}. {}. {}, {} of {}.",
            current.character_name,
            skill_shop_kind_label(current.kind),
            current.label,
            menu.label,
            menu.selected + 1,
            menu.count
        )
    } else {
        format!("{}, {} of {}.", menu.label, menu.selected + 1, menu.count)
    };
    match menu.selected {
        0 => {
            if let Some(cost) = detail.next_power_cost {
                message.push_str(&format!(
                    " Power enhancement +{} to +{}.",
                    detail.power_level,
                    detail.power_level + 1
                ));
                append_sp_cost_change(&mut message, detail.sp_cost[0], detail.sp_cost[1]);
                append_skill_shop_cost(&mut message, cost, detail.current_mana);
            } else {
                message.push_str(&format!(
                    " Power enhancement +{}. Maximum level.",
                    detail.power_level
                ));
            }
        }
        1 => {
            if detail.power_level > 0 {
                message.push_str(&format!(
                    " Power enhancement +{} to +{}.",
                    detail.power_level,
                    detail.power_level - 1
                ));
                append_sp_cost_change(&mut message, detail.sp_cost[0], detail.sp_cost[2]);
                message.push_str(" No Mana cost.");
            } else {
                message.push_str(" Power enhancement +0. Minimum level; cannot weaken.");
            }
        }
        2 => {
            if let Some(cost) = detail.next_area_cost {
                message.push_str(&format!(
                    " Area enhancement +{} to +{}.",
                    detail.area_level,
                    detail.area_level + 1
                ));
                append_skill_shop_cost(&mut message, cost, detail.current_mana);
            } else {
                message.push_str(&format!(
                    " Area enhancement +{}. Maximum level.",
                    detail.area_level
                ));
            }
        }
        _ => {}
    }
    message
}

pub(crate) fn format_skill_shop_speech(
    previous: Option<&SkillShopSpeechSnapshot>,
    current: &SkillShopSpeechSnapshot,
    include_description: bool,
) -> String {
    let context_changed = previous.is_none_or(|previous| {
        previous.root != current.root
            || previous.kind != current.kind
            || previous.character != current.character
    });
    if let Some((detail, menu)) = current
        .enhancement
        .as_ref()
        .and_then(|detail| detail.menu.as_ref().map(|menu| (detail, menu)))
    {
        let mut message =
            format_skill_shop_enhancement_menu(context_changed, current, detail, menu);
        if include_description && !current.description.is_empty() {
            message.push(' ');
            message.push_str(&current.description);
            if !message.ends_with('.') && !message.ends_with('!') && !message.ends_with('?') {
                message.push('.');
            }
        }
        return message;
    }
    if let Some(detail) = current.evility.as_ref() {
        return format_skill_shop_evility(context_changed, current, detail);
    }
    let mut message = if context_changed {
        format!(
            "{}. {}. {}, {} of {}.",
            current.character_name,
            skill_shop_kind_label(current.kind),
            current.label,
            current.selected + 1,
            current.count
        )
    } else {
        format!(
            "{}, {} of {}.",
            current.label,
            current.selected + 1,
            current.count
        )
    };
    if let Some(detail) = current.enhancement.as_ref() {
        message.push(' ');
        message.push_str(&skill_shop_enhancement_status(detail));
    }
    if include_description && !current.description.is_empty() {
        message.push(' ');
        message.push_str(&current.description);
        if !message.ends_with('.') && !message.ends_with('!') && !message.ends_with('?') {
            message.push('.');
        }
    }
    message
}

pub(crate) unsafe fn build_skill_shop_speech_snapshot(
    base: usize,
) -> Option<SkillShopSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SKILL_SHOP {
        return None;
    }
    let root = SKILL_SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000
        || !read_usize(root).is_some_and(|vtable| is_probable_game_vtable(vtable, base))
    {
        return None;
    }
    let state = read_i32(root.checked_add(SKILL_SHOP_STATE_OFFSET)?)?;
    let kind = match state {
        SKILL_SHOP_STRENGTHEN_STATE => SkillShopListKind::StrengthenSkill,
        SKILL_SHOP_LEARN_EVILITY_STATE => SkillShopListKind::LearnEvility,
        SKILL_SHOP_CONVERT_EVILITY_STATE => SkillShopListKind::ConvertEvility,
        _ => return None,
    };
    let character = read_usize(root.checked_add(SKILL_SHOP_CHARACTER_POINTER_OFFSET)?)?;
    character_pool_record_index(base, character)?;
    let character_name = status_page_character_name(character)?;

    let (control, count, selected, source_record, catalog_record, record_id, label, description) =
        match kind {
            SkillShopListKind::StrengthenSkill => {
                let control = root.checked_add(SKILL_SHOP_STRENGTHEN_CONTROL_OFFSET)?;
                let count = read_i32(root.checked_add(SKILL_SHOP_STRENGTHEN_COUNT_OFFSET)?)?;
                let selected = read_i32(root.checked_add(SKILL_SHOP_STRENGTHEN_SELECTED_OFFSET)?)?;
                if count <= 0
                    || count > SKILL_SHOP_MAX_ROWS
                    || selected < 0
                    || selected >= count
                    || !read_usize(control)
                        .is_some_and(|vtable| is_probable_game_vtable(vtable, base))
                {
                    return None;
                }
                let row = root
                    .checked_add(SKILL_SHOP_STRENGTHEN_ROWS_OFFSET)?
                    .checked_add(
                        (selected as usize).checked_mul(SKILL_SHOP_STRENGTHEN_ROW_STRIDE)?,
                    )?;
                let source_record =
                    read_usize(row.checked_add(SKILL_SHOP_STRENGTHEN_SOURCE_OFFSET)?)?;
                let (record_id, catalog_record) =
                    skill_master_record_from_source(base, source_record)?;
                (
                    control,
                    count,
                    selected,
                    source_record,
                    catalog_record,
                    record_id,
                    battle_skill_name(base, catalog_record)?,
                    battle_skill_help(base, catalog_record).unwrap_or_default(),
                )
            }
            SkillShopListKind::LearnEvility | SkillShopListKind::ConvertEvility => {
                let control = root.checked_add(SKILL_SHOP_EVILITY_CONTROL_OFFSET)?;
                let count = read_i32(root.checked_add(SKILL_SHOP_EVILITY_COUNT_OFFSET)?)?;
                let selected = read_i32(root.checked_add(SKILL_SHOP_EVILITY_SELECTED_OFFSET)?)?;
                if count <= 0
                    || count > SKILL_SHOP_MAX_ROWS
                    || selected < 0
                    || selected >= count
                    || !read_usize(control)
                        .is_some_and(|vtable| is_probable_game_vtable(vtable, base))
                {
                    return None;
                }
                let row = root
                    .checked_add(SKILL_SHOP_EVILITY_ROWS_OFFSET)?
                    .checked_add((selected as usize).checked_mul(SKILL_SHOP_EVILITY_ROW_STRIDE)?)?;
                let source_record = read_usize(row)?;
                let record_id = read_u32(source_record)?;
                let catalog_record = evility_record(base, record_id)?;
                if catalog_record != source_record {
                    return None;
                }
                (
                    control,
                    count,
                    selected,
                    source_record,
                    catalog_record,
                    record_id,
                    evility_record_name(base, record_id)?,
                    evility_record_description(base, record_id).unwrap_or_default(),
                )
            }
        };

    let enhancement = if kind == SkillShopListKind::StrengthenSkill {
        skill_shop_enhancement_detail(base, root, character, source_record, catalog_record)
    } else {
        None
    };

    let evility = if kind == SkillShopListKind::StrengthenSkill {
        None
    } else {
        skill_shop_evility_detail(kind, character, catalog_record)
    };

    Some(SkillShopSpeechSnapshot {
        root,
        state,
        kind,
        character,
        character_name,
        control,
        selected,
        count,
        source_record,
        catalog_record,
        record_id,
        label,
        description,
        enhancement,
        evility,
    })
}

pub(crate) unsafe fn poll_skill_shop_speech(frame: u64, suppress_speech: bool) {
    if frame % FACILITY_INNER_SPEECH_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SKILL_SHOP {
        reset_skill_shop_speech();
        return;
    }
    if suppress_speech {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let notice = poll_skill_shop_view(frame, base);
    if notice.is_none() && !facility_inner_input_is_recent(frame) {
        return;
    }
    let Some(snapshot) = build_skill_shop_speech_snapshot(base) else {
        let root = SKILL_SHOP_UI_ROOT.load(Ordering::SeqCst);
        if !matches!(
            read_i32(root.saturating_add(SKILL_SHOP_STATE_OFFSET)),
            Some(
                SKILL_SHOP_STRENGTHEN_STATE
                    | SKILL_SHOP_LEARN_EVILITY_STATE
                    | SKILL_SHOP_CONVERT_EVILITY_STATE
            )
        ) {
            reset_skill_shop_speech();
        }
        if let Some(notice) = notice {
            speak(&notice, true);
        }
        return;
    };
    if snapshot.kind == SkillShopListKind::StrengthenSkill
        && read_u8(
            snapshot
                .root
                .saturating_add(SKILL_SHOP_ENHANCEMENT_TRANSITION_ACTIVE_OFFSET),
        )
        .is_some_and(|active| active != 0)
    {
        return;
    }
    let message = {
        let Ok(mut last) = skill_shop_speech_last().lock() else {
            return;
        };
        if notice.is_none() && last.as_ref() == Some(&snapshot) {
            return;
        }
        let mut message = notice.unwrap_or_default();
        push_sentence(
            &mut message,
            &format_skill_shop_speech(last.as_ref(), &snapshot, false),
        );
        let new_skill = last
            .as_ref()
            .is_none_or(|last| last.catalog_record != snapshot.catalog_record);
        if new_skill && snapshot.kind == SkillShopListKind::StrengthenSkill {
            push_skill_look(&mut message, snapshot.catalog_record);
        }
        *last = Some(snapshot.clone());
        message
    };
    let spoken = speak(&message, true);
    let enhancement = snapshot.enhancement.as_ref();
    let enhancement_menu = enhancement.and_then(|detail| detail.menu.as_ref());
    log_line(&format!(
        "skill_shop_speak frame={} root=0x{:X} state={} kind={} character=0x{:X} control=0x{:X} selected={} count={} source=0x{:X} catalog=0x{:X} id={} power_level={:?} area_level={:?} next_power_cost={:?} next_area_cost={:?} mana={:?} enhancement_control={:?} enhancement_selected={:?} enhancement_count={:?} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.state,
        skill_shop_kind_label(snapshot.kind),
        snapshot.character,
        snapshot.control,
        snapshot.selected,
        snapshot.count,
        snapshot.source_record,
        snapshot.catalog_record,
        snapshot.record_id,
        enhancement.map(|detail| detail.power_level),
        enhancement.map(|detail| detail.area_level),
        enhancement.and_then(|detail| detail.next_power_cost),
        enhancement.and_then(|detail| detail.next_area_cost),
        enhancement.map(|detail| detail.current_mana),
        enhancement_menu.map(|menu| menu.control),
        enhancement_menu.map(|menu| menu.selected),
        enhancement_menu.map(|menu| menu.count),
        spoken,
        message
    ));
}

pub(crate) fn cheat_shop_setting_index(base: usize, value_pointer: usize) -> Option<usize> {
    let first = base.checked_add(CHEAT_SHOP_VALUE_TABLE_OFFSET)?;
    let delta = value_pointer.checked_sub(first)?;
    if delta % 2 != 0 {
        return None;
    }
    let index = delta / 2;
    (index < CHEAT_SHOP_VALUE_COUNT).then_some(index)
}

pub(crate) fn format_cheat_shop_value(setting_index: Option<usize>, value: u16) -> String {
    match setting_index {
        Some(0..=4) => format!("{} percent", value),
        Some(5) => format!("strength level {}", value),
        Some(6..=23) if value == 0 => "Off".to_string(),
        Some(6..=23) if value == 1 => "On".to_string(),
        _ => format!("setting {}", value),
    }
}

pub(crate) unsafe fn build_cheat_shop_speech_snapshot(
    base: usize,
) -> Option<CheatShopSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_CHEAT_SHOP {
        return None;
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if !ui_owner_heartbeat_is_current(frame, CHEAT_SHOP_LAST_FRAME.load(Ordering::SeqCst)) {
        return None;
    }
    let root = CHEAT_SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000
        || !read_usize(root).is_some_and(|vtable| is_probable_game_vtable(vtable, base))
    {
        return None;
    }
    let state = read_i32(root.checked_add(CHEAT_SHOP_STATE_OFFSET)?)?;
    if state != CHEAT_SHOP_ADJUST_STATE {
        return None;
    }
    let page = read_i32(root.checked_add(CHEAT_SHOP_PAGE_OFFSET)?)?;
    if !(0..CHEAT_SHOP_PAGE_COUNT).contains(&page) {
        return None;
    }
    let control = root
        .checked_add(CHEAT_SHOP_FIRST_CONTROL_OFFSET)?
        .checked_add((page as usize).checked_mul(CHEAT_SHOP_CONTROL_STRIDE)?)?;
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if count <= 0 || count > 64 || selected < 0 || selected >= count {
        return None;
    }
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add((selected as usize).checked_mul(CHEAT_SHOP_ROW_STRIDE)?)?;
    let record = read_usize(row)?;
    if record < 0x10000
        || !is_readable_range(
            record,
            CHEAT_SHOP_RECORD_VALUE_POINTER_OFFSET + std::mem::size_of::<usize>(),
        )
    {
        return None;
    }
    let label = read_utf8_c_string(
        record.checked_add(CHEAT_SHOP_RECORD_LABEL_OFFSET)?,
        CHEAT_SHOP_RECORD_TEXT_CAPACITY,
    )
    .and_then(|label| normalize_record_panel_text(&label))?;
    let description = read_utf8_c_string(
        record.checked_add(CHEAT_SHOP_RECORD_HELP_OFFSET)?,
        CHEAT_SHOP_RECORD_TEXT_CAPACITY,
    )
    .and_then(|description| normalize_record_panel_text(&description))
    .unwrap_or_default();
    let value_pointer = read_usize(record.checked_add(CHEAT_SHOP_RECORD_VALUE_POINTER_OFFSET)?)?;
    let value = read_i16(value_pointer)? as u16;
    let setting_index = cheat_shop_setting_index(base, value_pointer);

    Some(CheatShopSpeechSnapshot {
        root,
        state,
        page,
        control,
        selected,
        count,
        record,
        value_pointer,
        setting_index,
        value,
        label,
        description,
    })
}

pub(crate) fn format_cheat_shop_speech(
    previous: Option<&CheatShopSpeechSnapshot>,
    current: &CheatShopSpeechSnapshot,
) -> String {
    let value = format_cheat_shop_value(current.setting_index, current.value);
    let same_row = previous.is_some_and(|previous| {
        previous.root == current.root
            && previous.page == current.page
            && previous.selected == current.selected
            && previous.record == current.record
            && previous.label == current.label
    });
    if same_row && previous.is_some_and(|previous| previous.value != current.value) {
        return format!("{}.", value);
    }

    let mut message = format!(
        "{}, {}, page {} of {}, item {} of {}.",
        current.label,
        value,
        current.page + 1,
        CHEAT_SHOP_PAGE_COUNT,
        current.selected + 1,
        current.count
    );
    append_record_panel_description(&mut message, &current.description);
    message
}

pub(crate) unsafe fn poll_cheat_shop_speech(frame: u64, suppress_speech: bool) {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_CHEAT_SHOP {
        reset_cheat_shop_speech();
        return;
    }
    if suppress_speech || !facility_inner_input_is_recent(frame) {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let Some(snapshot) = build_cheat_shop_speech_snapshot(base) else {
        reset_cheat_shop_speech();
        return;
    };
    let message = {
        let Ok(mut last) = cheat_shop_speech_last().lock() else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            return;
        }
        let message = format_cheat_shop_speech(last.as_ref(), &snapshot);
        *last = Some(snapshot.clone());
        message
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "cheat_shop_speak frame={} root=0x{:X} state={} page={} control=0x{:X} selected={} count={} record=0x{:X} value_ptr=0x{:X} setting_index={:?} value={} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.state,
        snapshot.page,
        snapshot.control,
        snapshot.selected,
        snapshot.count,
        snapshot.record,
        snapshot.value_pointer,
        snapshot.setting_index,
        snapshot.value,
        spoken,
        message
    ));
}

pub(crate) unsafe fn innocent_shop_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    if let Some(message) = innocent_warehouse_detail(module) {
        return Some(ContextDetailAnnouncement {
            provider: ContextDetailProvider::InnocentShop,
            message,
        });
    }
    let snapshot = build_innocent_shop_speech_snapshot(module)?;
    let detail = item_context_detail(module, snapshot.item_record, snapshot.item_master)?;
    let title = if snapshot.browsing {
        snapshot.item_label.clone()
    } else {
        format!(
            "{}. {}",
            snapshot.item_label,
            innocent_shop_slot_speech(&snapshot)
        )
    };
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::InnocentShop,
        message: item_context_detail_message(&title, &detail),
    })
}

pub(crate) unsafe fn skill_shop_context_detail(module: usize) -> Option<ContextDetailAnnouncement> {
    let message = if let Some(snapshot) = build_skill_shop_speech_snapshot(module) {
        let mut message = format_skill_shop_speech(None, &snapshot, true);
        if snapshot.evility.is_some() {
            if let Some(evilities) = character_evilities_message(module, snapshot.character) {
                push_sentence(
                    &mut message,
                    &format!("{}'s Evilities. {}", snapshot.character_name, evilities),
                );
            }
        }
        message
    } else {
        skill_shop_character_detail(module)?
    };
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::SkillShop,
        message,
    })
}

pub(crate) unsafe fn cheat_shop_context_detail(module: usize) -> Option<ContextDetailAnnouncement> {
    let snapshot = build_cheat_shop_speech_snapshot(module)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::CheatShop,
        message: format_cheat_shop_speech(None, &snapshot),
    })
}

pub(crate) fn install_innocent_shop_ui_build_hook() -> Result<(), String> {
    if INNOCENT_SHOP_UI_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + INNOCENT_SHOP_UI_BUILD_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "Innocent Shop UI build",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x6C, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24,
                0x18,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_innocent_shop_ui_build as *mut c_void,
            INNOCENT_SHOP_UI_BUILD_PATCH_LEN,
        )?;
        INNOCENT_SHOP_UI_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        INNOCENT_SHOP_UI_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Innocent Shop UI build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_innocent_shop_ui_build(root: usize) {
    let call = INNOCENT_SHOP_UI_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = INNOCENT_SHOP_UI_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = INNOCENT_SHOP_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_INNOCENT_SHOP, root);
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if previous_root != root || previous_kind != FACILITY_INNOCENT_SHOP || call <= 3 {
        log_line(&format!(
            "innocent_shop_ui_build captured call={} frame={} root=0x{:X}",
            call, frame, root
        ));
    }
}

pub(crate) fn install_skill_shop_ui_build_hook() -> Result<(), String> {
    if SKILL_SHOP_UI_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + SKILL_SHOP_UI_BUILD_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "Skill Shop UI build",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x6C, 0x24, 0x18, 0x48, 0x89, 0x74, 0x24,
                0x20,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_skill_shop_ui_build as *mut c_void,
            SKILL_SHOP_UI_BUILD_PATCH_LEN,
        )?;
        SKILL_SHOP_UI_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SKILL_SHOP_UI_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Skill Shop UI build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_skill_shop_ui_build(root: usize) {
    let call = SKILL_SHOP_UI_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = SKILL_SHOP_UI_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = SKILL_SHOP_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_SKILL_SHOP, root);
    if previous_root != root || previous_kind != FACILITY_SKILL_SHOP || call <= 3 {
        log_line(&format!(
            "skill_shop_ui_build captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn install_cheat_shop_adjust_render_hook() -> Result<(), String> {
    if CHEAT_SHOP_ADJUST_RENDER_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + CHEAT_SHOP_ADJUST_RENDER_OFFSET) as *mut u8;
        let actual = read_byte_block::<CHEAT_SHOP_ADJUST_RENDER_PATCH_LEN>(target as usize)
            .ok_or_else(|| "Cheat Shop adjustment prologue is unreadable".to_string())?;
        if actual != CHEAT_SHOP_ADJUST_RENDER_PROLOGUE {
            return Err("Cheat Shop adjustment prologue did not match".to_string());
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_cheat_shop_adjust_render as *mut c_void,
            CHEAT_SHOP_ADJUST_RENDER_PATCH_LEN,
        )?;
        CHEAT_SHOP_ADJUST_RENDER_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        CHEAT_SHOP_ADJUST_RENDER_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Cheat Shop adjustment hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_cheat_shop_adjust_render(root: usize) {
    let call = CHEAT_SHOP_ADJUST_RENDER_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = CHEAT_SHOP_ADJUST_RENDER_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }

    if root >= 0x10000 {
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        let state = read_i32(root.saturating_add(CHEAT_SHOP_STATE_OFFSET)).unwrap_or(i32::MIN);
        let previous_root = CHEAT_SHOP_UI_ROOT.load(Ordering::SeqCst);
        let previous_state = CHEAT_SHOP_STATE.swap(state, Ordering::SeqCst);
        let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
        CHEAT_SHOP_LAST_FRAME.store(frame, Ordering::SeqCst);
        set_facility_ui_context(FACILITY_CHEAT_SHOP, root);
        if previous_root != root
            || previous_state != state
            || previous_kind != FACILITY_CHEAT_SHOP
            || call <= 3
        {
            log_line(&format!(
                "cheat_shop_owner_transition call={} frame={} root=0x{:X} state={}",
                call, frame, root, state
            ));
        }
    }
}
