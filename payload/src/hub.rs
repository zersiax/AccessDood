//! Hub destinations and remote activation.

use super::*;

pub(crate) const HUB_ACTIVATE_OFFSET: usize = 0x6A_74C0;

pub(crate) const HUB_ACTIVATE_PATCH_LEN: usize = 17;

pub(crate) const HUB_ROOM_ACTOR_DIAGNOSTIC_LIMIT: usize = 32;

pub(crate) type HubActivateFn = unsafe extern "system" fn(usize) -> i32;

pub(crate) static HUB_ACTIVATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static HUB_ACTIVATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static HUB_ACTIVATE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static HUB_INTERACTABLE_ACTORS: OnceLock<Mutex<Vec<HubInteractableActor>>> =
    OnceLock::new();

pub(crate) static HUB_INTERACTABLE_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) fn town_destination_label(destination: &TownDestination) -> String {
    format!(
        "{} ({}, {})",
        destination.name_en, destination.x, destination.y
    )
}

pub(crate) fn nearest_town_destinations(x: i32, y: i32, limit: usize) -> Vec<TownDestination> {
    let mut destinations = town_destination_catalog().to_vec();
    destinations.sort_by_key(|destination| {
        let dx = i64::from(destination.x) - i64::from(x);
        let dy = i64::from(destination.y) - i64::from(y);
        dx * dx + dy * dy
    });
    destinations.truncate(limit);
    destinations
}

pub(crate) fn hub_interactable_actors() -> &'static Mutex<Vec<HubInteractableActor>> {
    HUB_INTERACTABLE_ACTORS.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn matching_town_destination(
    event_id: i32,
    character_id: i32,
) -> Option<(usize, &'static TownDestination)> {
    let catalog = town_destination_catalog();
    catalog
        .iter()
        .enumerate()
        .find(|(_, destination)| {
            destination.shop_type == event_id && destination.character_id == character_id
        })
        .or_else(|| {
            catalog
                .iter()
                .enumerate()
                .find(|(_, destination)| destination.shop_type == event_id)
        })
}

pub(crate) fn preferred_hub_interactable_index(
    candidates: &[HubInteractableActor],
) -> Option<usize> {
    candidates
        .iter()
        .position(|candidate| {
            town_destination_catalog()
                .get(candidate.destination_index)
                .is_some_and(|destination| destination.name_en == "Dimension Guide")
        })
        .or_else(|| (!candidates.is_empty()).then_some(0))
}

pub(crate) fn cycled_hub_interactable_index(
    candidates: &[HubInteractableActor],
    previous: Option<&HubInteractableActor>,
    step: i8,
) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }
    if step == 0 {
        return preferred_hub_interactable_index(candidates);
    }

    // Chests and passers-by can share everything but their slot.
    let current = previous.and_then(|previous| {
        candidates.iter().position(|candidate| {
            candidate.event_id == previous.event_id
                && candidate.character_id == previous.character_id
                && (candidate.destination().is_some() || candidate.slot == previous.slot)
        })
    });
    current
        .map(|index| {
            if step < 0 {
                (index + candidates.len() - 1) % candidates.len()
            } else {
                (index + 1) % candidates.len()
            }
        })
        .or_else(|| preferred_hub_interactable_index(candidates))
}

pub(crate) fn is_treasure_chest(event_id: i32, character_id: i32) -> bool {
    event_id == 0 && (5000..5010).contains(&character_id)
}

/// Things in the hub that can be looked at. The game gives them no names.
pub(crate) fn hub_object_name(event_id: i32) -> Option<&'static str> {
    Some(match event_id {
        7_000_000 => "Killia's portrait",
        7_000_050 => "Dusty corner",
        7_000_100 => "Request board",
        7_000_150 => "Smelly corner",
        7_000_200 => "Colorful medicine",
        7_000_250 => "Something like Red Magnus",
        7_000_300 => "Heap of scraps",
        7_000_350 => "Cooking pot",
        7_000_400 => "Nether Research Ship Ranger",
        7_000_450 => "Nether Research Ship Endurance",
        7_000_500 => "Nether Research Ship Lazarus",
        _ => return None,
    })
}

