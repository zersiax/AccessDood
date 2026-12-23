//! Speech-only Attack Footprint Explorer.

use super::*;

pub(crate) const BATTLE_FOOTPRINT_EXPLORER_HALO: i32 = 1;

pub(crate) const BATTLE_FOOTPRINT_EXPLORER_RELEASE_QUIET_FRAMES: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleFootprintExplorerDirection {
    DecreaseX,
    IncreaseX,
    DecreaseY,
    IncreaseY,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BattleFootprintExplorerOccupant {
    pub(crate) label: String,
    pub(crate) resolved_target: Option<bool>,
}

pub(crate) static BATTLE_FOOTPRINT_EXPLORER_STATE: OnceLock<
    Mutex<Option<BattleFootprintExplorerState>>,
> = OnceLock::new();

pub(crate) static BATTLE_FOOTPRINT_EXPLORER_ACTIVE: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_FOOTPRINT_EXPLORER_RELEASE_BLOCK: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_FOOTPRINT_EXPLORER_RELEASE_NOT_BEFORE_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) fn battle_footprint_explorer_grid(
    pattern: &BattleAttackMapPattern,
    orientation: u8,
    anchor_x: i32,
    anchor_y: i32,
) -> Option<BattleFootprintExplorerGrid> {
    let grid_maximum = BATTLE_GRID_SIDE.checked_sub(1)? as i32;
    if !(0..=grid_maximum).contains(&anchor_x)
        || !(0..=grid_maximum).contains(&anchor_y)
        || orientation > 3
    {
        return None;
    }

    let mut affected_panels =
        battle_attack_map_absolute_cells(pattern, orientation, anchor_x, anchor_y);
    if affected_panels.is_empty() {
        return None;
    }
    affected_panels.sort_unstable();
    affected_panels.dedup();

    let footprint_minimum_x = affected_panels
        .iter()
        .map(|panel| panel.0)
        .chain(std::iter::once(anchor_x))
        .min()?;
    let footprint_maximum_x = affected_panels
        .iter()
        .map(|panel| panel.0)
        .chain(std::iter::once(anchor_x))
        .max()?;
    let footprint_minimum_y = affected_panels
        .iter()
        .map(|panel| panel.1)
        .chain(std::iter::once(anchor_y))
        .min()?;
    let footprint_maximum_y = affected_panels
        .iter()
        .map(|panel| panel.1)
        .chain(std::iter::once(anchor_y))
        .max()?;

    Some(BattleFootprintExplorerGrid {
        pattern_id: pattern.id,
        orientation,
        anchor_x,
        anchor_y,
        cursor_x: anchor_x,
        cursor_y: anchor_y,
        minimum_x: footprint_minimum_x
            .saturating_sub(BATTLE_FOOTPRINT_EXPLORER_HALO)
            .max(0),
        maximum_x: footprint_maximum_x
            .saturating_add(BATTLE_FOOTPRINT_EXPLORER_HALO)
            .min(grid_maximum),
        minimum_y: footprint_minimum_y
            .saturating_sub(BATTLE_FOOTPRINT_EXPLORER_HALO)
            .max(0),
        maximum_y: footprint_maximum_y
            .saturating_add(BATTLE_FOOTPRINT_EXPLORER_HALO)
            .min(grid_maximum),
        affected_panels,
    })
}

pub(crate) fn battle_footprint_explorer_move(
    grid: &mut BattleFootprintExplorerGrid,
    direction: BattleFootprintExplorerDirection,
) -> bool {
    let (delta_x, delta_y) = match direction {
        BattleFootprintExplorerDirection::DecreaseX => (-1, 0),
        BattleFootprintExplorerDirection::IncreaseX => (1, 0),
        BattleFootprintExplorerDirection::DecreaseY => (0, -1),
        BattleFootprintExplorerDirection::IncreaseY => (0, 1),
    };
    let candidate_x = grid.cursor_x.saturating_add(delta_x);
    let candidate_y = grid.cursor_y.saturating_add(delta_y);
    if !(grid.minimum_x..=grid.maximum_x).contains(&candidate_x)
        || !(grid.minimum_y..=grid.maximum_y).contains(&candidate_y)
    {
        return false;
    }
    grid.cursor_x = candidate_x;
    grid.cursor_y = candidate_y;
    true
}

pub(crate) fn battle_footprint_explorer_return_to_anchor(
    grid: &mut BattleFootprintExplorerGrid,
) -> bool {
    if (grid.cursor_x, grid.cursor_y) == (grid.anchor_x, grid.anchor_y) {
        return false;
    }
    grid.cursor_x = grid.anchor_x;
    grid.cursor_y = grid.anchor_y;
    true
}

