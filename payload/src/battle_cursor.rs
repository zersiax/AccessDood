//! Battle cursor, targeting, free-map and unit-cycle narration.

use super::*;

pub(crate) const BATTLE_CURSOR_UPDATE_OFFSET: usize = 0x60_E100;

pub(crate) const BATTLE_CURSOR_UPDATE_PROLOGUE: [u8; BATTLE_CURSOR_UPDATE_PATCH_LEN] = [
    0x48, 0x89, 0x5C, 0x24, 0x18, 0x48, 0x89, 0x74, 0x24, 0x20, 0x55, 0x41, 0x54, 0x41, 0x55,
];

pub(crate) const BATTLE_FREE_MAP_MANAGER_KIND: i32 = 0;

pub(crate) const BATTLE_TARGET_STATUS_OFFSET: usize = BATTLE_CONTEXT_HELP_OFFSET + 0x100;

pub(crate) const BATTLE_ACTION_TARGET_UNIT_OFFSET: usize = 0x89A60;

pub(crate) const BATTLE_MAP_EXPLORE_INPUT_WINDOW_FRAMES: u64 = 16;

pub(crate) const BATTLE_MAP_DIRECTION_SPEECH_TIMEOUT_FRAMES: u64 = 20;

pub(crate) const BATTLE_UNIT_CYCLE_SPEECH_SETTLE_FRAMES: u64 = 2;

pub(crate) const BATTLE_UNIT_CYCLE_SPEECH_TIMEOUT_FRAMES: u64 = 30;

pub(crate) const BATTLE_SKILL_TARGET_SPEECH_DEBOUNCE_FRAMES: u64 = 1;

pub(crate) const BATTLE_UNIT_PROBE_CACHE_MAX_AGE_FRAMES: u64 = 2;

pub(crate) type BattleCursorUpdateFn = unsafe extern "system" fn(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleUnitNarrationDetail {
    Concise,
    Target,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleMapDirectionTransition {
    Origin,
    AdjacentDestination,
    NonAdjacentJump,
}

pub(crate) static BATTLE_CURSOR_UPDATE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_CURSOR_UPDATE_SUPPRESSED_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_CURSOR_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_CURSOR_HOOK_TILE_PACKED: AtomicU64 = AtomicU64::new(u64::MAX);

pub(crate) static BATTLE_FACING_SPEECH_STATE: OnceLock<Mutex<BattleFacingSpeechState>> =
    OnceLock::new();

pub(crate) static BATTLE_CURSOR_RUNTIME_OBSERVATION: OnceLock<
    Mutex<Option<BattleCursorRuntimeObservation>>,
> = OnceLock::new();

pub(crate) static BATTLE_BASE_PANEL_LOCATION: OnceLock<Mutex<Option<BattleBasePanelLocation>>> =
    OnceLock::new();

pub(crate) static BATTLE_MAP_EXPLORE_UNTIL_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_MAP_EXPLORE_MANAGER: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_MAP_DIRECTION_SPEECH_PENDING: OnceLock<
    Mutex<Option<BattleMapDirectionSpeechRequest>>,
> = OnceLock::new();

pub(crate) static BATTLE_UNIT_CYCLE_SPEECH_PENDING: OnceLock<
    Mutex<Option<BattleUnitCycleSpeechRequest>>,
> = OnceLock::new();

pub(crate) static BATTLE_ENEMY_UNIT_CYCLE_SPEECH_PENDING: OnceLock<
    Mutex<Option<BattleUnitCycleSpeechRequest>>,
> = OnceLock::new();

pub(crate) fn update_battle_target_context(
    state: &mut BattleCursorSpeechState,
    manager: usize,
    manager_kind: i32,
    command_context: Option<BattleTargetContext>,
) -> Option<BattleTargetContext> {
    if state.target_context_manager != manager {
        state.target_context_manager = manager;
        state.target_context = None;
    }
    match manager_kind {
        BATTLE_COMMAND_MANAGER_KIND => {
            state.target_context = command_context;
        }
        BATTLE_SKILL_LIST_MANAGER_KIND => {
            state.target_context = Some(BattleTargetContext::SpecialSkill);
        }
        BATTLE_ITEM_LIST_MANAGER_KIND => {
            state.target_context = Some(BattleTargetContext::Item);
        }
        BATTLE_SKILL_TARGET_MANAGER_KIND => {}
        _ => state.target_context = None,
    }
    state.target_context
}

pub(crate) fn battle_targeting_mode_label(
    manager_kind: i32,
    target_context: Option<BattleTargetContext>,
) -> Option<&'static str> {
    match manager_kind {
        BATTLE_SKILL_TARGET_MANAGER_KIND if target_context == Some(BattleTargetContext::Item) => {
            Some("Item target")
        }
        BATTLE_SKILL_TARGET_MANAGER_KIND
            if target_context == Some(BattleTargetContext::Overload) =>
        {
            Some("Overload target")
        }
        BATTLE_SKILL_TARGET_MANAGER_KIND => Some("Special Skill range"),
        BATTLE_LIFT_TARGET_MANAGER_KIND => Some("Lift target"),
        BATTLE_THROW_TARGET_MANAGER_KIND => Some("Throw destination"),
        _ => None,
    }
}

pub(crate) fn battle_targeting_has_status(manager_kind: i32) -> bool {
    manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND
}

pub(crate) fn battle_unit_narration_detail(
    narration: BattleTileNarration,
) -> BattleUnitNarrationDetail {
    match narration {
        BattleTileNarration::RegularMap => BattleUnitNarrationDetail::Concise,
        BattleTileNarration::RegularTarget => BattleUnitNarrationDetail::Target,
        BattleTileNarration::Advanced => BattleUnitNarrationDetail::Full,
    }
}

pub(crate) fn battle_target_status_key(status: &str) -> &str {
    status
        .trim()
        .trim_end_matches(|character: char| matches!(character, '.' | '!' | '?'))
        .trim()
}

pub(crate) fn battle_target_status_is_no_target(status: &str) -> bool {
    battle_target_status_key(status).eq_ignore_ascii_case("No target")
}

pub(crate) fn battle_target_status_is_in_range(status: &str) -> bool {
    let status = battle_target_status_key(status);
    status.eq_ignore_ascii_case("In range")
        || status.eq_ignore_ascii_case("Ally unit in range")
        || status.eq_ignore_ascii_case("Enemy unit in range")
}

pub(crate) fn reconcile_battle_skill_target_status(
    status: &str,
    resolved_target_slots: Option<&[i16]>,
) -> String {
    let Some(slots) = resolved_target_slots else {
        return status.trim().to_string();
    };
    if battle_target_status_is_no_target(status) {
        return if slots.is_empty() {
            "No valid targets in the area.".to_string()
        } else {
            String::new()
        };
    }
    if !slots.is_empty() && battle_target_status_is_in_range(status) {
        return String::new();
    }
    status.trim().to_string()
}

pub(crate) fn format_battle_target_status_for_narration(
    target_status: &str,
    narration: BattleTileNarration,
) -> String {
    let status = target_status.trim();
    if narration != BattleTileNarration::Advanced
        && (status.eq_ignore_ascii_case("Ally unit in range.")
            || status.eq_ignore_ascii_case("Enemy unit in range."))
    {
        "In range.".to_string()
    } else {
        status.to_string()
    }
}

pub(crate) fn format_battle_targeting_announcement(
    manager_kind: i32,
    target_context: Option<BattleTargetContext>,
    mode_detail: &str,
    tile_announcement: &str,
    target_status: &str,
    tower_size: usize,
    throw_range: Option<usize>,
    announce_mode: bool,
    announce_tile: bool,
) -> String {
    let mut parts = Vec::new();
    if announce_mode {
        if let Some(mode_label) = battle_targeting_mode_label(manager_kind, target_context) {
            let mut prefix = mode_label.to_string();
            if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND {
                if tower_size > 1 {
                    prefix.push_str(&format!(". Tower of {}", tower_size));
                }
                if let Some(range) = throw_range {
                    prefix.push_str(&format!(
                        ". Maximum range {} panel{}",
                        range,
                        if range == 1 { "" } else { "s" }
                    ));
                }
            }
            let mode_detail = mode_detail
                .trim()
                .trim_end_matches(|character: char| matches!(character, '.' | '!' | '?'));
            if !mode_detail.is_empty() {
                prefix.push_str(". ");
                prefix.push_str(mode_detail);
            }
            if !prefix.ends_with('.') && !prefix.ends_with('!') && !prefix.ends_with('?') {
                prefix.push('.');
            }
            parts.push(prefix);
        }
    }
    if announce_tile && !tile_announcement.trim().is_empty() {
        parts.push(tile_announcement.trim().to_string());
    }
    let status = target_status.trim();
    if !status.is_empty() {
        let mut status = status.to_string();
        if !status.ends_with('.') && !status.ends_with('!') && !status.ends_with('?') {
            status.push('.');
        }
        parts.push(status);
    }
    parts.join(" ")
}

pub(crate) fn format_battle_coordinate_followup(
    cursor_x: i32,
    cursor_y: i32,
    detail: &str,
) -> String {
    let mut message = format!("Tile {}, {}.", cursor_x, cursor_y);
    let detail = detail.trim();
    if !detail.is_empty() {
        message.push(' ');
        message.push_str(detail);
    }
    message
}

pub(crate) fn is_battle_cursor_speech_manager_kind(
    manager_kind: i32,
    manual_map_input_active: bool,
) -> bool {
    is_battle_targeting_manager_kind(manager_kind)
        || (manager_kind == BATTLE_FREE_MAP_MANAGER_KIND && manual_map_input_active)
}

pub(crate) fn battle_free_map_cursor_baseline_source(
    manager_kind: i32,
    manual_map_input_active: bool,
    has_free_map_baseline: bool,
    unit_cycle_pending: bool,
) -> Option<&'static str> {
    if manager_kind == BATTLE_COMMAND_MANAGER_KIND {
        return Some("command");
    }
    (manager_kind == BATTLE_FREE_MAP_MANAGER_KIND
        && !manual_map_input_active
        && !has_free_map_baseline
        && !unit_cycle_pending)
        .then_some("idle_entry")
}

pub(crate) fn battle_unit_slots_at_tile(
    units: &[BattleUnitProbe],
    cursor_x: i32,
    cursor_y: i32,
) -> Vec<usize> {
    units
        .iter()
        .filter(|unit| unit.tile_x == cursor_x && unit.tile_y == cursor_y)
        .map(|unit| unit.slot)
        .collect()
}

pub(crate) fn join_battle_target_labels(labels: &[String]) -> String {
    match labels {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{} and {}", first, second),
        _ => format!(
            "{}, and {}",
            labels[..labels.len() - 1].join(", "),
            labels.last().unwrap()
        ),
    }
}

