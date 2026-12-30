//! Units, deployment and combat results.

use super::*;

pub(crate) const BATTLE_SKILL_DISPATCH_OFFSET: usize = 0x63_2350;

pub(crate) const BATTLE_SKILL_DISPATCH_PATCH_LEN: usize = 18;

pub(crate) const BATTLE_DEPLOY_UPDATE_PATCH_LEN: usize = 19;

pub(crate) const BATTLE_RESULT_PROBE_POLL_INTERVAL_FRAMES: u64 = 3;

pub(crate) const BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES: u64 = 18;

pub(crate) const BATTLE_ENEMY_MOVEMENT_SPEECH_SETTLE_FRAMES: u64 = 18;

pub(crate) const BATTLE_DEPLOY_SOURCE_COUNT_OFFSET: usize = 0x13C;

pub(crate) const BATTLE_DEPLOY_SELECTED_OFFSET: usize = 0x1C0;

pub(crate) const BATTLE_DEPLOY_SOURCE_ENTRIES_OFFSET: usize = 0x208;

pub(crate) const BATTLE_DEPLOY_SOURCE_ENTRY_STRIDE: usize = 0xB8;

pub(crate) const BATTLE_DEPLOY_SOURCE_UNAVAILABLE_OFFSET: usize = 0xB4;

pub(crate) const BATTLE_DEPLOY_FILTERED_INDICES_OFFSET: usize = 0xBA14;

pub(crate) const BATTLE_DEPLOY_FILTERED_COUNT_OFFSET: usize = 0xBE14;

pub(crate) const BATTLE_DEPLOY_MAX_ENTRIES: usize = 256;

pub(crate) type BattleSkillDispatchFn = unsafe extern "system" fn(usize, u32);

pub(crate) type BattleDeployUpdateFn = unsafe extern "system" fn(usize);

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct BattleResultUnitSample {
    pub(crate) slot: usize,
    pub(crate) character: usize,
    pub(crate) character_id: i32,
    pub(crate) faction: u8,
    pub(crate) name: String,
    pub(crate) current_hp: i64,
    pub(crate) max_hp: i64,
    pub(crate) current_sp: i64,
    pub(crate) max_sp: i64,
    pub(crate) level: i16,
    pub(crate) conditions: u8,
    pub(crate) tile_x: i32,
    pub(crate) tile_y: i32,
}

pub(crate) static BATTLE_SKILL_DISPATCH_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_SKILL_DISPATCH_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_SKILL_DISPATCH_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_RESULT_SPEECH_STATE: OnceLock<Mutex<BattleResultSpeechState>> =
    OnceLock::new();

pub(crate) static BATTLE_ENEMY_MOVEMENT_SPEECH_STATE: OnceLock<
    Mutex<BattleEnemyMovementSpeechState>,
> = OnceLock::new();

pub(crate) static BATTLE_UNIT_IDENTITY_CACHE: OnceLock<Mutex<BattleUnitIdentityCache>> =
    OnceLock::new();

pub(crate) static BATTLE_DEPLOY_UPDATE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_DEPLOY_SPEECH_LAST: OnceLock<Mutex<Option<BattleDeploySpeechSnapshot>>> =
    OnceLock::new();

pub(crate) fn reset_battle_deploy_speech() {
    if let Ok(mut last) = BATTLE_DEPLOY_SPEECH_LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *last = None;
    }
}

pub(crate) fn format_battle_deploy_unit_description(
    name: &str,
    class_name: Option<&str>,
    ordinal: usize,
    total: usize,
    unavailable: bool,
    level: i16,
    current_hp: i64,
    max_hp: i64,
    current_sp: i64,
    max_sp: i64,
) -> String {
    let mut message = format!("Ally {}.", name);
    if unavailable {
        message.push_str(" Unavailable.");
    }
    if let Some(class_name) = class_name {
        message.push_str(&format!(" Class {}.", class_name));
    }
    if level >= 0 {
        message.push_str(&format!(" Level {}.", level));
    }
    if current_hp >= 0 && max_hp >= 0 {
        message.push_str(&format!(" HP {} of {}.", current_hp, max_hp));
    }
    if current_sp >= 0 && max_sp >= 0 {
        message.push_str(&format!(" SP {} of {}.", current_sp, max_sp));
    }
    message.push_str(&format!(" {} of {}.", ordinal, total));
    message
}

