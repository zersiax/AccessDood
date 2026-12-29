//! Facility ownership, shared shop rows and facility hooks.

use super::*;

pub(crate) const FACILITY_UI_POLL_INTERVAL_FRAMES: u64 = 6;

pub(crate) const RECORD_PANEL_SPEECH_POLL_INTERVAL_FRAMES: u64 = 2;

pub(crate) const SHOP_UI_BUILD_OFFSET: usize = 0x79_D1A0;

pub(crate) const SHOP_UI_BUILD_PATCH_LEN: usize = 15;

pub(crate) const SHOP_CATEGORY_OFFSET: usize = 0x4C548;

pub(crate) const SHOP_SPEECH_POLL_INTERVAL_FRAMES: u64 = 2;

const SHOP_PROMPT_OPEN_OFFSET: usize = 0x5235C;
const SHOP_AMOUNT_OFFSET: usize = 0x52360;
const SHOP_MARKED_TOTAL_OFFSET: usize = 0x52368;
const SHOP_MARKED_COUNT_OFFSET: usize = 0x56D28;
const SHOP_MAX_AMOUNT: i32 = 2_000;

static SHOP_PROMPT_LAST: Mutex<Option<ShopPrompt>> = Mutex::new(None);

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_UI_SNAPSHOT_SIZE: usize = 0x40_228;

pub(crate) const CHEAT_SHOP_UI_SNAPSHOT_SIZE: usize = 0xF628;

pub(crate) const SQUAD_SHOP_PRISONER_SCROLL_OFFSET: usize = 0xBE0C;

pub(crate) const SQUAD_SHOP_PRISONER_VISIBLE_OFFSET: usize = 0xBE10;

pub(crate) const SQUAD_SHOP_UI_SNAPSHOT_SIZE: usize = 0x2_5808;

pub(crate) const FACILITY_INNER_UI_SNAPSHOT_CHUNK_SIZE: usize = 0x1000;

pub(crate) const RECRUITER_PERSONALITY_OFFSET: usize = 0x2F668;

pub(crate) const RECRUITER_ELEMENT_OFFSET: usize = 0x2F670;

pub(crate) const HOSPITAL_TOP_LEVEL_COUNT_OFFSET: usize = 0x5E048;

pub(crate) const HOSPITAL_TOP_LEVEL_SELECTED_OFFSET: usize = 0x5E04C;

pub(crate) const SETTINGS_PAGE_BUILD_OFFSET: usize = 0x26_C2F0;

pub(crate) const SETTINGS_PAGE_BUILD_PATCH_LEN: usize = 15;

pub(crate) const SETTINGS_UPDATE_OFFSET: usize = 0x27_24A0;

pub(crate) const SETTINGS_UPDATE_PROLOGUE: [u8; SETTINGS_UPDATE_PATCH_LEN] = [
    0x4C, 0x8B, 0xDC, 0x55, 0x41, 0x57, 0x49, 0x8D, 0x6B, 0xE8, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00,
    0x00,
];

pub(crate) const SETTINGS_VALUE_OFFSET: usize = 0x2B_D8F0;

pub(crate) const SETTINGS_STATE_OFFSET: usize = 0x14;

pub(crate) const SETTINGS_PAGE_OFFSET: usize = 0x25878;

pub(crate) const SETTINGS_PAGE_COUNT_OFFSET: usize = 0x2587C;

pub(crate) const SETTINGS_ROOT_SELECTED_OFFSET: usize = 0x256C8;

pub(crate) const SETTINGS_INCLUDE_FIRST_OPTION_OFFSET: usize = 0x260A8;

pub(crate) const SETTINGS_FIRST_CONTROL_OFFSET: usize = 0x80;

pub(crate) const SETTINGS_CONTROL_STRIDE: usize = 0x22F8;

pub(crate) const SETTINGS_ROW_ENTRY_STRIDE: usize = 0x10;

pub(crate) const SETTINGS_RECORD_LABEL_OFFSET: usize = 0x20;

pub(crate) const SETTINGS_RECORD_HELP_OFFSET: usize = 0x120;

const SETTINGS_RECORD_CHOICES_OFFSET: usize = 0x228;

const SETTINGS_CHOICE_STRIDE: usize = 0x100;

const SETTINGS_RECORD_CHOICE_INDEX_OFFSET: usize = 0xC28;

const SETTINGS_RECORD_CHOICE_COUNT_OFFSET: usize = 0xC2A;

/// The four volume settings are sliders from 0 to 10 without any text.
const SETTINGS_VOLUME_IDS: std::ops::RangeInclusive<i32> = 0x14..=0x17;

/// The screen shows a new choice slightly after the setting has changed.
const SETTINGS_TEXT_WAIT_FRAMES: u64 = 30;

static SETTINGS_TEXT_BEHIND_SINCE: AtomicU64 = AtomicU64::new(0);

pub(crate) const BATTLE_MANAGER_SIZE: usize = 0x0C_0620;

pub(crate) const BATTLE_UI_LEGEND_LABEL_OFFSET: usize = 0x87914;

pub(crate) const BATTLE_UI_LEGEND_LABEL_STRIDE: usize = 0x204;

pub(crate) const BATTLE_UI_LEGEND_COUNT_OFFSET: usize = 0x88730;

pub(crate) const BATTLE_UI_LEGEND_MASK_OFFSET: usize = 0x88738;

pub(crate) type SettingsValueFn = unsafe extern "system" fn(i32) -> i8;

pub(crate) type DatabaseRecordLookupFn = unsafe extern "system" fn(usize, i32, i32) -> i32;

pub(crate) static SHOP_UI_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SHOP_UI_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SHOP_UI_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static SHOP_SPEECH_LAST: OnceLock<Mutex<Option<ShopSpeechSnapshot>>> = OnceLock::new();

pub(crate) static FACILITY_INNER_UI_MEMORY_LAST: OnceLock<
    Mutex<Option<FacilityInnerUiMemorySnapshot>>,
> = OnceLock::new();

pub(crate) static SETTINGS_PAGE_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SETTINGS_PAGE_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SETTINGS_PAGE_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static SETTINGS_UI_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SETTINGS_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SETTINGS_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static RECORD_PANEL_SPEECH_LAST: OnceLock<Mutex<Option<RecordPanelSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) static FACILITY_PROBE_LAST: OnceLock<Mutex<Option<FacilityProbeSnapshot>>> =
    OnceLock::new();

pub(crate) static BATTLE_PROBE_LAST: OnceLock<Mutex<Option<BattleProbeSnapshot>>> = OnceLock::new();

pub(crate) static BATTLE_UI_MEMORY_LAST: OnceLock<Mutex<Option<BattleUiMemorySnapshot>>> =
    OnceLock::new();