/// The event of everyone who stands around in the hub without a role there.
pub(crate) const PASSER_BY_EVENT_ID: i32 = 3_200_000;
const ACTOR_NOT_TOUCHABLE_OFFSET: usize = 0x11F1;

impl HubInteractableActor {
    pub(crate) fn is_object(&self) -> bool {
        hub_object_name(self.event_id).is_some()
    }

    /// Shops and residents in the game's order, then other people, then
    /// objects, then chests.
    fn list_position(&self) -> (u8, usize, usize) {
        if self.is_treasure_chest() {
            (3, 0, self.slot)
        } else if self.is_object() {
            (2, self.event_id as usize, self.slot)
        } else if let Some(destination) = self.destination() {
            (0, destination.row_index, self.slot)
        } else {
            (1, 0, self.slot)
        }
    }

    pub(crate) fn is_treasure_chest(&self) -> bool {
        is_treasure_chest(self.event_id, self.character_id)
    }

    fn destination(&self) -> Option<&'static TownDestination> {
        town_destination_catalog().get(self.destination_index)
    }

    pub(crate) fn accessible_name(&self) -> &str {
        match (&self.name, self.destination()) {
            (Some(name), _) => name,
            (None, Some(destination)) => hub_destination_accessible_name(destination),
            (None, None) => "Treasure chest",
        }
    }

    fn catalog_name(&self) -> &'static str {
        self.destination()
            .map_or("<none>", |destination| destination.name_en.as_str())
    }
}

pub(crate) unsafe fn hub_actor_character_id(actor: usize) -> Option<i32> {
    let character = read_usize(actor.saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)).unwrap_or(0);
    if character >= 0x10000 {
        if let Some(character_id) = read_i32(character.saturating_add(HUB_CHARACTER_ID_OFFSET)) {
            return Some(character_id);
        }
    }
    read_i32(actor.saturating_add(HUB_ACTOR_FALLBACK_CHARACTER_ID_OFFSET))
}

pub(crate) fn record_hub_activation_provenance(frame: u64, event_id: Option<i32>, source: &str) {
    clear_strategy_assembly_room_actor_selection();
    let event_id = event_id.unwrap_or(i32::MIN);
    HUB_ACTIVATE_LAST_EVENT_ID.store(event_id, Ordering::SeqCst);
    HUB_ACTIVATE_LAST_FRAME.store(frame, Ordering::SeqCst);
    log_line(&format!(
        "hub_activation_provenance frame={} source={} event_id={}",
        frame, source, event_id
    ));
}

pub(crate) fn hub_actor_event_like_fields(bytes: &[u8]) -> Vec<(usize, i32)> {
    bytes
        .chunks_exact(4)
        .enumerate()
        .filter_map(|(index, bytes)| {
            let value = i32::from_le_bytes(bytes.try_into().ok()?);
            (1_000_000..=9_999_999)
                .contains(&value)
                .then_some((index * 4, value))
        })
        .take(16)
        .collect()
}