pub(crate) fn format_battle_target_faction_counts(units: &[&BattleUnitProbe]) -> String {
    let mut counts = [0usize; 4];
    for unit in units {
        let index = match unit.faction {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => 3,
        };
        counts[index] += 1;
    }
    let labels = ["ally", "enemy", "map object", "unknown unit"];
    counts
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(index, count)| {
            format!(
                "{} {}{}",
                count,
                labels[index],
                if *count == 1 { "" } else { "s" }
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) unsafe fn format_battle_skill_resolved_targets(
    manager: usize,
    target_slots: &[i16],
    units: &[BattleUnitProbe],
    narration: BattleTileNarration,
    blocking_status: &str,
) -> String {
    if target_slots.is_empty() {
        return String::new();
    }
    let targets = target_slots
        .iter()
        .filter_map(|slot| units.iter().find(|unit| unit.slot == *slot as usize))
        .collect::<Vec<_>>();
    let verb = if blocking_status.trim().is_empty() {
        "Affects"
    } else {
        "Area contains"
    };
    let name_limit = if narration == BattleTileNarration::Advanced {
        6
    } else {
        3
    };
    if targets.len() == target_slots.len() && targets.len() <= name_limit {
        let labels = targets
            .iter()
            .map(|unit| {
                let (name, _) = battle_unit_identity(manager, unit);
                let mut label = format!("{} {}", battle_faction_label(unit.faction), name);
                if narration == BattleTileNarration::Advanced {
                    label.push_str(&format!(" at {}, {}", unit.tile_x, unit.tile_y));
                }
                label
            })
            .collect::<Vec<_>>();
        return format!("{} {}.", verb, join_battle_target_labels(&labels));
    }
    if targets.len() == target_slots.len() {
        return format!(
            "{} {}.",
            verb,
            format_battle_target_faction_counts(&targets)
        );
    }
    format!(
        "{} {} target{}.",
        verb,
        target_slots.len(),
        if target_slots.len() == 1 { "" } else { "s" }
    )
}

pub(crate) fn battle_tower_slots(units: &[BattleUnitProbe], active_slot: i32) -> Vec<usize> {
    if active_slot < 0 {
        return Vec::new();
    }
    let mut tower = Vec::new();
    let mut current = active_slot as usize;
    while tower.len() < units.len() && !tower.contains(&current) {
        let Some(unit) = units.iter().find(|unit| unit.slot == current) else {
            break;
        };
        tower.push(current);
        let link = unit.flag_block[2];
        let encoded_slot = ((link >> 32) & 0xFFFF) as usize;
        let next = (link & 0xFFFF) as usize;
        if encoded_slot != current || next == 0xFFFF {
            break;
        }
        current = next;
    }
    tower
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleThrowTileStatus {
    ValidLanding,
    CarrierPosition,
    OutOfRange,
    NoPanel,
    LandingBlocked,
    LandingTooHigh,
    ThrowUnavailable(i16),
    PathBlocked,
    PathTooHigh,
    Occupied(usize),
}

pub(crate) fn battle_throw_tile_status(code: i16) -> BattleThrowTileStatus {
    match code {
        0 | 12 | 13 => BattleThrowTileStatus::ValidLanding,
        1 => BattleThrowTileStatus::CarrierPosition,
        2 => BattleThrowTileStatus::OutOfRange,
        3 => BattleThrowTileStatus::NoPanel,
        4 => BattleThrowTileStatus::LandingBlocked,
        5 => BattleThrowTileStatus::LandingTooHigh,
        10 => BattleThrowTileStatus::PathBlocked,
        11 => BattleThrowTileStatus::PathTooHigh,
        1000..=1999 => BattleThrowTileStatus::Occupied((code - 1000) as usize),
        other => BattleThrowTileStatus::ThrowUnavailable(other),
    }
}

pub(crate) fn battle_throw_distance(
    origin_x: i32,
    origin_y: i32,
    destination_x: i32,
    destination_y: i32,
) -> usize {
    origin_x.abs_diff(destination_x) as usize + origin_y.abs_diff(destination_y) as usize
}

pub(crate) fn format_battle_throw_tile_status(
    code: Option<i16>,
    distance: Option<usize>,
    throw_range: Option<usize>,
) -> String {
    let Some(code) = code else {
        return "Throw availability unknown.".to_string();
    };
    let distance_suffix = distance
        .map(|distance| {
            format!(
                ", {} panel{} from carrier",
                distance,
                if distance == 1 { "" } else { "s" }
            )
        })
        .unwrap_or_default();
    match battle_throw_tile_status(code) {
        BattleThrowTileStatus::ValidLanding => format!("Valid landing{}.", distance_suffix),
        BattleThrowTileStatus::CarrierPosition => {
            "Carrier position; choose a landing panel.".to_string()
        }
        BattleThrowTileStatus::OutOfRange => match distance.zip(throw_range) {
            Some((distance, throw_range)) if distance > throw_range => {
                let excess = distance - throw_range;
                format!(
                    "Out of Throw range by {} panel{}.",
                    excess,
                    if excess == 1 { "" } else { "s" }
                )
            }
            _ => "Out of Throw range.".to_string(),
        },
        BattleThrowTileStatus::NoPanel => "No landing panel.".to_string(),
        BattleThrowTileStatus::LandingBlocked => "Landing blocked.".to_string(),
        BattleThrowTileStatus::LandingTooHigh => "Landing too high.".to_string(),
        BattleThrowTileStatus::PathBlocked => "Throw path blocked.".to_string(),
        BattleThrowTileStatus::PathTooHigh => "Throw path exceeds the height limit.".to_string(),
        BattleThrowTileStatus::Occupied(_) => {
            format!("Valid occupied throw target{}.", distance_suffix)
        }
        BattleThrowTileStatus::ThrowUnavailable(_) => "Throw unavailable.".to_string(),
    }
}

pub(crate) fn battle_unit_throw_range(unit: &BattleUnitProbe) -> Option<usize> {
    (unit.throw_range != u8::MAX).then_some(unit.throw_range as usize)
}

pub(crate) unsafe fn read_battle_throw_grid_cell(
    manager: usize,
    tile_x: i32,
    tile_y: i32,
) -> Option<i16> {
    let cell = battle_tile_cell_index(tile_x, tile_y)?;
    read_i16(
        manager
            .checked_add(BATTLE_MANAGER_GRID_OFFSET)?
            .checked_add(cell.checked_mul(std::mem::size_of::<i16>())?)?,
    )
}

pub(crate) fn battle_throw_unchecked_endpoint(unit: &BattleUnitProbe) -> Option<(i32, i32)> {
    let distance = i32::try_from(battle_unit_throw_range(unit)?).ok()?;
    let (delta_x, delta_y) = match battle_facing_orientation(unit.facing_angle) {
        0 => (0, distance),
        1 => (distance, 0),
        2 => (0, -distance),
        3 => (-distance, 0),
        _ => return None,
    };
    Some((
        unit.tile_x.checked_add(delta_x)?,
        unit.tile_y.checked_add(delta_y)?,
    ))
}

pub(crate) unsafe fn format_battle_throw_chain_preview(
    manager: usize,
    status: Option<BattleThrowTileStatus>,
    units: &[BattleUnitProbe],
    active_unit: i32,
    tower_slots: &[usize],
) -> Option<String> {
    let BattleThrowTileStatus::Occupied(slot) = status? else {
        return None;
    };
    let carrier = (active_unit >= 0)
        .then_some(active_unit as usize)
        .and_then(|slot| units.iter().find(|unit| unit.slot == slot))?;
    let relay = units.iter().find(|unit| unit.slot == slot)?;
    if relay.geo_symbol || relay.faction != carrier.faction || tower_slots.contains(&relay.slot) {
        return None;
    }
    let throw_range = battle_unit_throw_range(relay)?;
    let (endpoint_x, endpoint_y) = battle_throw_unchecked_endpoint(relay)?;
    let (name, _) = battle_unit_identity(manager, relay);
    Some(format!(
        "Potential throw chain through {}: Throw {} {}, furthest possible tile {}, {} before landing checks.",
        name,
        throw_range,
        battle_facing_direction_label(battle_facing_orientation(relay.facing_angle)),
        endpoint_x,
        endpoint_y
    ))
}

pub(crate) fn battle_throw_grid_radius_from_cells(
    cells: &[i16],
    side: usize,
    origin_x: i32,
    origin_y: i32,
) -> Option<usize> {
    let cell_count = side.checked_mul(side)?;
    if side == 0
        || cells.len() != cell_count
        || origin_x < 0
        || origin_y < 0
        || origin_x as usize >= side
        || origin_y as usize >= side
    {
        return None;
    }

    let origin = (origin_x as usize)
        .checked_mul(side)?
        .checked_add(origin_y as usize)?;
    if cells[origin] != 1 {
        return None;
    }
    let outside_count = cells.iter().filter(|value| **value == 2).count();
    if outside_count.saturating_mul(4) < cell_count.saturating_mul(3) {
        return None;
    }

    let mut mask_cells = 0usize;
    let mut max_distance = 0usize;
    for (index, value) in cells.iter().enumerate() {
        if *value == 2 {
            continue;
        }
        mask_cells += 1;
        let x = (index / side) as i32;
        let y = (index % side) as i32;
        let distance = origin_x.abs_diff(x) as usize + origin_y.abs_diff(y) as usize;
        max_distance = max_distance.max(distance);
    }
    (mask_cells > 0 && max_distance < side).then_some(max_distance)
}

pub(crate) unsafe fn battle_throw_grid_radius(
    manager: usize,
    origin_x: i32,
    origin_y: i32,
) -> Option<usize> {
    let cell_count = BATTLE_GRID_SIDE.checked_mul(BATTLE_GRID_SIDE)?;
    let byte_count = cell_count.checked_mul(std::mem::size_of::<i16>())?;
    let pointer = manager.checked_add(BATTLE_MANAGER_GRID_OFFSET)?;
    if manager < 0x10000 || !is_readable_range(pointer, byte_count) {
        return None;
    }
    let cells = std::slice::from_raw_parts(pointer as *const i16, cell_count);
    battle_throw_grid_radius_from_cells(cells, BATTLE_GRID_SIDE, origin_x, origin_y)
}

pub(crate) fn battle_action_target_index(
    units: &[BattleUnitProbe],
    target_slot: i32,
) -> Option<usize> {
    (target_slot >= 0)
        .then_some(target_slot as usize)
        .and_then(|slot| units.iter().position(|unit| unit.slot == slot))
}

pub(crate) fn battle_resolved_target_index(
    manager_kind: i32,
    units: &[BattleUnitProbe],
    target_slot: i32,
    cursor: Option<(i32, i32)>,
) -> Option<usize> {
    let index = battle_action_target_index(units, target_slot)?;
    match manager_kind {
        BATTLE_ACTION_TARGET_MANAGER_KIND => Some(index),
        BATTLE_SKILL_TARGET_MANAGER_KIND => cursor
            .filter(|(cursor_x, cursor_y)| {
                units[index].tile_x == *cursor_x && units[index].tile_y == *cursor_y
            })
            .map(|_| index),
        _ => None,
    }
}

pub(crate) fn battle_cursor_speech_change(
    previous: Option<&BattleCursorSpeechSnapshot>,
    current: &BattleCursorSpeechSnapshot,
) -> Option<(bool, bool, bool, bool)> {
    if previous == Some(current) {
        return None;
    }
    let announce_mode = previous.map_or(true, |previous| {
        previous.manager != current.manager || previous.manager_kind != current.manager_kind
    });
    let coordinate_changed = previous.map_or(true, |previous| {
        previous.cursor_x != current.cursor_x || previous.cursor_y != current.cursor_y
    });
    let geo_panel_changed =
        previous.is_some_and(|previous| previous.geo_panel != current.geo_panel);
    let anchor_changed =
        previous.is_some_and(|previous| previous.target_slot != current.target_slot);
    let resolved_targets_changed = previous.is_some_and(|previous| {
        previous.skill_target.resolved_target_slots != current.skill_target.resolved_target_slots
    });
    let footprint_changed = previous.is_some_and(|previous| {
        previous.skill_target.attack_map_id != current.skill_target.attack_map_id
            || previous.skill_target.orientation != current.skill_target.orientation
    });
    let throw_grid_changed =
        previous.is_some_and(|previous| previous.throw_grid_code != current.throw_grid_code);
    let announce_tile = announce_mode
        || coordinate_changed
        || geo_panel_changed
        || footprint_changed
        || throw_grid_changed
        || (current.manager_kind == BATTLE_ACTION_TARGET_MANAGER_KIND && anchor_changed);
    let announce_target = !announce_tile && (anchor_changed || resolved_targets_changed);
    let announce_status = announce_tile
        || previous.map_or(true, |previous| {
            previous.target_status != current.target_status
        });
    Some((
        announce_mode,
        announce_tile,
        announce_target,
        announce_status,
    ))
}

pub(crate) fn update_battle_cursor_speech_state(
    state: &mut BattleCursorSpeechState,
    frame: u64,
    current: &BattleCursorSpeechSnapshot,
) -> Option<(bool, bool, bool, bool)> {
    if current.manager_kind == BATTLE_FREE_MAP_MANAGER_KIND {
        state.free_map_baseline = Some(BattleFreeMapCursorBaseline {
            manager: current.manager,
            cursor_x: current.cursor_x,
            cursor_y: current.cursor_y,
        });
    }
    if state.spoken.as_ref() == Some(current) {
        state.pending = None;
        return None;
    }
    let same_skill_target_coordinate = state.spoken.as_ref().is_some_and(|spoken| {
        spoken.manager == current.manager
            && spoken.manager_kind == current.manager_kind
            && spoken.cursor_x == current.cursor_x
            && spoken.cursor_y == current.cursor_y
    });
    if current.manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND && same_skill_target_coordinate {
        let stable = state
            .pending
            .as_ref()
            .is_some_and(|(pending, first_frame)| {
                pending == current
                    && frame.saturating_sub(*first_frame)
                        >= BATTLE_SKILL_TARGET_SPEECH_DEBOUNCE_FRAMES
            });
        if !stable {
            state.pending = Some((current.clone(), frame));
            return None;
        }
    }
    state.pending = None;
    let change = battle_cursor_speech_change(state.spoken.as_ref(), current);
    state.spoken = Some(current.clone());
    change
}

pub(crate) fn reset_battle_cursor_speech() {
    if let Ok(mut state) = BATTLE_CURSOR_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
        .lock()
    {
        *state = BattleCursorSpeechState::default();
    }
}

pub(crate) fn reset_battle_cursor_transient_speech() {
    if let Ok(mut state) = BATTLE_CURSOR_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
        .lock()
    {
        state.spoken = None;
        state.pending = None;
    }
}

pub(crate) fn battle_free_map_cursor_speech_baseline_from_state(
    state: &BattleCursorSpeechState,
    manager: usize,
) -> Option<(i32, i32)> {
    state.free_map_baseline.and_then(|baseline| {
        (baseline.manager == manager).then_some((baseline.cursor_x, baseline.cursor_y))
    })
}

pub(crate) fn battle_free_map_cursor_speech_baseline(manager: usize) -> Option<(i32, i32)> {
    BATTLE_CURSOR_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
        .lock()
        .ok()
        .and_then(|state| battle_free_map_cursor_speech_baseline_from_state(&state, manager))
}

pub(crate) fn battle_free_map_observed_cursor(manager: usize) -> Option<(i32, i32)> {
    BATTLE_CURSOR_RUNTIME_OBSERVATION
        .get_or_init(|| Mutex::new(None))
        .lock()
        .ok()
        .and_then(|observation| {
            observation
                .as_ref()
                .filter(|observation| {
                    observation.manager == manager
                        && observation.manager_kind == BATTLE_FREE_MAP_MANAGER_KIND
                })
                .and_then(|observation| observation.cursor)
        })
}

pub(crate) fn battle_map_direction_origin(
    baseline: Option<(i32, i32)>,
    previous_observation: Option<(i32, i32)>,
    current: (i32, i32),
) -> ((i32, i32), &'static str) {
    if let Some(previous) = previous_observation {
        if previous == current {
            let source = if baseline == Some(current) {
                "durable_baseline"
            } else {
                "settled_current"
            };
            return (current, source);
        }
        if classify_battle_map_direction_transition(previous.0, previous.1, current.0, current.1)
            == BattleMapDirectionTransition::AdjacentDestination
        {
            return (previous, "previous_observation");
        }
        return (current, "resynchronized_current");
    }

    match baseline {
        Some(origin)
            if classify_battle_map_direction_transition(
                origin.0, origin.1, current.0, current.1,
            ) != BattleMapDirectionTransition::NonAdjacentJump =>
        {
            (origin, "durable_baseline")
        }
        Some(_) => (current, "resynchronized_current"),
        None => (current, "current_cursor"),
    }
}

pub(crate) fn log_battle_cursor_runtime_observation(
    frame: u64,
    observation: BattleCursorRuntimeObservation,
    manual_map_input_active: bool,
) {
    let changed = {
        let Ok(mut previous) = BATTLE_CURSOR_RUNTIME_OBSERVATION
            .get_or_init(|| Mutex::new(None))
            .lock()
        else {
            return;
        };
        if previous.as_ref() == Some(&observation) {
            false
        } else {
            *previous = Some(observation);
            true
        }
    };
    if !changed {
        return;
    }
    let baseline = battle_free_map_cursor_speech_baseline(observation.manager);
    let direction_pending = BATTLE_MAP_DIRECTION_SPEECH_PENDING
        .get_or_init(|| Mutex::new(None))
        .lock()
        .ok()
        .is_some_and(|pending| pending.is_some());
    log_line(&format!(
        "battle_cursor_observed frame={} manager=0x{:X} kind={} cursor={:?} scene={} camera_preset={} manual={} baseline={:?} direction_pending={} cycle_pending={}",
        frame,
        observation.manager,
        observation.manager_kind,
        observation.cursor,
        observation.scene_kind,
        observation.camera_preset,
        manual_map_input_active,
        baseline,
        direction_pending,
        battle_unit_cycle_speech_is_pending()
    ));
}

pub(crate) fn update_battle_free_map_cursor_speech_state(
    state: &mut BattleCursorSpeechState,
    snapshot: BattleCursorSpeechSnapshot,
) -> bool {
    debug_assert_eq!(snapshot.manager_kind, BATTLE_FREE_MAP_MANAGER_KIND);
    let baseline = BattleFreeMapCursorBaseline {
        manager: snapshot.manager,
        cursor_x: snapshot.cursor_x,
        cursor_y: snapshot.cursor_y,
    };
    let changed =
        state.free_map_baseline != Some(baseline) || state.spoken.as_ref() != Some(&snapshot);
    state.free_map_baseline = Some(baseline);
    state.spoken = Some(snapshot);
    state.pending = None;
    changed
}

pub(crate) unsafe fn sync_battle_free_map_cursor_speech(
    base: usize,
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
) -> bool {
    let snapshot = BattleCursorSpeechSnapshot {
        manager,
        manager_kind: BATTLE_FREE_MAP_MANAGER_KIND,
        cursor_x,
        cursor_y,
        geo_panel: read_battle_geo_panel_color(base, cursor_x, cursor_y),
        target_slot: -1,
        target_status: String::new(),
        target_context: None,
        skill_target: BattleSkillTargetSpeechSnapshot::default(),
        throw_grid_code: None,
    };
    let Ok(mut state) = BATTLE_CURSOR_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
        .lock()
    else {
        return false;
    };
    update_battle_free_map_cursor_speech_state(&mut state, snapshot)
}

pub(crate) fn reset_battle_map_direction_speech() {
    BATTLE_MAP_EXPLORE_UNTIL_FRAME.store(0, Ordering::SeqCst);
    BATTLE_MAP_EXPLORE_MANAGER.store(0, Ordering::SeqCst);
    if let Ok(mut pending) = BATTLE_MAP_DIRECTION_SPEECH_PENDING
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *pending = None;
    }
}

pub(crate) fn extend_battle_map_exploration_input_window(frame: u64) {
    let manager = BATTLE_MAP_EXPLORE_MANAGER.load(Ordering::SeqCst);
    let until = BATTLE_MAP_EXPLORE_UNTIL_FRAME.load(Ordering::SeqCst);
    if manager < 0x10000 || until == 0 || frame > until {
        return;
    }
    BATTLE_MAP_EXPLORE_UNTIL_FRAME.store(
        frame.saturating_add(BATTLE_MAP_EXPLORE_INPUT_WINDOW_FRAMES),
        Ordering::SeqCst,
    );
    if let Ok(mut pending) = BATTLE_MAP_DIRECTION_SPEECH_PENDING
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        if let Some(request) = pending
            .as_mut()
            .filter(|request| request.manager == manager)
        {
            request.expires_frame =
                frame.saturating_add(BATTLE_MAP_DIRECTION_SPEECH_TIMEOUT_FRAMES);
        }
    }
}

pub(crate) fn battle_map_exploration_input_active(frame: u64, manager: usize) -> bool {
    battle_map_exploration_input_window_active(
        frame,
        manager,
        BATTLE_MAP_EXPLORE_MANAGER.load(Ordering::SeqCst),
        BATTLE_MAP_EXPLORE_UNTIL_FRAME.load(Ordering::SeqCst),
    )
}

pub(crate) fn battle_map_exploration_input_window_active(
    frame: u64,
    manager: usize,
    authorized_manager: usize,
    until_frame: u64,
) -> bool {
    manager >= 0x10000 && authorized_manager == manager && until_frame != 0 && until_frame >= frame
}

pub(crate) fn classify_battle_map_direction_transition(
    origin_x: i32,
    origin_y: i32,
    cursor_x: i32,
    cursor_y: i32,
) -> BattleMapDirectionTransition {
    if cursor_x == origin_x && cursor_y == origin_y {
        BattleMapDirectionTransition::Origin
    } else if cursor_x.abs_diff(origin_x) <= 1 && cursor_y.abs_diff(origin_y) <= 1 {
        BattleMapDirectionTransition::AdjacentDestination
    } else {
        BattleMapDirectionTransition::NonAdjacentJump
    }
}

pub(crate) unsafe fn read_battle_cursor_tile(base: usize) -> Option<(i32, i32)> {
    let world_x = read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET))?;
    let world_y = read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET))?;
    let tile_size = read_f32_scalar_at(base.saturating_add(BATTLE_TILE_WORLD_SIZE_OFFSET))
        .filter(|value| value.is_finite() && value.abs() >= 0.001)
        .unwrap_or(12.0);
    let cursor_x = battle_world_to_tile(world_x, tile_size);
    let cursor_y = battle_world_to_tile(world_y, tile_size);
    (cursor_x != i32::MIN && cursor_y != i32::MIN).then_some((cursor_x, cursor_y))
}