pub(crate) fn facility_probe_last() -> &'static Mutex<Option<FacilityProbeSnapshot>> {
    FACILITY_PROBE_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn shop_speech_last() -> &'static Mutex<Option<ShopSpeechSnapshot>> {
    SHOP_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_shop_speech() {
    let Some(state) = SHOP_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn facility_inner_ui_memory_last(
) -> &'static Mutex<Option<FacilityInnerUiMemorySnapshot>> {
    FACILITY_INNER_UI_MEMORY_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn clear_facility_inner_ui_memory_snapshot() {
    if let Ok(mut last) = facility_inner_ui_memory_last().lock() {
        *last = None;
    }
}

pub(crate) fn record_panel_speech_last() -> &'static Mutex<Option<RecordPanelSpeechSnapshot>> {
    RECORD_PANEL_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_record_panel_speech() {
    let Some(state) = RECORD_PANEL_SPEECH_LAST.get() else {
        return;
    };
    if let Ok(mut last) = state.lock() {
        *last = None;
    }
}

pub(crate) fn clear_facility_ui_context() {
    FACILITY_UI_KIND.store(FACILITY_NONE, Ordering::SeqCst);
    FACILITY_UI_CONTEXT_START_FRAME.store(
        PRESENT_FRAMES.load(Ordering::SeqCst).max(1),
        Ordering::SeqCst,
    );
    if let Ok(mut detail) = menu_detail_last_announced().lock() {
        *detail = None;
    }
    reset_dimension_guide_speech();
    if let Ok(mut last) = facility_probe_last().lock() {
        *last = None;
    }
    reset_shop_speech();
    reset_innocent_shop_speech();
    reset_skill_shop_speech();
    reset_strategy_assembly_speech();
    reset_cheat_shop_speech();
    reset_squad_shop_speech();
    clear_facility_inner_ui_memory_snapshot();
    clear_recruiter_ui_memory_snapshot();
    reset_recruiter_speech();
    reset_record_panel_speech();
}

pub(crate) fn set_facility_ui_context(kind: usize, root: usize) {
    // A freshly built facility supersedes any remote hub selection made
    // beforehand. This preserves the F11 -> F12 handoff after returning to the
    // hub without allowing its grace window to survive entry into a real page.
    HUB_INTERACTABLE_LAST_EXPLICIT_FRAME.store(0, Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.swap(kind, Ordering::SeqCst);
    let previous_root = match kind {
        FACILITY_SHOP => SHOP_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_RECRUITER => RECRUITER_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_HOSPITAL => HOSPITAL_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_QUEST => QUEST_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_SETTINGS => SETTINGS_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_INNOCENT_SHOP => INNOCENT_SHOP_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_SKILL_SHOP => SKILL_SHOP_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_STRATEGY_ASSEMBLY => STRATEGY_ASSEMBLY_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_CHEAT_SHOP => CHEAT_SHOP_UI_ROOT.swap(root, Ordering::SeqCst),
        FACILITY_SQUAD_SHOP => SQUAD_SHOP_UI_ROOT.swap(root, Ordering::SeqCst),
        _ => 0,
    };
    if previous_kind != kind || previous_root != root {
        FACILITY_UI_CONTEXT_START_FRAME.store(
            PRESENT_FRAMES.load(Ordering::SeqCst).max(1),
            Ordering::SeqCst,
        );
        if let Ok(mut detail) = menu_detail_last_announced().lock() {
            *detail = None;
        }
        if let Ok(mut last) = facility_probe_last().lock() {
            *last = None;
        }
        reset_shop_speech();
        reset_innocent_shop_speech();
        reset_skill_shop_speech();
        reset_strategy_assembly_speech();
        reset_cheat_shop_speech();
        reset_squad_shop_speech();
        clear_facility_inner_ui_memory_snapshot();
        clear_recruiter_ui_memory_snapshot();
        reset_recruiter_speech();
        reset_record_panel_speech();
    }
}

pub(crate) fn facility_kind_name(kind: usize) -> &'static str {
    match kind {
        FACILITY_SHOP => "shop",
        FACILITY_RECRUITER => "recruiter",
        FACILITY_HOSPITAL => "hospital",
        FACILITY_QUEST => "quest",
        FACILITY_SETTINGS => "settings",
        FACILITY_INNOCENT_SHOP => "innocent_shop",
        FACILITY_SKILL_SHOP => "skill_shop",
        FACILITY_STRATEGY_ASSEMBLY => "strategy_assembly",
        FACILITY_CHEAT_SHOP => "cheat_shop",
        FACILITY_SQUAD_SHOP => "squad_shop",
        _ => "none",
    }
}

pub(crate) fn classify_facility_labels(labels: &[String], fallback: usize) -> usize {
    if fallback == FACILITY_SETTINGS {
        FACILITY_SETTINGS
    } else if labels
        .iter()
        .any(|label| matches!(label.as_str(), "Buy Item" | "Sell Item"))
    {
        FACILITY_SHOP
    } else if labels
        .iter()
        .any(|label| matches!(label.as_str(), "Hire Character" | "Dismiss Character"))
    {
        FACILITY_RECRUITER
    } else if labels
        .iter()
        .any(|label| matches!(label.as_str(), "Get Treated" | "Claim Prize"))
    {
        FACILITY_HOSPITAL
    } else if labels
        .iter()
        .any(|label| matches!(label.as_str(), "Accept Quests" | "Review Quests"))
    {
        FACILITY_QUEST
    } else {
        fallback
    }
}

pub(crate) unsafe fn facility_i32_fields(base: usize, offsets: &[usize]) -> Vec<(usize, i32)> {
    offsets
        .iter()
        .map(|offset| {
            (
                *offset,
                read_i32(base.saturating_add(*offset)).unwrap_or(i32::MIN),
            )
        })
        .collect()
}

pub(crate) fn format_facility_fields(fields: &[(usize, i32)]) -> String {
    fields
        .iter()
        .map(|(offset, value)| format!("+0x{:X}={}", offset, value))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) unsafe fn build_facility_probe_snapshot(
    base: usize,
    hinted_kind: usize,
) -> Option<FacilityProbeSnapshot> {
    let common_root = read_usize(base.saturating_add(FACILITY_COMMON_ROOT_PTR_OFFSET))?;
    if common_root < 0x10000 || !is_readable_range(common_root, 8) {
        return None;
    }

    let label_count =
        read_i32(common_root.saturating_add(FACILITY_COMMON_LABEL_COUNT_OFFSET)).unwrap_or(-1);
    let readable_label_count = if (0..=9).contains(&label_count) {
        label_count as usize
    } else {
        0
    };
    let labels = (0..readable_label_count)
        .map(|index| {
            read_c_string(
                common_root
                    .saturating_add(FACILITY_COMMON_LABELS_OFFSET)
                    .saturating_add(index.saturating_mul(FACILITY_COMMON_LABEL_STRIDE)),
                FACILITY_COMMON_LABEL_STRIDE,
            )
            .unwrap_or_else(|| "<unreadable>".to_string())
        })
        .collect::<Vec<_>>();
    let kind = classify_facility_labels(&labels, hinted_kind);
    let list = common_root.saturating_add(FACILITY_COMMON_LIST_OFFSET);
    let list_count = read_i32(list.saturating_add(0x0C)).unwrap_or(-1);
    let selected = read_i32(list.saturating_add(MENU_SELECTED_FIELD_OFFSET)).unwrap_or(i32::MIN);
    let facility_root = match kind {
        FACILITY_SHOP => SHOP_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_RECRUITER => RECRUITER_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_HOSPITAL => HOSPITAL_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_QUEST => QUEST_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_SETTINGS => SETTINGS_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_INNOCENT_SHOP => INNOCENT_SHOP_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_SKILL_SHOP => SKILL_SHOP_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_STRATEGY_ASSEMBLY => STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_CHEAT_SHOP => CHEAT_SHOP_UI_ROOT.load(Ordering::SeqCst),
        FACILITY_SQUAD_SHOP => SQUAD_SHOP_UI_ROOT.load(Ordering::SeqCst),
        _ => 0,
    };

    let mut root_fields = Vec::new();
    let mut control_ptr = 0;
    let mut control_fields = Vec::new();
    let mut selected_record = 0;
    let mut record_fields = Vec::new();
    let mut record_ascii = String::new();

    if facility_root >= 0x10000 && is_readable_range(facility_root, 0xA8) {
        match kind {
            FACILITY_SHOP => {
                root_fields = facility_i32_fields(
                    facility_root,
                    &[
                        0x9C,
                        SHOP_BUY_ITEM_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                        SHOP_CATEGORY_OFFSET,
                        SHOP_MODE_OFFSET,
                        0x56D28,
                        0x187DFC,
                        SHOP_SELL_ITEM_LIST_OFFSET + 0x0C,
                        SHOP_SELL_ITEM_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                        SHOP_SELL_ITEM_LIST_OFFSET + 0x94,
                        SHOP_SELL_ITEM_LIST_OFFSET + 0x98,
                    ],
                );
                control_ptr = read_usize(facility_root.saturating_add(0x80)).unwrap_or(0);
                if control_ptr >= 0x10000 {
                    control_fields = facility_i32_fields(control_ptr, &[0x08, 0x0C, 0x10, 0x2C]);
                }

                let mode = read_i32(facility_root.saturating_add(SHOP_MODE_OFFSET)).unwrap_or(-1);
                if let Some(selection) = active_shop_item_control(facility_root, mode)
                    .and_then(|control| shop_list_selection(base, control))
                {
                    selected_record = selection.item_record;
                    if selected_record >= 0x10000 && is_readable_range(selected_record, 0x80) {
                        record_fields = (0..0x80usize)
                            .step_by(4)
                            .filter_map(|offset| {
                                read_i32(selected_record.saturating_add(offset))
                                    .filter(|value| *value != 0)
                                    .map(|value| (offset, value))
                            })
                            .collect();
                        record_ascii = summarize_memory(selected_record as *const u8, 0x258, 8);
                    }
                }
            }
            FACILITY_RECRUITER => {
                let valid_root = read_usize(facility_root)
                    .is_some_and(|vtable| is_probable_game_vtable(vtable, base));
                if valid_root {
                    root_fields = facility_i32_fields(
                        facility_root,
                        &[
                            0x08,
                            RECRUITER_WORKFLOW_ACTIVE_OFFSET,
                            0x80,
                            0x84,
                            0x88,
                            0x90,
                            0x94,
                            0x98,
                            0x9C,
                            0xA0,
                            0xA4,
                            0xA8,
                            0xAC,
                            0x109F0,
                            RECRUITER_WORKFLOW_PAGE_OFFSET,
                            RECRUITER_WORKFLOW_PAGE_MIRROR_OFFSET,
                            RECRUITER_WORKFLOW_NEXT_PAGE_OFFSET,
                            RECRUITER_CLASS_SELECTED_OFFSET,
                            RECRUITER_CLASS_PACKED_ID_OFFSET,
                            RECRUITER_CAPABILITY_LIST_OFFSET + 0x0C,
                            RECRUITER_CAPABILITY_LIST_OFFSET
                                + RECRUITER_LIST_SELECTED_MIRROR_OFFSET,
                            RECRUITER_CAPABILITY_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                            RECRUITER_BONUS_LIST_OFFSET + 0x0C,
                            RECRUITER_BONUS_LIST_OFFSET + RECRUITER_LIST_SELECTED_MIRROR_OFFSET,
                            RECRUITER_BONUS_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                            RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET + 0x0C,
                            RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET
                                + RECRUITER_LIST_SELECTED_MIRROR_OFFSET,
                            RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                            RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET + 0x0C,
                            RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET
                                + RECRUITER_LIST_SELECTED_MIRROR_OFFSET,
                            RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                            RECRUITER_COLOR_LIST_OFFSET + 0x0C,
                            RECRUITER_COLOR_LIST_OFFSET + RECRUITER_LIST_SELECTED_MIRROR_OFFSET,
                            RECRUITER_COLOR_LIST_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                            RECRUITER_BONUS_REMAINING_OFFSET,
                            RECRUITER_MAX_LEVEL_OFFSET,
                            RECRUITER_CONFIRM_YES_OFFSET,
                            RECRUITER_CLASS_ID_OFFSET,
                            RECRUITER_CAPABILITY_OFFSET,
                            RECRUITER_PERSONALITY_OFFSET,
                            RECRUITER_COLOR_OFFSET,
                            RECRUITER_ELEMENT_OFFSET,
                            RECRUITER_LEVEL_OFFSET,
                            RECRUITER_BONUS_ALLOCATION_OFFSET,
                            RECRUITER_BONUS_ALLOCATION_OFFSET + RECRUITER_BONUS_ALLOCATION_STRIDE,
                            RECRUITER_BONUS_ALLOCATION_OFFSET
                                + RECRUITER_BONUS_ALLOCATION_STRIDE * 2,
                            RECRUITER_BONUS_ALLOCATION_OFFSET
                                + RECRUITER_BONUS_ALLOCATION_STRIDE * 3,
                            RECRUITER_BONUS_ALLOCATION_OFFSET
                                + RECRUITER_BONUS_ALLOCATION_STRIDE * 4,
                            RECRUITER_BONUS_ALLOCATION_OFFSET
                                + RECRUITER_BONUS_ALLOCATION_STRIDE * 5,
                            RECRUITER_BONUS_ALLOCATION_OFFSET
                                + RECRUITER_BONUS_ALLOCATION_STRIDE * 6,
                            RECRUITER_BONUS_ALLOCATION_OFFSET
                                + RECRUITER_BONUS_ALLOCATION_STRIDE * 7,
                        ],
                    );
                    control_ptr = read_usize(facility_root.saturating_add(0x4BB8)).unwrap_or(0);
                    if control_ptr >= 0x10000 {
                        control_fields =
                            facility_i32_fields(control_ptr, &[0x08, 0x0C, 0x10, 0x2C]);
                    }
                }
            }
            FACILITY_HOSPITAL => {
                root_fields = facility_i32_fields(
                    facility_root,
                    &[
                        HOSPITAL_TOP_LEVEL_COUNT_OFFSET,
                        HOSPITAL_TOP_LEVEL_SELECTED_OFFSET,
                    ],
                );
                control_ptr = facility_root.saturating_add(0x80);
                if is_readable_range(control_ptr, MENU_SELECTED_FIELD_OFFSET + 8) {
                    control_fields =
                        facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                }
            }
            FACILITY_QUEST => {
                root_fields = facility_i32_fields(
                    facility_root,
                    &[
                        QUEST_TOP_LEVEL_SELECTED_OFFSET,
                        QUEST_MASTER_LIST_COUNT_OFFSET,
                        QUEST_MASTER_LIST_SELECTED_OFFSET,
                        QUEST_STATUS_LIST_COUNT_OFFSET,
                        QUEST_STATUS_LIST_SELECTED_OFFSET,
                    ],
                );
            }
            FACILITY_SETTINGS => {
                root_fields = facility_i32_fields(
                    facility_root,
                    &[
                        SETTINGS_STATE_OFFSET,
                        SETTINGS_ROOT_SELECTED_OFFSET,
                        SETTINGS_PAGE_OFFSET,
                        SETTINGS_PAGE_COUNT_OFFSET,
                    ],
                );
                let page =
                    read_i32(facility_root.saturating_add(SETTINGS_PAGE_OFFSET)).unwrap_or(-1);
                if (0..=4).contains(&page) {
                    control_ptr = facility_root
                        .saturating_add(SETTINGS_FIRST_CONTROL_OFFSET)
                        .saturating_add(page as usize * SETTINGS_CONTROL_STRIDE);
                    control_fields =
                        facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                    let selected = read_i32(control_ptr.saturating_add(MENU_SELECTED_FIELD_OFFSET))
                        .unwrap_or(-1);
                    if selected >= 0 {
                        selected_record = read_usize(
                            control_ptr
                                .saturating_add(MENU_ENTRY_BASE_OFFSET)
                                .saturating_add(selected as usize * SETTINGS_ROW_ENTRY_STRIDE),
                        )
                        .unwrap_or(0);
                    }
                }
            }
            FACILITY_INNOCENT_SHOP => {
                root_fields = facility_i32_fields(facility_root, &[INNOCENT_SHOP_STATE_OFFSET]);
                let manager =
                    read_usize(base.saturating_add(INNOCENT_SHOP_MANAGER_PTR_OFFSET)).unwrap_or(0);
                if manager >= 0x10000 {
                    control_ptr = manager.saturating_add(INNOCENT_SHOP_ITEM_CONTROL_OFFSET);
                    control_fields = facility_i32_fields(
                        manager,
                        &[
                            INNOCENT_SHOP_ITEM_CONTROL_OFFSET + 0x0C,
                            INNOCENT_SHOP_ITEM_CONTROL_OFFSET + MENU_SELECTED_FIELD_OFFSET,
                            INNOCENT_SHOP_SELECTION_STAGE_OFFSET,
                            INNOCENT_SHOP_SELECTED_SLOT_OFFSET,
                        ],
                    );
                    selected_record =
                        read_usize(manager.saturating_add(INNOCENT_SHOP_SELECTED_ITEM_OFFSET))
                            .unwrap_or(0);
                }
            }
            FACILITY_SKILL_SHOP => {
                let state =
                    read_i32(facility_root.saturating_add(SKILL_SHOP_STATE_OFFSET)).unwrap_or(-1);
                root_fields = facility_i32_fields(
                    facility_root,
                    &[
                        SKILL_SHOP_STATE_OFFSET,
                        SKILL_SHOP_STRENGTHEN_COUNT_OFFSET,
                        SKILL_SHOP_STRENGTHEN_SELECTED_OFFSET,
                        SKILL_SHOP_EVILITY_COUNT_OFFSET,
                        SKILL_SHOP_EVILITY_SELECTED_OFFSET,
                    ],
                );
                control_ptr = match state {
                    SKILL_SHOP_STRENGTHEN_STATE => {
                        facility_root.saturating_add(SKILL_SHOP_STRENGTHEN_CONTROL_OFFSET)
                    }
                    SKILL_SHOP_LEARN_EVILITY_STATE | SKILL_SHOP_CONVERT_EVILITY_STATE => {
                        facility_root.saturating_add(SKILL_SHOP_EVILITY_CONTROL_OFFSET)
                    }
                    _ => 0,
                };
            }
            FACILITY_STRATEGY_ASSEMBLY => {
                let state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
                let mut offsets =
                    vec![STRATEGY_ASSEMBLY_STATE_OFFSET, 0x08, 0x0C, 0x20, 0x24, 0x28];
                if state == STRATEGY_ASSEMBLY_BILL_LIST_STATE {
                    offsets.extend_from_slice(&[
                        STRATEGY_ASSEMBLY_BILL_COUNT_OFFSET,
                        STRATEGY_ASSEMBLY_BILL_SELECTED_OFFSET,
                    ]);
                } else if state == STRATEGY_ASSEMBLY_SENATOR_LIST_STATE {
                    offsets.extend_from_slice(&[
                        STRATEGY_ASSEMBLY_SENATOR_COUNT_OFFSET,
                        STRATEGY_ASSEMBLY_SENATOR_SELECTED_OFFSET,
                    ]);
                }
                root_fields = facility_i32_fields(facility_root, &offsets);
                if state == STRATEGY_ASSEMBLY_BILL_LIST_STATE {
                    control_ptr =
                        facility_root.saturating_add(STRATEGY_ASSEMBLY_BILL_CONTROL_OFFSET);
                    control_fields =
                        facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                    let count =
                        read_i32(facility_root.saturating_add(STRATEGY_ASSEMBLY_BILL_COUNT_OFFSET))
                            .unwrap_or(-1);
                    let selected = read_i32(
                        facility_root.saturating_add(STRATEGY_ASSEMBLY_BILL_SELECTED_OFFSET),
                    )
                    .unwrap_or(-1);
                    if count > 0 && selected >= 0 && selected < count {
                        let row_offset = STRATEGY_ASSEMBLY_BILL_ROWS_OFFSET
                            .saturating_add(selected as usize * STRATEGY_ASSEMBLY_BILL_ROW_STRIDE);
                        let row = facility_root.saturating_add(row_offset);
                        selected_record = read_usize(row).unwrap_or(0);
                        root_fields.push((
                            row_offset.saturating_add(0x0C),
                            read_i32(row.saturating_add(0x0C)).unwrap_or(i32::MIN),
                        ));
                    }
                } else if state == STRATEGY_ASSEMBLY_SENATOR_LIST_STATE {
                    control_ptr =
                        facility_root.saturating_add(STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET);
                    control_fields =
                        facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                    let count = read_i32(
                        facility_root.saturating_add(STRATEGY_ASSEMBLY_SENATOR_COUNT_OFFSET),
                    )
                    .unwrap_or(-1);
                    let selected = read_i32(
                        facility_root.saturating_add(STRATEGY_ASSEMBLY_SENATOR_SELECTED_OFFSET),
                    )
                    .unwrap_or(-1);
                    if count > 0 && selected >= 0 && selected < count {
                        let row_offset = STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET.saturating_add(
                            selected as usize * STRATEGY_ASSEMBLY_SENATOR_ROW_STRIDE,
                        );
                        let row = facility_root.saturating_add(row_offset);
                        root_fields.push((row_offset, read_i32(row).unwrap_or(i32::MIN)));
                        root_fields.push((
                            row_offset.saturating_add(0x08),
                            read_i32(row.saturating_add(0x08)).unwrap_or(i32::MIN),
                        ));
                        root_fields.push((
                            row_offset.saturating_add(0x10),
                            read_i32(row.saturating_add(0x10)).unwrap_or(i32::MIN),
                        ));
                        let roster_record = read_usize(row).unwrap_or(0);
                        let senator_id = read_i16(roster_record).unwrap_or(0) as u16;
                        selected_record =
                            strategy_assembly_senator_master(base, senator_id).unwrap_or(0);
                    }
                }
            }
            FACILITY_CHEAT_SHOP => {
                let page =
                    read_i32(facility_root.saturating_add(CHEAT_SHOP_PAGE_OFFSET)).unwrap_or(-1);
                let mut offsets = vec![CHEAT_SHOP_STATE_OFFSET, CHEAT_SHOP_PAGE_OFFSET];
                for page_index in 0..CHEAT_SHOP_PAGE_COUNT as usize {
                    let control_offset = CHEAT_SHOP_FIRST_CONTROL_OFFSET
                        .saturating_add(page_index.saturating_mul(CHEAT_SHOP_CONTROL_STRIDE));
                    offsets.push(control_offset.saturating_add(0x0C));
                    offsets.push(control_offset.saturating_add(MENU_SELECTED_FIELD_OFFSET));
                }
                root_fields = facility_i32_fields(facility_root, &offsets);
                if (0..CHEAT_SHOP_PAGE_COUNT).contains(&page) {
                    control_ptr = facility_root
                        .saturating_add(CHEAT_SHOP_FIRST_CONTROL_OFFSET)
                        .saturating_add(page as usize * CHEAT_SHOP_CONTROL_STRIDE);
                    control_fields =
                        facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                    let count = read_i32(control_ptr.saturating_add(0x0C)).unwrap_or(-1);
                    let selected = read_i32(control_ptr.saturating_add(MENU_SELECTED_FIELD_OFFSET))
                        .unwrap_or(-1);
                    if count > 0 && selected >= 0 && selected < count {
                        let row = control_ptr
                            .saturating_add(MENU_ENTRY_BASE_OFFSET)
                            .saturating_add(selected as usize * CHEAT_SHOP_ROW_STRIDE);
                        selected_record = read_usize(row).unwrap_or(0);
                    }
                }
            }
            FACILITY_SQUAD_SHOP => {
                let state =
                    read_i32(facility_root.saturating_add(SQUAD_SHOP_STATE_OFFSET)).unwrap_or(-1);
                root_fields = facility_i32_fields(
                    facility_root,
                    &[
                        SQUAD_SHOP_STATE_OFFSET,
                        SQUAD_SHOP_LIST_SELECTED_OFFSET,
                        SQUAD_SHOP_LIST_SCROLL_OFFSET,
                        SQUAD_SHOP_MEMBER_COLUMN_OFFSET,
                        SQUAD_SHOP_MEMBER_ROW_OFFSET,
                        SQUAD_SHOP_COUNT_OFFSET,
                        SQUAD_SHOP_SELECTED_SQUAD_OFFSET,
                        SQUAD_SHOP_MEMBER_CANDIDATE_ACTIVE_OFFSET,
                        SQUAD_SHOP_MEMBER_DETAIL_PAGE_OFFSET,
                        SQUAD_SHOP_EFFECT_LIST_ACTIVE_OFFSET,
                        SQUAD_SHOP_CHARACTER_COUNT_OFFSET,
                        SQUAD_SHOP_CHARACTER_SELECTED_OFFSET,
                        SQUAD_SHOP_PRISONER_COUNT_OFFSET,
                        SQUAD_SHOP_PRISONER_SELECTED_OFFSET,
                        SQUAD_SHOP_PRISONER_SCROLL_OFFSET,
                        SQUAD_SHOP_PRISONER_VISIBLE_OFFSET,
                    ],
                );
                let squad_position = if state == SQUAD_SHOP_LIST_STATE {
                    read_i32(facility_root.saturating_add(SQUAD_SHOP_LIST_SELECTED_OFFSET))
                        .unwrap_or(-1)
                        .saturating_add(
                            read_i32(facility_root.saturating_add(SQUAD_SHOP_LIST_SCROLL_OFFSET))
                                .unwrap_or(-1),
                        )
                } else {
                    read_i32(facility_root.saturating_add(SQUAD_SHOP_SELECTED_SQUAD_OFFSET))
                        .unwrap_or(-1)
                };
                let squad_count =
                    read_i32(facility_root.saturating_add(SQUAD_SHOP_COUNT_OFFSET)).unwrap_or(-1);
                if squad_position >= 0
                    && squad_position < squad_count
                    && squad_position < SQUAD_SHOP_MAX_SQUADS
                {
                    let id_offset =
                        SQUAD_SHOP_ID_ARRAY_OFFSET.saturating_add(squad_position as usize * 4);
                    let squad_id =
                        read_u32(facility_root.saturating_add(id_offset)).unwrap_or(u32::MAX);
                    root_fields.push((id_offset, squad_id as i32));
                    if state == SQUAD_SHOP_LIST_STATE {
                        selected_record = squad_group_master_record(base, squad_id).unwrap_or(0);
                    }
                }

                if state == SQUAD_SHOP_MEMBER_STATE {
                    let candidates_active = read_u8(
                        facility_root.saturating_add(SQUAD_SHOP_MEMBER_CANDIDATE_ACTIVE_OFFSET),
                    )
                    .is_some_and(|active| active != 0);
                    if candidates_active {
                        control_ptr =
                            facility_root.saturating_add(SQUAD_SHOP_CHARACTER_CONTROL_OFFSET);
                        control_fields =
                            facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                        let count = read_i32(
                            facility_root.saturating_add(SQUAD_SHOP_CHARACTER_COUNT_OFFSET),
                        )
                        .unwrap_or(-1);
                        let selected = read_i32(
                            facility_root.saturating_add(SQUAD_SHOP_CHARACTER_SELECTED_OFFSET),
                        )
                        .unwrap_or(-1);
                        if count > 0 && selected >= 0 && selected < count {
                            let row = facility_root
                                .saturating_add(SQUAD_SHOP_CHARACTER_ROWS_OFFSET)
                                .saturating_add(
                                    selected as usize * SQUAD_SHOP_CHARACTER_ROW_STRIDE,
                                );
                            selected_record = read_usize(row).unwrap_or(0);
                        }
                    } else if let Some((_, squad_id)) =
                        squad_shop_selected_squad_id(base, facility_root, state)
                    {
                        if let Some(slot) = squad_shop_selected_member_slot(facility_root) {
                            selected_record =
                                squad_runtime_member_character(base, squad_id, slot).unwrap_or(0);
                        }
                    }
                } else if state == SQUAD_SHOP_STRENGTHEN_STATE {
                    control_ptr = facility_root.saturating_add(SQUAD_SHOP_PRISONER_CONTROL_OFFSET);
                    control_fields =
                        facility_i32_fields(control_ptr, &[0x0C, MENU_SELECTED_FIELD_OFFSET]);
                    let count =
                        read_i32(facility_root.saturating_add(SQUAD_SHOP_PRISONER_COUNT_OFFSET))
                            .unwrap_or(-1);
                    let selected =
                        read_i32(facility_root.saturating_add(SQUAD_SHOP_PRISONER_SELECTED_OFFSET))
                            .unwrap_or(-1);
                    if count > 0 && selected >= 0 && selected < count {
                        let row = facility_root
                            .saturating_add(SQUAD_SHOP_PRISONER_ROWS_OFFSET)
                            .saturating_add(selected as usize * SQUAD_SHOP_PRISONER_ROW_STRIDE);
                        selected_record = read_usize(row).unwrap_or(0);
                    }
                }

                if selected_record >= 0x10000 {
                    if state == SQUAD_SHOP_LIST_STATE {
                        record_fields = facility_i32_fields(
                            selected_record,
                            &[
                                SQUAD_GROUP_ID_OFFSET,
                                SQUAD_GROUP_MAX_LEVEL_OFFSET,
                                SQUAD_GROUP_LEVEL_THRESHOLD_OFFSET,
                            ],
                        );
                        record_ascii = summarize_memory(
                            selected_record as *const u8,
                            SQUAD_GROUP_RECORD_STRIDE,
                            8,
                        );
                    } else {
                        record_fields = facility_i32_fields(
                            selected_record,
                            &[
                                CHARACTER_MANA_OFFSET,
                                SQUAD_PRISONER_BASE_STRENGTH_OFFSET,
                                SQUAD_PRISONER_BONUS_STRENGTH_OFFSET,
                                STATUS_PAGE_SQUAD_ID_OFFSET,
                            ],
                        );
                        record_ascii = summarize_memory(selected_record as *const u8, 0x3108, 8);
                    }
                }
            }
            _ => {}
        }

        if selected_record >= 0x10000 && record_fields.is_empty() {
            match kind {
                FACILITY_STRATEGY_ASSEMBLY => {
                    let state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
                    if state == STRATEGY_ASSEMBLY_SENATOR_LIST_STATE {
                        record_fields = facility_i32_fields(
                            selected_record,
                            &[STRATEGY_ASSEMBLY_SENATOR_MASTER_ID_OFFSET, 0x10C, 0x128],
                        );
                        record_ascii = summarize_memory(
                            selected_record as *const u8,
                            STRATEGY_ASSEMBLY_SENATOR_MASTER_RECORD_STRIDE,
                            8,
                        );
                    } else {
                        record_fields = facility_i32_fields(
                            selected_record,
                            &[0x00, STRATEGY_ASSEMBLY_WISH_COST_OFFSET],
                        );
                        record_ascii = summarize_memory(selected_record as *const u8, 0x80, 8);
                    }
                }
                FACILITY_CHEAT_SHOP => {
                    record_fields = facility_i32_fields(
                        selected_record,
                        &[0x00, CHEAT_SHOP_RECORD_VALUE_POINTER_OFFSET],
                    );
                    record_ascii = summarize_memory(selected_record as *const u8, 0x230, 8);
                }
                FACILITY_SQUAD_SHOP => {}
                _ => {}
            }
        }
    }

    Some(FacilityProbeSnapshot {
        kind,
        common_root,
        list_count,
        label_count,
        selected,
        labels,
        facility_root,
        root_fields,
        control_ptr,
        control_fields,
        selected_record,
        record_fields,
        record_ascii,
    })
}

pub(crate) unsafe fn build_shop_speech_snapshot(base: usize) -> Option<ShopSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SHOP {
        return None;
    }
    let root = SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000 {
        return None;
    }

    let common_root = read_usize(base.checked_add(FACILITY_COMMON_ROOT_PTR_OFFSET)?)?;
    if common_root < 0x10000
        || read_i32(common_root.checked_add(FACILITY_COMMON_LABEL_COUNT_OFFSET)?)? != 0
    {
        return None;
    }

    let mode = read_i32(root.checked_add(SHOP_MODE_OFFSET)?)?;
    let control = active_shop_item_control(root, mode)?;
    let selection = shop_list_selection(base, control)?;
    let category = read_i32(root.checked_add(SHOP_CATEGORY_OFFSET)?)?;
    let (label, item_master) = item_instance_menu_label(base, selection.item_record, mode == 0)?;
    if item_master != selection.item_master {
        return None;
    }
    let price = shop_item_price(base, selection.item_record, mode)?;
    let description = item_master_localized_description(base, item_master).unwrap_or_default();

    Some(ShopSpeechSnapshot {
        root,
        mode,
        category,
        control,
        selected: selection.selected,
        count: selection.count,
        physical_index: selection.physical_index,
        item_record: selection.item_record,
        item_master,
        label,
        price,
        description,
    })
}

