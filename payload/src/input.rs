//! Keyboard edge tracking.

use super::*;

pub(crate) fn battle_direction_input_is_down(mask: u64) -> bool {
    INPUT_WATCH_KEYS
        .iter()
        .enumerate()
        .any(|(index, (_vk, name))| (mask & (1u64 << index)) != 0 && is_battle_direction_key(name))
}

pub(crate) fn is_menu_interaction_key(name: &str) -> bool {
    matches!(
        name,
        "Backspace"
            | "Tab"
            | "Enter"
            | "Escape"
            | "Space"
            | "Left"
            | "Up"
            | "Right"
            | "Down"
            | "A"
            | "D"
            | "E"
            | "J"
            | "K"
            | "L"
            | "Q"
            | "S"
            | "W"
            | "X"
            | "Z"
            | "GamepadA"
            | "GamepadB"
            | "GamepadX"
            | "GamepadRightShoulder"
            | "GamepadLeftShoulder"
            | "GamepadDpadUp"
            | "GamepadDpadDown"
            | "GamepadDpadLeft"
            | "GamepadDpadRight"
    )
}

pub(crate) fn arm_menu_control_navigation_hold(frame: u64) {
    MENU_CONTROL_INTERACTION_FRAME.store(frame, Ordering::SeqCst);
    MENU_CONTROL_NAVIGATION_FRAME.store(frame, Ordering::SeqCst);
}

pub(crate) fn arm_menu_control_interaction(frame: u64, navigation: bool) {
    MENU_CONTROL_INTERACTION_FRAME.store(frame, Ordering::SeqCst);
    if navigation {
        MENU_CONTROL_NAVIGATION_FRAME.store(frame, Ordering::SeqCst);
    }
    MENU_CONTROL_INTERACTION_GENERATION.fetch_add(1, Ordering::SeqCst);
}

pub(crate) fn input_edges_from_async_state(
    old_mask: u64,
    new_mask: u64,
    pressed_since_last_mask: u64,
) -> (u64, u64) {
    (
        (new_mask & !old_mask) | pressed_since_last_mask,
        old_mask & !new_mask,
    )
}

const FOCUS_CHECK_INTERVAL: Duration = Duration::from_millis(50);
static FOCUSED: AtomicBool = AtomicBool::new(false);
/// Set once another window has had the focus, until the player is back.
static WAS_AWAY: AtomicBool = AtomicBool::new(true);
/// Keys held since before the player came back, one bit for each key code.
static HELD_FROM_AWAY: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Notices another window getting the focus even while the game draws nothing.
pub(crate) fn start_focus_watch() {
    let started = std::thread::Builder::new()
        .name("focus".to_string())
        .spawn(|| loop {
            if !unsafe { game_has_focus() } {
                WAS_AWAY.store(true, Ordering::SeqCst);
            }
            std::thread::sleep(FOCUS_CHECK_INTERVAL);
        });
    if let Err(error) = started {
        log_line(&format!("ERROR: focus watch did not start: {error}"));
    }
}

/// Call before reading any key for a new picture. Forgets what was pressed in
/// other windows, which Windows would otherwise report as new.
pub(crate) fn begin_key_frame() {
    let focused = unsafe { game_has_focus() };
    FOCUSED.store(focused, Ordering::SeqCst);
    if !focused {
        WAS_AWAY.store(true, Ordering::SeqCst);
    } else if WAS_AWAY.swap(false, Ordering::SeqCst) {
        for (word, held) in HELD_FROM_AWAY.iter().enumerate() {
            let mut bits = 0u64;
            for bit in 0..64 {
                let vk = (word * 64 + bit) as i32;
                if vk != 0 && unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000 != 0 {
                    bits |= 1 << bit;
                }
            }
            held.store(bits, Ordering::SeqCst);
        }
    }
}

