//! Hit chance and damage forecasts.

use super::*;

pub(crate) const BATTLE_FORECAST_BUILD_OFFSET: usize = 0x4B_06D0;

pub(crate) const BATTLE_FORECAST_BUILD_PROLOGUE: [u8; BATTLE_FORECAST_BUILD_PATCH_LEN] = [
    0x48, 0x8B, 0xC4, 0x48, 0x89, 0x50, 0x10, 0x56, 0x57, 0x41, 0x57, 0x48, 0x83, 0xEC, 0x70,
];

pub(crate) const BATTLE_FORECAST_CONTEXT_COPY_OFFSET: usize = 0x88748;

pub(crate) const BATTLE_FORECAST_UI_TARGET_COUNT_OFFSET: usize = 0xAFA60;

pub(crate) const BATTLE_FORECAST_MAX_AGE_FRAMES: u64 = 120;

pub(crate) const BATTLE_FORECAST_MAX_NARRATED_TARGETS: usize = 16;

pub(crate) const BATTLE_RESOLUTION_SOURCE_RECORD_STRIDE: usize = 0x1E8;

pub(crate) const BATTLE_RESOLUTION_TARGET_ROW_STRIDE: usize = 0x260;

pub(crate) const BATTLE_RESOLUTION_TARGET_UNIT_OFFSET: usize = 0x00;

pub(crate) const BATTLE_RESOLUTION_TARGET_DELTA_OFFSET: usize = 0x10;

pub(crate) const BATTLE_RESOLUTION_TARGET_ROLL_STATE_OFFSET: usize = 0x18;

pub(crate) const BATTLE_RESOLUTION_TARGET_X_OFFSET: usize = 0x1C;

pub(crate) const BATTLE_RESOLUTION_TARGET_Y_OFFSET: usize = 0x1E;

pub(crate) const BATTLE_RESOLUTION_TARGET_RELATION_OFFSET: usize = 0x20;

pub(crate) const BATTLE_RESOLUTION_TARGET_POSITIONAL_OFFSET: usize = 0x24;

pub(crate) const BATTLE_RESOLUTION_TARGET_ACCURACY_MODIFIER_OFFSET: usize = 0x210;

pub(crate) const BATTLE_RESOLUTION_TARGET_FLAGS_OFFSET: usize = 0x212;

pub(crate) const BATTLE_RESOLUTION_TARGET_HIT_CHANCE_OFFSET: usize = 0x225;

pub(crate) const BATTLE_RESOLUTION_TARGET_MAX_HP_OFFSET: usize = 0x228;

pub(crate) const BATTLE_RESOLUTION_TARGET_CURRENT_HP_OFFSET: usize = 0x230;

pub(crate) const BATTLE_RESOLUTION_TARGET_MAX_SP_OFFSET: usize = 0x238;

pub(crate) const BATTLE_RESOLUTION_TARGET_CURRENT_SP_OFFSET: usize = 0x240;

pub(crate) const BATTLE_RESOLUTION_TARGET_CHARACTER_ID_OFFSET: usize = 0x248;

pub(crate) const BATTLE_RESOLUTION_PROBE_TAIL_U32S: usize = 48;

pub(crate) const BATTLE_FORECAST_EFFECT_CODE_OFFSET: usize = 0x3E0;

pub(crate) const BATTLE_FORECAST_EFFECT_CODE_LEN: usize = 6;

pub(crate) const BATTLE_FORECAST_SP_EFFECT_CODE: u8 = b'j';

pub(crate) type BattleForecastBuildFn = unsafe extern "system" fn(usize, usize, u8, u8);

pub(crate) static BATTLE_FORECAST_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_FORECAST_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_FORECAST_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_FORECAST_UI_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_FORECAST_SOURCE_CONTEXT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_FORECAST_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_FORECAST_LIMIT_TO_SEVEN: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_FORECAST_PROBE_LAST: OnceLock<Mutex<Option<BattleForecastSnapshot>>> =
    OnceLock::new();

