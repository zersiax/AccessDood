//! What the Skill Shop and Innocent Shop show beside their selected row:
//! list category and order, a character's Evilities and details pages, skill
//! costs and shapes, and the Innocent Warehouse.

use super::*;

const CHARACTER_SELECTION_STATES: [i32; 3] = [3, 4, 7];
const CHARACTER_CONTROL_OFFSET: usize = 0x88;
const CATEGORY_OFFSET: usize = 0x1_B850;
const SORT_BY_COST_OFFSET: usize = 0x1_B858;
const DETAILS_PAGE_OFFSET: usize = 0x2_0200;
const CATEGORY_COUNT: i32 = 19;
const CATEGORY_FIRST_STRING_ID: u32 = 0x311B;
const CATEGORY_CHARA_WORLD_STRING_ID: u32 = 0x312F;
const CATEGORY_OTHER_STRING_ID: u32 = 0x312C;
const DETAILS_PAGE_COUNT: i32 = 5;

const EVILITY_MANA_COST_OFFSET: usize = 0x4C;
const EVILITY_ID_TABLE_PTR_OFFSET: usize = 0xA0_4E48;
const EVILITY_COUNT_OFFSET: usize = 0xA0_4E38;
const EVILITY_MAX_COUNT: usize = 1_000;
const CHARACTER_KNOWN_EVILITIES_OFFSET: usize = 0x2E70;
/// Id lists of the equipped Evilities: ids, their count, and the room there is.
const CHARACTER_UNIQUE_EVILITIES: (usize, usize, usize) = (0x2EEE, 0x2EFA, 5);
const CHARACTER_COMMON_EVILITIES: [(usize, usize, usize); 2] =
    [(0x2EFC, 0x2F2C, 10), (0x2F10, 0x2F2E, 10)];

const SKILL_SP_COST_FUNCTION_OFFSET: usize = 0x1D_7600;
const SKILL_LEVEL_OFFSET: usize = 0x09;

const INNOCENT_LIST_ITEMS: i32 = 0;
const INNOCENT_LIST_SLOTS: i32 = 1;
const INNOCENT_LIST_WAREHOUSE: i32 = 2;
const WAREHOUSE_CONTROL_OFFSET: usize = 0x2_9190;
const WAREHOUSE_SLOTS_OFFSET: usize = 0x584_6EEC;
const WAREHOUSE_SLOT_COUNT: usize = 256;
const WAREHOUSE_ROW_STRIDE: usize = 0x10;
const MOVE_SOURCE_OFFSET: usize = 0x2_A278;

type SkillSpCostFn = unsafe extern "system" fn(usize, i32, i32, i32, usize, usize) -> i64;

static SKILL_SHOP_VIEW: Mutex<Option<SkillShopView>> = Mutex::new(None);
static INNOCENT_WAREHOUSE_LAST: Mutex<Option<InnocentWarehouseRow>> = Mutex::new(None);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillShopEvilityDetail {
    /// The price in the Learn list, the Mana received in the Convert list.
    pub(crate) mana: u32,
    pub(crate) current_mana: u32,
    pub(crate) slot_cost: Option<i32>,
}

/// The parts of the screen that change without moving to another row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillShopView {
    pub(crate) state: i32,
    pub(crate) character: usize,
    pub(crate) category: i32,
    pub(crate) sorted_by_cost: bool,
    pub(crate) page: i32,
    pub(crate) empty: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SkillShopViewChange {
    pub(crate) category: bool,
    pub(crate) order: bool,
    pub(crate) page: bool,
    pub(crate) empty: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InnocentWarehouseRow {
    pub(crate) moving: bool,
    pub(crate) source: Option<String>,
    pub(crate) selected: i32,
    pub(crate) count: i32,
    pub(crate) label: String,
    pub(crate) description: Option<String>,
}

fn is_evility_list(state: i32) -> bool {
    state == SKILL_SHOP_LEARN_EVILITY_STATE || state == SKILL_SHOP_CONVERT_EVILITY_STATE
}

unsafe fn skill_shop_root(base: usize) -> Option<usize> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SKILL_SHOP {
        return None;
    }
    let root = SKILL_SHOP_UI_ROOT.load(Ordering::SeqCst);
    (root >= 0x10000 && is_probable_game_vtable(read_usize(root)?, base)).then_some(root)
}