pub(crate) unsafe fn read_battle_cursor_world_bits(base: usize) -> Option<(u32, u32)> {
    Some((
        read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET))?.to_bits(),
        read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET))?.to_bits(),
    ))
}

pub(crate) fn update_battle_base_panel_location(
    location: &mut Option<BattleBasePanelLocation>,
    manager: usize,
    manager_kind: i32,
    cursor: Option<(i32, i32)>,
) -> bool {
    let previous = *location;
    if manager < 0x10000 {
        *location = None;
    } else {
        if location.is_some_and(|known| known.manager != manager) {
            *location = None;
        }
        if manager_kind == BATTLE_DEPLOY_MANAGER_KIND {
            if let Some((cursor_x, cursor_y)) = cursor.filter(|(x, y)| {
                *x >= 0
                    && *y >= 0
                    && (*x as usize) < BATTLE_GRID_SIDE
                    && (*y as usize) < BATTLE_GRID_SIDE
            }) {
                *location = Some(BattleBasePanelLocation {
                    manager,
                    cursor_x,
                    cursor_y,
                });
            }
        }
    }
    previous != *location
}

pub(crate) fn battle_base_panel_location_matches(
    location: Option<BattleBasePanelLocation>,
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
) -> bool {
    location.is_some_and(|known| {
        known.manager == manager && known.cursor_x == cursor_x && known.cursor_y == cursor_y
    })
}