pub(crate) unsafe fn poll_battle_deploy_speech(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_deploy_speech();
        return;
    };
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000
        || read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET))
            != Some(BATTLE_DEPLOY_MANAGER_KIND)
    {
        reset_battle_deploy_speech();
        return;
    }
    let controller = BATTLE_DEPLOY_CONTROLLER.load(Ordering::SeqCst);
    if controller < 0x10000
        || read_usize(controller.saturating_add(BATTLE_DEPLOY_MANAGER_PTR_OFFSET)) != Some(manager)
        || read_usize(controller.saturating_add(BATTLE_DEPLOY_UI_PTR_OFFSET))
            != Some(manager.saturating_add(BATTLE_UI_ROOT_OFFSET))
    {
        reset_battle_deploy_speech();
        return;
    }

    let count =
        read_i32(controller.saturating_add(BATTLE_DEPLOY_FILTERED_COUNT_OFFSET)).unwrap_or(-1);
    let selected = read_i32(controller.saturating_add(BATTLE_DEPLOY_SELECTED_OFFSET)).unwrap_or(-1);
    let source_count =
        read_i32(controller.saturating_add(BATTLE_DEPLOY_SOURCE_COUNT_OFFSET)).unwrap_or(-1);
    if count <= 0
        || count as usize > BATTLE_DEPLOY_MAX_ENTRIES
        || selected < 0
        || selected >= count
        || source_count <= 0
        || source_count as usize > BATTLE_DEPLOY_MAX_ENTRIES
    {
        reset_battle_deploy_speech();
        return;
    }
    let source_index = read_i32(
        controller
            .saturating_add(BATTLE_DEPLOY_FILTERED_INDICES_OFFSET)
            .saturating_add(selected as usize * 4),
    )
    .unwrap_or(-1);
    if source_index < 0 || source_index >= source_count {
        reset_battle_deploy_speech();
        return;
    }
    let source_entry = controller
        .saturating_add(BATTLE_DEPLOY_SOURCE_ENTRIES_OFFSET)
        .saturating_add(source_index as usize * BATTLE_DEPLOY_SOURCE_ENTRY_STRIDE);
    let character = read_usize(source_entry).unwrap_or(0);
    if character < 0x10000
        || !is_readable_range(character, BATTLE_CHARACTER_FACTION_OFFSET.saturating_add(1))
    {
        reset_battle_deploy_speech();
        return;
    }
    let unavailable =
        read_u32(source_entry.saturating_add(BATTLE_DEPLOY_SOURCE_UNAVAILABLE_OFFSET)).unwrap_or(0)
            != 0;
    let snapshot = BattleDeploySpeechSnapshot {
        manager,
        controller,
        selected,
        count,
        source_index,
        character,
        unavailable,
    };
    let should_speak = {
        let Ok(mut last) = BATTLE_DEPLOY_SPEECH_LAST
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

    let fallback = format!("Unit {}", selected + 1);
    let (name, class_name) = battle_character_identity(character, &fallback);
    let level =
        read_i16(character.saturating_add(BATTLE_CHARACTER_LEVEL_OFFSET)).unwrap_or(i16::MIN);
    let current_hp =
        read_i64(character.saturating_add(BATTLE_CHARACTER_CURRENT_HP_OFFSET)).unwrap_or(i64::MIN);
    let max_hp =
        read_i64(character.saturating_add(BATTLE_CHARACTER_MAX_HP_OFFSET)).unwrap_or(i64::MIN);
    let current_sp =
        read_i64(character.saturating_add(BATTLE_CHARACTER_CURRENT_SP_OFFSET)).unwrap_or(i64::MIN);
    let max_sp =
        read_i64(character.saturating_add(BATTLE_CHARACTER_MAX_SP_OFFSET)).unwrap_or(i64::MIN);
    let message = format_battle_deploy_unit_description(
        &name,
        class_name.as_deref(),
        selected as usize + 1,
        count as usize,
        unavailable,
        level,
        current_hp,
        max_hp,
        current_sp,
        max_sp,
    );
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_deploy_speak frame={} manager=0x{:X} controller=0x{:X} selected={} count={} source_index={} character=0x{:X} unavailable={} speech={} message={:?}",
        frame,
        manager,
        controller,
        selected,
        count,
        source_index,
        character,
        unavailable,
        spoken,
        message
    ));
}

pub(crate) fn battle_faction_label(faction: u8) -> &'static str {
    match faction {
        0 => "Ally",
        1 => "Enemy",
        2 => "Map object",
        _ => "Unknown unit",
    }
}

pub(crate) fn battle_result_unit_state(sample: &BattleResultUnitSample) -> BattleResultUnitState {
    BattleResultUnitState {
        character: sample.character,
        character_id: sample.character_id,
        faction: sample.faction,
        name: sample.name.clone(),
        current_hp: sample.current_hp,
        max_hp: sample.max_hp,
        current_sp: sample.current_sp,
        max_sp: sample.max_sp,
        level: sample.level,
        conditions: sample.conditions,
        tile_x: sample.tile_x,
        tile_y: sample.tile_y,
    }
}

pub(crate) fn battle_result_identity_matches(
    state: &BattleResultUnitState,
    sample: &BattleResultUnitSample,
) -> bool {
    state.character == sample.character && state.character_id == sample.character_id
}

pub(crate) fn update_battle_result_speech_state(
    state: &mut BattleResultSpeechState,
    manager: usize,
    frame: u64,
    samples: &[BattleResultUnitSample],
) -> Vec<PendingBattleHpSpeech> {
    if state.manager != manager {
        state.manager = manager;
        state.pending.clear();
        state.units = samples
            .iter()
            .map(|sample| (sample.slot, battle_result_unit_state(sample)))
            .collect();
        return Vec::new();
    }

    let mut next_units = HashMap::new();
    for sample in samples {
        if state.pending.get(&sample.slot).is_some_and(|pending| {
            pending.character != sample.character || pending.character_id != sample.character_id
        }) {
            state.pending.remove(&sample.slot);
        }
        if let Some(previous) = state.units.get(&sample.slot) {
            if battle_result_identity_matches(previous, sample) {
                if previous.current_hp != sample.current_hp
                    || previous.max_hp != sample.max_hp
                    || previous.current_sp != sample.current_sp
                    || previous.max_sp != sample.max_sp
                    || previous.level != sample.level
                    || previous.conditions != sample.conditions
                {
                    let replace = state.pending.get(&sample.slot).map_or(true, |pending| {
                        pending.character != sample.character
                            || pending.character_id != sample.character_id
                    });
                    if replace {
                        state.pending.insert(
                            sample.slot,
                            PendingBattleHpSpeech {
                                slot: sample.slot,
                                character: sample.character,
                                character_id: sample.character_id,
                                faction: sample.faction,
                                name: sample.name.clone(),
                                start_hp: previous.current_hp,
                                start_max_hp: previous.max_hp,
                                current_hp: sample.current_hp,
                                max_hp: sample.max_hp,
                                start_sp: previous.current_sp,
                                start_max_sp: previous.max_sp,
                                current_sp: sample.current_sp,
                                max_sp: sample.max_sp,
                                start_level: previous.level,
                                level: sample.level,
                                start_conditions: previous.conditions,
                                conditions: sample.conditions,
                                last_change_frame: frame,
                            },
                        );
                    } else if let Some(pending) = state.pending.get_mut(&sample.slot) {
                        pending.faction = sample.faction;
                        pending.name = sample.name.clone();
                        pending.current_hp = sample.current_hp;
                        pending.max_hp = sample.max_hp;
                        pending.current_sp = sample.current_sp;
                        pending.max_sp = sample.max_sp;
                        pending.level = sample.level;
                        pending.conditions = sample.conditions;
                        pending.last_change_frame = frame;
                    }
                    if state.pending.get(&sample.slot).is_some_and(|pending| {
                        pending.start_hp == pending.current_hp
                            && pending.start_max_hp == pending.max_hp
                            && pending.start_sp == pending.current_sp
                            && pending.start_max_sp == pending.max_sp
                            && pending.start_level == pending.level
                            && pending.start_conditions == pending.conditions
                    }) {
                        state.pending.remove(&sample.slot);
                    }
                }
            } else {
                state.pending.remove(&sample.slot);
            }
        }
        next_units.insert(sample.slot, battle_result_unit_state(sample));
    }
    state.units = next_units;
    if state.pending.is_empty() {
        return Vec::new();
    }
    let mut ready_slots = state
        .pending
        .iter()
        .filter(|(_, pending)| {
            frame.saturating_sub(pending.last_change_frame) >= BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES
        })
        .map(|(slot, _)| *slot)
        .collect::<Vec<_>>();
    ready_slots.sort_unstable();
    ready_slots
        .into_iter()
        .filter_map(|slot| state.pending.remove(&slot))
        .collect()
}