unsafe fn listed_character(base: usize, root: usize) -> Option<usize> {
    let control = root.checked_add(CHARACTER_CONTROL_OFFSET)?;
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if count > i32::from(CHARACTER_RECORD_MAX_COUNT) || selected < 0 || selected >= count {
        return None;
    }
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add((selected as usize).checked_mul(MENU_WIDE_ROW_LEN)?)?;
    wide_menu_row_character(base, row)
}

pub(crate) unsafe fn skill_shop_view(base: usize) -> Option<SkillShopView> {
    let root = skill_shop_root(base)?;
    let state = read_i32(root.checked_add(SKILL_SHOP_STATE_OFFSET)?)?;
    let list = is_evility_list(state);
    let character = if list {
        let character = read_usize(root.checked_add(SKILL_SHOP_CHARACTER_POINTER_OFFSET)?)?;
        character_pool_record_index(base, character)?;
        character
    } else if CHARACTER_SELECTION_STATES.contains(&state) {
        listed_character(base, root)?
    } else {
        return None;
    };
    Some(SkillShopView {
        state,
        character,
        category: read_i32(root.checked_add(CATEGORY_OFFSET)?)?,
        sorted_by_cost: read_u8(root.checked_add(SORT_BY_COST_OFFSET)?)? != 0,
        page: read_i32(root.checked_add(DETAILS_PAGE_OFFSET)?)?,
        empty: list && read_i32(root.checked_add(SKILL_SHOP_EVILITY_COUNT_OFFSET)?)? == 0,
    })
}

/// `previous` is the view of the last poll. An empty list is reported on the
/// second poll that sees it, because lists are refilled while they open.
pub(crate) fn skill_shop_view_change(
    previous: Option<&SkillShopView>,
    current: &SkillShopView,
    empty_reported: bool,
) -> SkillShopViewChange {
    let Some(previous) = previous.filter(|previous| previous.state == current.state) else {
        return SkillShopViewChange::default();
    };
    let list = is_evility_list(current.state);
    SkillShopViewChange {
        category: list && previous.category != current.category,
        order: list && previous.sorted_by_cost != current.sorted_by_cost,
        page: previous.page != current.page,
        empty: current.empty && previous == current && !empty_reported,
    }
}

pub(crate) fn skill_shop_category_string_id(category: i32) -> Option<u32> {
    match category {
        0..=16 => Some(CATEGORY_FIRST_STRING_ID + category as u32),
        17 => Some(CATEGORY_CHARA_WORLD_STRING_ID),
        18 => Some(CATEGORY_OTHER_STRING_ID),
        _ => None,
    }
}

unsafe fn category_label(base: usize, category: i32) -> String {
    skill_shop_category_string_id(category)
        .and_then(|id| localized_ui_string_by_id(base, id))
        .unwrap_or_else(|| format!("{} of {}", category.saturating_add(1), CATEGORY_COUNT))
}

/// Speaks category, order and details page changes. Returns the words that
/// belong in front of the selected row, when the list itself changed.
pub(crate) unsafe fn poll_skill_shop_view(frame: u64, base: usize) -> Option<String> {
    static EMPTY_REPORTED: AtomicBool = AtomicBool::new(false);

    let view = skill_shop_view(base);
    let change = {
        let mut last = SKILL_SHOP_VIEW.lock().ok()?;
        let change = view.as_ref().map(|view| {
            if !view.empty {
                EMPTY_REPORTED.store(false, Ordering::SeqCst);
            }
            skill_shop_view_change(last.as_ref(), view, EMPTY_REPORTED.load(Ordering::SeqCst))
        });
        *last = view.clone();
        change?
    };
    let view = view?;
    let mut notice = String::new();
    if change.category {
        push_sentence(
            &mut notice,
            &format!("Category: {}", category_label(base, view.category)),
        );
        EMPTY_REPORTED.store(false, Ordering::SeqCst);
    }
    if change.order {
        push_sentence(
            &mut notice,
            if view.sorted_by_cost {
                "Sorted by slot cost"
            } else {
                "Standard order"
            },
        );
    }
    if change.page {
        let page = details_page_message(base, view.character, view.page).unwrap_or_else(|| {
            format!(
                "Details page {} of {}",
                view.page.saturating_add(1),
                DETAILS_PAGE_COUNT
            )
        });
        let mut message = String::new();
        push_sentence(&mut message, &page);
        speak_view(frame, "page", &message, true);
    }
    if change.empty {
        EMPTY_REPORTED.store(true, Ordering::SeqCst);
        speak_view(frame, "empty", &empty_list_message(base, &view), false);
    }
    if !notice.is_empty() && view.empty {
        speak_view(frame, "category", &notice, true);
        return None;
    }
    (!notice.is_empty()).then_some(notice)
}