pub(crate) fn battle_cursor_is_base_panel(manager: usize, cursor_x: i32, cursor_y: i32) -> bool {
    let Ok(location) = BATTLE_BASE_PANEL_LOCATION
        .get_or_init(|| Mutex::new(None))
        .lock()
    else {
        return false;
    };
    battle_base_panel_location_matches(*location, manager, cursor_x, cursor_y)
}

pub(crate) unsafe fn poll_battle_base_panel_location(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    let manager_kind = if manager >= 0x10000 {
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN)
    } else {
        i32::MIN
    };
    let cursor = read_battle_cursor_tile(base);
    let Ok(mut location) = BATTLE_BASE_PANEL_LOCATION
        .get_or_init(|| Mutex::new(None))
        .lock()
    else {
        return;
    };
    if !update_battle_base_panel_location(&mut location, manager, manager_kind, cursor) {
        return;
    }
    if let Some(known) = *location {
        log_line(&format!(
            "battle_base_panel_learned frame={} manager=0x{:X} cursor=({},{}) source_kind={}",
            frame, known.manager, known.cursor_x, known.cursor_y, manager_kind
        ));
    }
}

pub(crate) unsafe fn arm_battle_map_direction_speech(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_map_direction_speech();
        log_line(&format!(
            "battle_map_direction_speech rejected frame={} reason=module_base",
            frame
        ));
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    let manager_kind = if manager >= 0x10000 {
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN)
    } else {
        i32::MIN
    };
    let scene_kind = read_u8(base.saturating_add(GAME_SCENE_KIND_GLOBAL_OFFSET)).unwrap_or(u8::MAX);
    let camera_preset =
        read_i32(base.saturating_add(BATTLE_CAMERA_PRESET_GLOBAL_OFFSET)).unwrap_or(i32::MIN);
    let Some(current_cursor) = read_battle_cursor_tile(base) else {
        reset_battle_map_direction_speech();
        log_line(&format!(
            "battle_map_direction_speech rejected frame={} manager=0x{:X} kind={} scene={} camera_preset={} reason=cursor_unreadable",
            frame, manager, manager_kind, scene_kind, camera_preset
        ));
        return;
    };
    if manager_kind != BATTLE_FREE_MAP_MANAGER_KIND {
        reset_battle_map_direction_speech();
        log_verbose(|| {
            format!(
                "battle_map_direction_speech rejected frame={} manager=0x{:X} kind={} scene={} camera_preset={} cursor=({},{}) reason=manager_kind",
                frame,
                manager,
                manager_kind,
                scene_kind,
                camera_preset,
                current_cursor.0,
                current_cursor.1
            )
        });
        return;
    }
    let baseline = battle_free_map_cursor_speech_baseline(manager);
    let previous_observation = battle_free_map_observed_cursor(manager);
    let ((origin_x, origin_y), origin_source) =
        battle_map_direction_origin(baseline, previous_observation, current_cursor);
    let request = BattleMapDirectionSpeechRequest {
        manager,
        origin_x,
        origin_y,
        requested_frame: frame,
        expires_frame: frame.saturating_add(BATTLE_MAP_DIRECTION_SPEECH_TIMEOUT_FRAMES),
    };
    if let Ok(mut pending) = BATTLE_MAP_DIRECTION_SPEECH_PENDING
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *pending = Some(request);
        BATTLE_MAP_EXPLORE_MANAGER.store(manager, Ordering::SeqCst);
        BATTLE_MAP_EXPLORE_UNTIL_FRAME.store(
            frame.saturating_add(BATTLE_MAP_EXPLORE_INPUT_WINDOW_FRAMES),
            Ordering::SeqCst,
        );
        log_line(&format!(
            "battle_map_direction_speech armed frame={} manager=0x{:X} scene={} camera_preset={} source={} origin=({},{}) previous={:?} current=({},{})",
            frame,
            manager,
            scene_kind,
            camera_preset,
            origin_source,
            origin_x,
            origin_y,
            previous_observation,
            current_cursor.0,
            current_cursor.1
        ));
    } else {
        BATTLE_MAP_EXPLORE_MANAGER.store(0, Ordering::SeqCst);
        BATTLE_MAP_EXPLORE_UNTIL_FRAME.store(0, Ordering::SeqCst);
    }
}

pub(crate) fn take_battle_map_direction_transition(
    frame: u64,
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
) -> Option<(
    BattleMapDirectionSpeechRequest,
    BattleMapDirectionTransition,
)> {
    let Ok(mut pending) = BATTLE_MAP_DIRECTION_SPEECH_PENDING
        .get_or_init(|| Mutex::new(None))
        .lock()
    else {
        return None;
    };
    let Some(request) = *pending else {
        return None;
    };
    if request.manager != manager || frame > request.expires_frame {
        *pending = None;
        return None;
    }
    let transition = classify_battle_map_direction_transition(
        request.origin_x,
        request.origin_y,
        cursor_x,
        cursor_y,
    );
    if transition != BattleMapDirectionTransition::Origin {
        *pending = None;
    }
    Some((request, transition))
}

pub(crate) fn update_battle_facing_speech_state(
    state: &mut BattleFacingSpeechState,
    current: Option<BattleFacingSpeechSnapshot>,
) -> Option<BattleFacingSpeechSnapshot> {
    let changed = match (state.current, current) {
        (Some(previous), Some(current))
            if previous.manager == current.manager
                && previous.slot == current.slot
                && previous.character == current.character
                && previous.orientation != current.orientation =>
        {
            Some(current)
        }
        _ => None,
    };
    state.current = current;
    changed
}

pub(crate) unsafe fn current_battle_facing_speech_snapshot(
    base: usize,
    manager: usize,
    manager_kind: i32,
) -> Option<BattleFacingSpeechSnapshot> {
    if manager < 0x10000 || manager_kind != BATTLE_FREE_MAP_MANAGER_KIND {
        return None;
    }
    let slot = read_i32(manager.checked_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)?)?;
    if slot < 0 || slot as usize >= HUB_ACTOR_POOL_COUNT {
        return None;
    }
    let actor = base
        .checked_add(HUB_ACTOR_POOL_OFFSET)?
        .checked_add(slot as usize * HUB_ACTOR_STRIDE)?;
    if read_u8(actor.checked_add(HUB_ACTOR_ACTIVE_OFFSET)?)? == 0 {
        return None;
    }
    let character = read_usize(actor.checked_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)?)?;
    if character < 0x10000 {
        return None;
    }
    let angle = read_i16(actor.checked_add(BATTLE_ACTOR_FACING_ANGLE_OFFSET)?)?;
    Some(BattleFacingSpeechSnapshot {
        manager,
        slot: slot as usize,
        character,
        orientation: battle_facing_orientation(angle),
    })
}

pub(crate) fn poll_battle_facing_speech(frame: u64) {
    let current = unsafe {
        (|| -> Option<BattleFacingSpeechSnapshot> {
            let base = module_base().ok()?;
            let manager = read_usize(base.checked_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)?)?;
            let manager_kind = read_i32(manager.checked_add(BATTLE_MANAGER_KIND_OFFSET)?)?;
            current_battle_facing_speech_snapshot(base, manager, manager_kind)
        })()
    };
    let changed = {
        let Ok(mut state) = BATTLE_FACING_SPEECH_STATE
            .get_or_init(|| Mutex::new(BattleFacingSpeechState::default()))
            .lock()
        else {
            return;
        };
        update_battle_facing_speech_state(&mut state, current)
    };
    let Some(changed) = changed else {
        return;
    };

    reset_battle_map_direction_speech();
    let message = format!(
        "Facing {}.",
        battle_facing_direction_label(changed.orientation)
    );
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_facing_speak frame={} manager=0x{:X} slot={} character=0x{:X} orientation={} speech={} message={:?}",
        frame,
        changed.manager,
        changed.slot,
        changed.character,
        changed.orientation,
        spoken,
        message
    ));
}