pub(crate) fn battle_footprint_explorer_current_panel_is_affected(
    grid: &BattleFootprintExplorerGrid,
) -> bool {
    grid.affected_panels
        .contains(&(grid.cursor_x, grid.cursor_y))
}

pub(crate) fn battle_footprint_explorer_axis_offset(axis: char, offset: i32) -> String {
    match offset.cmp(&0) {
        std::cmp::Ordering::Less => format!("{} minus {}", axis, offset.unsigned_abs()),
        std::cmp::Ordering::Equal => format!("{} zero", axis),
        std::cmp::Ordering::Greater => format!("{} plus {}", axis, offset),
    }
}

pub(crate) fn format_battle_footprint_explorer_cell(grid: &BattleFootprintExplorerGrid) -> String {
    let at_anchor = (grid.cursor_x, grid.cursor_y) == (grid.anchor_x, grid.anchor_y);
    let mut message = if at_anchor {
        format!("Anchor, tile {}, {}.", grid.cursor_x, grid.cursor_y)
    } else {
        format!(
            "Tile {}, {}. {}, {} from anchor.",
            grid.cursor_x,
            grid.cursor_y,
            battle_footprint_explorer_axis_offset('X', grid.cursor_x - grid.anchor_x),
            battle_footprint_explorer_axis_offset('Y', grid.cursor_y - grid.anchor_y),
        )
    };
    message.push_str(
        if battle_footprint_explorer_current_panel_is_affected(grid) {
            " Affected."
        } else {
            " Not affected."
        },
    );
    message
}

pub(crate) fn format_battle_footprint_explorer_cell_with_occupants(
    grid: &BattleFootprintExplorerGrid,
    occupants: &[BattleFootprintExplorerOccupant],
) -> String {
    let mut message = format_battle_footprint_explorer_cell(grid);
    if occupants.is_empty() {
        message.push_str(" Empty.");
        return message;
    }
    for occupant in occupants {
        let label = occupant.label.trim().trim_end_matches('.');
        match occupant.resolved_target {
            Some(true) => message.push_str(&format!(" Resolved target: {}.", label)),
            Some(false) => {
                message.push_str(&format!(" Contains {}; not a resolved target.", label))
            }
            None => message.push_str(&format!(" Contains {}.", label)),
        }
    }
    message
}

pub(crate) fn format_battle_footprint_explorer_entry_with_cell(
    grid: &BattleFootprintExplorerGrid,
    cell: &str,
) -> String {
    format!(
        "Footprint explorer. {} affected {}. {} Game controls are paused. Use W, A, S, D, arrow keys, or the D-pad to explore. K or controller A returns to the anchor. L, Escape, F12, or controller B closes.",
        grid.affected_panels.len(),
        if grid.affected_panels.len() == 1 {
            "panel"
        } else {
            "panels"
        },
        cell,
    )
}

pub(crate) fn format_battle_footprint_explorer_entry(grid: &BattleFootprintExplorerGrid) -> String {
    format_battle_footprint_explorer_entry_with_cell(
        grid,
        &format_battle_footprint_explorer_cell(grid),
    )
}

pub(crate) fn battle_footprint_explorer_input_directions(
    mask: u64,
) -> Vec<BattleFootprintExplorerDirection> {
    let candidates = [
        (
            BattleFootprintExplorerDirection::DecreaseX,
            &["A", "Left", "GamepadDpadLeft"][..],
        ),
        (
            BattleFootprintExplorerDirection::IncreaseX,
            &["D", "Right", "GamepadDpadRight"][..],
        ),
        (
            BattleFootprintExplorerDirection::DecreaseY,
            &["S", "Down", "GamepadDpadDown"][..],
        ),
        (
            BattleFootprintExplorerDirection::IncreaseY,
            &["W", "Up", "GamepadDpadUp"][..],
        ),
    ];
    candidates
        .into_iter()
        .filter_map(|(direction, names)| {
            input_mask_contains_named_key(mask, names).then_some(direction)
        })
        .collect()
}

pub(crate) fn battle_footprint_explorer_cancel_pressed(mask: u64) -> bool {
    input_mask_contains_named_key(mask, &["Escape", "L", "GamepadB"])
}

pub(crate) fn battle_footprint_explorer_confirm_pressed(mask: u64) -> bool {
    input_mask_contains_named_key(mask, &["Enter", "Space", "K", "GamepadA"])
}