pub(crate) fn shop_speech_should_announce(
    previous: Option<&ShopSpeechSnapshot>,
    current: &ShopSpeechSnapshot,
) -> bool {
    let Some(previous) = previous else {
        return true;
    };
    previous.root != current.root
        || previous.mode != current.mode
        || previous.category != current.category
        || previous.selected != current.selected
        || previous.count != current.count
        || previous.label != current.label
        || previous.price != current.price
        || previous.description != current.description
}

/// The amount picker when buying, or the confirmation when selling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ShopPrompt {
    Buy {
        item: usize,
        amount: i32,
        total: i64,
        funds: Option<i64>,
    },
    SellOne {
        label: String,
        total: i64,
    },
    SellMarked {
        count: i32,
        total: i64,
    },
}

pub(crate) fn format_shop_prompt(previous: Option<&ShopPrompt>, current: &ShopPrompt) -> String {
    match current {
        ShopPrompt::Buy {
            item,
            amount,
            total,
            funds,
        } => {
            let opened =
                !matches!(previous, Some(ShopPrompt::Buy { item: old, .. }) if old == item);
            let short = funds.is_some_and(|funds| *total > funds);
            let mut message = if opened {
                format!("How many? {amount}, {total} HL")
            } else {
                format!("{amount}, {total} HL")
            };
            if short {
                message.push_str(", not enough HL");
            }
            message.push('.');
            if let (true, Some(funds)) = (opened, funds) {
                message.push_str(&format!(" You have {funds} HL."));
            }
            message
        }
        ShopPrompt::SellOne { label, total } => format!("Sell {label} for {total} HL?"),
        ShopPrompt::SellMarked { count, total } => format!(
            "Sell {count} {} for {total} HL?",
            if *count == 1 { "item" } else { "items" }
        ),
    }
}