pub(crate) unsafe fn log_unmapped_hub_actor_inventory(frame: u64, pool: usize) {
    let module = module_base().ok();
    let mut logged = 0usize;
    for slot in 0..HUB_ACTOR_POOL_COUNT {
        if logged >= HUB_ROOM_ACTOR_DIAGNOSTIC_LIMIT {
            break;
        }
        let actor = pool.saturating_add(slot.saturating_mul(HUB_ACTOR_STRIDE));
        let active_raw = read_i32(actor.saturating_add(HUB_ACTOR_ACTIVE_OFFSET));
        if !active_raw.is_some_and(|value| value & 0xff != 0) {
            continue;
        }
        logged += 1;
        let vtable = read_usize(actor);
        let probable_vtable = module
            .zip(vtable)
            .is_some_and(|(module, vtable)| is_probable_game_vtable(vtable, module));
        let event_id = read_i32(actor.saturating_add(HUB_ACTOR_EVENT_ID_OFFSET));
        let character =
            read_usize(actor.saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)).unwrap_or(0);
        let character_id = hub_actor_character_id(actor);
        let name = (character >= 0x10000)
            .then(|| status_page_character_name(character))
            .flatten();
        let class_name = (character >= 0x10000)
            .then(|| {
                read_c_string(
                    character.saturating_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET),
                    96,
                )
            })
            .flatten();
        let world = read_f32_triple_at(actor.saturating_add(BATTLE_ACTOR_WORLD_X_OFFSET));
        let facing = read_i16(actor.saturating_add(BATTLE_ACTOR_FACING_ANGLE_OFFSET));
        let event_like = read_memory_snapshot(actor, HUB_ACTOR_STRIDE)
            .map(|bytes| {
                hub_actor_event_like_fields(&bytes)
                    .iter()
                    .map(|(offset, value)| format!("+0x{:X}={}", offset, value))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        log_line(&format!(
            "room_actor_probe frame={} rank={} slot={} actor=0x{:X} active={:?} vtable={:?} probable_vtable={} event_id={:?} character=0x{:X} character_id={:?} name={:?} class={:?} world_x_height_y={:?} facing_angle={:?} event_like=[{}]",
            frame,
            logged,
            slot,
            actor,
            active_raw,
            vtable,
            probable_vtable,
            event_id,
            character,
            character_id,
            name,
            class_name,
            world,
            facing,
            event_like
        ));
    }
    log_line(&format!(
        "room_actor_probe_complete frame={} pool=0x{:X} logged={} limit={} {}",
        frame,
        pool,
        logged,
        HUB_ROOM_ACTOR_DIAGNOSTIC_LIMIT,
        module
            .map(|base| rest_area_diagnostics(base))
            .unwrap_or_default()
    ));
}

pub(crate) unsafe fn collect_hub_interactable_actors(
) -> Result<(usize, usize, Vec<HubInteractableActor>), String> {
    let module = module_base()?;
    let pool = module
        .checked_add(HUB_ACTOR_POOL_OFFSET)
        .ok_or("hub actor pool address overflow")?;
    let last_actor = pool
        .checked_add(
            HUB_ACTOR_POOL_COUNT
                .saturating_sub(1)
                .checked_mul(HUB_ACTOR_STRIDE)
                .ok_or("hub actor pool size overflow")?,
        )
        .ok_or("hub actor pool end overflow")?;
    let first_probe = pool
        .checked_add(HUB_ACTOR_ACTIVE_OFFSET)
        .ok_or("hub actor first probe overflow")?;
    let last_probe = last_actor
        .checked_add(HUB_ACTOR_EVENT_ID_OFFSET)
        .ok_or("hub actor last probe overflow")?;
    if !is_readable_range(first_probe, size_of::<i32>())
        || !is_readable_range(last_probe, size_of::<i32>())
    {
        return Err(format!("hub actor pool is unreadable: 0x{:X}", pool));
    }

    let in_rest_area = in_item_world_rest_area(module);
    let in_hub = read_u8(module + GAME_SCENE_KIND_GLOBAL_OFFSET) == Some(0) || in_rest_area;
    let mut active_slots = 0usize;
    let mut candidates = Vec::new();
    for slot in 0..HUB_ACTOR_POOL_COUNT {
        let actor = pool.saturating_add(slot.saturating_mul(HUB_ACTOR_STRIDE));
        let active = read_i32(actor.saturating_add(HUB_ACTOR_ACTIVE_OFFSET))
            .is_some_and(|value| value & 0xff != 0);
        if !active {
            continue;
        }
        active_slots += 1;

        let Some(event_id) = read_i32(actor.saturating_add(HUB_ACTOR_EVENT_ID_OFFSET)) else {
            continue;
        };
        let Some(character_id) = hub_actor_character_id(actor) else {
            continue;
        };
        if in_hub && is_treasure_chest(event_id, character_id) {
            candidates.push(HubInteractableActor {
                slot,
                address: actor,
                event_id,
                character_id,
                destination_index: usize::MAX,
                name: None,
            });
            continue;
        }
        if event_id <= 0 {
            continue;
        }
        if in_rest_area {
            if let Some(name) = rest_area_person_name(actor) {
                candidates.push(HubInteractableActor {
                    slot,
                    address: actor,
                    event_id,
                    character_id,
                    destination_index: usize::MAX,
                    name: Some(name),
                });
            }
            continue;
        }
        if in_hub {
            let name = if event_id == PASSER_BY_EVENT_ID {
                // The player's own character and whoever can't be spoken to.
                let touchable = read_u8(actor + ACTOR_NOT_TOUCHABLE_OFFSET) == Some(0);
                touchable.then(|| rest_area_person_name(actor)).flatten()
            } else {
                hub_object_name(event_id).map(str::to_string)
            };
            if name.is_some() {
                candidates.push(HubInteractableActor {
                    slot,
                    address: actor,
                    event_id,
                    character_id,
                    destination_index: usize::MAX,
                    name,
                });
                continue;
            }
        }
        let Some((destination_index, destination)) =
            matching_town_destination(event_id, character_id)
        else {
            continue;
        };
        if destination.character_id != character_id {
            continue;
        }

        candidates.push(HubInteractableActor {
            slot,
            address: actor,
            event_id,
            character_id,
            destination_index,
            name: None,
        });
    }

    candidates.sort_unstable_by_key(HubInteractableActor::list_position);
    Ok((pool, active_slots, candidates))
}