pub(crate) fn update_battle_enemy_movement_speech_state(
    state: &mut BattleEnemyMovementSpeechState,
    manager: usize,
    frame: u64,
    samples: &[BattleResultUnitSample],
) -> Vec<PendingBattleEnemyMovementSpeech> {
    if state.manager != manager {
        state.manager = manager;
        state.pending.clear();
        state.units = samples
            .iter()
            .map(|sample| (sample.slot, battle_result_unit_state(sample)))
            .collect();
        return Vec::new();
    }

    let mut next_units = HashMap::new();
    for sample in samples {
        if state.pending.get(&sample.slot).is_some_and(|pending| {
            pending.character != sample.character || pending.character_id != sample.character_id
        }) {
            state.pending.remove(&sample.slot);
        }

        if let Some(previous) = state.units.get(&sample.slot) {
            if battle_result_identity_matches(previous, sample) {
                let previous_tile_valid =
                    battle_tile_cell_index(previous.tile_x, previous.tile_y).is_some();
                let current_tile_valid =
                    battle_tile_cell_index(sample.tile_x, sample.tile_y).is_some();
                if sample.faction == 1
                    && sample.current_hp > 0
                    && previous_tile_valid
                    && current_tile_valid
                {
                    if previous.tile_x != sample.tile_x || previous.tile_y != sample.tile_y {
                        let replace = state.pending.get(&sample.slot).map_or(true, |pending| {
                            pending.character != sample.character
                                || pending.character_id != sample.character_id
                        });
                        if replace {
                            state.pending.insert(
                                sample.slot,
                                PendingBattleEnemyMovementSpeech {
                                    slot: sample.slot,
                                    character: sample.character,
                                    character_id: sample.character_id,
                                    name: sample.name.clone(),
                                    origin_x: previous.tile_x,
                                    origin_y: previous.tile_y,
                                    destination_x: sample.tile_x,
                                    destination_y: sample.tile_y,
                                    last_change_frame: frame,
                                },
                            );
                        } else if let Some(pending) = state.pending.get_mut(&sample.slot) {
                            pending.name = sample.name.clone();
                            pending.destination_x = sample.tile_x;
                            pending.destination_y = sample.tile_y;
                            pending.last_change_frame = frame;
                        }
                        if state.pending.get(&sample.slot).is_some_and(|pending| {
                            pending.origin_x == pending.destination_x
                                && pending.origin_y == pending.destination_y
                        }) {
                            state.pending.remove(&sample.slot);
                        }
                    }
                } else {
                    state.pending.remove(&sample.slot);
                }
            } else {
                state.pending.remove(&sample.slot);
            }
        }
        next_units.insert(sample.slot, battle_result_unit_state(sample));
    }
    state.units = next_units;

    // Do not carry a route through despawn, defeat, faction changes, or an
    // invalid/off-map coordinate. The destination must still be the unit's
    // authoritative current tile while the route settles.
    let units = &state.units;
    state.pending.retain(|slot, pending| {
        units.get(slot).is_some_and(|current| {
            current.character == pending.character
                && current.character_id == pending.character_id
                && current.faction == 1
                && current.current_hp > 0
                && battle_tile_cell_index(current.tile_x, current.tile_y).is_some()
                && current.tile_x == pending.destination_x
                && current.tile_y == pending.destination_y
        })
    });

    let mut ready_slots = state
        .pending
        .iter()
        .filter(|(_, pending)| {
            frame.saturating_sub(pending.last_change_frame)
                >= BATTLE_ENEMY_MOVEMENT_SPEECH_SETTLE_FRAMES
        })
        .map(|(slot, _)| *slot)
        .collect::<Vec<_>>();
    ready_slots.sort_unstable();
    ready_slots
        .into_iter()
        .filter_map(|slot| state.pending.remove(&slot))
        .collect()
}

pub(crate) fn format_battle_enemy_movement(event: &PendingBattleEnemyMovementSpeech) -> String {
    format!(
        "Enemy {} moved from tile {}, {} to tile {}, {}.",
        event.name, event.origin_x, event.origin_y, event.destination_x, event.destination_y
    )
}

pub(crate) unsafe fn battle_character_identity_if_available(
    character: usize,
) -> Option<(String, Option<String>)> {
    if character < 0x10000 {
        return None;
    }
    let class_name = read_c_string(
        character.saturating_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET),
        96,
    )
    .filter(|value| is_useful_menu_label(value));
    let display_name = choose_character_row_label(
        read_c_string(character.saturating_add(BATTLE_CHARACTER_NAME_OFFSET), 96),
        class_name.clone(),
    )?;
    let distinct_class = class_name.filter(|value| value != &display_name);
    Some((display_name, distinct_class))
}