pub(crate) unsafe fn poll_battle_cursor_speech(frame: u64) {
    if battle_footprint_explorer_suppresses_game_input() {
        return;
    }
    let Ok(base) = module_base() else {
        reset_battle_cursor_speech();
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        reset_battle_cursor_speech();
        reset_battle_map_direction_speech();
        return;
    }
    let manager_kind =
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN);
    let command_context = if manager_kind == BATTLE_COMMAND_MANAGER_KIND {
        let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
        let selected =
            read_i32(ui.saturating_add(BATTLE_COMMAND_SELECTED_OFFSET)).unwrap_or(i32::MIN);
        let help = read_c_string(ui.saturating_add(BATTLE_CONTEXT_HELP_OFFSET), 0x200)
            .map(|text| normalize_dialogue_message(&text))
            .unwrap_or_default();
        let unavailable = (0..=8).contains(&selected)
            && battle_command_availability_is_unavailable(read_u8(
                ui.saturating_add(BATTLE_COMMAND_AVAILABILITY_OFFSET)
                    .saturating_add(selected as usize),
            ));
        battle_command_target_context(selected, &help, unavailable)
    } else {
        None
    };
    let target_context = BATTLE_CURSOR_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
        .lock()
        .ok()
        .and_then(|mut state| {
            update_battle_target_context(&mut state, manager, manager_kind, command_context)
        });
    let scene_kind = read_u8(base.saturating_add(GAME_SCENE_KIND_GLOBAL_OFFSET)).unwrap_or(u8::MAX);
    let camera_preset =
        read_i32(base.saturating_add(BATTLE_CAMERA_PRESET_GLOBAL_OFFSET)).unwrap_or(i32::MIN);
    let observed_cursor = read_battle_cursor_tile(base);
    let authorized_manager = BATTLE_MAP_EXPLORE_MANAGER.load(Ordering::SeqCst);
    if authorized_manager != 0 && authorized_manager != manager {
        reset_battle_map_direction_speech();
    }
    let manual_map_input_active = battle_map_exploration_input_active(frame, manager);
    log_battle_cursor_runtime_observation(
        frame,
        BattleCursorRuntimeObservation {
            manager,
            manager_kind,
            cursor: observed_cursor,
            scene_kind,
            camera_preset,
        },
        manual_map_input_active,
    );
    if manager_kind != BATTLE_FREE_MAP_MANAGER_KIND {
        reset_battle_map_direction_speech();
    }
    let has_free_map_baseline = battle_free_map_cursor_speech_baseline(manager).is_some();
    let unit_cycle_pending = manager_kind == BATTLE_FREE_MAP_MANAGER_KIND
        && !manual_map_input_active
        && battle_unit_cycle_speech_is_pending();
    if let Some(source) = battle_free_map_cursor_baseline_source(
        manager_kind,
        manual_map_input_active,
        has_free_map_baseline,
        unit_cycle_pending,
    ) {
        // Move confirmation returns to the character command menu before the
        // player cancels back to free exploration. The cursor beneath that
        // menu is the new character position. Idle free-map entry is also a
        // safe point to establish a missing origin before directional input.
        if let Some((cursor_x, cursor_y)) = read_battle_cursor_tile(base) {
            if sync_battle_free_map_cursor_speech(base, manager, cursor_x, cursor_y) {
                log_line(&format!(
                    "battle_free_map_cursor_baseline frame={} manager=0x{:X} source={} cursor=({},{})",
                    frame, manager, source, cursor_x, cursor_y
                ));
            }
        }
    }
    if manager_kind == BATTLE_COMMAND_MANAGER_KIND {
        return;
    }
    if manager_kind == BATTLE_FREE_MAP_MANAGER_KIND && !manual_map_input_active {
        // Keep the last free-map snapshot. Z/X and fast direction taps need a
        // durable origin; clearing it between short-lived input windows made
        // later moves indistinguishable from mode entry.
        return;
    }
    if !is_battle_cursor_speech_manager_kind(manager_kind, manual_map_input_active) {
        reset_battle_cursor_transient_speech();
        return;
    }

    let target_slot = match manager_kind {
        BATTLE_ACTION_TARGET_MANAGER_KIND => {
            let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
            read_i32(ui.saturating_add(BATTLE_ACTION_TARGET_UNIT_OFFSET)).unwrap_or(-1)
        }
        BATTLE_SKILL_TARGET_MANAGER_KIND => {
            read_i32(manager.saturating_add(BATTLE_PREVIOUS_UNIT_INDEX_OFFSET)).unwrap_or(-1)
        }
        _ => -1,
    };
    let raw_target_status = if battle_targeting_has_status(manager_kind) {
        let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
        read_c_string(ui.saturating_add(BATTLE_TARGET_STATUS_OFFSET), 0x100)
            .map(|text| normalize_dialogue_message(&text))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let skill_target = if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND {
        let mut target = battle_skill_target_speech_snapshot(manager);
        if target_context == Some(BattleTargetContext::Item) {
            target.attack_map_id = None;
            target.orientation = None;
        }
        target
    } else {
        BattleSkillTargetSpeechSnapshot::default()
    };
    let target_status = if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND {
        reconcile_battle_skill_target_status(
            &raw_target_status,
            skill_target.resolved_target_slots.as_deref(),
        )
    } else {
        raw_target_status.clone()
    };
    let global_cursor = read_battle_cursor_tile(base);
    if global_cursor.is_none() && manager_kind != BATTLE_ACTION_TARGET_MANAGER_KIND {
        reset_battle_cursor_transient_speech();
        return;
    }
    let (snapshot_cursor_x, snapshot_cursor_y) = global_cursor.unwrap_or((i32::MIN, i32::MIN));
    if manager_kind == BATTLE_FREE_MAP_MANAGER_KIND {
        if let Some((request, transition)) = take_battle_map_direction_transition(
            frame,
            manager,
            snapshot_cursor_x,
            snapshot_cursor_y,
        ) {
            match transition {
                BattleMapDirectionTransition::Origin => return,
                BattleMapDirectionTransition::AdjacentDestination => {
                    log_line(&format!(
                        "battle_map_direction_speech destination frame={} requested_frame={} manager=0x{:X} origin=({},{}) destination=({},{})",
                        frame,
                        request.requested_frame,
                        manager,
                        request.origin_x,
                        request.origin_y,
                        snapshot_cursor_x,
                        snapshot_cursor_y
                    ));
                }
                BattleMapDirectionTransition::NonAdjacentJump => {
                    reset_battle_map_direction_speech();
                    let synchronized = sync_battle_free_map_cursor_speech(
                        base,
                        manager,
                        snapshot_cursor_x,
                        snapshot_cursor_y,
                    );
                    log_line(&format!(
                        "battle_map_direction_speech rejected_transition frame={} requested_frame={} manager=0x{:X} origin=({},{}) destination=({},{}) synchronized={} reason=non_adjacent_jump",
                        frame,
                        request.requested_frame,
                        manager,
                        request.origin_x,
                        request.origin_y,
                        snapshot_cursor_x,
                        snapshot_cursor_y,
                        synchronized
                    ));
                    return;
                }
            }
        }
    }
    let snapshot = BattleCursorSpeechSnapshot {
        manager,
        manager_kind,
        cursor_x: snapshot_cursor_x,
        cursor_y: snapshot_cursor_y,
        geo_panel: global_cursor
            .and_then(|(cursor_x, cursor_y)| read_battle_geo_panel_color(base, cursor_x, cursor_y)),
        target_slot,
        target_status: target_status.clone(),
        target_context,
        skill_target,
        throw_grid_code: if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND {
            read_battle_throw_grid_cell(manager, snapshot_cursor_x, snapshot_cursor_y)
        } else {
            None
        },
    };
    let speech_change = {
        let Ok(mut state) = BATTLE_CURSOR_SPEECH_STATE
            .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
            .lock()
        else {
            return;
        };
        update_battle_cursor_speech_state(&mut state, frame, &snapshot)
    };
    let Some((announce_mode, announce_tile, announce_target, announce_status)) = speech_change
    else {
        return;
    };
    let narration = battle_tile_narration(manager_kind);
    let spoken_target_status = format_battle_target_status_for_narration(&target_status, narration);
    let attack_pattern = snapshot
        .skill_target
        .attack_map_id
        .and_then(|pattern_id| battle_attack_map_pattern(base, pattern_id));
    let mode_detail = if announce_mode {
        attack_pattern
            .as_ref()
            .and_then(format_battle_attack_map_shape)
            .unwrap_or_default()
    } else {
        String::new()
    };

    if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND
        && !announce_tile
        && !announce_target
        && announce_status
    {
        let tile_announcement = format_battle_coordinate_followup(
            snapshot_cursor_x,
            snapshot_cursor_y,
            &spoken_target_status,
        );
        let message = format_battle_targeting_announcement(
            manager_kind,
            target_context,
            "",
            &tile_announcement,
            "",
            0,
            None,
            false,
            true,
        );
        if message.is_empty() {
            return;
        }
        let spoken = speak(&message, true);
        log_line(&format!(
            "battle_cursor_status_speak frame={} manager=0x{:X} kind={} cursor=({},{}) raw_target_status={:?} target_status={:?} resolved_targets={:?} speech={} message={:?}",
            frame,
            manager,
            manager_kind,
            snapshot_cursor_x,
            snapshot_cursor_y,
            raw_target_status,
            target_status,
            snapshot.skill_target.resolved_target_slots,
            spoken,
            message
        ));
        return;
    }

    let (units, _) =
        build_battle_unit_probes(base, manager, None, BATTLE_UNIT_PROBE_CACHE_MAX_AGE_FRAMES);
    let item_target = target_context == Some(BattleTargetContext::Item);
    let selected_target =
        battle_resolved_target_index(manager_kind, &units, target_slot, global_cursor);
    let (cursor_x, cursor_y, mut hovered_slots) = if let Some(index) = selected_target {
        let unit = &units[index];
        (unit.tile_x, unit.tile_y, vec![unit.slot])
    } else {
        let Some((cursor_x, cursor_y)) = global_cursor else {
            reset_battle_cursor_transient_speech();
            return;
        };
        (
            cursor_x,
            cursor_y,
            battle_unit_slots_at_tile(&units, cursor_x, cursor_y),
        )
    };
    if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND {
        if let Some(BattleThrowTileStatus::Occupied(slot)) =
            snapshot.throw_grid_code.map(battle_throw_tile_status)
        {
            if units
                .iter()
                .any(|unit| unit.slot == slot && unit.tile_x == cursor_x && unit.tile_y == cursor_y)
            {
                hovered_slots = vec![slot];
            }
        }
    }
    if let Some(slot) = hovered_slots.first() {
        BATTLE_QUERY_SELECTED_SLOT.store(*slot, Ordering::SeqCst);
    }
    let base_panel =
        selected_target.is_none() && battle_cursor_is_base_panel(manager, cursor_x, cursor_y);
    let geo_panel = read_battle_geo_panel_color(base, cursor_x, cursor_y);
    let active_unit =
        read_i32(manager.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)).unwrap_or(-1);
    let active_throw_unit = (manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND && active_unit >= 0)
        .then_some(active_unit as usize)
        .and_then(|slot| units.iter().find(|unit| unit.slot == slot));
    let tower_slots = if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND {
        battle_tower_slots(&units, active_unit)
    } else {
        Vec::new()
    };
    let throw_range = active_throw_unit.and_then(battle_unit_throw_range);
    let throw_distance = active_throw_unit
        .map(|unit| battle_throw_distance(unit.tile_x, unit.tile_y, cursor_x, cursor_y));
    let throw_tile_status = snapshot.throw_grid_code.map(battle_throw_tile_status);
    let throw_status = if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND && announce_tile {
        format_battle_throw_tile_status(snapshot.throw_grid_code, throw_distance, throw_range)
    } else {
        String::new()
    };
    let throw_grid_radius = if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND && announce_mode {
        active_throw_unit
            .and_then(|unit| battle_throw_grid_radius(manager, unit.tile_x, unit.tile_y))
    } else {
        None
    };
    let (tile_height, origin_height) = if narration == BattleTileNarration::Advanced {
        let origin_height = (active_unit >= 0)
            .then_some(active_unit as usize)
            .and_then(|slot| units.iter().find(|unit| unit.slot == slot))
            .map(|unit| unit.tile_height)
            .filter(|height| *height != i16::MIN);
        (
            read_battle_tile_height(base, cursor_x, cursor_y),
            origin_height,
        )
    } else {
        (None, None)
    };
    let mut movement_cost = None;
    let mut movement_range = None;
    let mut movement_surface = None;
    let mut movement_status = None;
    if manager_kind == BATTLE_MOVE_TARGET_MANAGER_KIND && announce_tile {
        movement_cost = read_battle_tile_byte(base, BATTLE_TILE_FLAGS_OFFSET, cursor_x, cursor_y);
        movement_surface =
            read_battle_tile_byte(base, BATTLE_TILE_SURFACE_OFFSET, cursor_x, cursor_y);
        movement_range = battle_movement_range(base, manager, &units, active_unit, announce_mode);
        let current_position = (active_unit >= 0)
            && units.iter().any(|unit| {
                unit.slot == active_unit as usize
                    && unit.tile_x == cursor_x
                    && unit.tile_y == cursor_y
            });
        let occupied = hovered_slots
            .iter()
            .any(|slot| active_unit < 0 || *slot != active_unit as usize);
        movement_status = movement_cost
            .zip(movement_range)
            .zip(movement_surface)
            .and_then(|((cost, movement), surface)| {
                format_battle_movement_accessibility(
                    cost,
                    movement,
                    surface,
                    occupied,
                    current_position,
                    narration,
                    announce_mode,
                )
            });
    }
    let primary_status = if manager_kind == BATTLE_MOVE_TARGET_MANAGER_KIND {
        movement_status.as_deref().unwrap_or("")
    } else if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND {
        throw_status.as_str()
    } else if announce_status {
        spoken_target_status.as_str()
    } else {
        ""
    };
    let area_panels = if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND
        && narration == BattleTileNarration::Advanced
        && announce_tile
    {
        attack_pattern.as_ref().and_then(|pattern| {
            snapshot.skill_target.orientation.and_then(|orientation| {
                format_battle_attack_map_panels(pattern, orientation, cursor_x, cursor_y)
            })
        })
    } else {
        None
    };
    let mut tile_announcement = if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND
        && !item_target
        && (announce_tile || announce_target)
    {
        format_battle_skill_anchor_announcement(
            base,
            manager,
            cursor_x,
            cursor_y,
            &hovered_slots,
            &units,
            base_panel,
            geo_panel,
            tile_height,
            origin_height,
            narration,
            if announce_tile { primary_status } else { "" },
            area_panels.as_deref(),
        )
    } else if announce_tile {
        format_battle_cursor_announcement(
            base,
            manager,
            cursor_x,
            cursor_y,
            &hovered_slots,
            &units,
            base_panel,
            geo_panel,
            tile_height,
            origin_height,
            narration,
            primary_status,
        )
    } else if announce_target {
        let contents = format_battle_cursor_contents_announcement(
            base,
            manager,
            &hovered_slots,
            &units,
            base_panel,
            geo_panel,
            battle_unit_narration_detail(narration),
            true,
        );
        format_battle_coordinate_followup(cursor_x, cursor_y, &contents)
    } else {
        String::new()
    };
    if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND
        && !item_target
        && (announce_tile || announce_target)
    {
        if let Some(target_slots) = snapshot.skill_target.resolved_target_slots.as_deref() {
            let targets = format_battle_skill_resolved_targets(
                manager,
                target_slots,
                &units,
                narration,
                &target_status,
            );
            if !targets.is_empty() {
                if !tile_announcement.is_empty() {
                    tile_announcement.push(' ');
                }
                tile_announcement.push_str(&targets);
            }
        }
    }
    let expected_forecast_targets =
        if manager_kind == BATTLE_ACTION_TARGET_MANAGER_KIND && target_slot >= 0 {
            vec![target_slot as i16]
        } else if manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND {
            snapshot
                .skill_target
                .resolved_target_slots
                .clone()
                .unwrap_or_default()
        } else {
            Vec::new()
        };
    let mut forecast_debug = None;
    if (announce_tile || announce_target) && !expected_forecast_targets.is_empty() {
        let target_scope = if manager_kind == BATTLE_ACTION_TARGET_MANAGER_KIND {
            BattleForecastTargetScope::SelectedActor
        } else {
            BattleForecastTargetScope::ExactResolvedSet
        };
        if let Some((forecast_message, forecast, narrated_targets)) =
            current_battle_forecast_message(
                base,
                frame,
                manager,
                active_unit,
                &expected_forecast_targets,
                target_scope,
                &units,
            )
        {
            if !tile_announcement.is_empty() {
                tile_announcement.push(' ');
            }
            tile_announcement.push_str(&forecast_message);
            forecast_debug = Some((
                forecast.action_id,
                narrated_targets
                    .iter()
                    .map(|target| {
                        (
                            target.slot,
                            target.hit_chance,
                            target.delta,
                            target.resource,
                        )
                    })
                    .collect::<Vec<_>>(),
            ));
        }
    }
    let throw_chain_preview =
        if manager_kind == BATTLE_THROW_TARGET_MANAGER_KIND && (announce_tile || announce_target) {
            format_battle_throw_chain_preview(
                manager,
                throw_tile_status,
                &units,
                active_unit,
                &tower_slots,
            )
        } else {
            None
        };
    if let Some(preview) = throw_chain_preview.as_deref() {
        if !tile_announcement.is_empty() {
            tile_announcement.push(' ');
        }
        tile_announcement.push_str(preview);
    }
    let message = format_battle_targeting_announcement(
        manager_kind,
        target_context,
        &mode_detail,
        &tile_announcement,
        "",
        tower_slots.len(),
        throw_range,
        announce_mode,
        announce_tile || announce_target,
    );
    if message.is_empty() {
        return;
    }
    let hovered_geo_symbols = hovered_slots
        .iter()
        .filter_map(|slot| units.iter().find(|unit| unit.slot == *slot))
        .filter(|unit| unit.geo_symbol)
        .map(|unit| (unit.slot, unit.geo_color, unit.geo_effect_id))
        .collect::<Vec<_>>();
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_cursor_speak frame={} manager=0x{:X} kind={} target_context={:?} narration={:?} cursor=({},{}) target_slot={} raw_target_status={:?} target_status={:?} attack_map_id={:?} orientation={:?} resolved_targets={:?} forecast={:?} base_panel={} geo_panel={:?} hovered={:?} geo_symbols={:?} tile_height={:?} origin_height={:?} movement_cost={:?} movement_range={:?} movement_surface={:?} movement_status={:?} tower={:?} throw_range={:?} throw_grid_radius={:?} throw_distance={:?} throw_grid_code={:?} throw_tile_status={:?} throw_status={:?} throw_chain_preview={:?} announce_mode={} announce_tile={} announce_target={} announce_status={} speech={} message={:?}",
        frame, manager, manager_kind, target_context, narration, cursor_x, cursor_y, target_slot, raw_target_status, target_status, snapshot.skill_target.attack_map_id, snapshot.skill_target.orientation, snapshot.skill_target.resolved_target_slots, forecast_debug, base_panel, geo_panel, hovered_slots, hovered_geo_symbols, tile_height, origin_height, movement_cost, movement_range, movement_surface, movement_status, tower_slots, throw_range, throw_grid_radius, throw_distance, snapshot.throw_grid_code, throw_tile_status, throw_status, throw_chain_preview, announce_mode, announce_tile, announce_target, announce_status, spoken, message
    ));
}