pub(crate) fn battle_footprint_explorer_state_matches_runtime(
    state: &BattleFootprintExplorerState,
    scene_kind: u8,
    manager: usize,
    manager_kind: i32,
    cursor: Option<(i32, i32)>,
    attack_map_id: Option<u32>,
    orientation: Option<u8>,
    target_controller_valid: bool,
) -> bool {
    scene_kind == 1
        && manager == state.manager
        && manager_kind == BATTLE_SKILL_TARGET_MANAGER_KIND
        && cursor == Some((state.grid.anchor_x, state.grid.anchor_y))
        && attack_map_id == Some(state.grid.pattern_id)
        && orientation == Some(state.grid.orientation)
        && state.target_context != Some(BattleTargetContext::Item)
        && target_controller_valid
}

pub(crate) fn battle_footprint_explorer_should_suppress_game_input(
    active: bool,
    release_block: bool,
) -> bool {
    active || release_block
}

pub(crate) fn battle_footprint_explorer_release_can_finish(
    frame: u64,
    not_before_frame: u64,
    input_down_mask: u64,
    f12_down: bool,
) -> bool {
    frame >= not_before_frame && input_down_mask == 0 && !f12_down
}

pub(crate) fn battle_footprint_explorer_state(
) -> &'static Mutex<Option<BattleFootprintExplorerState>> {
    BATTLE_FOOTPRINT_EXPLORER_STATE.get_or_init(|| Mutex::new(None))
}

pub(crate) fn battle_footprint_explorer_is_active() -> bool {
    BATTLE_FOOTPRINT_EXPLORER_ACTIVE.load(Ordering::SeqCst)
}

pub(crate) fn battle_footprint_explorer_release_is_blocked() -> bool {
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_BLOCK.load(Ordering::SeqCst)
}

pub(crate) fn battle_footprint_explorer_suppresses_game_input() -> bool {
    battle_footprint_explorer_should_suppress_game_input(
        battle_footprint_explorer_is_active(),
        battle_footprint_explorer_release_is_blocked(),
    )
}

pub(crate) fn battle_footprint_explorer_target_context(
    manager: usize,
) -> Option<BattleTargetContext> {
    BATTLE_CURSOR_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleCursorSpeechState::default()))
        .lock()
        .ok()
        .and_then(|state| {
            (state.target_context_manager == manager)
                .then_some(state.target_context)
                .flatten()
        })
}

pub(crate) unsafe fn battle_footprint_explorer_cell_message(
    base: usize,
    state: &BattleFootprintExplorerState,
) -> String {
    let (units, hovered_slots) = build_battle_unit_probes(
        base,
        state.manager,
        Some((state.grid.cursor_x, state.grid.cursor_y)),
        0,
    );
    let occupants = hovered_slots
        .iter()
        .filter_map(|slot| units.iter().find(|unit| unit.slot == *slot))
        .map(|unit| {
            let (name, _) = battle_unit_identity(state.manager, unit);
            let resolved_target = state.resolved_target_slots.as_ref().map(|slots| {
                i16::try_from(unit.slot)
                    .ok()
                    .is_some_and(|slot| slots.contains(&slot))
            });
            BattleFootprintExplorerOccupant {
                label: format!("{} {}", battle_faction_label(unit.faction), name),
                resolved_target,
            }
        })
        .collect::<Vec<_>>();
    format_battle_footprint_explorer_cell_with_occupants(&state.grid, &occupants)
}