pub(crate) unsafe fn battle_forecast_resource(
    base: usize,
    action_id: i32,
    target_slot: i16,
) -> BattleForecastResource {
    let skill_uses_sp = battle_skill_record_by_id(base, action_id).is_some_and(|record| {
        (0..BATTLE_FORECAST_EFFECT_CODE_LEN).any(|index| {
            read_u8(
                record
                    .saturating_add(BATTLE_FORECAST_EFFECT_CODE_OFFSET)
                    .saturating_add(index),
            ) == Some(BATTLE_FORECAST_SP_EFFECT_CODE)
        })
    });
    if skill_uses_sp || battle_actor_abilities_force_sp(base, target_slot) {
        BattleForecastResource::Sp
    } else {
        BattleForecastResource::Hp
    }
}

pub(crate) unsafe fn build_battle_forecast_snapshot(
    base: usize,
    frame: u64,
    require_recent: bool,
) -> Option<BattleForecastSnapshot> {
    let hook_frame = BATTLE_FORECAST_LAST_FRAME.load(Ordering::SeqCst);
    if hook_frame == 0
        || (require_recent && frame.saturating_sub(hook_frame) > BATTLE_FORECAST_MAX_AGE_FRAMES)
    {
        return None;
    }
    let ui = BATTLE_FORECAST_UI_ROOT.load(Ordering::SeqCst);
    let source_context = BATTLE_FORECAST_SOURCE_CONTEXT.load(Ordering::SeqCst);
    let context = ui.checked_add(BATTLE_FORECAST_CONTEXT_COPY_OFFSET)?;
    if ui < 0x10000
        || !is_readable_range(ui, BATTLE_FORECAST_UI_TARGET_COUNT_OFFSET.saturating_add(2))
        || !is_readable_range(
            context,
            BATTLE_RESOLUTION_TAIL_OFFSET.saturating_add(BATTLE_RESOLUTION_PROBE_TAIL_U32S * 4),
        )
    {
        return None;
    }

    let source_count = read_i16(context.checked_add(BATTLE_RESOLUTION_SOURCE_COUNT_OFFSET)?)?;
    let target_count = read_i16(context.checked_add(BATTLE_RESOLUTION_TARGET_COUNT_OFFSET)?)?;
    let ui_target_count =
        read_i16(ui.checked_add(BATTLE_FORECAST_UI_TARGET_COUNT_OFFSET)?).unwrap_or(-1);
    if !(0..=10).contains(&source_count)
        || !(0..=HUB_ACTOR_POOL_COUNT as i16).contains(&target_count)
        || !(-1..=HUB_ACTOR_POOL_COUNT as i16).contains(&ui_target_count)
    {
        return None;
    }
    let action_id = read_i32(context.checked_add(BATTLE_RESOLUTION_ACTION_ID_OFFSET)?)?;
    let action_record =
        read_usize(context.checked_add(BATTLE_RESOLUTION_ACTION_RECORD_PTR_OFFSET)?).unwrap_or(0);
    let source_slots = (0..source_count as usize)
        .filter_map(|index| {
            read_i16(
                context.checked_add(index.checked_mul(BATTLE_RESOLUTION_SOURCE_RECORD_STRIDE)?)?,
            )
        })
        .collect::<Vec<_>>();

    let limit_to_seven = BATTLE_FORECAST_LIMIT_TO_SEVEN.load(Ordering::SeqCst);
    let mut materialized_chances = ui_target_count.max(0) as usize;
    if limit_to_seven {
        materialized_chances = materialized_chances.min(7);
    }
    let captured_targets = (target_count as usize).min(BATTLE_FORECAST_MAX_NARRATED_TARGETS);
    let mut targets = Vec::with_capacity(captured_targets);
    for index in 0..captured_targets {
        let row = context
            .checked_add(BATTLE_RESOLUTION_TARGET_ROWS_OFFSET)?
            .checked_add(index.checked_mul(BATTLE_RESOLUTION_TARGET_ROW_STRIDE)?)?;
        let slot = read_i16(row.checked_add(BATTLE_RESOLUTION_TARGET_UNIT_OFFSET)?)?;
        let hit_chance = (index < materialized_chances)
            .then(|| read_u8(row.checked_add(BATTLE_RESOLUTION_TARGET_HIT_CHANCE_OFFSET)?))
            .flatten()
            .filter(|chance| *chance <= 100);
        targets.push(BattleForecastTarget {
            slot,
            hit_chance,
            delta: read_i64(row.checked_add(BATTLE_RESOLUTION_TARGET_DELTA_OFFSET)?)?,
            resource: battle_forecast_resource(base, action_id, slot),
            roll_state: read_i32(row.checked_add(BATTLE_RESOLUTION_TARGET_ROLL_STATE_OFFSET)?)
                .unwrap_or(i32::MIN),
            tile_x: read_i16(row.checked_add(BATTLE_RESOLUTION_TARGET_X_OFFSET)?)
                .unwrap_or(i16::MIN),
            tile_y: read_i16(row.checked_add(BATTLE_RESOLUTION_TARGET_Y_OFFSET)?)
                .unwrap_or(i16::MIN),
            relation: read_i32(row.checked_add(BATTLE_RESOLUTION_TARGET_RELATION_OFFSET)?)
                .unwrap_or(i32::MIN),
            positional: read_i32(row.checked_add(BATTLE_RESOLUTION_TARGET_POSITIONAL_OFFSET)?)
                .unwrap_or(i32::MIN),
            accuracy_modifier: read_i16(
                row.checked_add(BATTLE_RESOLUTION_TARGET_ACCURACY_MODIFIER_OFFSET)?,
            )
            .unwrap_or(i16::MIN),
            flags: read_byte_block::<16>(row.checked_add(BATTLE_RESOLUTION_TARGET_FLAGS_OFFSET)?)
                .unwrap_or([u8::MAX; 16]),
            max_hp: read_i64(row.checked_add(BATTLE_RESOLUTION_TARGET_MAX_HP_OFFSET)?)
                .unwrap_or(i64::MIN),
            current_hp: read_i64(row.checked_add(BATTLE_RESOLUTION_TARGET_CURRENT_HP_OFFSET)?)
                .unwrap_or(i64::MIN),
            max_sp: read_i64(row.checked_add(BATTLE_RESOLUTION_TARGET_MAX_SP_OFFSET)?)
                .unwrap_or(i64::MIN),
            current_sp: read_i64(row.checked_add(BATTLE_RESOLUTION_TARGET_CURRENT_SP_OFFSET)?)
                .unwrap_or(i64::MIN),
            character_id: read_i32(row.checked_add(BATTLE_RESOLUTION_TARGET_CHARACTER_ID_OFFSET)?)
                .unwrap_or(i32::MIN),
        });
    }
    let tail = (0..BATTLE_RESOLUTION_PROBE_TAIL_U32S)
        .map(|index| {
            read_u32(
                context
                    .saturating_add(BATTLE_RESOLUTION_TAIL_OFFSET)
                    .saturating_add(index * 4),
            )
            .unwrap_or(u32::MAX)
        })
        .collect();
    Some(BattleForecastSnapshot {
        ui,
        source_context,
        context,
        hook_frame,
        limit_to_seven,
        source_count,
        source_slots,
        target_count,
        ui_target_count,
        action_id,
        action_record,
        targets,
        tail,
    })
}