pub(crate) fn battle_unit_cycle_speech_pending(
    kind: BattleUnitCycleKind,
) -> &'static Mutex<Option<BattleUnitCycleSpeechRequest>> {
    match kind {
        BattleUnitCycleKind::Ally => {
            BATTLE_UNIT_CYCLE_SPEECH_PENDING.get_or_init(|| Mutex::new(None))
        }
        BattleUnitCycleKind::Enemy => {
            BATTLE_ENEMY_UNIT_CYCLE_SPEECH_PENDING.get_or_init(|| Mutex::new(None))
        }
    }
}

pub(crate) fn reset_battle_unit_cycle_speech(kind: BattleUnitCycleKind) {
    if let Ok(mut pending) = battle_unit_cycle_speech_pending(kind).lock() {
        *pending = None;
    }
}

pub(crate) fn battle_unit_cycle_speech_is_pending() -> bool {
    [BattleUnitCycleKind::Ally, BattleUnitCycleKind::Enemy]
        .into_iter()
        .any(|kind| {
            battle_unit_cycle_speech_pending(kind)
                .lock()
                .ok()
                .is_some_and(|pending| pending.is_some())
        })
}

pub(crate) unsafe fn arm_battle_unit_cycle_speech(frame: u64, kind: BattleUnitCycleKind) {
    let Ok(base) = module_base() else {
        reset_battle_unit_cycle_speech(kind);
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000
        || read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET))
            != Some(BATTLE_FREE_MAP_MANAGER_KIND)
    {
        reset_battle_unit_cycle_speech(kind);
        return;
    }
    let Some(current_cursor) = read_battle_cursor_tile(base) else {
        reset_battle_unit_cycle_speech(kind);
        return;
    };

    reset_battle_map_direction_speech();
    reset_battle_unit_cycle_speech(kind.opposite());
    let (origin_x, origin_y) =
        battle_free_map_cursor_speech_baseline(manager).unwrap_or(current_cursor);
    let candidate = BattleUnitCycleSpeechRequest {
        manager,
        origin_x,
        origin_y,
        origin_active_unit: read_i32(manager.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET))
            .unwrap_or(-1),
        origin_previous_unit: read_i32(manager.saturating_add(BATTLE_PREVIOUS_UNIT_INDEX_OFFSET))
            .unwrap_or(-1),
        requested_frame: frame,
        latest_requested_frame: frame,
        expires_frame: frame.saturating_add(BATTLE_UNIT_CYCLE_SPEECH_TIMEOUT_FRAMES),
        press_count: 1,
        candidate: None,
    };
    if let Ok(mut pending) = battle_unit_cycle_speech_pending(kind).lock() {
        let request = coalesce_battle_unit_cycle_request(*pending, candidate);
        *pending = Some(request);
        log_line(&format!(
            "battle_unit_cycle_speech armed frame={} key={} kind={} first_frame={} manager=0x{:X} origin=({},{}) origin_active_unit={} origin_previous_unit={} presses={} resolve_after={} expires={}",
            frame,
            kind.key_label(),
            kind.label(),
            request.requested_frame,
            manager,
            request.origin_x,
            request.origin_y,
            request.origin_active_unit,
            request.origin_previous_unit,
            request.press_count,
            request
                .latest_requested_frame
                .saturating_add(BATTLE_UNIT_CYCLE_SPEECH_SETTLE_FRAMES),
            request.expires_frame
        ));
    }
}