pub(crate) unsafe fn open_battle_footprint_explorer(
    frame: u64,
) -> BattleFootprintExplorerOpenOutcome {
    if battle_footprint_explorer_is_active() {
        return BattleFootprintExplorerOpenOutcome::Opened;
    }
    if battle_footprint_explorer_release_is_blocked() {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "Release the explorer controls before reopening it.".to_string(),
        );
    }
    if !BATTLE_CURSOR_UPDATE_INSTALLED.load(Ordering::SeqCst)
        || BATTLE_CURSOR_UPDATE_TRAMPOLINE.load(Ordering::SeqCst) == 0
    {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "Footprint explorer input protection is unavailable in this build.".to_string(),
        );
    }
    let Ok(base) = module_base() else {
        return BattleFootprintExplorerOpenOutcome::NotApplicable;
    };
    if read_u8(base.saturating_add(GAME_SCENE_KIND_GLOBAL_OFFSET)) != Some(1) {
        return BattleFootprintExplorerOpenOutcome::NotApplicable;
    }
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000
        || read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET))
            != Some(BATTLE_SKILL_TARGET_MANAGER_KIND)
    {
        return BattleFootprintExplorerOpenOutcome::NotApplicable;
    }
    let target_context = battle_footprint_explorer_target_context(manager);
    if target_context == Some(BattleTargetContext::Item) {
        return BattleFootprintExplorerOpenOutcome::NotApplicable;
    }
    if validated_battle_skill_target_controller(manager).is_none() {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "The Special Skill target controller is not ready yet. Move the targeting cursor once, then try F12 again."
                .to_string(),
        );
    }
    let Some((anchor_x, anchor_y)) = read_battle_cursor_tile(base) else {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "The current targeting anchor is unavailable.".to_string(),
        );
    };
    let target = battle_skill_target_speech_snapshot(manager);
    let Some(pattern_id) = target.attack_map_id else {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "This selection does not expose an attack footprint.".to_string(),
        );
    };
    let Some(orientation) = target.orientation else {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "The current footprint orientation is unavailable.".to_string(),
        );
    };
    let Some(pattern) = battle_attack_map_pattern(base, pattern_id) else {
        return BattleFootprintExplorerOpenOutcome::Unavailable(format!(
            "Attack footprint {} could not be resolved.",
            pattern_id
        ));
    };
    let Some(grid) = battle_footprint_explorer_grid(&pattern, orientation, anchor_x, anchor_y)
    else {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "The selected attack has no explorable panels at this anchor.".to_string(),
        );
    };
    let state = BattleFootprintExplorerState {
        manager,
        target_context,
        resolved_target_slots: target.resolved_target_slots,
        grid,
    };
    let Ok(mut current) = battle_footprint_explorer_state().lock() else {
        return BattleFootprintExplorerOpenOutcome::Unavailable(
            "Footprint explorer state could not be initialized.".to_string(),
        );
    };
    *current = Some(state.clone());
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_NOT_BEFORE_FRAME.store(0, Ordering::SeqCst);
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_BLOCK.store(false, Ordering::SeqCst);
    BATTLE_FOOTPRINT_EXPLORER_ACTIVE.store(true, Ordering::SeqCst);
    drop(current);

    let cell = battle_footprint_explorer_cell_message(base, &state);
    let message = format_battle_footprint_explorer_entry_with_cell(&state.grid, &cell);
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_footprint_explorer_open frame={} manager=0x{:X} pattern={} orientation={} anchor=({},{}) bounds=({}..{},{}..{}) affected={} resolved_targets={:?} context={:?} speech={} message={:?}",
        frame,
        manager,
        state.grid.pattern_id,
        state.grid.orientation,
        state.grid.anchor_x,
        state.grid.anchor_y,
        state.grid.minimum_x,
        state.grid.maximum_x,
        state.grid.minimum_y,
        state.grid.maximum_y,
        state.grid.affected_panels.len(),
        state.resolved_target_slots,
        state.target_context,
        spoken,
        message
    ));
    BattleFootprintExplorerOpenOutcome::Opened
}

pub(crate) fn begin_battle_footprint_explorer_release_block(frame: u64) {
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_NOT_BEFORE_FRAME.store(
        frame.saturating_add(BATTLE_FOOTPRINT_EXPLORER_RELEASE_QUIET_FRAMES),
        Ordering::SeqCst,
    );
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_BLOCK.store(true, Ordering::SeqCst);
    BATTLE_FOOTPRINT_EXPLORER_ACTIVE.store(false, Ordering::SeqCst);
}

pub(crate) unsafe fn close_battle_footprint_explorer(
    frame: u64,
    changed_reason: Option<&str>,
) -> bool {
    if !battle_footprint_explorer_is_active() {
        return false;
    }
    begin_battle_footprint_explorer_release_block(frame);
    let previous = battle_footprint_explorer_state()
        .lock()
        .ok()
        .and_then(|mut state| state.take());
    let message = match (previous.as_ref(), changed_reason) {
        (Some(state), None) => format!(
            "Footprint explorer closed. Targeting remains at tile {}, {}. Release controls to resume the game.",
            state.grid.anchor_x, state.grid.anchor_y
        ),
        (_, Some(reason)) => format!(
            "Footprint explorer closed because {}. Release controls to resume the game.",
            reason
        ),
        (None, None) => {
            "Footprint explorer closed. Release controls to resume the game.".to_string()
        }
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_footprint_explorer_close frame={} reason={:?} had_state={} release_not_before={} speech={} message={:?}",
        frame,
        changed_reason,
        previous.is_some(),
        BATTLE_FOOTPRINT_EXPLORER_RELEASE_NOT_BEFORE_FRAME.load(Ordering::SeqCst),
        spoken,
        message
    ));
    true
}