pub(crate) fn battle_forecast_targets_match(
    expected: &[i16],
    actual: &[BattleForecastTarget],
) -> bool {
    if expected.is_empty() || actual.is_empty() {
        return false;
    }
    let mut expected = expected.to_vec();
    expected.sort_unstable();
    expected.dedup();
    let mut actual = actual.iter().map(|target| target.slot).collect::<Vec<_>>();
    actual.sort_unstable();
    actual.dedup();
    expected == actual
}

pub(crate) fn battle_forecast_targets_for_narration(
    expected: &[i16],
    actual: &[BattleForecastTarget],
    scope: BattleForecastTargetScope,
) -> Option<Vec<BattleForecastTarget>> {
    match scope {
        BattleForecastTargetScope::SelectedActor => {
            let mut expected = expected.to_vec();
            expected.sort_unstable();
            expected.dedup();
            if expected.len() != 1 {
                return None;
            }
            let selected = actual
                .iter()
                .filter(|target| target.slot == expected[0])
                .cloned()
                .collect::<Vec<_>>();
            (selected.len() == 1).then_some(selected)
        }
        BattleForecastTargetScope::ExactResolvedSet => {
            battle_forecast_targets_match(expected, actual).then(|| actual.to_vec())
        }
    }
}

pub(crate) fn format_battle_forecast_effect(target: &BattleForecastTarget) -> String {
    let resource = target.resource.label();
    if target.delta > 0 {
        format!("{} {} damage", target.delta as u64, resource)
    } else if target.delta < 0 {
        let amount = target.delta.unsigned_abs();
        if target.resource == BattleForecastResource::Hp {
            format!("{} HP healing", amount)
        } else {
            format!("{} SP recovery", amount)
        }
    } else {
        format!("no {} change", resource)
    }
}