fn speak_view(frame: u64, event: &str, message: &str, interrupt: bool) {
    let spoken = speak(message, interrupt);
    log_line(&format!(
        "skill_shop_view_speak frame={} event={} speech={} message={:?}",
        frame, event, spoken, message
    ));
}

unsafe fn empty_list_message(base: usize, view: &SkillShopView) -> String {
    let action = if view.state == SKILL_SHOP_LEARN_EVILITY_STATE {
        "learn"
    } else {
        "convert"
    };
    if view.category == 0 {
        format!("No Evilities to {}.", action)
    } else {
        format!(
            "No Evilities to {} in category {}.",
            action,
            category_label(base, view.category)
        )
    }
}

pub(crate) unsafe fn details_page_message(
    base: usize,
    character: usize,
    page: i32,
) -> Option<String> {
    if page == 2 {
        let (unique, _) = equipped_evilities(character)?;
        let names = evility_names(base, &unique);
        return Some(if names.is_empty() {
            "Unique Evilities: none".to_string()
        } else {
            format!("Unique Evilities: {}", names.join("; "))
        });
    }
    let detail = character_status_detail(base, character)?;
    match page {
        0 => character_status_stat_sections(&detail)
            .into_iter()
            .find(|section| section.starts_with("Stats:")),
        1 => Some(character_status_equipment_section(&detail)),
        3 => Some(character_status_resistance_sections(&detail).join(". ")),
        4 => Some(character_status_aptitudes_section(&detail)),
        _ => None,
    }
}

unsafe fn evility_id_list(
    character: usize,
    (ids, count, capacity): (usize, usize, usize),
) -> Option<Vec<u32>> {
    let count = read_i16(character.checked_add(count)?)?;
    let count = usize::try_from(count).ok()?.min(capacity);
    (0..count)
        .map(|index| read_i16(character.checked_add(ids)?.checked_add(index * 2)?))
        .filter(|id| id.is_none_or(|id| id > 0))
        .map(|id| id.map(|id| id as u32))
        .collect()
}

/// Unique and common Evilities the character has equipped.
pub(crate) unsafe fn equipped_evilities(character: usize) -> Option<(Vec<u32>, Vec<u32>)> {
    let unique = evility_id_list(character, CHARACTER_UNIQUE_EVILITIES)?;
    let mut common = Vec::new();
    for list in CHARACTER_COMMON_EVILITIES {
        for id in evility_id_list(character, list)? {
            if !common.contains(&id) {
                common.push(id);
            }
        }
    }
    Some((unique, common))
}

/// Every Evility the character owns, equipped or not.
pub(crate) unsafe fn known_evilities(base: usize, character: usize) -> Option<Vec<u32>> {
    let ids = read_usize(base.checked_add(EVILITY_ID_TABLE_PTR_OFFSET)?)?;
    let count = read_i16(base.checked_add(EVILITY_COUNT_OFFSET)?)? as u16 as usize;
    if ids < 0x10000 {
        return None;
    }
    let known = character.checked_add(CHARACTER_KNOWN_EVILITIES_OFFSET)?;
    let mut found = Vec::new();
    for index in 0..count.min(EVILITY_MAX_COUNT) {
        if read_u8(known.checked_add(index / 8)?)? & (1 << (index % 8)) != 0 {
            found.push(read_u32(ids.checked_add(index * 4)?)?);
        }
    }
    Some(found)
}