/// What counts of a key's state: nothing while another window has the focus,
/// nor for a key held since then. Also whether to keep ignoring that key.
pub(crate) fn key_state_that_counts(
    focused: bool,
    held_from_away: bool,
    state: u16,
) -> (u16, bool) {
    if !focused {
        return (0, held_from_away);
    }
    let still_held = held_from_away && state & 0x8000 != 0;
    (if held_from_away { 0 } else { state }, still_held)
}

/// A key as Windows reports it, but only if it was meant for the game.
/// Everything the mod reads from the keyboard goes through here.
pub(crate) fn key_state(vk: i32) -> u16 {
    let state = unsafe { GetAsyncKeyState(vk) } as u16;
    let held = &HELD_FROM_AWAY[(vk as usize & 0xFF) / 64];
    let bit = 1u64 << (vk & 63);
    let was_held = held.load(Ordering::SeqCst) & bit != 0;
    let (counts, still_held) =
        key_state_that_counts(FOCUSED.load(Ordering::SeqCst), was_held, state);
    if was_held && !still_held {
        held.fetch_and(!bit, Ordering::SeqCst);
    }
    counts
}

static FUNCTION_KEYS_DOWN: AtomicU64 = AtomicU64::new(0);

/// Whether a function key was pressed since the previous check. The "pressed
/// since last call" bit is shared with every other program and may already be
/// used up, so the held state decides, and that bit only catches quick taps.
pub(crate) fn function_key_edge(was_down: bool, state: u16) -> bool {
    !was_down && (state & 0x8001) != 0
}

pub(crate) fn function_key_pressed(vk: i32) -> bool {
    let bit = 1u64 << (vk & 0x3F);
    let state = key_state(vk);
    let previous = if (state & 0x8000) != 0 {
        FUNCTION_KEYS_DOWN.fetch_or(bit, Ordering::SeqCst)
    } else {
        FUNCTION_KEYS_DOWN.fetch_and(!bit, Ordering::SeqCst)
    };
    function_key_edge((previous & bit) != 0, state)
}