pub(crate) fn format_battle_forecast_message(
    entries: &[(String, BattleForecastTarget)],
) -> Option<String> {
    if entries.is_empty() {
        return None;
    }
    let rows = entries
        .iter()
        .map(|(name, target)| {
            let effect = format_battle_forecast_effect(target);
            match target.hit_chance {
                Some(chance) => format!("{}, {} percent hit, {}", name, chance, effect),
                None => format!("{}, {}", name, effect),
            }
        })
        .collect::<Vec<_>>();
    Some(format!("Forecast: {}.", rows.join("; ")))
}

pub(crate) unsafe fn current_battle_forecast_message(
    base: usize,
    frame: u64,
    manager: usize,
    active_unit: i32,
    expected_targets: &[i16],
    target_scope: BattleForecastTargetScope,
    units: &[BattleUnitProbe],
) -> Option<(String, BattleForecastSnapshot, Vec<BattleForecastTarget>)> {
    let forecast = build_battle_forecast_snapshot(base, frame, true)?;
    if active_unit >= 0 && !forecast.source_slots.contains(&(active_unit as i16)) {
        return None;
    }
    if forecast.target_count as usize != forecast.targets.len() {
        return None;
    }
    let narrated_targets =
        battle_forecast_targets_for_narration(expected_targets, &forecast.targets, target_scope)?;
    let entries = narrated_targets
        .iter()
        .cloned()
        .map(|target| {
            let name = units
                .iter()
                .find(|unit| unit.slot == target.slot as usize)
                .map(|unit| battle_unit_identity(manager, unit).0)
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| format!("unit slot {}", target.slot));
            (name, target)
        })
        .collect::<Vec<_>>();
    format_battle_forecast_message(&entries).map(|message| (message, forecast, narrated_targets))
}

pub(crate) fn battle_forecast_probe_last() -> &'static Mutex<Option<BattleForecastSnapshot>> {
    BATTLE_FORECAST_PROBE_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) unsafe fn poll_battle_forecast_probe(frame: u64) {
    if !battle_ui_trace_active() || frame % BATTLE_GLOBAL_PROBE_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let Some(snapshot) = build_battle_forecast_snapshot(base, frame, false) else {
        return;
    };
    {
        let Ok(mut previous) = battle_forecast_probe_last().lock() else {
            return;
        };
        if previous.as_ref() == Some(&snapshot) {
            return;
        }
        *previous = Some(snapshot.clone());
    }

    let sources = snapshot
        .source_slots
        .iter()
        .enumerate()
        .map(|(index, slot)| format!("{}:{}", index, slot))
        .collect::<Vec<_>>()
        .join(",");
    let tail = snapshot
        .tail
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
    log_line(&format!(
        "battle_forecast_probe frame={} hook_frame={} age={} ui=0x{:X} source_context=0x{:X} copied_context=0x{:X} source_count={} sources=[{}] target_count={} captured_targets={} ui_target_count={} limit_to_seven={} action_id=0x{:08X} action_record=0x{:X} tail=[{}]",
        frame,
        snapshot.hook_frame,
        frame.saturating_sub(snapshot.hook_frame),
        snapshot.ui,
        snapshot.source_context,
        snapshot.context,
        snapshot.source_count,
        sources,
        snapshot.target_count,
        snapshot.targets.len(),
        snapshot.ui_target_count,
        snapshot.limit_to_seven,
        snapshot.action_id as u32,
        snapshot.action_record,
        tail
    ));
    for (index, target) in snapshot.targets.iter().enumerate() {
        let projected_hp = (target.max_hp >= 0).then(|| {
            target
                .current_hp
                .saturating_sub(target.delta)
                .clamp(0, target.max_hp)
        });
        let projected_sp = (target.max_sp >= 0).then(|| {
            target
                .current_sp
                .saturating_sub(target.delta)
                .clamp(0, target.max_sp)
        });
        log_line(&format!(
            "battle_forecast_target_probe frame={} row={} slot={} hit_chance={:?} delta={} resource={:?} roll_state={} tile=({},{}) relation={} positional={} accuracy_modifier={} flags={} hp={}/{} projected_hp={} sp={}/{} projected_sp={} character_id={}",
            frame,
            index,
            target.slot,
            target.hit_chance,
            target.delta,
            target.resource,
            target.roll_state,
            target.tile_x,
            target.tile_y,
            target.relation,
            target.positional,
            target.accuracy_modifier,
            format_hex_bytes(&target.flags),
            target.current_hp,
            target.max_hp,
            projected_hp.map_or_else(|| "unknown".to_string(), |value| value.to_string()),
            target.current_sp,
            target.max_sp,
            projected_sp.map_or_else(|| "unknown".to_string(), |value| value.to_string()),
            target.character_id
        ));
    }
}