unsafe fn read_shop_prompt(base: usize) -> Option<ShopPrompt> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SHOP {
        return None;
    }
    let root = SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000 || read_u8(root.checked_add(SHOP_PROMPT_OPEN_OFFSET)?)? != 1 {
        return None;
    }
    let mode = read_i32(root.checked_add(SHOP_MODE_OFFSET)?)?;
    let selection = shop_list_selection(base, active_shop_item_control(root, mode)?)?;
    if mode == 0 {
        let amount = read_i32(root.checked_add(SHOP_AMOUNT_OFFSET)?)?;
        if !(1..=SHOP_MAX_AMOUNT).contains(&amount) {
            return None;
        }
        let price = shop_item_price(base, selection.item_record, mode)?;
        return Some(ShopPrompt::Buy {
            item: selection.item_record,
            amount,
            total: price.checked_mul(i64::from(amount))?,
            funds: read_current_hl(base).and_then(|hl| i64::try_from(hl).ok()),
        });
    }
    let count = read_i32(root.checked_add(SHOP_MARKED_COUNT_OFFSET)?)?;
    if (1..=SHOP_MAX_AMOUNT).contains(&count) {
        return Some(ShopPrompt::SellMarked {
            count,
            total: read_i64(root.checked_add(SHOP_MARKED_TOTAL_OFFSET)?)?,
        });
    }
    let (label, _) = item_instance_menu_label(base, selection.item_record, false)?;
    Some(ShopPrompt::SellOne {
        label,
        total: shop_item_price(base, selection.item_record, mode)?,
    })
}