pub(crate) unsafe fn refresh_hub_interactable_actors(frame: u64, step: i8, announce: bool) -> bool {
    let previous_selected = HUB_INTERACTABLE_SELECTED.load(Ordering::SeqCst);
    let previous_candidates = hub_interactable_actors()
        .lock()
        .map(|cache| cache.clone())
        .unwrap_or_default();
    let previous_candidate = previous_candidates.get(previous_selected);
    let (pool, active_slots, candidates) = match collect_hub_interactable_actors() {
        Ok(result) => result,
        Err(error) => {
            HUB_INTERACTABLE_SELECTED.store(usize::MAX, Ordering::SeqCst);
            clear_strategy_assembly_room_actor_selection();
            if announce {
                HUB_INTERACTABLE_LAST_EXPLICIT_FRAME.store(0, Ordering::SeqCst);
            }
            if let Ok(mut cache) = hub_interactable_actors().lock() {
                cache.clear();
            }
            log_line(&format!(
                "hub interactable scan failed frame={} source={} reason={}",
                frame,
                if announce { "F11" } else { "F12" },
                error
            ));
            if announce {
                let spoken = speak("No hub interactables are available.", true);
                log_line(&format!(
                    "hub interactable selection speech returned {}",
                    spoken
                ));
            }
            return false;
        }
    };

    let selected =
        cycled_hub_interactable_index(&candidates, previous_candidate, step).unwrap_or(usize::MAX);
    let list_changed = previous_candidates != candidates;
    HUB_INTERACTABLE_SELECTED.store(selected, Ordering::SeqCst);
    if let Ok(mut cache) = hub_interactable_actors().lock() {
        *cache = candidates.clone();
    }

    let action = if step < 0 {
        "previous"
    } else if step > 0 {
        "next"
    } else {
        "preferred"
    };
    log_line(&format!(
        "{} hub interactable scan frame={} action={} pool=0x{:X} slots={} active={} matched={} list_changed={} selected={}",
        if announce { "F11" } else { "F12" },
        frame,
        action,
        pool,
        HUB_ACTOR_POOL_COUNT,
        active_slots,
        candidates.len(),
        list_changed,
        if selected == usize::MAX {
            "none".to_string()
        } else {
            (selected + 1).to_string()
        }
    ));
    if list_changed {
        for (index, candidate) in candidates.iter().enumerate() {
            log_line(&format!(
                "hub_interactable_actor rank={} selected={} slot={} actor=0x{:X} event_id={} character_id={} name={:?} catalog_name={:?}",
                index + 1,
                index == selected,
                candidate.slot,
                candidate.address,
                candidate.event_id,
                candidate.character_id,
                candidate.accessible_name(),
                candidate.catalog_name()
            ));
        }
    }

    if selected == usize::MAX
        && active_slots > 0
        && candidates.is_empty()
        && strategy_assembly_activation_is_current()
        && !STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.load(Ordering::SeqCst)
        && !ui_owner_heartbeat_is_current(
            frame,
            STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst),
        )
        && refresh_strategy_assembly_room_actors(frame, pool, step, announce)
    {
        return true;
    }

    if selected == usize::MAX {
        clear_strategy_assembly_room_actor_selection();
        if announce {
            HUB_INTERACTABLE_LAST_EXPLICIT_FRAME.store(0, Ordering::SeqCst);
        }
        if announce {
            let room_probe = active_slots > 0 && candidates.is_empty();
            if room_probe {
                log_unmapped_hub_actor_inventory(frame, pool);
            }
            let message = if room_probe {
                "This room's destinations are not mapped yet. Diagnostics recorded."
            } else {
                "No hub interactables are available."
            };
            let spoken = speak(message, true);
            log_line(&format!(
                "hub interactable selection speech returned {} for {:?}",
                spoken, message
            ));
        }
        return false;
    }

    clear_strategy_assembly_room_actor_selection();
    let name = candidates[selected].accessible_name();
    if announce {
        HUB_INTERACTABLE_LAST_EXPLICIT_FRAME.store(frame, Ordering::SeqCst);
    }
    log_line(&format!(
        "hub_interactable_selection frame={} direction={} selected={} count={} name={:?}",
        frame,
        action,
        selected + 1,
        candidates.len(),
        name
    ));
    if announce {
        let message = format!("{}, {} of {}", name, selected + 1, candidates.len());
        let spoken = speak(&message, true);
        log_line(&format!(
            "hub interactable selection speech returned {} for {:?}",
            spoken, message
        ));
    }
    true
}