pub(crate) fn install_battle_forecast_build_hook() -> Result<(), String> {
    if BATTLE_FORECAST_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + BATTLE_FORECAST_BUILD_OFFSET) as *mut u8;
        let actual = read_byte_block::<BATTLE_FORECAST_BUILD_PATCH_LEN>(target as usize)
            .ok_or_else(|| "battle forecast builder prologue is unreadable".to_string())?;
        if actual != BATTLE_FORECAST_BUILD_PROLOGUE {
            return Err(format!(
                "battle forecast builder prologue did not match: {}",
                format_hex_bytes(&actual)
            ));
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_battle_forecast_build as *mut c_void,
            BATTLE_FORECAST_BUILD_PATCH_LEN,
        )?;
        BATTLE_FORECAST_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        BATTLE_FORECAST_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "battle forecast builder hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_battle_forecast_build(
    ui: usize,
    context: usize,
    refresh: u8,
    limit_to_seven: u8,
) {
    let call = BATTLE_FORECAST_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = BATTLE_FORECAST_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: BattleForecastBuildFn = std::mem::transmute(original);
        original_fn(ui, context, refresh, limit_to_seven);
    }
    if refresh == 0 || ui < 0x10000 {
        return;
    }
    let copied = ui.saturating_add(BATTLE_FORECAST_CONTEXT_COPY_OFFSET);
    let source_count = read_i16(copied.saturating_add(BATTLE_RESOLUTION_SOURCE_COUNT_OFFSET));
    let target_count = read_i16(copied.saturating_add(BATTLE_RESOLUTION_TARGET_COUNT_OFFSET));
    if !source_count.is_some_and(|count| (1..=10).contains(&count))
        || !target_count.is_some_and(|count| (0..=HUB_ACTOR_POOL_COUNT as i16).contains(&count))
    {
        return;
    }

    let previous_ui = BATTLE_FORECAST_UI_ROOT.swap(ui, Ordering::SeqCst);
    let previous_context = BATTLE_FORECAST_SOURCE_CONTEXT.swap(context, Ordering::SeqCst);
    BATTLE_FORECAST_LIMIT_TO_SEVEN.store(limit_to_seven != 0, Ordering::SeqCst);
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst).max(1);
    BATTLE_FORECAST_LAST_FRAME.store(frame, Ordering::SeqCst);
    if call <= 3 || previous_ui != ui || previous_context != context {
        log_line(&format!(
            "battle_forecast_build captured call={} frame={} ui=0x{:X} source_context=0x{:X} copied_context=0x{:X} source_count={:?} target_count={:?} limit_to_seven={}",
            call,
            frame,
            ui,
            context,
            copied,
            source_count,
            target_count,
            limit_to_seven != 0
        ));
    }
}