pub(crate) fn coalesce_battle_unit_cycle_request(
    existing: Option<BattleUnitCycleSpeechRequest>,
    candidate: BattleUnitCycleSpeechRequest,
) -> BattleUnitCycleSpeechRequest {
    let Some(mut existing) = existing.filter(|existing| {
        existing.manager == candidate.manager && candidate.requested_frame <= existing.expires_frame
    }) else {
        return candidate;
    };
    existing.latest_requested_frame = candidate.requested_frame;
    existing.expires_frame = candidate.expires_frame;
    existing.press_count = existing.press_count.saturating_add(1);
    existing.origin_x = candidate.origin_x;
    existing.origin_y = candidate.origin_y;
    existing.origin_active_unit = candidate.origin_active_unit;
    existing.origin_previous_unit = candidate.origin_previous_unit;
    existing.candidate = None;
    existing
}

pub(crate) fn battle_unit_cycle_roster(
    units: &[BattleUnitProbe],
    kind: BattleUnitCycleKind,
) -> Vec<BattleUnitProbe> {
    units
        .iter()
        .filter(|unit| unit.faction == kind.faction() && unit.current_hp > 0)
        .cloned()
        .collect()
}

pub(crate) fn battle_unit_cycle_index(
    units: &[BattleUnitProbe],
    selected_slot: i32,
) -> Option<usize> {
    (selected_slot >= 0)
        .then_some(selected_slot as usize)
        .and_then(|slot| units.iter().position(|unit| unit.slot == slot))
}

pub(crate) fn battle_unit_cycle_semantic_slot(
    kind: BattleUnitCycleKind,
    active_unit: i32,
    previous_unit: i32,
) -> i32 {
    match kind {
        BattleUnitCycleKind::Ally => active_unit,
        BattleUnitCycleKind::Enemy => previous_unit,
    }
}

pub(crate) fn battle_unit_cycle_selection_at_cursor(
    units: &[BattleUnitProbe],
    kind: BattleUnitCycleKind,
    active_unit: i32,
    previous_unit: i32,
    cursor_world_x_bits: u32,
    cursor_world_y_bits: u32,
    base_panel: bool,
) -> Option<BattleUnitCycleSelection> {
    let semantic_slot = battle_unit_cycle_semantic_slot(kind, active_unit, previous_unit);
    if let Some(unit) = (semantic_slot >= 0)
        .then_some(semantic_slot as usize)
        .and_then(|slot| units.iter().find(|unit| unit.slot == slot))
        .filter(|unit| {
            unit.world_bits[0] == cursor_world_x_bits && unit.world_bits[2] == cursor_world_y_bits
        })
    {
        return Some(BattleUnitCycleSelection::Unit(unit.slot));
    }
    (kind.includes_base_panel() && base_panel).then_some(BattleUnitCycleSelection::BasePanel)
}

pub(crate) fn same_battle_unit_cycle_destination(
    left: &BattleUnitCycleCandidate,
    right: &BattleUnitCycleCandidate,
) -> bool {
    left.selection == right.selection
        && left.cursor_x == right.cursor_x
        && left.cursor_y == right.cursor_y
        && left.cursor_world_x_bits == right.cursor_world_x_bits
        && left.cursor_world_y_bits == right.cursor_world_y_bits
}

pub(crate) fn observe_battle_unit_cycle_candidate(
    request: &mut BattleUnitCycleSpeechRequest,
    observed: Option<BattleUnitCycleCandidate>,
    frame: u64,
) -> Option<BattleUnitCycleCandidate> {
    let Some(mut observed) = observed else {
        request.candidate = None;
        return None;
    };
    if let Some(previous) = request
        .candidate
        .filter(|previous| same_battle_unit_cycle_destination(previous, &observed))
    {
        observed.first_observed_frame = previous.first_observed_frame;
    } else {
        observed.first_observed_frame = frame;
    }
    request.candidate = Some(observed);
    Some(observed)
}

pub(crate) fn battle_unit_cycle_candidate_changed(
    request: &BattleUnitCycleSpeechRequest,
    kind: BattleUnitCycleKind,
    candidate: &BattleUnitCycleCandidate,
) -> bool {
    if candidate.cursor_x != request.origin_x || candidate.cursor_y != request.origin_y {
        return true;
    }
    match candidate.selection {
        BattleUnitCycleSelection::Unit(slot) => {
            battle_unit_cycle_semantic_slot(
                kind,
                request.origin_active_unit,
                request.origin_previous_unit,
            ) != slot as i32
        }
        BattleUnitCycleSelection::BasePanel => false,
    }
}

pub(crate) fn battle_unit_cycle_candidate_ready(
    request: &BattleUnitCycleSpeechRequest,
    kind: BattleUnitCycleKind,
    candidate: &BattleUnitCycleCandidate,
    frame: u64,
    allow_unchanged: bool,
) -> bool {
    frame.saturating_sub(candidate.first_observed_frame) >= BATTLE_UNIT_CYCLE_SPEECH_SETTLE_FRAMES
        && (allow_unchanged || battle_unit_cycle_candidate_changed(request, kind, candidate))
}

pub(crate) fn battle_unit_cycle_ready_to_resolve(
    request: &BattleUnitCycleSpeechRequest,
    frame: u64,
) -> bool {
    frame.saturating_sub(request.latest_requested_frame) >= BATTLE_UNIT_CYCLE_SPEECH_SETTLE_FRAMES
}

pub(crate) unsafe fn poll_battle_unit_cycle_speech(frame: u64, kind: BattleUnitCycleKind) {
    let request = {
        let Ok(pending) = battle_unit_cycle_speech_pending(kind).lock() else {
            return;
        };
        *pending
    };
    let Some(request) = request else {
        return;
    };
    if !battle_unit_cycle_ready_to_resolve(&request, frame) {
        return;
    }

    let Ok(base) = module_base() else {
        reset_battle_unit_cycle_speech(kind);
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    let manager_kind = if manager >= 0x10000 {
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN)
    } else {
        i32::MIN
    };
    if manager != request.manager || manager_kind != BATTLE_FREE_MAP_MANAGER_KIND {
        reset_battle_unit_cycle_speech(kind);
        return;
    }
    let Some((cursor_x, cursor_y)) = read_battle_cursor_tile(base) else {
        if frame >= request.expires_frame {
            reset_battle_unit_cycle_speech(kind);
        }
        return;
    };
    let Some((cursor_world_x_bits, cursor_world_y_bits)) = read_battle_cursor_world_bits(base)
    else {
        if frame >= request.expires_frame {
            reset_battle_unit_cycle_speech(kind);
        }
        return;
    };
    let active_unit =
        read_i32(manager.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)).unwrap_or(-1);
    let previous_unit =
        read_i32(manager.saturating_add(BATTLE_PREVIOUS_UNIT_INDEX_OFFSET)).unwrap_or(-1);
    let (all_units, hovered_slots) =
        build_battle_unit_probes(base, manager, Some((cursor_x, cursor_y)), 0);
    let units = battle_unit_cycle_roster(&all_units, kind);
    let base_panel = battle_cursor_is_base_panel(manager, cursor_x, cursor_y);
    let observed_selection = battle_unit_cycle_selection_at_cursor(
        &units,
        kind,
        active_unit,
        previous_unit,
        cursor_world_x_bits,
        cursor_world_y_bits,
        base_panel,
    );
    let observed = observed_selection.map(|selection| BattleUnitCycleCandidate {
        selection,
        cursor_x,
        cursor_y,
        cursor_world_x_bits,
        cursor_world_y_bits,
        first_observed_frame: frame,
    });
    let allow_unchanged = match kind {
        BattleUnitCycleKind::Enemy => units.len() == 1,
        BattleUnitCycleKind::Ally => units.is_empty() && base_panel,
    };
    let resolved = {
        let Ok(mut pending) = battle_unit_cycle_speech_pending(kind).lock() else {
            return;
        };
        let Some(live_request) = pending.as_mut() else {
            return;
        };
        if live_request.manager != request.manager
            || live_request.requested_frame != request.requested_frame
            || live_request.latest_requested_frame != request.latest_requested_frame
        {
            return;
        }
        let candidate = observe_battle_unit_cycle_candidate(live_request, observed, frame);
        let ready = candidate.as_ref().is_some_and(|candidate| {
            battle_unit_cycle_candidate_ready(live_request, kind, candidate, frame, allow_unchanged)
        });
        if !ready && frame < live_request.expires_frame {
            return;
        }
        let resolved = ready.then_some(candidate).flatten();
        *pending = None;
        resolved
    };

    sync_battle_free_map_cursor_speech(base, manager, cursor_x, cursor_y);
    if let Some(BattleUnitCycleCandidate {
        selection: BattleUnitCycleSelection::Unit(slot),
        first_observed_frame,
        ..
    }) = resolved
    {
        let Some(index) = battle_unit_cycle_index(&units, slot as i32) else {
            return;
        };
        let unit = &units[index];
        BATTLE_QUERY_SELECTED_SLOT.store(unit.slot, Ordering::SeqCst);
        let (name, class_name) = battle_unit_identity(manager, unit);
        let geo_effect_name = current_battle_geo_symbol_effect_name(unit);
        let message = format!(
            "Selected {}",
            format_battle_unit_description(
                unit,
                &name,
                class_name.as_deref(),
                geo_effect_name.as_deref(),
                index + 1,
                units.len(),
                kind == BattleUnitCycleKind::Ally
                    && active_unit >= 0
                    && active_unit as usize == unit.slot,
                false,
            )
        );
        let spoken = speak(&message, true);
        let semantic_source = match kind {
            BattleUnitCycleKind::Ally => "manager_active_unit",
            BattleUnitCycleKind::Enemy => "manager_previous_unit",
        };
        log_line(&format!(
            "battle_unit_cycle_speak frame={} key={} kind={} first_requested_frame={} latest_requested_frame={} presses={} manager=0x{:X} cursor=({},{}) cursor_world=(0x{:08X},0x{:08X}) slot={} source={} candidate_first_frame={} active_unit={} previous_unit={} speech={} message={:?}",
            frame,
            kind.key_label(),
            kind.label(),
            request.requested_frame,
            request.latest_requested_frame,
            request.press_count,
            manager,
            cursor_x,
            cursor_y,
            cursor_world_x_bits,
            cursor_world_y_bits,
            unit.slot,
            semantic_source,
            first_observed_frame,
            active_unit,
            previous_unit,
            spoken,
            message
        ));
        return;
    }

    let narration = battle_tile_narration(BATTLE_FREE_MAP_MANAGER_KIND);
    let (tile_height, origin_height) = if narration == BattleTileNarration::Advanced {
        let origin_height = (active_unit >= 0)
            .then_some(active_unit as usize)
            .and_then(|slot| all_units.iter().find(|unit| unit.slot == slot))
            .map(|unit| unit.tile_height)
            .filter(|height| *height != i16::MIN);
        (
            read_battle_tile_height(base, cursor_x, cursor_y),
            origin_height,
        )
    } else {
        (None, None)
    };
    let tile_message = format_battle_cursor_announcement(
        base,
        manager,
        cursor_x,
        cursor_y,
        &hovered_slots,
        &all_units,
        base_panel,
        read_battle_geo_panel_color(base, cursor_x, cursor_y),
        tile_height,
        origin_height,
        narration,
        "",
    );
    let prefix = match resolved.map(|candidate| candidate.selection) {
        Some(BattleUnitCycleSelection::BasePanel) => "Selected",
        Some(BattleUnitCycleSelection::Unit(_)) => "Cycle target unavailable",
        None if units.is_empty() => match kind {
            BattleUnitCycleKind::Ally => "No living ally target",
            BattleUnitCycleKind::Enemy => "No living enemy target",
        },
        None => "Cycle target unavailable",
    };
    let message = format!("{}. {}", prefix, tile_message);
    let spoken = speak(&message, true);
    let source = if resolved.is_some() {
        "settled_base_panel"
    } else {
        "timeout_no_consistent_destination"
    };
    log_line(&format!(
        "battle_unit_cycle_speak frame={} key={} kind={} first_requested_frame={} latest_requested_frame={} presses={} manager=0x{:X} cursor=({},{}) cursor_world=(0x{:08X},0x{:08X}) slot=none source={} active_unit={} previous_unit={} speech={} message={:?}",
        frame,
        kind.key_label(),
        kind.label(),
        request.requested_frame,
        request.latest_requested_frame,
        request.press_count,
        manager,
        cursor_x,
        cursor_y,
        cursor_world_x_bits,
        cursor_world_y_bits,
        source,
        active_unit,
        previous_unit,
        spoken,
        message
    ));
}

