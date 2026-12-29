//! Z and X in battle: go through allies or enemies, nearest first.
//!
//! On the open map and while moving, the game asks for the next unit itself,
//! and that question is answered here. While choosing a target it ignores
//! these keys, so they are handled from the key press. A normal attack has no
//! cursor; its selected target is switched instead.

use super::*;

const CURSOR_OBJECT_OFFSET: usize = 0x01E2_CD60;
const CURSOR_MOVE_OFFSET: usize = 0x2E_61F0;
const CURSOR_MOVE_PROLOGUE: [u8; 20] = [
    0x33, 0xC0, 0x48, 0xC7, 0x41, 0x58, 0x00, 0x00, 0x80, 0x3F, 0x89, 0x81, 0xD4, 0x00, 0x00, 0x00,
    0x0F, 0x28, 0xE1, 0xF3,
];
const GROUND_HEIGHT_OFFSET: usize = 0x1C_F4D0;
const GROUND_HEIGHT_PROLOGUE: [u8; 20] = [
    0x48, 0x83, 0xEC, 0x58, 0x0F, 0x29, 0x74, 0x24, 0x40, 0x41, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x0F,
    0x29, 0x7C, 0x24, 0x30,
];
const NEXT_UNIT_OFFSET: usize = 0x4D_1970;
const NEXT_UNIT_PATCH_LEN: usize = 15;
const NEXT_UNIT_PROLOGUE: [u8; NEXT_UNIT_PATCH_LEN] = [
    0x44, 0x89, 0x44, 0x24, 0x18, 0x89, 0x54, 0x24, 0x10, 0x53, 0x55, 0x56, 0x57, 0x41, 0x54,
];
const ATTACK_INPUT_OFFSET: usize = 0x62_7090;
const ATTACK_INPUT_PATCH_LEN: usize = 14;
const ATTACK_INPUT_PROLOGUE: [u8; ATTACK_INPUT_PATCH_LEN] = [
    0x4C, 0x8B, 0xDC, 0x49, 0x89, 0x5B, 0x20, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55,
];
const ATTACK_CONTROLLER_PHASE_OFFSET: usize = 0x18;
const ATTACK_CONTROLLER_MANAGER_OFFSET: usize = 0x108;
const ATTACK_CONTROLLER_ROW_OFFSET: usize = 0xBE38;
const ATTACK_CONTROLLER_SCROLL_OFFSET: usize = 0xBE3C;
const ATTACK_TARGETS_OFFSET: usize = 0x74C;
const ATTACK_TARGET_COUNT_OFFSET: usize = 0x94C;
const ATTACK_SELECTED_INDEX_OFFSET: usize = 0xA_FE7C;
const ATTACK_TARGET_CAPACITY: i32 = 256;
const ATTACK_VISIBLE_ROWS: i32 = 7;
const SKILL_CASTING_RANGE_OFFSET: usize = 0x9018;

/// One frame, so that no tile in between is read out.
const CURSOR_MOVE_FRAMES: f32 = 1.0;
/// How long the cursor or target may take before the unit is read without it.
const ARRIVAL_TIMEOUT_FRAMES: u64 = 12;
/// One press can arrive both from the game and from the keyboard.
const SAME_PRESS_FRAMES: u64 = 4;

type CursorMoveFn = unsafe extern "system" fn(usize, f32, f32, f32, f32);
type GroundHeightFn = unsafe extern "system" fn(f32, f32) -> f32;
type NextUnitFn = unsafe extern "system" fn(i32, i32, i32) -> i32;
type AttackInputFn = unsafe extern "system" fn(usize);