pub(crate) fn poll_input_edges(frame: u64, f12_down: bool) {
    let mut new_mask = 0u64;
    let mut pressed_since_last_mask = 0u64;
    for (index, (vk, _name)) in INPUT_WATCH_KEYS.iter().enumerate() {
        let state = key_state(*vk);
        if (state & 0x8000) != 0 {
            new_mask |= 1u64 << index;
        }
        if (state & 0x0001) != 0 {
            pressed_since_last_mask |= 1u64 << index;
        }
    }
    let old_mask = INPUT_KEY_DOWN_MASK.swap(new_mask, Ordering::SeqCst);
    let (pressed, released) =
        input_edges_from_async_state(old_mask, new_mask, pressed_since_last_mask);

    if battle_footprint_explorer_is_active() {
        unsafe {
            handle_battle_footprint_explorer_input(frame, pressed);
        }
        return;
    }
    if battle_footprint_explorer_release_is_blocked() {
        poll_battle_footprint_explorer_release_block(frame, new_mask, f12_down);
        return;
    }

    if battle_direction_input_is_down(new_mask) {
        extend_battle_map_exploration_input_window(frame);
        arm_menu_control_navigation_hold(frame);
    }
    if battle_direction_input_is_down(pressed) {
        cancel_battle_target_cycle();
        unsafe {
            arm_battle_map_direction_speech(frame);
        }
    }
    if pressed == 0 && released == 0 {
        return;
    }

    let diagnostic_trace = string_trace_active() || battle_ui_trace_active();
    let mut ui_probe_keys = Vec::new();
    for (index, (_vk, name)) in INPUT_WATCH_KEYS.iter().enumerate() {
        let bit = 1u64 << index;
        if (pressed & bit) != 0 {
            if diagnostic_trace || is_battle_direction_key(name) {
                log_line(&format!(
                    "input_edge frame={} key={} state=down",
                    frame, name
                ));
            }
            if is_menu_interaction_key(name) {
                arm_menu_control_interaction(frame, is_battle_direction_key(name));
            }
            if strategy_assembly_activation_is_current() && matches!(*name, "Escape" | "GamepadB") {
                STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(false, Ordering::SeqCst);
                STRATEGY_ASSEMBLY_PICKER_INVALIDATION_FRAME.store(frame, Ordering::SeqCst);
            }
            if strategy_assembly_activation_is_current()
                && matches!(*name, "Enter" | "Space" | "GamepadA")
            {
                let fallback_visible = STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.load(Ordering::SeqCst);
                let activation_frame = HUB_ACTIVATE_LAST_FRAME.load(Ordering::SeqCst);
                let invalidation_frame =
                    STRATEGY_ASSEMBLY_PICKER_INVALIDATION_FRAME.load(Ordering::SeqCst);
                let live_character_picker = unsafe {
                    strategy_assembly_candidate_from_observed_controls(frame).is_some_and(
                        |(control_frame, _, _)| {
                            strategy_assembly_picker_confirmation_is_live(
                                activation_frame,
                                control_frame,
                                invalidation_frame,
                                frame,
                                fallback_visible,
                            )
                        },
                    )
                };
                if live_character_picker {
                    STRATEGY_ASSEMBLY_CHARACTER_CONFIRM_FRAME.store(frame, Ordering::SeqCst);
                } else {
                    STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(false, Ordering::SeqCst);
                    STRATEGY_ASSEMBLY_PICKER_INVALIDATION_FRAME.store(frame, Ordering::SeqCst);
                }
            }
            if matches!(*_vk, 0x4A | 0x4B) {
                request_dialogue_auto_discovery(frame);
            }
            if matches!(*name, "Enter" | "Space" | "GamepadA") {
                request_dialogue_auto_discovery(frame);
            }
            if let Some(kind) = match *name {
                "Z" => Some(BattleUnitCycleKind::Ally),
                "X" => Some(BattleUnitCycleKind::Enemy),
                _ => None,
            } {
                unsafe {
                    cycle_battle_target(frame, kind);
                }
            }
            if diagnostic_trace
                && matches!(
                    *name,
                    "Enter"
                        | "Escape"
                        | "Space"
                        | "Left"
                        | "Up"
                        | "Right"
                        | "Down"
                        | "A"
                        | "D"
                        | "E"
                        | "J"
                        | "K"
                        | "L"
                        | "Q"
                        | "S"
                        | "W"
                        | "X"
                        | "Z"
                        | "GamepadA"
                        | "GamepadB"
                        | "GamepadX"
                        | "GamepadRightShoulder"
                        | "GamepadLeftShoulder"
                        | "GamepadDpadUp"
                        | "GamepadDpadDown"
                        | "GamepadDpadLeft"
                        | "GamepadDpadRight"
                )
            {
                ui_probe_keys.push(*name);
            }
        }
        if (diagnostic_trace || is_battle_direction_key(name)) && (released & bit) != 0 {
            log_line(&format!("input_edge frame={} key={} state=up", frame, name));
        }
    }

    if !ui_probe_keys.is_empty() && battle_ui_trace_active() {
        let reason = ui_probe_keys.join("+");
        unsafe {
            capture_strategy_assembly_control_ancestry(frame, &reason);
            capture_strategy_assembly_standalone_senator_probe(frame, &reason);
            capture_battle_ui_input_snapshot(frame, &reason);
            capture_recruiter_ui_input_snapshot(frame, &reason);
            capture_facility_inner_ui_input_snapshot(frame, &reason);
            capture_status_page_input_snapshot(frame, &reason);
        }
    }
}

pub(crate) fn describe_menu_items(cache: &MenuCache) -> String {
    cache
        .items
        .iter()
        .map(|item| format!("{}:{}", item.index, item.label))
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn label_for_index(cache: &MenuCache, index: u32) -> Option<&str> {
    cache
        .items
        .iter()
        .find(|item| item.index == index)
        .map(|item| item.label.as_str())
}