pub(crate) fn format_battle_cursor_unit_description(
    unit: &BattleUnitProbe,
    name: &str,
    class_name: Option<&str>,
    geo_effect_name: Option<&str>,
    detail: BattleUnitNarrationDetail,
) -> String {
    let mut message = format!("{} {}", battle_faction_label(unit.faction), name);
    if let Some(effect_name) = geo_effect_name {
        message.push_str(&format!(", effect {}", effect_name));
    }
    if detail == BattleUnitNarrationDetail::Full && !unit.geo_symbol {
        if let Some(class_name) = class_name {
            message.push_str(&format!(", {}", class_name));
        }
        if unit.level >= 0 {
            message.push_str(&format!(", level {}", unit.level));
        }
    }
    if !unit.geo_symbol && detail != BattleUnitNarrationDetail::Target {
        message.push_str(&format!(
            ", facing {}",
            battle_facing_direction_label(battle_facing_orientation(unit.facing_angle))
        ));
    }
    if detail != BattleUnitNarrationDetail::Concise && unit.current_hp >= 0 && unit.max_hp >= 0 {
        message.push_str(&format!(", HP {} of {}", unit.current_hp, unit.max_hp));
    }
    if detail == BattleUnitNarrationDetail::Full
        && !unit.geo_symbol
        && unit.current_sp >= 0
        && unit.max_sp >= 0
    {
        message.push_str(&format!(", SP {} of {}", unit.current_sp, unit.max_sp));
    }
    if detail == BattleUnitNarrationDetail::Full && !unit.geo_symbol && unit.faction <= 1 {
        if let Some(revenge) = format_battle_revenge_gauge(unit.revenge_gauge) {
            message.push_str(&format!(", {}", revenge));
        }
    }
    message.push('.');
    message
}

pub(crate) unsafe fn format_battle_cursor_announcement(
    base: usize,
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
    hovered_slots: &[usize],
    units: &[BattleUnitProbe],
    base_panel: bool,
    geo_panel: Option<BattleGeoColor>,
    tile_height: Option<i16>,
    origin_height: Option<i16>,
    narration: BattleTileNarration,
    primary_status: &str,
) -> String {
    let mut message = format!("Tile {}, {}.", cursor_x, cursor_y);
    let status = primary_status.trim();
    if !status.is_empty() {
        message.push(' ');
        message.push_str(status);
        if !status.ends_with('.') && !status.ends_with('!') && !status.ends_with('?') {
            message.push('.');
        }
    }
    if narration == BattleTileNarration::Advanced {
        if let Some(elevation) = format_battle_elevation(tile_height, origin_height) {
            message.push(' ');
            message.push_str(&elevation);
        }
    }
    let unit_detail = battle_unit_narration_detail(narration);
    let include_empty = narration == BattleTileNarration::Advanced || status.is_empty();
    let contents = format_battle_cursor_contents_announcement(
        base,
        manager,
        hovered_slots,
        units,
        base_panel,
        geo_panel,
        unit_detail,
        include_empty,
    );
    if !contents.is_empty() {
        message.push(' ');
        message.push_str(&contents);
    }
    message
}

pub(crate) unsafe fn format_battle_cursor_contents_announcement(
    base: usize,
    manager: usize,
    hovered_slots: &[usize],
    units: &[BattleUnitProbe],
    base_panel: bool,
    geo_panel: Option<BattleGeoColor>,
    detail: BattleUnitNarrationDetail,
    include_empty: bool,
) -> String {
    let mut message = String::new();
    let hovered = hovered_slots
        .iter()
        .filter_map(|slot| units.iter().find(|unit| unit.slot == *slot))
        .collect::<Vec<_>>();
    if hovered.is_empty() {
        if !base_panel && include_empty {
            if !message.is_empty() {
                message.push(' ');
            }
            message.push_str("Empty.");
        }
    } else {
        for unit in hovered {
            let (name, class_name) = battle_unit_identity(manager, unit);
            let geo_effect_name = unit
                .geo_symbol
                .then(|| battle_geo_effect_name(base, unit.geo_effect_id))
                .flatten();
            if !message.is_empty() {
                message.push(' ');
            }
            message.push_str(&format_battle_cursor_unit_description(
                unit,
                &name,
                class_name.as_deref(),
                geo_effect_name.as_deref(),
                detail,
            ));
        }
    }
    if base_panel {
        if !message.is_empty() {
            message.push(' ');
        }
        message.push_str("Base Panel.");
    }
    if let Some(color) = geo_panel {
        if !message.is_empty() {
            message.push(' ');
        }
        let effects = battle_geo_panel_effect_names(base, units, color);
        message.push_str(&format_battle_geo_panel_description(color, &effects));
    }
    message
}

pub(crate) fn install_battle_cursor_update_hook() -> Result<(), String> {
    if BATTLE_CURSOR_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + BATTLE_CURSOR_UPDATE_OFFSET) as *mut u8;
        let actual = read_byte_block::<BATTLE_CURSOR_UPDATE_PATCH_LEN>(target as usize)
            .ok_or_else(|| "battle cursor update prologue is unreadable".to_string())?;
        if actual != BATTLE_CURSOR_UPDATE_PROLOGUE {
            return Err(format!(
                "battle cursor update prologue did not match: {}",
                format_hex_bytes(&actual)
            ));
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_battle_cursor_update as *mut c_void,
            BATTLE_CURSOR_UPDATE_PATCH_LEN,
        )?;
        BATTLE_CURSOR_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        BATTLE_CURSOR_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "battle cursor update hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_battle_cursor_update(root: usize) {
    let call = BATTLE_CURSOR_UPDATE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = BATTLE_CURSOR_UPDATE_TRAMPOLINE.load(Ordering::SeqCst);
    let suppress = battle_footprint_explorer_suppresses_game_input();
    if original != 0 && !suppress {
        let original_fn: BattleCursorUpdateFn = std::mem::transmute(original);
        original_fn(root);
    } else if suppress {
        let suppressed = BATTLE_CURSOR_UPDATE_SUPPRESSED_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
        if suppressed <= 3 {
            log_line(&format!(
                "battle_cursor_update suppressed call={} frame={} root=0x{:X}",
                suppressed,
                PRESENT_FRAMES.load(Ordering::SeqCst),
                root
            ));
        }
    }
    let previous = BATTLE_CURSOR_ROOT.swap(root, Ordering::SeqCst);
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    BATTLE_CURSOR_LAST_FRAME.store(frame.max(1), Ordering::SeqCst);
    if root >= 0x10000 {
        let cursor_x = ptr::read_unaligned(root as *const i16);
        let cursor_y = ptr::read_unaligned(root.saturating_add(2) as *const i16);
        let packed = ((cursor_x as u16 as u64) << 16) | cursor_y as u16 as u64;
        let previous_tile = BATTLE_CURSOR_HOOK_TILE_PACKED.swap(packed, Ordering::SeqCst);
        if previous_tile != packed {
            log_line(&format!(
                "battle_cursor_native frame={} root=0x{:X} cursor=({},{})",
                frame, root, cursor_x, cursor_y
            ));
        }
    }
    if call <= 3 || previous != root {
        log_line(&format!(
            "battle_cursor_update captured call={} frame={} root=0x{:X}",
            call, frame, root
        ));
    }
}