static NEXT_UNIT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static ATTACK_INPUT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
/// The unit a normal attack should switch to, or -1.
static ATTACK_TARGET_REQUEST: AtomicI32 = AtomicI32::new(-1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetCycleMode {
    /// The open map: the cursor jumps and the unit is read at once.
    FreeMap,
    /// The cursor jumps and the usual tile narration reads it.
    MoveCursor,
    /// A normal attack: its target is switched.
    SelectTarget,
    /// Nothing can be moved, so the unit is only read.
    ReadOnly,
}

impl TargetCycleMode {
    fn moves_cursor(self) -> bool {
        matches!(self, Self::FreeMap | Self::MoveCursor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CycleStopId {
    Unit(usize),
    Panel(i32, i32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CycleStop {
    pub(crate) id: CycleStopId,
    pub(crate) tile: (i32, i32),
    pub(crate) world: (f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CyclePlace {
    Cursor((i32, i32)),
    Target(i32),
}

/// Where the last press went, so that the next one can carry on from there.
#[derive(Clone, Copy, Debug)]
struct LastStop {
    manager: usize,
    manager_kind: i32,
    cycle: BattleUnitCycleKind,
    id: CycleStopId,
    anchor: (i32, i32),
    place: Option<CyclePlace>,
    frame: u64,
}

#[derive(Clone, Copy, Debug)]
struct HandledPress {
    cycle: BattleUnitCycleKind,
    from_game: bool,
    frame: u64,
}

#[derive(Default)]
struct TargetCycleState {
    last: Option<LastStop>,
    handled: Option<HandledPress>,
    arriving: bool,
}

static TARGET_CYCLE_STATE: OnceLock<Mutex<TargetCycleState>> = OnceLock::new();

fn target_cycle_state() -> &'static Mutex<TargetCycleState> {
    TARGET_CYCLE_STATE.get_or_init(|| Mutex::new(TargetCycleState::default()))
}

pub(crate) fn target_cycle_mode(
    manager_kind: i32,
    skill_casting_range: Option<i32>,
) -> Option<TargetCycleMode> {
    match manager_kind {
        BATTLE_FREE_MAP_MANAGER_KIND => Some(TargetCycleMode::FreeMap),
        BATTLE_MOVE_TARGET_MANAGER_KIND
        | BATTLE_LIFT_TARGET_MANAGER_KIND
        | BATTLE_THROW_TARGET_MANAGER_KIND => Some(TargetCycleMode::MoveCursor),
        BATTLE_ACTION_TARGET_MANAGER_KIND => Some(TargetCycleMode::SelectTarget),
        // Without a casting range, directions turn the caster and the cursor
        // has to stay on them.
        BATTLE_SKILL_TARGET_MANAGER_KIND if skill_casting_range.is_some_and(|range| range > 0) => {
            Some(TargetCycleMode::MoveCursor)
        }
        BATTLE_SKILL_TARGET_MANAGER_KIND => Some(TargetCycleMode::ReadOnly),
        _ => None,
    }
}

/// Units and Base Panels to stop at, nearest to `anchor` first. Where the
/// cursor jumps, a tile counts once. In a normal attack, units that can be
/// attacked come before those that can't.
pub(crate) fn target_cycle_stops(
    units: &[BattleUnitProbe],
    panels: &[(f32, f32)],
    cycle: BattleUnitCycleKind,
    mode: TargetCycleMode,
    anchor: (i32, i32),
    attackable: &[i32],
) -> Vec<CycleStop> {
    let can_attack = |slot: usize| attackable.contains(&(slot as i32));
    let mut stops = battle_unit_cycle_roster(units, cycle)
        .iter()
        .filter(|unit| {
            mode == TargetCycleMode::ReadOnly
                || (mode == TargetCycleMode::SelectTarget && can_attack(unit.slot))
                || !battle_unit_is_carried(units, unit)
        })
        .map(|unit| CycleStop {
            id: CycleStopId::Unit(unit.slot),
            tile: (unit.tile_x, unit.tile_y),
            world: (
                f32::from_bits(unit.world_bits[0]),
                f32::from_bits(unit.world_bits[2]),
            ),
        })
        .collect::<Vec<_>>();
    if mode.moves_cursor() {
        stops.extend(panels.iter().map(|&(x, y)| {
            let tile = battle_world_tile(x, y);
            CycleStop {
                id: CycleStopId::Panel(tile.0, tile.1),
                tile,
                world: (x, y),
            }
        }));
        let mut tiles = Vec::new();
        stops.retain(|stop| {
            let first = !tiles.contains(&stop.tile);
            tiles.push(stop.tile);
            first
        });
    }
    // The sort keeps the game's order between units that are equally far.
    stops.sort_by_key(|stop| {
        let distance = stop.tile.0.abs_diff(anchor.0) + stop.tile.1.abs_diff(anchor.1);
        let out_of_reach = mode == TargetCycleMode::SelectTarget
            && !matches!(stop.id, CycleStopId::Unit(slot) if can_attack(slot));
        (out_of_reach, distance)
    });
    stops
}

/// The stop after `current`, or the nearest if there is no current one.
pub(crate) fn next_target_cycle_index(
    stops: &[CycleStop],
    current: Option<CycleStopId>,
) -> Option<usize> {
    if stops.is_empty() {
        return None;
    }
    let current = current.and_then(|id| stops.iter().position(|stop| stop.id == id));
    Some(current.map_or(0, |index| (index + 1) % stops.len()))
}

/// Row and scroll position that select an entry of the attack target list,
/// scrolling no further than needed.
pub(crate) fn attack_target_row(index: i32, count: i32, scroll: i32) -> (i32, i32) {
    let last_scroll = (count - ATTACK_VISIBLE_ROWS).max(0);
    let scroll = scroll
        .clamp(index - (ATTACK_VISIBLE_ROWS - 1), index)
        .clamp(0, last_scroll);
    (index - scroll, scroll)
}

unsafe fn attack_targets(manager: usize) -> Vec<i32> {
    let Some(count) = read_i32(manager.saturating_add(ATTACK_TARGET_COUNT_OFFSET))
        .filter(|count| (1..=ATTACK_TARGET_CAPACITY).contains(count))
    else {
        return Vec::new();
    };
    (0..count as usize)
        .map_while(|index| read_i16(manager + ATTACK_TARGETS_OFFSET + index * 2))
        .map(i32::from)
        .collect()
}

/// The entry of the attack target list the game has selected, if it is one.
pub(crate) fn attack_target_choice(targets: &[i32], selected: Option<i32>) -> Option<(usize, i32)> {
    let index = usize::try_from(selected?).ok()?;
    targets.get(index).map(|slot| (index, *slot))
}

unsafe fn attack_target_selection(manager: usize) -> Option<(usize, i32)> {
    attack_target_choice(
        &attack_targets(manager),
        read_i32(manager + BATTLE_UI_ROOT_OFFSET + ATTACK_SELECTED_INDEX_OFFSET),
    )
}

/// The unit slot a normal attack is aimed at, or -1.
pub(crate) unsafe fn selected_attack_target(manager: usize) -> i32 {
    attack_target_selection(manager).map_or(-1, |(_, slot)| slot)
}

/// "2 of 3." when a normal attack has more than one possible target.
pub(crate) unsafe fn attack_target_position(manager: usize) -> Option<String> {
    let count = attack_targets(manager).len();
    let (index, _) = attack_target_selection(manager)?;
    (count > 1).then(|| format!("{} of {}.", index + 1, count))
}

unsafe fn base_panels(
    base: usize,
    manager_kind: i32,
    cycle: BattleUnitCycleKind,
) -> Vec<(f32, f32)> {
    if !matches!(
        manager_kind,
        BATTLE_FREE_MAP_MANAGER_KIND
            | BATTLE_MOVE_TARGET_MANAGER_KIND
            | BATTLE_THROW_TARGET_MANAGER_KIND
    ) {
        return Vec::new();
    }
    battle_panels(base)
        .into_iter()
        .filter(|(panel, _)| {
            (*panel == BattlePanel::EnemyBase) == (cycle == BattleUnitCycleKind::Enemy)
        })
        .map(|(_, position)| position)
        .collect()
}

unsafe fn move_battle_cursor(base: usize, stop: &CycleStop) -> bool {
    let cursor_move = base + CURSOR_MOVE_OFFSET;
    let ground_height = base + GROUND_HEIGHT_OFFSET;
    if read_byte_block::<20>(cursor_move) != Some(CURSOR_MOVE_PROLOGUE)
        || read_byte_block::<20>(ground_height) != Some(GROUND_HEIGHT_PROLOGUE)
    {
        return false;
    }
    let (x, y) = (stop.world.0.round(), stop.world.1.round());
    if !x.is_finite() || !y.is_finite() {
        return false;
    }
    let ground_height: GroundHeightFn = std::mem::transmute(ground_height);
    let height = ground_height(x, y).trunc();
    if !height.is_finite() {
        return false;
    }
    let cursor_move: CursorMoveFn = std::mem::transmute(cursor_move);
    cursor_move(
        base + CURSOR_OBJECT_OFFSET,
        x,
        height,
        y,
        CURSOR_MOVE_FRAMES,
    );
    true
}

/// `note` goes before the count, which always comes last.
unsafe fn speak_target_cycle_stop(
    manager: usize,
    units: &[BattleUnitProbe],
    stops: &[CycleStop],
    index: usize,
    note: &str,
) -> String {
    let stop = &stops[index];
    let ordinal = (index + 1, stops.len());
    let unit = match stop.id {
        CycleStopId::Unit(slot) => units.iter().find(|unit| unit.slot == slot),
        CycleStopId::Panel(..) => None,
    };
    let message = if let Some(unit) = unit {
        BATTLE_QUERY_SELECTED_SLOT.store(unit.slot, Ordering::SeqCst);
        CURSOR_IS_ON_EMPTY_TILE.store(false, Ordering::SeqCst);
        let (name, class_name) = battle_unit_identity(manager, unit);
        let geo_effect_name = current_battle_geo_symbol_effect_name(unit);
        let active_unit =
            read_i32(manager.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)).unwrap_or(-1);
        let mut message = format_battle_unit_description(
            unit,
            &name,
            class_name.as_deref(),
            geo_effect_name.as_deref(),
            unit.faction == 0 && usize::try_from(active_unit) == Ok(unit.slot),
            false,
        );
        message.push_str(note);
        append_battle_unit_surroundings(&mut message, unit, units, ordinal);
        message
    } else {
        let panel = module_base()
            .ok()
            .and_then(|base| battle_panel_at(base, stop.tile))
            .unwrap_or(BattlePanel::Base);
        format!(
            "{}. Tile {}, {}.{note} {} of {}.",
            panel.label(),
            stop.tile.0,
            stop.tile.1,
            ordinal.0,
            ordinal.1
        )
    };
    speak(&message, true);
    message
}

/// The battle manager, its mode, and what Z and X do in it.
unsafe fn current_target_cycle(base: usize) -> Option<(usize, i32, TargetCycleMode)> {
    if !battle_is_running(base) {
        return None;
    }
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET))
        .filter(|manager| *manager >= 0x10000)?;
    let manager_kind = read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET))?;
    let range = read_i32(manager.saturating_add(SKILL_CASTING_RANGE_OFFSET));
    Some((
        manager,
        manager_kind,
        target_cycle_mode(manager_kind, range)?,
    ))
}

unsafe fn current_place(base: usize, manager: usize, mode: TargetCycleMode) -> Option<CyclePlace> {
    if mode == TargetCycleMode::SelectTarget {
        Some(CyclePlace::Target(selected_attack_target(manager)))
    } else {
        read_battle_cursor_tile(base).map(CyclePlace::Cursor)
    }
}

/// Answers a Z or X press from the keyboard, where the game doesn't.
pub(crate) unsafe fn cycle_battle_target(frame: u64, cycle: BattleUnitCycleKind) {
    let Ok(base) = module_base() else {
        return;
    };
    // The open map always asks through the game.
    if !matches!(current_target_cycle(base), Some((_, _, mode)) if mode != TargetCycleMode::FreeMap)
        || !game_has_focus()
    {
        return;
    }
    cycle_to_next_stop(base, frame, cycle, false);
}

/// Returns false if the press could not be answered at all.
unsafe fn cycle_to_next_stop(
    base: usize,
    frame: u64,
    cycle: BattleUnitCycleKind,
    from_game: bool,
) -> bool {
    let Some((manager, manager_kind, mode)) = current_target_cycle(base) else {
        return false;
    };
    let Ok(mut state) = target_cycle_state().lock() else {
        return false;
    };
    if state.handled.is_some_and(|handled| {
        handled.cycle == cycle
            && handled.from_game != from_game
            && frame.saturating_sub(handled.frame) < SAME_PRESS_FRAMES
    }) {
        return true;
    }
    let (units, _) = build_battle_unit_probes(base, manager, None, 0);
    let place = current_place(base, manager, mode);
    let cursor = match place {
        Some(CyclePlace::Cursor(tile)) => Some(tile),
        _ => None,
    };
    let last = state.last.filter(|last| {
        last.manager == manager
            && last.manager_kind == manager_kind
            && last.cycle == cycle
            && (last.place == place || frame.saturating_sub(last.frame) < ARRIVAL_TIMEOUT_FRAMES)
    });
    // Distances stay measured from where the round started. Otherwise two
    // units next to each other would keep pointing back at one another.
    let actor_tile = || {
        let active = read_i32(manager.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET))?;
        units
            .iter()
            .find(|unit| usize::try_from(active) == Ok(unit.slot))
            .map(|unit| (unit.tile_x, unit.tile_y))
    };
    let start = match mode {
        TargetCycleMode::FreeMap => cursor.or_else(actor_tile),
        _ => actor_tile().or(cursor),
    };
    let Some(anchor) = last.map(|last| last.anchor).or(start) else {
        return false;
    };
    let attackable = if mode == TargetCycleMode::SelectTarget
        && ATTACK_INPUT_TRAMPOLINE.load(Ordering::SeqCst) != 0
    {
        attack_targets(manager)
    } else {
        Vec::new()
    };
    let stops = target_cycle_stops(
        &units,
        &base_panels(base, manager_kind, cycle),
        cycle,
        mode,
        anchor,
        &attackable,
    );
    let current = last.map(|last| last.id).or_else(|| match place? {
        CyclePlace::Cursor(tile) => stops
            .iter()
            .find(|stop| stop.tile == tile)
            .map(|stop| stop.id),
        CyclePlace::Target(slot) => usize::try_from(slot).ok().map(CycleStopId::Unit),
    });
    state.arriving = false;
    state.handled = Some(HandledPress {
        cycle,
        from_game,
        frame,
    });
    let Some(index) = next_target_cycle_index(&stops, current) else {
        let message = match cycle {
            BattleUnitCycleKind::Ally => "No allies on the map.",
            BattleUnitCycleKind::Enemy => "No enemies on the map.",
        };
        speak(message, true);
        return true;
    };

    let stop = stops[index];
    let mut note = String::new();
    let mut destination = place;
    let mut moved = false;
    match mode {
        TargetCycleMode::FreeMap | TargetCycleMode::MoveCursor => {
            if cursor != Some(stop.tile) && move_battle_cursor(base, &stop) {
                moved = true;
                destination = Some(CyclePlace::Cursor(stop.tile));
            }
        }
        TargetCycleMode::SelectTarget => {
            if let CycleStopId::Unit(slot) = stop.id {
                let slot = slot as i32;
                if !attackable.contains(&slot) {
                    note.push_str(" Can't be attacked from here. Your target hasn't changed.");
                } else if place != Some(CyclePlace::Target(slot)) {
                    ATTACK_TARGET_REQUEST.store(slot, Ordering::SeqCst);
                    moved = true;
                    destination = Some(CyclePlace::Target(slot));
                }
            }
        }
        TargetCycleMode::ReadOnly => note.push_str(" The cursor stays where it is."),
    }
    if !moved {
        ATTACK_TARGET_REQUEST.store(-1, Ordering::SeqCst);
    }
    if mode == TargetCycleMode::FreeMap {
        reset_battle_map_direction_speech();
        if moved {
            sync_battle_free_map_cursor_speech(base, manager, stop.tile.0, stop.tile.1);
        }
    }
    // Elsewhere the usual narration speaks on arrival, with more to tell.
    let message = if moved && mode != TargetCycleMode::FreeMap {
        state.arriving = true;
        String::new()
    } else {
        speak_target_cycle_stop(manager, &units, &stops, index, &note)
    };
    state.last = Some(LastStop {
        manager,
        manager_kind,
        cycle,
        id: stop.id,
        anchor,
        place: destination,
        frame,
    });
    log_line(&format!(
        "battle_target_cycle frame={} key={} from_game={} manager=0x{:X} kind={} mode={:?} place={:?} anchor={:?} stop={:?} index={} count={} moved={} message={:?}",
        frame,
        cycle.key_label(),
        from_game,
        manager,
        manager_kind,
        mode,
        place,
        anchor,
        stop,
        index,
        stops.len(),
        moved,
        message
    ));
    true
}

/// Reads the unit after all if the cursor or target never got there.
pub(crate) unsafe fn poll_battle_target_cycle(frame: u64) {
    let Ok(mut state) = target_cycle_state().lock() else {
        return;
    };
    if !state.arriving {
        return;
    }
    let Some(last) = state.last else {
        return;
    };
    let Ok(base) = module_base() else {
        return;
    };
    let Some((_, _, mode)) = current_target_cycle(base).filter(|(manager, manager_kind, _)| {
        *manager == last.manager && *manager_kind == last.manager_kind
    }) else {
        ATTACK_TARGET_REQUEST.store(-1, Ordering::SeqCst);
        state.arriving = false;
        return;
    };
    let place = current_place(base, last.manager, mode);
    if place == last.place {
        state.arriving = false;
        return;
    }
    if frame.saturating_sub(last.frame) < ARRIVAL_TIMEOUT_FRAMES {
        return;
    }
    state.arriving = false;
    state.last = Some(LastStop { place, ..last });
    ATTACK_TARGET_REQUEST.store(-1, Ordering::SeqCst);
    let (units, _) = build_battle_unit_probes(base, last.manager, None, 0);
    let stops = target_cycle_stops(
        &units,
        &base_panels(base, last.manager_kind, last.cycle),
        last.cycle,
        mode,
        last.anchor,
        &attack_targets(last.manager),
    );
    let Some(index) = stops.iter().position(|stop| stop.id == last.id) else {
        return;
    };
    let note = if mode == TargetCycleMode::SelectTarget {
        " Your target hasn't changed."
    } else {
        " The cursor didn't move there."
    };
    let message = speak_target_cycle_stop(last.manager, &units, &stops, index, note);
    log_line(&format!(
        "battle_target_cycle not_arrived frame={frame} last={last:?} place={place:?} message={message:?}"
    ));
}

/// A direction key takes over from a jump and starts a new round.
pub(crate) fn cancel_battle_target_cycle() {
    ATTACK_TARGET_REQUEST.store(-1, Ordering::SeqCst);
    if let Ok(mut state) = target_cycle_state().lock() {
        state.arriving = false;
        state.last = None;
    }
}

/// The game asks where to jump: -1 for the player's side, 1 for the enemy's.
unsafe extern "system" fn hooked_next_unit(current: i32, unused: i32, side: i32) -> i32 {
    let cycle = match side {
        -1 => Some(BattleUnitCycleKind::Ally),
        1 => Some(BattleUnitCycleKind::Enemy),
        _ => None,
    };
    if let (Some(cycle), Ok(base)) = (cycle, module_base()) {
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        if cycle_to_next_stop(base, frame, cycle, true) {
            return current;
        }
    }
    let original = NEXT_UNIT_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return current;
    }
    let original: NextUnitFn = std::mem::transmute(original);
    original(current, unused, side)
}