/// Returns true while the prompt is open. When it closes, the focused item is
/// read again so the player knows they are back in the list.
unsafe fn poll_shop_prompt_speech(base: usize, frame: u64) -> bool {
    let current = read_shop_prompt(base);
    let Ok(mut last) = SHOP_PROMPT_LAST.lock() else {
        return current.is_some();
    };
    if *last == current {
        return current.is_some();
    }
    let previous = std::mem::replace(&mut *last, current.clone());
    drop(last);
    let Some(current) = current else {
        if let Ok(mut item) = shop_speech_last().lock() {
            *item = None;
        }
        return false;
    };
    let message = format_shop_prompt(previous.as_ref(), &current);
    let spoken = speak(&message, true);
    log_line(&format!(
        "shop_prompt frame={frame} prompt={current:?} text={message:?} returned={spoken}"
    ));
    true
}

pub(crate) unsafe fn poll_shop_speech(frame: u64) {
    if frame % SHOP_SPEECH_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    if poll_shop_prompt_speech(base, frame) {
        return;
    }
    let snapshot = build_shop_speech_snapshot(base);
    let should_announce = {
        let Ok(mut last) = shop_speech_last().lock() else {
            return;
        };
        let Some(snapshot) = snapshot.as_ref() else {
            *last = None;
            return;
        };
        let should_announce = shop_speech_should_announce(last.as_ref(), snapshot);
        *last = Some(snapshot.clone());
        should_announce
    };
    if !should_announce {
        return;
    }

    let Some(snapshot) = snapshot else {
        return;
    };
    let message = format_shop_item_speech(&snapshot);
    let spoken = speak(&message, true);
    log_line(&format!(
        "shop_item_speak frame={} root=0x{:X} mode={} category={} control=0x{:X} selected={} count={} physical={} row_item=0x{:X} master=0x{:X} price={} text={:?} returned={}",
        frame,
        snapshot.root,
        snapshot.mode,
        snapshot.category,
        snapshot.control,
        snapshot.selected,
        snapshot.count,
        snapshot.physical_index,
        snapshot.item_record,
        snapshot.item_master,
        snapshot.price,
        message,
        spoken
    ));
}

pub(crate) fn facility_inner_input_is_recent(frame: u64) -> bool {
    menu_control_frame_is_recent(
        frame,
        MENU_CONTROL_INTERACTION_FRAME.load(Ordering::SeqCst),
        MENU_CONTROL_INPUT_GRACE_FRAMES,
    )
}

pub(crate) unsafe fn localized_ui_string_by_id(base: usize, id: u32) -> Option<String> {
    if id == 0 {
        return None;
    }
    let count = read_i16(base.checked_add(STRING_LOOKUP_COUNT_OFFSET)?)? as u16 as usize;
    let text_base = read_usize(base.checked_add(STRING_LOOKUP_BASE_PTR_OFFSET)?)?;
    let ids = read_usize(base.checked_add(STRING_LOOKUP_ID_TABLE_OFFSET)?)?;
    let offsets = read_usize(base.checked_add(STRING_LOOKUP_OFFSET_TABLE_OFFSET)?)?;
    if count == 0 || count > 100_000 || text_base < 0x10000 || ids < 0x10000 || offsets < 0x10000 {
        return None;
    }
    let index = binary_search_index_by_u32(id, count, |index| {
        read_u32(ids.checked_add(index.checked_mul(4)?)?)
    })?;
    let record = offsets.checked_add(index.checked_mul(STRING_LOOKUP_RECORD_STRIDE)?)?;
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let offset = read_i32(
            record
                .checked_add(0x08)?
                .checked_add(language.checked_mul(0x08)?)?,
        )?;
        if offset < 0 {
            continue;
        }
        let Some(address) = text_base.checked_add(offset as usize) else {
            continue;
        };
        if let Some(text) =
            read_utf8_c_string(address, 0x200).and_then(|text| normalize_record_panel_text(&text))
        {
            return Some(text);
        }
    }
    None
}

pub(crate) unsafe fn poll_facility_ui_probe(frame: u64) {
    if !string_trace_active() || frame % FACILITY_UI_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let hinted_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    if hinted_kind == FACILITY_NONE {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let Some(snapshot) = build_facility_probe_snapshot(base, hinted_kind) else {
        return;
    };
    let changed = {
        let Ok(mut last) = facility_probe_last().lock() else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            false
        } else {
            *last = Some(snapshot.clone());
            true
        }
    };
    if !changed {
        return;
    }

    let labels = snapshot
        .labels
        .iter()
        .enumerate()
        .map(|(index, label)| format!("{}:{:?}", index, label))
        .collect::<Vec<_>>()
        .join(",");
    log_line(&format!(
        "facility_probe frame={} kind={} common=0x{:X} list_count={} label_count={} selected={} labels=[{}]",
        frame,
        facility_kind_name(snapshot.kind),
        snapshot.common_root,
        snapshot.list_count,
        snapshot.label_count,
        snapshot.selected,
        labels
    ));
    log_line(&format!(
        "facility_probe_root frame={} kind={} root=0x{:X} fields=[{}] control=0x{:X} control_fields=[{}]",
        frame,
        facility_kind_name(snapshot.kind),
        snapshot.facility_root,
        format_facility_fields(&snapshot.root_fields),
        snapshot.control_ptr,
        format_facility_fields(&snapshot.control_fields)
    ));
    if snapshot.selected_record != 0 {
        log_line(&format!(
            "facility_probe_selected_record frame={} root=0x{:X} fields=[{}] ascii={}",
            frame,
            snapshot.selected_record,
            format_facility_fields(&snapshot.record_fields),
            snapshot.record_ascii
        ));
    }
}

pub(crate) fn record_panel_kind_name(kind: RecordPanelKind) -> &'static str {
    match kind {
        RecordPanelKind::QuestAccept => "quest_accept",
        RecordPanelKind::QuestReview => "quest_review",
        RecordPanelKind::Settings => "settings",
    }
}

pub(crate) fn normalize_record_panel_text(text: &str) -> Option<String> {
    let text = normalize_dialogue_message(text);
    (!text.is_empty() && text.chars().any(|character| character.is_alphanumeric())).then_some(text)
}

pub(crate) unsafe fn facility_common_record_panel_is_active(base: usize) -> bool {
    let Some(common_root) = read_usize(base.saturating_add(FACILITY_COMMON_ROOT_PTR_OFFSET)) else {
        return false;
    };
    common_root >= 0x10000
        && read_i32(common_root.saturating_add(FACILITY_COMMON_LABEL_COUNT_OFFSET)) == Some(0)
}