pub(crate) unsafe fn activate_selected_hub_interactable(frame: u64) {
    let mut selected = HUB_INTERACTABLE_SELECTED.load(Ordering::SeqCst);
    let mut candidate = hub_interactable_actors()
        .lock()
        .ok()
        .and_then(|cache| cache.get(selected).cloned());
    if candidate.is_none() {
        refresh_hub_interactable_actors(frame, 0, false);
        selected = HUB_INTERACTABLE_SELECTED.load(Ordering::SeqCst);
        candidate = hub_interactable_actors()
            .lock()
            .ok()
            .and_then(|cache| cache.get(selected).cloned());
    }
    let Some(candidate) = candidate else {
        if activate_selected_strategy_assembly_room_actor(frame) {
            return;
        }
        log_line(&format!(
            "F12 hub remote activation rejected frame={} reason=no_valid_interactable",
            frame
        ));
        let _ = speak("No hub interactable is selected. Press F11 first.", true);
        return;
    };

    let active = read_i32(candidate.address.saturating_add(HUB_ACTOR_ACTIVE_OFFSET))
        .is_some_and(|value| value & 0xff != 0);
    let current_event = read_i32(candidate.address.saturating_add(HUB_ACTOR_EVENT_ID_OFFSET));
    let current_character = hub_actor_character_id(candidate.address);
    if !active
        || current_event != Some(candidate.event_id)
        || current_character != Some(candidate.character_id)
    {
        log_line(&format!(
            "F12 hub remote activation rejected frame={} actor=0x{:X} reason=stale active={} event={:?}/{} character={:?}/{}",
            frame,
            candidate.address,
            active,
            current_event,
            candidate.event_id,
            current_character,
            candidate.character_id
        ));
        let _ = speak(
            "The selected hub interactable changed. Press F11 to refresh.",
            true,
        );
        return;
    }

    if candidate.is_treasure_chest() {
        let _ = speak("Treasure chest. Press G to walk there.", true);
        return;
    }

    let original = HUB_ACTIVATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        log_line(&format!(
            "F12 hub remote activation rejected frame={} reason=activation_hook_unavailable",
            frame
        ));
        let _ = speak("Hub activation is unavailable.", true);
        return;
    }
    let name = candidate.accessible_name();
    log_line(&format!(
        "F12 hub remote activation request frame={} selected={} slot={} actor=0x{:X} event_id={} character_id={} name={:?} catalog_name={:?}",
        frame,
        selected + 1,
        candidate.slot,
        candidate.address,
        candidate.event_id,
        candidate.character_id,
        name,
        candidate.catalog_name()
    ));
    let opening = if candidate.is_object() {
        format!("Looking at {name}.")
    } else if candidate.name.is_some() {
        format!("Talking to {name}.")
    } else {
        format!("Opening {name}.")
    };
    let spoken = speak(&opening, true);
    log_line(&format!(
        "hub interactable activation speech returned {} for {:?}",
        spoken, opening
    ));
    clear_facility_ui_context();
    record_hub_activation_provenance(frame, Some(candidate.event_id), "F12_remote");
    note_activated_character(Some(candidate.character_id));
    let original_fn: HubActivateFn = std::mem::transmute(original);
    let result = original_fn(candidate.address);
    log_line(&format!(
        "F12 hub remote activation returned frame={} actor=0x{:X} event_id={} result={}",
        frame, candidate.address, candidate.event_id, result
    ));
    // Portrait scenes report a failure here and still open a moment later.
    if let Ok(mut pending) = PENDING_HUB_ACTIVATION.lock() {
        *pending = (result <= 0).then(|| (frame, name.to_string()));
    }
}