unsafe fn apply_attack_target_request(controller: usize, slot: i32) -> Option<()> {
    let base = module_base().ok()?;
    let (manager, _, mode) = current_target_cycle(base)?;
    if mode != TargetCycleMode::SelectTarget
        || read_usize(controller + ATTACK_CONTROLLER_MANAGER_OFFSET)? != manager
        || read_i32(controller + ATTACK_CONTROLLER_PHASE_OFFSET)? != 0
    {
        return None;
    }
    let targets = attack_targets(manager);
    let index = targets.iter().position(|target| *target == slot)?;
    let scroll = read_i32(controller + ATTACK_CONTROLLER_SCROLL_OFFSET)?;
    read_i32(controller + ATTACK_CONTROLLER_ROW_OFFSET)?;
    let (row, scroll) = attack_target_row(index as i32, targets.len() as i32, scroll);
    ptr::write_unaligned((controller + ATTACK_CONTROLLER_ROW_OFFSET) as *mut i32, row);
    ptr::write_unaligned(
        (controller + ATTACK_CONTROLLER_SCROLL_OFFSET) as *mut i32,
        scroll,
    );
    Some(())
}

/// Runs just before the game reads its keys, which then shows the new target.
unsafe extern "system" fn hooked_attack_input(controller: usize) {
    let slot = ATTACK_TARGET_REQUEST.swap(-1, Ordering::SeqCst);
    if slot >= 0 && apply_attack_target_request(controller, slot).is_none() {
        log_line(&format!(
            "battle_target_cycle attack target not applied slot={slot} controller=0x{controller:X}"
        ));
    }
    let original = ATTACK_INPUT_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original: AttackInputFn = std::mem::transmute(original);
        original(controller);
    }
}

unsafe fn install_cycle_hook(
    label: &str,
    offset: usize,
    prologue: &[u8],
    detour: *mut c_void,
    trampoline: &AtomicUsize,
) -> Result<(), String> {
    if trampoline.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    let target = (module_base()? + offset) as *mut u8;
    verify_inline_hook_prefix(label, target, prologue)?;
    let original = install_inline_abs_jmp_hook(target, detour, prologue.len())?;
    trampoline.store(original as usize, Ordering::SeqCst);
    Ok(())
}

pub(crate) fn install_battle_target_cycle_hooks() -> Result<(), String> {
    unsafe {
        install_cycle_hook(
            "next battle unit",
            NEXT_UNIT_OFFSET,
            &NEXT_UNIT_PROLOGUE,
            hooked_next_unit as *mut c_void,
            &NEXT_UNIT_TRAMPOLINE,
        )?;
        install_cycle_hook(
            "attack target input",
            ATTACK_INPUT_OFFSET,
            &ATTACK_INPUT_PROLOGUE,
            hooked_attack_input as *mut c_void,
            &ATTACK_INPUT_TRAMPOLINE,
        )
    }
}