pub(crate) unsafe fn indexed_database_record(
    base: usize,
    lookup_offset: usize,
    descriptor_offset: usize,
    table_ptr_offset: usize,
    table_count_offset: usize,
    record_stride: usize,
    id: i32,
) -> Option<usize> {
    if id <= 0 {
        return None;
    }
    let lookup_address = base.checked_add(lookup_offset)?;
    let descriptor = base.checked_add(descriptor_offset)?;
    if !is_readable_range(lookup_address, 1) || !is_readable_range(descriptor, 1) {
        return None;
    }
    let lookup: DatabaseRecordLookupFn = std::mem::transmute(lookup_address);
    let index = lookup(descriptor, id, 0);
    let count = read_i32(base.checked_add(table_count_offset)?)?;
    if count <= 0 || count > 100_000 || index < 0 || index >= count {
        return None;
    }
    let table = read_usize(base.checked_add(table_ptr_offset)?)?;
    let record = table.checked_add(usize::try_from(index).ok()?.checked_mul(record_stride)?)?;
    is_readable_range(record, record_stride).then_some(record)
}

pub(crate) fn settings_config_id(
    page: i32,
    selected: i32,
    include_first_option: bool,
) -> Option<i32> {
    if selected < 0 {
        return None;
    }
    match page {
        0 => {
            let config_id = selected + i32::from(!include_first_option);
            (0..=10).contains(&config_id).then_some(config_id)
        }
        1 => (selected < 9).then_some(0x0B + selected),
        2 => (selected < 10).then_some(0x14 + selected),
        3 => (selected < 3).then_some(0x1E + selected),
        4 => (selected < 2).then_some(0x21 + selected),
        _ => None,
    }
}

pub(crate) unsafe fn settings_value(base: usize, setting_id: i32) -> Option<i32> {
    let function_address = base.checked_add(SETTINGS_VALUE_OFFSET)?;
    if !is_readable_range(function_address, 1) {
        return None;
    }
    let function: SettingsValueFn = std::mem::transmute(function_address);
    Some(i32::from(function(setting_id)))
}

/// The choice in effect from the text of a row, which lists every choice and
/// puts the current one in brackets.
pub(crate) fn settings_choice_text(text: &str) -> Option<String> {
    let marked = text
        .split_once('【')
        .and_then(|(_, rest)| rest.split_once('】'))
        .map_or(text, |(choice, _)| choice)
        // Arrows around a value that can be changed, and "Loading...".
        .trim_matches(|character: char| {
            character.is_whitespace() || matches!(character, '＜' | '＞' | '.')
        });
    if !marked.is_empty() && marked.chars().all(|character| character == '＊') {
        return Some("unavailable".to_string());
    }
    normalize_record_panel_text(marked)
}

unsafe fn settings_value_text(
    record: usize,
    setting_id: Option<i32>,
    value: Option<i32>,
) -> Option<String> {
    if setting_id.is_some_and(|id| SETTINGS_VOLUME_IDS.contains(&id)) {
        return value.map(|value| format!("{value} of 10"));
    }
    let index = read_i16(record.checked_add(SETTINGS_RECORD_CHOICE_INDEX_OFFSET)?)?;
    let count = read_i16(record.checked_add(SETTINGS_RECORD_CHOICE_COUNT_OFFSET)?)?;
    if !(1..=10).contains(&count) || !(0..count).contains(&index) {
        return None;
    }
    let choice = record
        .checked_add(SETTINGS_RECORD_CHOICES_OFFSET + index as usize * SETTINGS_CHOICE_STRIDE)?;
    settings_choice_text(&read_utf8_c_string(choice, SETTINGS_CHOICE_STRIDE)?)
}

pub(crate) fn same_settings_row(
    previous: &RecordPanelSpeechSnapshot,
    current: &RecordPanelSpeechSnapshot,
) -> bool {
    current.kind == RecordPanelKind::Settings
        && previous.kind == current.kind
        && previous.root == current.root
        && previous.context == current.context
        && previous.selected == current.selected
        && previous.record_id == current.record_id
        && previous.label == current.label
}

/// The setting has changed but the row still shows the old choice.
pub(crate) fn settings_text_is_behind(
    previous: &RecordPanelSpeechSnapshot,
    current: &RecordPanelSpeechSnapshot,
) -> bool {
    same_settings_row(previous, current)
        && previous.value != current.value
        && current.value_text.is_some()
        && previous.value_text == current.value_text
}

pub(crate) unsafe fn build_settings_speech_snapshot(
    base: usize,
) -> Option<RecordPanelSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SETTINGS {
        return None;
    }
    let root = SETTINGS_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000 {
        return None;
    }
    let state = read_i32(root.checked_add(SETTINGS_STATE_OFFSET)?)?;
    if state == 5 {
        return None;
    }
    let page = read_i32(root.checked_add(SETTINGS_PAGE_OFFSET)?)?;
    let page_count = read_i32(root.checked_add(SETTINGS_PAGE_COUNT_OFFSET)?)?;
    if page < 0 || page >= page_count || !(4..=5).contains(&page_count) {
        return None;
    }
    let control = root
        .checked_add(SETTINGS_FIRST_CONTROL_OFFSET)?
        .checked_add((page as usize).checked_mul(SETTINGS_CONTROL_STRIDE)?)?;
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if count <= 0 || count > 11 || selected < 0 || selected >= count {
        return None;
    }
    let root_selected = read_i32(root.checked_add(SETTINGS_ROOT_SELECTED_OFFSET)?)?;
    if root_selected != selected {
        return None;
    }
    let row_entry = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add((selected as usize).checked_mul(SETTINGS_ROW_ENTRY_STRIDE)?)?;
    let source_record = read_usize(row_entry)?;
    if source_record < 0x10000 {
        return None;
    }
    let label = read_utf8_c_string(
        source_record.checked_add(SETTINGS_RECORD_LABEL_OFFSET)?,
        0x100,
    )
    .and_then(|text| normalize_record_panel_text(&text))?;
    let description = read_utf8_c_string(
        source_record.checked_add(SETTINGS_RECORD_HELP_OFFSET)?,
        0x100,
    )
    .and_then(|text| normalize_record_panel_text(&text))
    .unwrap_or_default();
    let include_first_option =
        read_u8(root.checked_add(SETTINGS_INCLUDE_FIRST_OPTION_OFFSET)?)? != 0;
    let setting_id = settings_config_id(page, selected, include_first_option);
    let value = setting_id.and_then(|setting_id| settings_value(base, setting_id));
    let value_text = settings_value_text(source_record, setting_id, value);

    Some(RecordPanelSpeechSnapshot {
        kind: RecordPanelKind::Settings,
        root,
        context: page,
        context_count: page_count,
        control,
        selected,
        count,
        source_record,
        catalog_record: 0,
        record_id: setting_id.unwrap_or(-1),
        label,
        description,
        setting_id,
        value,
        value_text,
    })
}

pub(crate) unsafe fn build_record_panel_speech_snapshot(
    base: usize,
) -> Option<RecordPanelSpeechSnapshot> {
    match FACILITY_UI_KIND.load(Ordering::SeqCst) {
        FACILITY_QUEST => build_quest_speech_snapshot(base),
        FACILITY_SETTINGS => build_settings_speech_snapshot(base),
        _ => None,
    }
}

pub(crate) fn record_panel_speech_should_announce(
    previous: Option<&RecordPanelSpeechSnapshot>,
    current: &RecordPanelSpeechSnapshot,
) -> bool {
    let Some(previous) = previous else {
        return true;
    };
    previous.kind != current.kind
        || previous.root != current.root
        || previous.context != current.context
        || previous.context_count != current.context_count
        || previous.selected != current.selected
        || previous.count != current.count
        || previous.record_id != current.record_id
        || previous.label != current.label
        || previous.description != current.description
        || previous.setting_id != current.setting_id
        || previous.value != current.value
        || previous.value_text != current.value_text
}

pub(crate) fn append_record_panel_description(message: &mut String, description: &str) {
    if description.is_empty() {
        return;
    }
    message.push(' ');
    message.push_str(description);
    if !description.ends_with(['.', '!', '?']) {
        message.push('.');
    }
}

pub(crate) fn format_record_panel_speech(
    previous: Option<&RecordPanelSpeechSnapshot>,
    current: &RecordPanelSpeechSnapshot,
) -> String {
    if current.kind == RecordPanelKind::Settings {
        if let Some(previous) = previous.filter(|previous| same_settings_row(previous, current)) {
            let text = current
                .value_text
                .as_ref()
                .filter(|_| !settings_text_is_behind(previous, current));
            return match (text, current.value) {
                (Some(text), _) => format!("{text}."),
                (None, Some(value)) => format!("Value {value}."),
                (None, None) => "Value unavailable.".to_string(),
            };
        }

        let mut message = current.label.clone();
        if let Some(text) = &current.value_text {
            message.push_str(&format!(", {text}"));
        } else if let Some(value) = current.value {
            message.push_str(&format!(", value {}", value));
        }
        message.push_str(&format!(
            ", page {} of {}, item {} of {}.",
            current.context + 1,
            current.context_count,
            current.selected + 1,
            current.count
        ));
        append_record_panel_description(&mut message, &current.description);
        return message;
    }

    let mut message = format!(
        "{}, {} of {}.",
        current.label,
        current.selected + 1,
        current.count
    );
    append_record_panel_description(&mut message, &current.description);
    message
}