pub(crate) fn resolve_battle_unit_identity(
    live: Option<(String, Option<String>)>,
    cached: Option<(String, Option<String>)>,
    fallback: &str,
) -> (String, Option<String>) {
    live.or(cached)
        .unwrap_or_else(|| (fallback.to_string(), None))
}

pub(crate) unsafe fn battle_character_identity(
    character: usize,
    fallback: &str,
) -> (String, Option<String>) {
    resolve_battle_unit_identity(
        battle_character_identity_if_available(character),
        None,
        fallback,
    )
}

pub(crate) unsafe fn battle_unit_identity(
    manager: usize,
    unit: &BattleUnitProbe,
) -> (String, Option<String>) {
    if let Some(name) = battle_geo_symbol_name(unit) {
        return (name, None);
    }
    let live = battle_character_identity_if_available(unit.character);
    let cached = if let Ok(mut cache) = BATTLE_UNIT_IDENTITY_CACHE
        .get_or_init(|| Mutex::new(BattleUnitIdentityCache::default()))
        .lock()
    {
        if cache.manager != manager {
            cache.manager = manager;
            cache.entries.clear();
        }
        if let Some(entry) = cache.entries.get(&unit.slot).filter(|entry| {
            entry.character == unit.character && entry.character_id == unit.character_id
        }) {
            Some((entry.name.clone(), entry.class_name.clone()))
        } else {
            None
        }
    } else {
        None
    };
    let fallback = format!("Unit {}", unit.slot + 1);
    let identity = resolve_battle_unit_identity(live.clone(), cached, &fallback);
    if live.is_some() {
        if let Ok(mut cache) = BATTLE_UNIT_IDENTITY_CACHE
            .get_or_init(|| Mutex::new(BattleUnitIdentityCache::default()))
            .lock()
        {
            if cache.manager != manager {
                cache.manager = manager;
                cache.entries.clear();
            }
            cache.entries.insert(
                unit.slot,
                BattleUnitIdentityCacheEntry {
                    character: unit.character,
                    character_id: unit.character_id,
                    name: identity.0.clone(),
                    class_name: identity.1.clone(),
                },
            );
        }
    }
    identity
}

pub(crate) unsafe fn current_battle_geo_symbol_effect_name(
    unit: &BattleUnitProbe,
) -> Option<String> {
    if !unit.geo_symbol {
        return None;
    }
    let base = module_base().ok()?;
    battle_geo_symbol_effect(base, unit.geo_effect_id)
}

pub(crate) fn reset_battle_result_speech() {
    clear_battle_hits();
    if let Ok(mut state) = BATTLE_RESULT_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleResultSpeechState::default()))
        .lock()
    {
        *state = BattleResultSpeechState::default();
    }
    if let Ok(mut state) = BATTLE_ENEMY_MOVEMENT_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleEnemyMovementSpeechState::default()))
        .lock()
    {
        *state = BattleEnemyMovementSpeechState::default();
    }
}

pub(crate) unsafe fn poll_battle_result_speech(
    frame: u64,
    base: usize,
    manager: usize,
    units: &[BattleUnitProbe],
) {
    let (mut hp_events, changing, samples) = {
        let Ok(mut state) = BATTLE_RESULT_SPEECH_STATE
            .get_or_init(|| Mutex::new(BattleResultSpeechState::default()))
            .lock()
        else {
            return;
        };
        let same_manager = state.manager == manager;
        let mut samples = Vec::new();
        for unit in units {
            if unit.current_hp < 0 || unit.max_hp <= 0 {
                continue;
            }
            let cached_name = (!unit.geo_symbol && same_manager)
                .then(|| state.units.get(&unit.slot))
                .flatten()
                .filter(|previous| {
                    previous.character == unit.character
                        && previous.character_id == unit.character_id
                })
                .map(|previous| previous.name.clone());
            let name = cached_name.unwrap_or_else(|| battle_unit_identity(manager, unit).0);
            samples.push(BattleResultUnitSample {
                slot: unit.slot,
                character: unit.character,
                character_id: unit.character_id,
                faction: unit.faction,
                name,
                current_hp: unit.current_hp,
                max_hp: unit.max_hp,
                current_sp: unit.current_sp,
                max_sp: unit.max_sp,
                level: unit.level,
                conditions: unit.conditions,
                tile_x: unit.tile_x,
                tile_y: unit.tile_y,
            });
        }
        let resource_events =
            update_battle_result_speech_state(&mut state, manager, frame, &samples);
        let changing = state.pending.keys().copied().collect::<HashSet<_>>();
        (resource_events, changing, samples)
    };
    let movement_events = {
        let Ok(mut state) = BATTLE_ENEMY_MOVEMENT_SPEECH_STATE
            .get_or_init(|| Mutex::new(BattleEnemyMovementSpeechState::default()))
            .lock()
        else {
            return;
        };
        update_battle_enemy_movement_speech_state(&mut state, manager, frame, &samples)
    };
    // Defeats matter most, so they come before anything that may be cut off.
    hp_events.sort_by_key(|event| !battle_result_is_defeat(event));
    let mut messages = hp_events
        .iter()
        .filter_map(|event| {
            if event.level > event.start_level {
                note_spoken_level(&event.name, event.level);
            }
            let source = take_battle_hit_source(base, event.slot, &samples);
            format_battle_result(event, &source)
        })
        .collect::<Vec<_>>();
    messages.extend(take_battle_actions_without_change(
        base, frame, &changing, &samples,
    ));
    messages.extend(movement_events.iter().map(format_battle_enemy_movement));
    if messages.is_empty() {
        return;
    }
    remember_battle_results(&messages);

    let message = messages.join(" ");
    let spoken = speak(&message, false);
    let hp_count = hp_events
        .iter()
        .filter(|event| event.start_hp != event.current_hp || event.start_max_hp != event.max_hp)
        .count();
    let sp_count = hp_events
        .iter()
        .filter(|event| event.start_sp != event.current_sp || event.start_max_sp != event.max_sp)
        .count();
    log_line(&format!(
        "battle_result_speak frame={} manager=0x{:X} events={} movements={} hp_events={} sp_events={} interrupt=false speech={} message={:?}",
        frame,
        manager,
        movement_events.len() + hp_events.len(),
        movement_events.len(),
        hp_count,
        sp_count,
        spoken,
        message
    ));
}