pub(crate) unsafe fn poll_battle_footprint_explorer_lifecycle(frame: u64) {
    if !battle_footprint_explorer_is_active() {
        return;
    }
    let state = battle_footprint_explorer_state()
        .lock()
        .ok()
        .and_then(|state| state.clone());
    let Some(state) = state else {
        close_battle_footprint_explorer(frame, Some("its internal state became unavailable"));
        return;
    };
    let Ok(base) = module_base() else {
        close_battle_footprint_explorer(frame, Some("the battle scene became unavailable"));
        return;
    };
    let scene_kind = read_u8(base.saturating_add(GAME_SCENE_KIND_GLOBAL_OFFSET)).unwrap_or(u8::MAX);
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    let manager_kind = if manager >= 0x10000 {
        read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN)
    } else {
        i32::MIN
    };
    let target = if manager == state.manager {
        battle_skill_target_speech_snapshot(manager)
    } else {
        BattleSkillTargetSpeechSnapshot::default()
    };
    let matches = battle_footprint_explorer_state_matches_runtime(
        &state,
        scene_kind,
        manager,
        manager_kind,
        read_battle_cursor_tile(base),
        target.attack_map_id,
        target.orientation,
        manager == state.manager && validated_battle_skill_target_controller(manager).is_some(),
    );
    if !matches {
        close_battle_footprint_explorer(frame, Some("the targeting state changed"));
    }
}

pub(crate) unsafe fn handle_battle_footprint_explorer_input(frame: u64, pressed: u64) {
    if battle_footprint_explorer_cancel_pressed(pressed) {
        close_battle_footprint_explorer(frame, None);
        return;
    }
    let directions = battle_footprint_explorer_input_directions(pressed);
    if directions.len() > 1 {
        let message = "Use one direction at a time in the footprint explorer.";
        let spoken = speak(message, true);
        log_line(&format!(
            "battle_footprint_explorer_input frame={} action=ambiguous_direction count={} speech={}",
            frame,
            directions.len(),
            spoken
        ));
        return;
    }
    let confirm = battle_footprint_explorer_confirm_pressed(pressed);
    if directions.is_empty() && !confirm {
        return;
    }
    let (state, moved, action) = {
        let Ok(mut current) = battle_footprint_explorer_state().lock() else {
            close_battle_footprint_explorer(frame, Some("its internal state became unavailable"));
            return;
        };
        let Some(state) = current.as_mut() else {
            drop(current);
            close_battle_footprint_explorer(frame, Some("its internal state became unavailable"));
            return;
        };
        let (moved, action) = if confirm {
            (
                battle_footprint_explorer_return_to_anchor(&mut state.grid),
                "anchor",
            )
        } else {
            (
                battle_footprint_explorer_move(&mut state.grid, directions[0]),
                "direction",
            )
        };
        (state.clone(), moved, action)
    };
    let Ok(base) = module_base() else {
        close_battle_footprint_explorer(frame, Some("the battle scene became unavailable"));
        return;
    };
    let cell = battle_footprint_explorer_cell_message(base, &state);
    let message = if moved {
        cell
    } else if action == "anchor" {
        format!("Already at the anchor. {}", cell)
    } else {
        format!("Explorer edge. {}", cell)
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_footprint_explorer_input frame={} action={} moved={} cursor=({},{}) affected={} speech={} message={:?}",
        frame,
        action,
        moved,
        state.grid.cursor_x,
        state.grid.cursor_y,
        battle_footprint_explorer_current_panel_is_affected(&state.grid),
        spoken,
        message
    ));
}

pub(crate) fn poll_battle_footprint_explorer_release_block(
    frame: u64,
    input_down_mask: u64,
    f12_down: bool,
) {
    if !battle_footprint_explorer_release_is_blocked() {
        return;
    }
    let not_before = BATTLE_FOOTPRINT_EXPLORER_RELEASE_NOT_BEFORE_FRAME.load(Ordering::SeqCst);
    if !battle_footprint_explorer_release_can_finish(frame, not_before, input_down_mask, f12_down) {
        return;
    }
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_BLOCK.store(false, Ordering::SeqCst);
    BATTLE_FOOTPRINT_EXPLORER_RELEASE_NOT_BEFORE_FRAME.store(0, Ordering::SeqCst);
    log_line(&format!(
        "battle_footprint_explorer_release_complete frame={}",
        frame
    ));
}