pub(crate) unsafe fn poll_record_panel_speech(frame: u64) {
    if frame % RECORD_PANEL_SPEECH_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let snapshot = build_record_panel_speech_snapshot(base);
    let message = {
        let Ok(mut last) = record_panel_speech_last().lock() else {
            return;
        };
        let Some(snapshot) = snapshot.as_ref() else {
            *last = None;
            SETTINGS_TEXT_BEHIND_SINCE.store(0, Ordering::SeqCst);
            return;
        };
        if !record_panel_speech_should_announce(last.as_ref(), snapshot) {
            *last = Some(snapshot.clone());
            SETTINGS_TEXT_BEHIND_SINCE.store(0, Ordering::SeqCst);
            return;
        }
        if last
            .as_ref()
            .is_some_and(|last| settings_text_is_behind(last, snapshot))
        {
            let since = SETTINGS_TEXT_BEHIND_SINCE
                .compare_exchange(0, frame, Ordering::SeqCst, Ordering::SeqCst)
                .map_or_else(|since| since, |_| frame);
            if frame.saturating_sub(since) < SETTINGS_TEXT_WAIT_FRAMES {
                return;
            }
        }
        SETTINGS_TEXT_BEHIND_SINCE.store(0, Ordering::SeqCst);
        let message = format_record_panel_speech(last.as_ref(), snapshot);
        *last = Some(snapshot.clone());
        message
    };
    let Some(snapshot) = snapshot else {
        return;
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "record_panel_speak frame={} kind={} root=0x{:X} context={} context_count={} control=0x{:X} selected={} count={} source=0x{:X} catalog=0x{:X} record_id={} setting_id={:?} value={:?} value_text={:?} label={:?} description={:?} text={:?} returned={}",
        frame,
        record_panel_kind_name(snapshot.kind),
        snapshot.root,
        snapshot.context,
        snapshot.context_count,
        snapshot.control,
        snapshot.selected,
        snapshot.count,
        snapshot.source_record,
        snapshot.catalog_record,
        snapshot.record_id,
        snapshot.setting_id,
        snapshot.value,
        snapshot.value_text,
        snapshot.label,
        snapshot.description,
        message,
        spoken
    ));
}

pub(crate) fn shift_jis_character_width(first: u8) -> usize {
    if (0x81..=0x9F).contains(&first) || (0xE0..=0xFC).contains(&first) {
        2
    } else {
        1
    }
}

pub(crate) unsafe fn read_shift_jis_character(address: usize) -> Option<String> {
    let first = read_u8(address)?;
    if first == 0 {
        return None;
    }
    let width = shift_jis_character_width(first);
    if width == 2 && read_u8(address.checked_add(1)?)? == 0 {
        return None;
    }
    if !is_readable_range(address, width) {
        return None;
    }

    let mut wide = [0u16; 2];
    let count = MultiByteToWideChar(
        932,
        0,
        address as *const c_char,
        width as i32,
        wide.as_mut_ptr(),
        wide.len() as i32,
    );
    if count <= 0 {
        return None;
    }
    String::from_utf16(&wide[..count as usize]).ok()
}

pub(crate) fn context_detail_provider_name(provider: ContextDetailProvider) -> &'static str {
    match provider {
        ContextDetailProvider::RecruiterClass => "recruiter_class",
        ContextDetailProvider::ShopItem => "shop_item",
        ContextDetailProvider::InnocentShop => "innocent_shop",
        ContextDetailProvider::SkillShop => "skill_shop",
        ContextDetailProvider::StrategyAssembly => "strategy_assembly",
        ContextDetailProvider::AssemblyClass => "assembly_class",
        ContextDetailProvider::CheatShop => "cheat_shop",
        ContextDetailProvider::SquadShop => "squad_shop",
        ContextDetailProvider::Interrogation => "interrogation",
        ContextDetailProvider::EquipmentItem => "equipment_item",
        ContextDetailProvider::ItemsScreen => "items_screen",
        ContextDetailProvider::BattleItem => "battle_item",
        ContextDetailProvider::BattleBonusList => "battle_bonus_list",
    }
}

pub(crate) fn install_shop_ui_build_hook() -> Result<(), String> {
    if SHOP_UI_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + SHOP_UI_BUILD_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_shop_ui_build as *mut c_void,
            SHOP_UI_BUILD_PATCH_LEN,
        )?;
        SHOP_UI_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SHOP_UI_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "shop UI build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_shop_ui_build(root: usize) {
    let call = SHOP_UI_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = SHOP_UI_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = SHOP_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_SHOP, root);
    if previous_root != root || previous_kind != FACILITY_SHOP || call <= 3 {
        log_line(&format!(
            "shop_ui_build captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn install_settings_page_build_hook() -> Result<(), String> {
    if SETTINGS_PAGE_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + SETTINGS_PAGE_BUILD_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "settings page build",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24, 0x18, 0x48, 0x89, 0x7C, 0x24,
                0x20,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_settings_page_build as *mut c_void,
            SETTINGS_PAGE_BUILD_PATCH_LEN,
        )?;
        SETTINGS_PAGE_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SETTINGS_PAGE_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "settings page build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_settings_page_build(root: usize) {
    let call = SETTINGS_PAGE_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = SETTINGS_PAGE_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = SETTINGS_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_SETTINGS, root);
    if previous_root != root || previous_kind != FACILITY_SETTINGS || call <= 3 {
        log_line(&format!(
            "settings_page_build captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn install_settings_update_hook() -> Result<(), String> {
    if SETTINGS_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + SETTINGS_UPDATE_OFFSET) as *mut u8;
        let actual = read_byte_block::<SETTINGS_UPDATE_PATCH_LEN>(target as usize)
            .ok_or_else(|| "Settings ownership prologue is unreadable".to_string())?;
        if actual != SETTINGS_UPDATE_PROLOGUE {
            return Err("Settings ownership prologue did not match".to_string());
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_settings_update as *mut c_void,
            SETTINGS_UPDATE_PATCH_LEN,
        )?;
        SETTINGS_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SETTINGS_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Settings ownership hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_settings_update(root: usize) {
    if root >= 0x10000 {
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        let state = ptr::read_unaligned(root.saturating_add(SETTINGS_STATE_OFFSET) as *const i32);
        let previous_root = SETTINGS_UPDATE_ROOT.swap(root, Ordering::SeqCst);
        let previous_state = SETTINGS_UPDATE_STATE.swap(state, Ordering::SeqCst);
        SETTINGS_UPDATE_LAST_FRAME.store(frame, Ordering::SeqCst);
        SETTINGS_UI_ROOT.store(root, Ordering::SeqCst);
        if previous_root != root || previous_state != state {
            log_line(&format!(
                "settings_owner_transition frame={} root=0x{:X} state={}",
                frame, root, state
            ));
        }
    }

    let original = SETTINGS_UPDATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
}

pub(crate) fn battle_probe_last() -> &'static Mutex<Option<BattleProbeSnapshot>> {
    BATTLE_PROBE_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn format_hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|value| format!("{:02X}", value))
        .collect::<Vec<_>>()
        .join("")
}

pub(crate) fn battle_ui_memory_last() -> &'static Mutex<Option<BattleUiMemorySnapshot>> {
    BATTLE_UI_MEMORY_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn snapshot_i32(bytes: &[u8], offset: usize) -> Option<i32> {
    let raw: [u8; 4] = bytes
        .get(offset..offset.saturating_add(4))?
        .try_into()
        .ok()?;
    Some(i32::from_le_bytes(raw))
}

pub(crate) fn snapshot_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    let raw: [u8; 8] = bytes
        .get(offset..offset.saturating_add(8))?
        .try_into()
        .ok()?;
    Some(u64::from_le_bytes(raw))
}

pub(crate) fn snapshot_bytes_hash(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub(crate) fn format_battle_ui_relative_offset(offset: usize) -> String {
    if offset >= BATTLE_UI_ROOT_OFFSET {
        format!("ui+0x{:X}", offset - BATTLE_UI_ROOT_OFFSET)
    } else {
        format!("manager+0x{:X}", offset)
    }
}

pub(crate) unsafe fn read_memory_snapshot(address: usize, len: usize) -> Option<Vec<u8>> {
    if address < 0x10000 || len == 0 {
        return None;
    }
    let mut bytes = vec![0u8; len];
    let mut bytes_read = 0usize;
    if ReadProcessMemory(
        GetCurrentProcess(),
        address as *const c_void,
        bytes.as_mut_ptr() as *mut c_void,
        len,
        &mut bytes_read,
    ) == 0
        || bytes_read != len
    {
        return None;
    }
    Some(bytes)
}

pub(crate) unsafe fn capture_facility_inner_ui_input_snapshot(frame: u64, reason: &str) {
    let kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    let (root, size, last_frame, state_offset) = match kind {
        FACILITY_STRATEGY_ASSEMBLY => (
            STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst),
            if STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst)
                == STRATEGY_ASSEMBLY_SENATOR_LIST_STATE
            {
                STRATEGY_ASSEMBLY_SENATOR_UI_SNAPSHOT_SIZE
            } else {
                STRATEGY_ASSEMBLY_UI_SNAPSHOT_SIZE
            },
            STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst),
            STRATEGY_ASSEMBLY_STATE_OFFSET,
        ),
        FACILITY_CHEAT_SHOP => (
            CHEAT_SHOP_UI_ROOT.load(Ordering::SeqCst),
            CHEAT_SHOP_UI_SNAPSHOT_SIZE,
            CHEAT_SHOP_LAST_FRAME.load(Ordering::SeqCst),
            CHEAT_SHOP_STATE_OFFSET,
        ),
        FACILITY_SQUAD_SHOP => (
            SQUAD_SHOP_UI_ROOT.load(Ordering::SeqCst),
            SQUAD_SHOP_UI_SNAPSHOT_SIZE,
            SQUAD_SHOP_LAST_FRAME.load(Ordering::SeqCst),
            SQUAD_SHOP_STATE_OFFSET,
        ),
        _ => return,
    };
    if root < 0x10000 || !ui_owner_heartbeat_is_current(frame, last_frame) {
        return;
    }
    let state = if kind == FACILITY_STRATEGY_ASSEMBLY {
        STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst)
    } else {
        read_i32(root.saturating_add(state_offset)).unwrap_or(i32::MIN)
    };
    let Some(bytes) = read_memory_snapshot(root, size) else {
        log_line(&format!(
            "facility_inner_ui_input frame={} key={} kind={} root=0x{:X} state={} read_failed size=0x{:X}",
            frame,
            reason,
            facility_kind_name(kind),
            root,
            state,
            size
        ));
        return;
    };

    let full_hash = snapshot_bytes_hash(&bytes);
    let mut snapshot_kind = "baseline";
    let mut diff = RecruiterUiMemoryDiff::default();
    let mut text_summaries = Vec::new();
    if let Ok(mut last) = facility_inner_ui_memory_last().lock() {
        if let Some(previous) = last
            .as_ref()
            .filter(|previous| previous.kind == kind && previous.root == root)
        {
            snapshot_kind = "diff";
            diff = diff_recruiter_ui_memory(&previous.bytes, &bytes);
            text_summaries = summarize_recruiter_changed_chunk_text(
                &previous.bytes,
                &bytes,
                &diff.changed_chunks,
            );
        }
        *last = Some(FacilityInnerUiMemorySnapshot { kind, root, bytes });
    }

    let chunks = diff
        .changed_chunks
        .iter()
        .map(|offset| format!("+0x{:X}", offset))
        .collect::<Vec<_>>()
        .join(",");
    log_line(&format!(
        "facility_inner_ui_input frame={} key={} kind={} root=0x{:X} state={} snapshot={} size=0x{:X} chunk_size=0x{:X} hash=0x{:016X} changed_words={} changed_chunks={} chunks=[{}]",
        frame,
        reason,
        facility_kind_name(kind),
        root,
        state,
        snapshot_kind,
        size,
        FACILITY_INNER_UI_SNAPSHOT_CHUNK_SIZE,
        full_hash,
        diff.changed_words,
        diff.changed_chunks.len(),
        chunks
    ));

    if !diff.word_diffs.is_empty() {
        let words = diff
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
            "facility_inner_ui_words frame={} key={} kind={} root=0x{:X} state={} prioritized=[{}]{}",
            frame,
            reason,
            facility_kind_name(kind),
            root,
            state,
            words,
            if diff.word_diffs.len() > RECRUITER_UI_MAX_LOGGED_WORD_DIFFS {
                " truncated"
            } else {
                ""
            }
        ));
    }

    if !diff.pointer_diffs.is_empty() {
        let pointers = diff
            .pointer_diffs
            .iter()
            .take(RECRUITER_UI_MAX_LOGGED_POINTER_DIFFS)
            .map(|diff| format!("+0x{:X}:0x{:X}>0x{:X}", diff.offset, diff.old, diff.new))
            .collect::<Vec<_>>()
            .join(",");
        log_line(&format!(
            "facility_inner_ui_pointers frame={} key={} kind={} root=0x{:X} state={} aligned=[{}]{}",
            frame,
            reason,
            facility_kind_name(kind),
            root,
            state,
            pointers,
            if diff.pointer_diffs.len() > RECRUITER_UI_MAX_LOGGED_POINTER_DIFFS {
                " truncated"
            } else {
                ""
            }
        ));
    }

    if snapshot_kind == "diff" {
        log_line(&format!(
            "facility_inner_ui_text frame={} key={} kind={} root=0x{:X} state={} summaries=[{}]",
            frame,
            reason,
            facility_kind_name(kind),
            root,
            state,
            text_summaries.join(" ; ")
        ));
    }
}