pub(crate) unsafe fn poll_battle_result_speech_runtime(frame: u64) {
    let Ok(base) = module_base() else {
        reset_battle_result_speech();
        return;
    };
    if !battle_is_running(base) {
        reset_battle_result_speech();
        return;
    }
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        reset_battle_result_speech();
        return;
    }
    if let Some(kind) = read_i32(manager.saturating_add(BATTLE_MANAGER_KIND_OFFSET)) {
        poll_battle_phase(frame, manager, kind);
    }
    if frame % BATTLE_RESULT_PROBE_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let (units, _) = build_battle_unit_probes(base, manager, None, 0);
    poll_battle_result_speech(frame, base, manager, &units);
}

pub(crate) fn format_battle_revenge_gauge(value: i16) -> Option<String> {
    if !(0..=10_000).contains(&value) {
        return None;
    }
    Some(match value {
        0 => "Revenge Gauge empty".to_string(),
        10_000 => "Revenge Gauge full".to_string(),
        _ => format!(
            "Revenge Gauge {} percent",
            ((i32::from(value) + 50) / 100).min(99)
        ),
    })
}

pub(crate) fn battle_facing_orientation(angle: i16) -> u8 {
    let normalized = (i32::from(angle) + 180).rem_euclid(360) - 180;
    match normalized {
        -45..=44 => 0,
        45..=134 => 1,
        135..=179 | -180..=-136 => 2,
        -135..=-46 => 3,
        _ => unreachable!("normalized battle-facing angle must be within -180..180"),
    }
}

pub(crate) fn battle_facing_direction_label(orientation: u8) -> &'static str {
    match orientation {
        0 => "toward increasing Y",
        1 => "toward increasing X",
        2 => "toward decreasing Y",
        3 => "toward decreasing X",
        _ => "in an unknown direction",
    }
}

pub(crate) unsafe fn format_battle_skill_anchor_announcement(
    base: usize,
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
    hovered_slots: &[usize],
    units: &[BattleUnitProbe],
    panel: Option<BattlePanel>,
    geo_panel: Option<BattleGeoColor>,
    tile_height: Option<i16>,
    origin_height: Option<i16>,
    narration: BattleTileNarration,
    primary_status: &str,
    area_panels: Option<&str>,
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
    let contents = format_battle_cursor_contents_announcement(
        base,
        manager,
        hovered_slots,
        units,
        panel,
        geo_panel,
        battle_unit_narration_detail(narration),
        true,
    );
    message.push(' ');
    if contents.eq_ignore_ascii_case("Empty.") {
        message.push_str("Anchor empty.");
    } else if contents.is_empty() {
        message.push_str("Anchor empty.");
    } else {
        message.push_str("Anchor: ");
        message.push_str(&contents);
    }
    if let Some(area_panels) = area_panels.filter(|detail| !detail.trim().is_empty()) {
        message.push(' ');
        message.push_str(area_panels.trim());
    }
    message
}

/// "HP 25 of 30, poisoned", or nothing for something without HP.
pub(crate) fn format_battle_unit_health(unit: &BattleUnitProbe) -> Option<String> {
    let mut parts = Vec::new();
    if unit.current_hp >= 0 && unit.max_hp >= 0 {
        parts.push(format!("HP {} of {}", unit.current_hp, unit.max_hp));
    }
    parts.extend(
        battle_condition_labels(unit.conditions)
            .into_iter()
            .map(str::to_string),
    );
    (!parts.is_empty()).then(|| parts.join(", "))
}

pub(crate) fn format_battle_unit_description(
    unit: &BattleUnitProbe,
    name: &str,
    class_name: Option<&str>,
    geo_effect_name: Option<&str>,
    is_active: bool,
    detailed: bool,
) -> String {
    let mut message = format!(
        "{} {}. Tile {}, {}.",
        battle_faction_label(unit.faction),
        name,
        unit.tile_x,
        unit.tile_y
    );
    if let Some(effect_name) = geo_effect_name {
        message.push_str(&format!(" Effect: {}.", effect_name));
    }
    if detailed || !unit.geo_symbol {
        if let Some(health) = format_battle_unit_health(unit) {
            message.push_str(&format!(" {health}."));
        }
    }
    if let Some(effect) = item_symbol_effect(unit.character_id) {
        message.push(' ');
        message.push_str(effect);
    }
    if is_active {
        message.push_str(" Active unit.");
    }
    if detailed && !unit.geo_symbol {
        if let Some(class_name) = class_name {
            message.push_str(&format!(" Class {}.", class_name));
        }
        if unit.level >= 0 {
            message.push_str(&format!(" Level {}.", unit.level));
        }
    }
    if let Some(elevation) = battle_accessible_elevation(unit.tile_height) {
        message.push_str(&format!(" Elevation {}.", elevation));
    }
    if !unit.geo_symbol {
        message.push_str(&format!(
            " Facing {}.",
            battle_facing_direction_label(battle_facing_orientation(unit.facing_angle))
        ));
    }
    if detailed {
        if !unit.geo_symbol && unit.current_sp >= 0 && unit.max_sp >= 0 {
            message.push_str(&format!(" SP {} of {}.", unit.current_sp, unit.max_sp));
        }
        if !unit.geo_symbol && unit.faction <= 1 {
            if let Some(revenge) = format_battle_revenge_gauge(unit.revenge_gauge) {
                message.push_str(&format!(" {}.", revenge));
            }
        }
    }
    message
}