unsafe fn evility_names(base: usize, ids: &[u32]) -> Vec<String> {
    ids.iter()
        .filter_map(|id| evility_record_name(base, *id))
        .collect()
}

pub(crate) fn format_character_evilities(
    unique: &[String],
    common: &[String],
    others: &[String],
) -> String {
    let list = |names: &[String]| {
        if names.is_empty() {
            "none".to_string()
        } else {
            names.join("; ")
        }
    };
    let mut message = String::new();
    push_sentence(&mut message, &format!("Unique Evilities: {}", list(unique)));
    push_sentence(
        &mut message,
        &format!("Equipped common Evilities: {}", list(common)),
    );
    if others.is_empty() {
        push_sentence(&mut message, "No other Evilities owned");
    } else {
        push_sentence(
            &mut message,
            &format!(
                "Also owns {}, not equipped: {}",
                others.len(),
                others.join("; ")
            ),
        );
    }
    message
}

pub(crate) unsafe fn character_evilities_message(base: usize, character: usize) -> Option<String> {
    let (unique, common) = equipped_evilities(character)?;
    let others = known_evilities(base, character)?
        .into_iter()
        .filter(|id| !unique.contains(id) && !common.contains(id))
        .collect::<Vec<_>>();
    Some(format_character_evilities(
        &evility_names(base, &unique),
        &evility_names(base, &common),
        &evility_names(base, &others),
    ))
}

/// F12 where no skill or Evility row is selected: the character list, and
/// Evility lists that are empty.
pub(crate) unsafe fn skill_shop_character_detail(base: usize) -> Option<String> {
    let view = skill_shop_view(base)?;
    if is_evility_list(view.state) && !view.empty {
        return None;
    }
    let mut message = String::new();
    if view.empty {
        push_sentence(&mut message, &empty_list_message(base, &view));
    }
    push_sentence(&mut message, &status_page_character_name(view.character)?);
    if let Some(mana) = read_character_mana(view.character) {
        push_sentence(&mut message, &format!("{} Mana", mana));
    }
    if let Some(detail) = character_status_detail(base, view.character) {
        for section in character_status_stat_sections(&detail) {
            push_sentence(&mut message, &section);
        }
    }
    if let Some(evilities) = character_evilities_message(base, view.character) {
        push_sentence(&mut message, &evilities);
    }
    Some(message)
}