pub(crate) unsafe fn capture_battle_ui_input_snapshot(frame: u64, reason: &str) {
    let Ok(base) = module_base() else {
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        return;
    }
    let Some(bytes) = read_memory_snapshot(manager, BATTLE_MANAGER_SIZE) else {
        log_line(&format!(
            "battle_ui_input frame={} key={} manager=0x{:X} read_failed size=0x{:X}",
            frame, reason, manager, BATTLE_MANAGER_SIZE
        ));
        return;
    };

    let manager_kind = snapshot_i32(&bytes, BATTLE_MANAGER_KIND_OFFSET).unwrap_or(i32::MIN);
    let active_unit = snapshot_i32(&bytes, BATTLE_ACTIVE_UNIT_INDEX_OFFSET).unwrap_or(-1);
    let previous_unit = snapshot_i32(&bytes, BATTLE_PREVIOUS_UNIT_INDEX_OFFSET).unwrap_or(-1);
    let full_hash = snapshot_bytes_hash(&bytes);
    let mut prior_label = "baseline";
    let mut changed_words = 0usize;
    let mut changed_chunks = Vec::new();
    let mut small_diffs: Vec<(u8, usize, i32, i32)> = Vec::new();

    if let Ok(mut last) = battle_ui_memory_last().lock() {
        if let Some(previous) = last.as_ref().filter(|previous| previous.manager == manager) {
            prior_label = "diff";
            for offset in (0..BATTLE_MANAGER_SIZE.saturating_sub(3)).step_by(4) {
                let Some(old) = snapshot_i32(&previous.bytes, offset) else {
                    continue;
                };
                let Some(new) = snapshot_i32(&bytes, offset) else {
                    continue;
                };
                if old == new {
                    continue;
                }
                changed_words += 1;
                let old_tiny = (-1..=64).contains(&old);
                let new_tiny = (-1..=64).contains(&new);
                let old_small = (-4096..=4096).contains(&old);
                let new_small = (-4096..=4096).contains(&new);
                if old_small && new_small {
                    let delta = (new as i64 - old as i64).unsigned_abs();
                    let score = if old_tiny && new_tiny && delta <= 16 {
                        0
                    } else if delta <= 16 {
                        1
                    } else if old_tiny && new_tiny {
                        2
                    } else {
                        3
                    };
                    small_diffs.push((score, offset, old, new));
                }
            }
            for (index, (old, new)) in previous
                .bytes
                .chunks(0x1000)
                .zip(bytes.chunks(0x1000))
                .enumerate()
            {
                if old != new {
                    changed_chunks.push(index * 0x1000);
                }
            }
            small_diffs.sort_by_key(|(score, offset, _, _)| (*score, *offset));
        }
        *last = Some(BattleUiMemorySnapshot {
            manager,
            bytes: bytes.clone(),
        });
    }

    let diff_text = small_diffs
        .iter()
        .take(240)
        .map(|(_, offset, old, new)| {
            format!(
                "{}:{}>{}",
                format_battle_ui_relative_offset(*offset),
                old,
                new
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let chunk_text = changed_chunks
        .iter()
        .take(96)
        .map(|offset| format_battle_ui_relative_offset(*offset))
        .collect::<Vec<_>>()
        .join(",");
    log_line(&format!(
        "battle_ui_input frame={} key={} manager=0x{:X} ui=0x{:X} kind={} active_unit={} previous_unit={} snapshot={} hash=0x{:016X} changed_words={} changed_chunks={} chunks=[{}] small_diffs=[{}]{}",
        frame,
        reason,
        manager,
        manager.saturating_add(BATTLE_UI_ROOT_OFFSET),
        manager_kind,
        active_unit,
        previous_unit,
        prior_label,
        full_hash,
        changed_words,
        changed_chunks.len(),
        chunk_text,
        diff_text,
        if small_diffs.len() > 240 { " truncated" } else { "" }
    ));

    const HEADER_FIELDS: [usize; 15] = [
        0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20, 0x24, 0x28, 0x2C, 0x70, 0x78, 0x80, 0x84, 0x8C,
    ];
    const PANELS: [(&str, usize, usize, usize); 14] = [
        ("p0", 0x138, 0x90, 10),
        ("p1", 0x31C8, 0x90, 11),
        ("p2", 0x6820, 0x90, 4),
        ("p3", 0x7C48, 0x90, 22),
        ("p4", 0xE688, 0xC8, 2),
        ("p5", 0xF0F0, 0x98, 1),
        ("p6", 0xF658, 0x98, 7),
        ("p7", 0x4A798, 0x98, 7),
        ("p8", 0x858D8, 0x90, 2),
        ("p9", 0x86310, 0, 0),
        ("p10", 0x86400, 0, 0),
        ("p11", 0x864F0, 0, 0),
        ("p12", 0x86590, 0, 0),
        ("p13", 0x86630, 0x98, 1),
    ];
    let panel_text = PANELS
        .iter()
        .map(|(name, panel_offset, row_start, row_count)| {
            let offset = BATTLE_UI_ROOT_OFFSET.saturating_add(*panel_offset);
            let vtable = snapshot_u64(&bytes, offset).unwrap_or(0);
            let vtable_label = if vtable >= base as u64 {
                format!("+0x{:X}", vtable - base as u64)
            } else {
                format!("0x{:X}", vtable)
            };
            let header = HEADER_FIELDS
                .iter()
                .map(|field| {
                    snapshot_i32(&bytes, offset + *field)
                        .unwrap_or(i32::MIN)
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(",");
            let tail = if *row_count == 0 {
                String::new()
            } else {
                let stride = if matches!(*name, "p6" | "p7") {
                    0x86E0
                } else {
                    0x4C8
                };
                let tail_offset = offset
                    .saturating_add(*row_start)
                    .saturating_add(row_count.saturating_mul(stride));
                (0..16)
                    .map(|index| {
                        snapshot_i32(&bytes, tail_offset + index * 4)
                            .unwrap_or(i32::MIN)
                            .to_string()
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            };
            format!(
                "{}@0x{:X}:vt{}:h[{}]:t[{}]",
                name, panel_offset, vtable_label, header, tail
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    log_line(&format!(
        "battle_ui_panels frame={} key={} header_fields=[08,0C,10,14,18,1C,20,24,28,2C,70,78,80,84,8C] {}",
        frame, reason, panel_text
    ));

    let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
    let legend_count = read_i32(ui.saturating_add(BATTLE_UI_LEGEND_COUNT_OFFSET)).unwrap_or(-1);
    let legend_mask = read_u64(ui.saturating_add(BATTLE_UI_LEGEND_MASK_OFFSET)).unwrap_or(0);
    let labels = if (0..=7).contains(&legend_count) {
        (0..legend_count as usize)
            .map(|index| {
                read_c_string(
                    ui.saturating_add(BATTLE_UI_LEGEND_LABEL_OFFSET)
                        .saturating_add(index * BATTLE_UI_LEGEND_LABEL_STRIDE),
                    0x200,
                )
                .unwrap_or_else(|| "<unreadable>".to_string())
            })
            .collect::<Vec<_>>()
            .join(" | ")
    } else {
        String::new()
    };
    let contextual_ascii = summarize_memory(ui.saturating_add(0x87682) as *const u8, 0x10C0, 28);
    log_line(&format!(
        "battle_ui_text frame={} key={} legend_count={} legend_mask=0x{:016X} labels=[{}] contextual_ascii={}",
        frame, reason, legend_count, legend_mask, labels, contextual_ascii
    ));
}