pub(crate) fn preferred_battle_query_slot(snapshot: &BattleProbeSnapshot) -> Option<usize> {
    snapshot.hovered_slots.first().copied().or_else(|| {
        (snapshot.active_unit >= 0)
            .then_some(snapshot.active_unit as usize)
            .filter(|slot| snapshot.units.iter().any(|unit| unit.slot == *slot))
    })
}

pub(crate) fn selected_battle_query_unit(
    snapshot: &BattleProbeSnapshot,
) -> Option<(usize, &BattleUnitProbe)> {
    let selected_slot = BATTLE_QUERY_SELECTED_SLOT.load(Ordering::SeqCst);
    let index = (selected_slot != usize::MAX)
        .then_some(selected_slot)
        .and_then(|slot| snapshot.units.iter().position(|unit| unit.slot == slot))
        .or_else(|| {
            preferred_battle_query_slot(snapshot)
                .and_then(|slot| snapshot.units.iter().position(|unit| unit.slot == slot))
        })?;
    Some((index, &snapshot.units[index]))
}

pub(crate) fn cycled_battle_query_index(
    units: &[BattleUnitProbe],
    current_slot: Option<usize>,
    preferred_slot: Option<usize>,
    step: i8,
) -> Option<usize> {
    if units.is_empty() {
        return None;
    }
    if let Some(index) =
        current_slot.and_then(|slot| units.iter().position(|unit| unit.slot == slot))
    {
        return Some(if step < 0 {
            (index + units.len() - 1) % units.len()
        } else {
            (index + 1) % units.len()
        });
    }
    preferred_slot
        .and_then(|slot| units.iter().position(|unit| unit.slot == slot))
        .or_else(|| Some(if step < 0 { units.len() - 1 } else { 0 }))
}

pub(crate) unsafe fn cycle_battle_query_unit(frame: u64, snapshot: &BattleProbeSnapshot, step: i8) {
    let selected_slot = BATTLE_QUERY_SELECTED_SLOT.load(Ordering::SeqCst);
    let current_slot = (selected_slot != usize::MAX).then_some(selected_slot);
    let Some(index) = cycled_battle_query_index(
        &snapshot.units,
        current_slot,
        preferred_battle_query_slot(snapshot),
        step,
    ) else {
        let message = "No battle units are available.";
        let spoken = speak(message, true);
        log_line(&format!(
            "F11 battle unit query unavailable frame={} speech={}",
            frame, spoken
        ));
        return;
    };
    let unit = &snapshot.units[index];
    BATTLE_QUERY_SELECTED_SLOT.store(unit.slot, Ordering::SeqCst);
    CURSOR_IS_ON_EMPTY_TILE.store(false, Ordering::SeqCst);
    let (name, class_name) = battle_unit_identity(snapshot.root, unit);
    let geo_effect_name = current_battle_geo_symbol_effect_name(unit);
    let mut message = format_battle_unit_description(
        unit,
        &name,
        class_name.as_deref(),
        geo_effect_name.as_deref(),
        snapshot.active_unit >= 0 && snapshot.active_unit as usize == unit.slot,
        false,
    );
    append_battle_unit_surroundings(
        &mut message,
        unit,
        &snapshot.units,
        (index + 1, snapshot.units.len()),
    );
    let spoken = speak(&message, true);
    log_line(&format!(
        "F11 battle unit query frame={} direction={} manager=0x{:X} selected={} count={} slot={} faction={} speech={} message={:?}",
        frame,
        if step < 0 { "previous" } else { "next" },
        snapshot.root,
        index + 1,
        snapshot.units.len(),
        unit.slot,
        unit.faction,
        spoken,
        message
    ));
}

/// Ends a unit description, with "1 of 10" as the very last thing.
pub(crate) unsafe fn append_battle_unit_surroundings(
    message: &mut String,
    unit: &BattleUnitProbe,
    units: &[BattleUnitProbe],
    (ordinal, total): (usize, usize),
) {
    if let Some(position) = format_battle_tower_position(units, unit.slot) {
        message.push(' ');
        message.push_str(&position);
    }
    if let Some(hazard) = module_base()
        .ok()
        .and_then(|base| battle_tile_hazard(base, unit.tile_x, unit.tile_y))
    {
        message.push(' ');
        message.push_str(&hazard);
    }
    message.push_str(&format!(" {ordinal} of {total}."));
}

pub(crate) unsafe fn announce_selected_battle_unit(frame: u64, snapshot: &BattleProbeSnapshot) {
    let Some((index, unit)) = selected_battle_query_unit(snapshot) else {
        let message = "No battle units are available.";
        let spoken = speak(message, true);
        log_line(&format!(
            "F12 battle detail query unavailable frame={} speech={}",
            frame, spoken
        ));
        return;
    };
    BATTLE_QUERY_SELECTED_SLOT.store(unit.slot, Ordering::SeqCst);
    let (name, class_name) = battle_unit_identity(snapshot.root, unit);
    let geo_effect_name = current_battle_geo_symbol_effect_name(unit);
    let mut message = format_battle_unit_description(
        unit,
        &name,
        class_name.as_deref(),
        geo_effect_name.as_deref(),
        snapshot.active_unit >= 0 && snapshot.active_unit as usize == unit.slot,
        true,
    );
    if let Some(help) = module_base()
        .ok()
        .filter(|_| unit.geo_symbol)
        .and_then(|base| battle_geo_effect_help(base, unit.geo_effect_id))
    {
        message.push(' ');
        message.push_str(&help);
    }
    let looks = (!unit.geo_symbol)
        .then(|| character_appearance(unit.character))
        .flatten();
    if let Some(looks) = looks {
        push_sentence(&mut message, &looks);
    }
    append_battle_unit_surroundings(
        &mut message,
        unit,
        &snapshot.units,
        (index + 1, snapshot.units.len()),
    );
    let spoken = speak(&message, true);
    log_line(&format!(
        "F12 battle detail query frame={} manager=0x{:X} selected={} count={} slot={} faction={} speech={} message={:?}",
        frame,
        snapshot.root,
        index + 1,
        snapshot.units.len(),
        unit.slot,
        unit.faction,
        spoken,
        message
    ));
}