/// The Mana of the character highlighted in the shop's character list.
pub(crate) unsafe fn skill_shop_character_mana_for_candidate(
    candidate: &MenuSpeechCandidate,
) -> Option<String> {
    let base = module_base().ok()?;
    let root = skill_shop_root(base)?;
    if candidate.control != root.checked_add(CHARACTER_CONTROL_OFFSET)?
        || read_i32(candidate.control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?
            != candidate.selected
    {
        return None;
    }
    read_character_mana(listed_character(base, root)?).map(|mana| format!("{} Mana.", mana))
}

pub(crate) unsafe fn skill_shop_evility_detail(
    kind: SkillShopListKind,
    character: usize,
    record: usize,
) -> Option<SkillShopEvilityDetail> {
    let price = u32::try_from(read_i32(record.checked_add(EVILITY_MANA_COST_OFFSET)?)?).ok()?;
    Some(SkillShopEvilityDetail {
        mana: if kind == SkillShopListKind::ConvertEvility {
            price / 2
        } else {
            price
        },
        current_mana: read_character_mana(character)?,
        slot_cost: read_i32(record.checked_add(EVILITY_RECORD_SLOT_COST_OFFSET)?)
            .filter(|cost| (1..=99).contains(cost)),
    })
}

const SKILL_RANGE_OFFSET: usize = 0x435;
const SKILL_RANGE_SHAPE_OFFSET: usize = 0x436;
const SKILL_ATTACK_MAP_OFFSET: usize = 0x438;
const SKILL_RANGE_FROM_CHARACTER_OFFSET: usize = 0x441;

/// Which tiles a skill hits and how far away it can be aimed. Magic has no
/// shape of its own: the player picks one of several when using it.
pub(crate) unsafe fn skill_shop_shape(base: usize, master: usize) -> Option<String> {
    if !is_readable_range(master, 0x474) {
        return None;
    }
    let map = read_i16(master + SKILL_ATTACK_MAP_OFFSET)? as u16;
    if map == 0 {
        return Some("You choose the area when you use it".to_string());
    }
    let mut parts = Vec::new();
    parts.extend(
        battle_attack_map_pattern(base, u32::from(map))
            .as_ref()
            .and_then(format_battle_attack_map_shape),
    );
    let range = read_u8(master + SKILL_RANGE_OFFSET)?;
    if range > 0 && read_u8(master + SKILL_RANGE_FROM_CHARACTER_OFFSET)? == 0 {
        let straight_lines = read_u8(master + SKILL_RANGE_SHAPE_OFFSET)? == 1;
        parts.push(format_skill_reach(i32::from(range), straight_lines));
    }
    (!parts.is_empty()).then(|| parts.join(". "))
}

/// The SP a skill costs as the shop shows it, for a given enhancement level.
pub(crate) unsafe fn skill_shop_sp_cost(
    base: usize,
    master: usize,
    source: usize,
    enhancement: u8,
) -> Option<i64> {
    if !is_readable_range(master, 0x474) {
        return None;
    }
    let level = read_u8(source.checked_add(SKILL_LEVEL_OFFSET)?)? as i8;
    let address = base.checked_add(SKILL_SP_COST_FUNCTION_OFFSET)?;
    if !is_readable_range(address, 1) {
        return None;
    }
    let function: SkillSpCostFn = std::mem::transmute(address);
    let cost = function(master, i32::from(level), i32::from(enhancement), 1, 0, 0);
    (1..=9_999_999_999).contains(&cost).then_some(cost)
}

pub(crate) fn format_item_innocents(
    slots: i32,
    innocents: Option<&[ItemInnocentDetail]>,
) -> String {
    if slots == 0 {
        return "No Innocent slots.".to_string();
    }
    let noun = if slots == 1 { "slot" } else { "slots" };
    let Some(innocents) = innocents else {
        return format!("{} Innocent {}.", slots, noun);
    };
    if innocents.is_empty() {
        return format!("{} Innocent {}, all empty.", slots, noun);
    }
    let names = innocents
        .iter()
        .map(|innocent| {
            format!(
                "{} {}, {}",
                innocent.name,
                innocent.value,
                if innocent.subdued {
                    "subdued"
                } else {
                    "not subdued"
                }
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "{} of {} Innocent {} filled: {}.",
        innocents.len(),
        slots,
        noun,
        names
    )
}

unsafe fn innocent_shop_manager(base: usize) -> Option<usize> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_INNOCENT_SHOP {
        return None;
    }
    let root = INNOCENT_SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000
        || !is_probable_game_vtable(read_usize(root)?, base)
        || read_i32(root.checked_add(INNOCENT_SHOP_STATE_OFFSET)?)? != INNOCENT_SHOP_MANAGE_STATE
    {
        return None;
    }
    let manager = read_usize(base.checked_add(INNOCENT_SHOP_MANAGER_PTR_OFFSET)?)?;
    (manager >= 0x10000 && is_readable_range(manager, INNOCENT_SHOP_MANAGER_MIN_SIZE))
        .then_some(manager)
}

/// Whether the item list itself is being browsed; `None` when the Innocent
/// Warehouse has the focus.
pub(crate) unsafe fn innocent_shop_is_browsing(manager: usize) -> Option<bool> {
    match read_i32(manager)? {
        INNOCENT_LIST_ITEMS => Some(true),
        INNOCENT_LIST_SLOTS => Some(false),
        _ => None,
    }
}

/// The shop's lists are read by this module and `specialty_shops`, not by the
/// general menu reader.
pub(crate) unsafe fn innocent_shop_owns_control(control: usize) -> bool {
    FACILITY_UI_KIND.load(Ordering::SeqCst) == FACILITY_INNOCENT_SHOP
        && module_base()
            .ok()
            .and_then(|base| innocent_shop_manager(base))
            .is_some_and(|manager| {
                control == manager + INNOCENT_SHOP_ITEM_CONTROL_OFFSET
                    || control == manager + WAREHOUSE_CONTROL_OFFSET
            })
}

pub(crate) unsafe fn warehouse_row(base: usize, manager: usize) -> Option<InnocentWarehouseRow> {
    let control = manager.checked_add(WAREHOUSE_CONTROL_OFFSET)?;
    let count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if count > WAREHOUSE_SLOT_COUNT as i32 || selected < 0 || selected >= count {
        return None;
    }
    let slot = read_usize(
        control
            .checked_add(MENU_ENTRY_BASE_OFFSET)?
            .checked_add(selected as usize * WAREHOUSE_ROW_STRIDE)?,
    )?;
    let offset = slot.checked_sub(base.checked_add(WAREHOUSE_SLOTS_OFFSET)?)?;
    if offset % ITEM_INSTANCE_INNOCENT_STRIDE != 0
        || offset / ITEM_INSTANCE_INNOCENT_STRIDE >= WAREHOUSE_SLOT_COUNT
    {
        return None;
    }
    let moving = read_i32(manager.checked_add(INNOCENT_SHOP_SELECTION_STAGE_OFFSET)?)? == 1;
    let source = if moving {
        read_usize(manager.checked_add(MOVE_SOURCE_OFFSET)?)
            .filter(|source| *source >= 0x10000)
            .and_then(|source| innocent_label(base, source))
    } else {
        None
    };
    let id = read_u32(slot.checked_add(ITEM_INSTANCE_INNOCENT_ID_OFFSET)?)?;
    Some(InnocentWarehouseRow {
        moving,
        source,
        selected,
        count,
        label: innocent_label(base, slot)?,
        description: innocent_master_record(base, id)
            .and_then(|master| innocent_master_localized_description(base, master)),
    })
}

pub(crate) fn format_warehouse_row(
    previous: Option<&InnocentWarehouseRow>,
    current: &InnocentWarehouseRow,
) -> String {
    let mut message = String::new();
    if previous.is_none() {
        push_sentence(&mut message, "Innocent Warehouse");
    }
    let was_moving = previous.is_some_and(|previous| previous.moving);
    if current.moving && !was_moving {
        push_sentence(
            &mut message,
            &format!(
                "Moving {}. Choose where it goes and confirm, or cancel to stop",
                current.source.as_deref().unwrap_or("the chosen Innocent")
            ),
        );
    } else if was_moving && !current.moving {
        push_sentence(&mut message, "Move selection ended");
    }
    push_sentence(&mut message, &current.label);
    push_sentence(&mut message, current.description.as_deref().unwrap_or(""));
    push_sentence(
        &mut message,
        &format!("{} of {}", current.selected + 1, current.count),
    );
    message
}

/// Reads the Innocent Warehouse inside the shop. Returns whether that list has
/// the focus, so the item reader can stay quiet.
pub(crate) unsafe fn poll_innocent_warehouse(frame: u64, base: usize) -> bool {
    let manager = innocent_shop_manager(base)
        .filter(|manager| read_i32(*manager) == Some(INNOCENT_LIST_WAREHOUSE));
    let Some(manager) = manager else {
        if let Ok(mut last) = INNOCENT_WAREHOUSE_LAST.lock() {
            *last = None;
        }
        return false;
    };
    let Some(row) = warehouse_row(base, manager) else {
        return true;
    };
    let message = {
        let Ok(mut last) = INNOCENT_WAREHOUSE_LAST.lock() else {
            return true;
        };
        if last.as_ref() == Some(&row) {
            return true;
        }
        let message = format_warehouse_row(last.as_ref(), &row);
        *last = Some(row);
        message
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "innocent_warehouse_speak frame={} manager=0x{:X} speech={} message={:?}",
        frame, manager, spoken, message
    ));
    true
}

pub(crate) unsafe fn innocent_warehouse_detail(base: usize) -> Option<String> {
    let manager = innocent_shop_manager(base)
        .filter(|manager| read_i32(*manager) == Some(INNOCENT_LIST_WAREHOUSE))?;
    let row = warehouse_row(base, manager)?;
    Some(format_warehouse_row(None, &row))
}