const HUB_ACTIVATION_GRACE_FRAMES: u64 = 90;

static PENDING_HUB_ACTIVATION: Mutex<Option<(u64, String)>> = Mutex::new(None);

/// `None` while it is too early to tell, then whether the activation failed.
pub(crate) fn hub_activation_failed(waited: u64, still_walking: bool) -> Option<bool> {
    if !still_walking {
        Some(false)
    } else {
        (waited >= HUB_ACTIVATION_GRACE_FRAMES).then_some(true)
    }
}

pub(crate) fn poll_pending_hub_activation(frame: u64) {
    let Ok(mut pending) = PENDING_HUB_ACTIVATION.lock() else {
        return;
    };
    let Some((started, name)) = pending.as_ref() else {
        return;
    };
    // The walking code keeps running behind some conversations.
    let talking = module_base()
        .ok()
        .is_some_and(|base| unsafe { running_event_dialogue(base) }.is_some());
    let still_walking = free_walk_is_current(frame) && !talking;
    let Some(failed) = hub_activation_failed(frame.saturating_sub(*started), still_walking) else {
        return;
    };
    if failed {
        let message = format!("{} did not open.", name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "hub_activation_failed frame={} speech={} message={:?}",
            frame, spoken, message
        ));
    }
    *pending = None;
}

pub(crate) fn install_hub_activate_hook() -> Result<(), String> {
    if HUB_ACTIVATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + HUB_ACTIVATE_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_hub_activate as *mut c_void,
            HUB_ACTIVATE_PATCH_LEN,
        )?;
        HUB_ACTIVATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        HUB_ACTIVATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "hub activation hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_hub_activate(actor: usize) -> i32 {
    clear_facility_ui_context();
    let call = HUB_ACTIVATE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let event_id = read_i32(actor.saturating_add(HUB_ACTOR_EVENT_ID_OFFSET));
    let character_id = hub_actor_character_id(actor);
    record_hub_activation_provenance(frame, event_id, "hook");
    note_activated_character(character_id);
    let name = event_id
        .zip(character_id)
        .and_then(|(event, character)| matching_town_destination(event, character))
        .map(|(_, destination)| hub_destination_accessible_name(destination))
        .unwrap_or("<unmapped>");
    log_line(&format!(
        "hub_activation pre call={} frame={} actor=0x{:X} event_id={:?} character_id={:?} name={:?}",
        call,
        frame,
        actor,
        event_id,
        character_id,
        name
    ));

    let original = HUB_ACTIVATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return -1;
    }
    let original_fn: HubActivateFn = std::mem::transmute(original);
    let result = original_fn(actor);
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    log_line(&format!(
        "hub_activation post call={} frame={} actor=0x{:X} result={}",
        call, frame, actor, result
    ));
    result
}