pub(crate) unsafe fn poll_battle_probe(frame: u64) {
    if !battle_ui_trace_active() || frame % BATTLE_GLOBAL_PROBE_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let root = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if root < 0x10000 {
        return;
    }
    let Some(snapshot) = build_battle_probe_snapshot(base, root, true) else {
        return;
    };

    let (units_changed, grid_changed, tile_flags_grid_changed) = {
        let Ok(mut last) = battle_probe_last().lock() else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            return;
        }
        let units_changed = last
            .as_ref()
            .map(|previous| previous.units != snapshot.units)
            .unwrap_or(true);
        let grid_changed = last
            .as_ref()
            .map(|previous| previous.grid != snapshot.grid)
            .unwrap_or(true);
        let tile_flags_grid_changed = last
            .as_ref()
            .map(|previous| previous.tile_flags_grid != snapshot.tile_flags_grid)
            .unwrap_or(true);
        *last = Some(snapshot.clone());
        (units_changed, grid_changed, tile_flags_grid_changed)
    };

    let hovered = snapshot
        .hovered_slots
        .iter()
        .map(|slot| slot.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let resolution_tail = snapshot
        .resolution_tail
        .iter()
        .enumerate()
        .map(|(index, value)| {
            format!(
                "+0x{:X}=0x{:08X}",
                BATTLE_RESOLUTION_TAIL_OFFSET + index * 4,
                value
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let cursor_world_x = f32::from_bits(snapshot.cursor_world_bits[0]);
    let cursor_world_height = f32::from_bits(snapshot.cursor_world_bits[1]);
    let cursor_world_y = f32::from_bits(snapshot.cursor_world_bits[2]);
    log_line(&format!(
        "battle_probe frame={} source=global manager=0x{:X} cursor=({},{}) cursor_world=({:.3},{:.3},{:.3}) height={} tile_flags=0x{:02X} active_state=0x{:X} manager_kind={} active_unit={} previous_unit={} resolution=0x{:X} source_first={} source_count={} target_first={} target_count={} action_id=0x{:08X} action_record=0x{:X} resolution_tail=[{}] scene_kind={} base_panel={} hovered=[{}] camera_preset={} state={} input_flag=0x{:02X} manager_header={} units={}",
        frame,
        snapshot.root,
        snapshot.cursor_x,
        snapshot.cursor_y,
        cursor_world_x,
        cursor_world_height,
        cursor_world_y,
        snapshot.cursor_height,
        snapshot.tile_flags,
        snapshot.active_state,
        snapshot.manager_kind,
        snapshot.active_unit,
        snapshot.previous_unit,
        snapshot.action,
        snapshot.resolution_first_source,
        snapshot.resolution_source_count,
        snapshot.resolution_first_target,
        snapshot.resolution_target_count,
        snapshot.resolution_action_id as u32,
        snapshot.resolution_action_record,
        resolution_tail,
        snapshot.scene_kind,
        snapshot.base_panel,
        hovered,
        snapshot.camera_preset,
        snapshot.state_global,
        snapshot.input_flag,
        format_hex_bytes(&snapshot.manager_header),
        snapshot.units.len()
    ));

    if grid_changed {
        let histogram = snapshot
            .grid
            .histogram
            .iter()
            .map(|(value, count)| format!("{}:{}", value, count))
            .collect::<Vec<_>>()
            .join(",");
        let samples = snapshot
            .grid
            .samples
            .iter()
            .map(|(x, y, value)| format!("({},{})={}", x, y, value))
            .collect::<Vec<_>>()
            .join(",");
        log_line(&format!(
            "battle_grid frame={} kind=manager_i16 offset=0x{:X} pointer=0x{:X} hash=0x{:016X} histogram=[{}] non_dominant_samples=[{}]",
            frame,
            BATTLE_MANAGER_GRID_OFFSET,
            snapshot.grid.pointer,
            snapshot.grid.hash,
            histogram,
            samples
        ));
    }

    if tile_flags_grid_changed {
        let histogram = snapshot
            .tile_flags_grid
            .histogram
            .iter()
            .map(|(value, count)| format!("{}:{}", value, count))
            .collect::<Vec<_>>()
            .join(",");
        let samples = snapshot
            .tile_flags_grid
            .samples
            .iter()
            .map(|(x, y, value)| format!("({},{})={}", x, y, value))
            .collect::<Vec<_>>()
            .join(",");
        log_line(&format!(
            "battle_tile_flags frame={} kind=global_u8 offset=0x{:X} pointer=0x{:X} hash=0x{:016X} histogram=[{}] non_dominant_samples=[{}]",
            frame,
            BATTLE_TILE_FLAGS_OFFSET,
            snapshot.tile_flags_grid.pointer,
            snapshot.tile_flags_grid.hash,
            histogram,
            samples
        ));
    }

    if units_changed {
        for unit in snapshot.units.iter() {
            let world_x = f32::from_bits(unit.world_bits[0]);
            let world_height = f32::from_bits(unit.world_bits[1]);
            let world_y = f32::from_bits(unit.world_bits[2]);
            let ascii = if unit.character >= 0x10000 {
                summarize_memory(unit.character as *const u8, 0x4750, 12)
            } else {
                "<no character object>".to_string()
            };
            log_line(&format!(
                "battle_unit frame={} slot={} actor=0x{:X} character=0x{:X} character_id={} class_id={} faction={} level={} throw@+0x2E21={} tile=({},{}) world=({:.3},{:.3},{:.3}) facing_angle@+0x2C2={} facing_orientation={} facing_direction={:?} hp={}/{} sp={}/{} revenge_gauge@+0x35BC={}/10000 flags=[{:016X},{:016X},{:016X},{:016X}] ascii={}",
                frame,
                unit.slot,
                unit.actor,
                unit.character,
                unit.character_id,
                unit.class_id,
                unit.faction,
                unit.level,
                unit.throw_range,
                unit.tile_x,
                unit.tile_y,
                world_x,
                world_height,
                world_y,
                unit.facing_angle,
                battle_facing_orientation(unit.facing_angle),
                battle_facing_direction_label(battle_facing_orientation(unit.facing_angle)),
                unit.current_hp,
                unit.max_hp,
                unit.current_sp,
                unit.max_sp,
                unit.revenge_gauge,
                unit.flag_block[0],
                unit.flag_block[1],
                unit.flag_block[2],
                unit.flag_block[3],
                ascii
            ));
        }
    }
}

pub(crate) unsafe fn install_battle_deploy_update_relocated_hook(
    target: *mut u8,
    detour: *mut c_void,
) -> Result<*mut c_void, String> {
    let expected_prefix = [
        0x40u8, 0x53, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00, 0x48, 0x8B, 0xD9, 0x48, 0x8B, 0x0D,
    ];
    for (index, byte) in expected_prefix.iter().enumerate() {
        if ptr::read(target.add(index)) != *byte {
            return Err(format!(
                "battle-deploy prologue mismatch at +0x{:X}: expected 0x{:02X}",
                index, byte
            ));
        }
    }

    let disp = ptr::read_unaligned(target.add(15) as *const i32) as isize;
    let rip_after_mov = target.add(BATTLE_DEPLOY_UPDATE_PATCH_LEN) as isize;
    let absolute_source = rip_after_mov.wrapping_add(disp) as usize;
    let trampoline_size = 12 + 13 + 14;
    let trampoline = VirtualAlloc(
        ptr::null_mut(),
        trampoline_size,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_EXECUTE_READWRITE,
    ) as *mut u8;
    if trampoline.is_null() {
        return Err("VirtualAlloc failed for battle-deploy trampoline".to_string());
    }

    ptr::copy_nonoverlapping(target, trampoline, 12);
    ptr::write(trampoline.add(12), 0x48u8);
    ptr::write(trampoline.add(13), 0xB9u8);
    ptr::write_unaligned(trampoline.add(14) as *mut usize, absolute_source);
    ptr::write(trampoline.add(22), 0x48u8);
    ptr::write(trampoline.add(23), 0x8Bu8);
    ptr::write(trampoline.add(24), 0x09u8);
    write_abs_jmp(
        trampoline.add(25),
        target.add(BATTLE_DEPLOY_UPDATE_PATCH_LEN) as *mut c_void,
    );
    FlushInstructionCache(
        GetCurrentProcess(),
        trampoline as *const c_void,
        trampoline_size,
    );

    let mut old_protect: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        BATTLE_DEPLOY_UPDATE_PATCH_LEN,
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return Err("VirtualProtect enable-write failed for battle-deploy hook".to_string());
    }

    write_abs_jmp(target, detour);
    for index in 14..BATTLE_DEPLOY_UPDATE_PATCH_LEN {
        ptr::write(target.add(index), 0x90u8);
    }
    FlushInstructionCache(
        GetCurrentProcess(),
        target as *const c_void,
        BATTLE_DEPLOY_UPDATE_PATCH_LEN,
    );

    let mut ignored: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        BATTLE_DEPLOY_UPDATE_PATCH_LEN,
        old_protect,
        &mut ignored,
    ) == 0
    {
        return Err("VirtualProtect restore failed for battle-deploy hook".to_string());
    }

    log_line(&format!(
        "battle-deploy relocated trampoline absolute_source=0x{:X}",
        absolute_source
    ));
    Ok(trampoline as *mut c_void)
}

pub(crate) unsafe extern "system" fn hooked_battle_deploy_update(controller: usize) {
    let call = BATTLE_DEPLOY_UPDATE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let previous = BATTLE_DEPLOY_CONTROLLER.swap(controller, Ordering::SeqCst);
    let original = BATTLE_DEPLOY_UPDATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: BattleDeployUpdateFn = std::mem::transmute(original);
        original_fn(controller);
    }
    if call <= 3 || previous != controller {
        log_line(&format!(
            "battle_deploy_update captured call={} frame={} controller=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            controller
        ));
    }
}

pub(crate) fn install_battle_skill_dispatch_hook() -> Result<(), String> {
    if BATTLE_SKILL_DISPATCH_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + BATTLE_SKILL_DISPATCH_OFFSET) as *mut u8;
        let expected = [
            0x48u8, 0x89, 0x5C, 0x24, 0x10, 0x55, 0x48, 0x8D, 0x6C, 0x24, 0xB0, 0x48, 0x81, 0xEC,
            0x50, 0x01, 0x00, 0x00,
        ];
        for (index, expected_byte) in expected.iter().enumerate() {
            let actual = ptr::read(target.add(index));
            if actual != *expected_byte {
                return Err(format!(
                    "battle-skill dispatcher prologue mismatch at +0x{:X}: expected 0x{:02X}, got 0x{:02X}",
                    index, expected_byte, actual
                ));
            }
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_battle_skill_dispatch as *mut c_void,
            BATTLE_SKILL_DISPATCH_PATCH_LEN,
        )?;
        BATTLE_SKILL_DISPATCH_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        BATTLE_SKILL_DISPATCH_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "battle skill dispatcher hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_battle_skill_dispatch(controller: usize, phase: u32) {
    let call = BATTLE_SKILL_DISPATCH_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let previous = BATTLE_SKILL_CONTROLLER.swap(controller, Ordering::SeqCst);
    BATTLE_SKILL_DISPATCH_FRAME.store(PRESENT_FRAMES.load(Ordering::SeqCst), Ordering::SeqCst);
    let original = BATTLE_SKILL_DISPATCH_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: BattleSkillDispatchFn = std::mem::transmute(original);
        original_fn(controller, phase);
    }
    if call <= 3 || previous != controller {
        log_line(&format!(
            "battle_skill_dispatch captured call={} frame={} controller=0x{:X} phase={}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            controller,
            phase
        ));
    }
}
