//! Bonus Gauge and post-battle Bonus List.

use super::*;

pub(crate) const BATTLE_BONUS_SCREEN_INIT_OFFSET: usize = 0x61_A1F0;

pub(crate) const BATTLE_BONUS_SCREEN_INIT_PROLOGUE: [u8; BATTLE_BONUS_SCREEN_INIT_PATCH_LEN] = [
    0x48, 0x89, 0x5C, 0x24, 0x08, 0x57, 0x48, 0x83, 0xEC, 0x30, 0x8B, 0x81, 0xB4, 0x65, 0x00, 0x00,
];

pub(crate) const BATTLE_BONUS_COMMIT_OFFSET: usize = 0x61_A5D0;

pub(crate) const BATTLE_BONUS_COMMIT_PROLOGUE: [u8; BATTLE_BONUS_COMMIT_PATCH_LEN] = [
    0x40, 0x55, 0x53, 0x48, 0x8D, 0xAC, 0x24, 0x68, 0xFB, 0xFF, 0xFF, 0x48, 0x81, 0xEC, 0x98, 0x05,
    0x00, 0x00,
];

pub(crate) const BATTLE_BONUS_TABLE_OFFSET: usize = 0x1E2_A380;

pub(crate) const BATTLE_BONUS_ROW_STRIDE: usize = 0x260;

pub(crate) const BATTLE_BONUS_TYPE_OFFSET: usize = 0x258;

pub(crate) const BATTLE_BONUS_AMOUNT_OFFSET: usize = 0x25C;

pub(crate) const BATTLE_BONUS_CONTROLLER_MANAGER_PTR_OFFSET: usize = 0x110;

pub(crate) const BATTLE_BONUS_EARNED_INDEX_OFFSET: usize = 0x2C;

pub(crate) const BATTLE_BONUS_DELAY_OFFSET: usize = 0x65E4;

pub(crate) const BATTLE_BONUS_LIST_PANEL_OFFSET: usize = 0x7C48;

pub(crate) const BATTLE_BONUS_LIST_PANEL_VTABLE_OFFSET: usize = 0x98_C040;

pub(crate) const BATTLE_BONUS_LIST_PANEL_STATE_OFFSET: usize = 0x10;

pub(crate) const BATTLE_BONUS_LIST_PANEL_ACTIVE_STATE: i32 = 0;

pub(crate) const BATTLE_BONUS_LIST_CURRENT_RANK_OFFSET: usize = 0x6A34;

pub(crate) const BATTLE_BONUS_LIST_DESTROY_HL_OFFSET: usize = 0x6A38;

pub(crate) const BATTLE_BONUS_LIVE_RANK_OFFSET: usize = 0x9060;

pub(crate) const BATTLE_BONUS_LIVE_PROGRESS_OFFSET: usize = 0x9064;

pub(crate) const BATTLE_BONUS_DESTROY_HL_GLOBAL_OFFSET: usize = 0x04FC_D528;

pub(crate) const BATTLE_BONUS_DESTROY_HL_OFFSET: usize = 0x6A38;

pub(crate) const BATTLE_FRAME_TICK_OFFSET: usize = 0xA2_D1AC;

pub(crate) const BATTLE_BONUS_MAX_ROWS: usize = 10;

pub(crate) const BATTLE_BONUS_CAPTURE_DEDUP_FRAMES: u64 = 600;

pub(crate) const BATTLE_DEPLOY_UPDATE_OFFSET: usize = 0x54_F830;

pub(crate) type BattleBonusScreenInitFn = unsafe extern "system" fn(usize);

pub(crate) type BattleBonusCommitFn = unsafe extern "system" fn(usize);

pub(crate) static BATTLE_BONUS_SCREEN_INIT_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_BONUS_SCREEN_INIT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_BONUS_SCREEN_INIT_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_BONUS_SCREEN_CONTROLLER: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_BONUS_SCREEN_GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_BONUS_SCREEN_SPOKEN_GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_BONUS_SCREEN_SPEECH_STATE: OnceLock<Mutex<BattleBonusScreenSpeechState>> =
    OnceLock::new();

pub(crate) static BATTLE_BONUS_COMMIT_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_BONUS_COMMIT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_BONUS_COMMIT_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static BATTLE_BONUS_LAST_CAPTURE: OnceLock<Mutex<Option<BattleBonusCaptureStamp>>> =
    OnceLock::new();

pub(crate) static BATTLE_DEPLOY_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_HUD_PROBE_LAST: OnceLock<Mutex<Option<BattleHudProbeSnapshot>>> =
    OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BattleBonusAward {
    pub(crate) bonus: usize,
    pub(crate) kind: BattleBonusAwardKind,
}

pub(crate) unsafe fn battle_bonus_list_is_selected(module: usize) -> bool {
    let Some((manager, BATTLE_MAIN_MENU_MANAGER_KIND)) = active_battle_manager(module) else {
        return false;
    };
    let ui = manager.saturating_add(BATTLE_UI_ROOT_OFFSET);
    let selected =
        read_i32(ui.saturating_add(BATTLE_MAIN_MENU_SELECTED_OFFSET)).unwrap_or(i32::MIN);
    let help = read_c_string(ui.saturating_add(BATTLE_CONTEXT_HELP_OFFSET), 0x200)
        .map(|text| normalize_dialogue_message(&text))
        .unwrap_or_default();
    battle_main_menu_accessible_label(selected, &help).as_deref() == Some("Bonus List")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BattleBonusListDisplay {
    pub(crate) current_rank: i32,
    pub(crate) progress_within_rank: Option<i32>,
    pub(crate) destroy_bonus_hl: u64,
}

pub(crate) fn validated_battle_bonus_progress(
    panel_rank: i32,
    live_rank: i32,
    live_progress: i32,
) -> Option<i32> {
    (live_rank == panel_rank && (0..100).contains(&live_progress)).then_some(live_progress)
}

pub(crate) unsafe fn battle_bonus_list_live_display(
    module: usize,
    manager: usize,
) -> Option<BattleBonusListDisplay> {
    let panel = manager
        .checked_add(BATTLE_UI_ROOT_OFFSET)?
        .checked_add(BATTLE_BONUS_LIST_PANEL_OFFSET)?;
    if read_usize(panel) != module.checked_add(BATTLE_BONUS_LIST_PANEL_VTABLE_OFFSET)
        || read_i32(panel.checked_add(BATTLE_BONUS_LIST_PANEL_STATE_OFFSET)?)
            != Some(BATTLE_BONUS_LIST_PANEL_ACTIVE_STATE)
    {
        return None;
    }
    let current_rank = read_i32(panel.checked_add(BATTLE_BONUS_LIST_CURRENT_RANK_OFFSET)?)?;
    if !(0..BATTLE_BONUS_MAX_ROWS as i32).contains(&current_rank) {
        return None;
    }
    let destroy_bonus_hl = read_u64(panel.checked_add(BATTLE_BONUS_LIST_DESTROY_HL_OFFSET)?)?;
    let live_rank = read_i32(manager.checked_add(BATTLE_BONUS_LIVE_RANK_OFFSET)?)?;
    let live_progress = read_i32(manager.checked_add(BATTLE_BONUS_LIVE_PROGRESS_OFFSET)?)?;
    let progress_within_rank =
        validated_battle_bonus_progress(current_rank, live_rank, live_progress);
    Some(BattleBonusListDisplay {
        current_rank,
        progress_within_rank,
        destroy_bonus_hl,
    })
}

pub(crate) fn format_battle_bonus_list_context(
    rewards: &str,
    live_display: Option<BattleBonusListDisplay>,
) -> String {
    let Some(BattleBonusListDisplay {
        current_rank,
        progress_within_rank,
        destroy_bonus_hl,
    }) = live_display
    else {
        return rewards.replacen("Battle rewards.", "Bonus List prizes.", 1);
    };
    let prizes = rewards
        .strip_prefix("Battle rewards.")
        .unwrap_or(rewards)
        .trim();
    let progress = if current_rank == BATTLE_BONUS_MAX_ROWS as i32 - 1 {
        " Maximum Bonus reached.".to_string()
    } else if let Some(progress) = progress_within_rank {
        format!(
            " Bonus gauge {} of 100 toward Bonus {}.",
            progress,
            current_rank + 1
        )
    } else {
        String::new()
    };
    format!(
        "Bonus List. Current Bonus {}.{} Destroy Bonus, {} HL. Prizes. {}",
        current_rank, progress, destroy_bonus_hl, prizes
    )
}

pub(crate) unsafe fn battle_bonus_list_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    if !battle_bonus_list_is_selected(module) {
        return None;
    }
    let manager = active_battle_manager(module)?.0;
    let table = module.checked_add(BATTLE_BONUS_TABLE_OFFSET)?;
    let snapshot = read_memory_snapshot(
        table,
        BATTLE_BONUS_MAX_ROWS.checked_mul(BATTLE_BONUS_ROW_STRIDE)?,
    )?;
    let awards = decode_battle_bonus_awards(&snapshot, (BATTLE_BONUS_MAX_ROWS - 1) as i32);
    let rewards = format_battle_bonus_rewards(&awards, |index| {
        let record = table.checked_add(index.checked_mul(BATTLE_BONUS_ROW_STRIDE)?)?;
        item_instance_display_name(module, record)
    })?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::BattleBonusList,
        message: format_battle_bonus_list_context(
            &rewards,
            battle_bonus_list_live_display(module, manager),
        ),
    })
}

pub(crate) unsafe fn battle_bonus_probe_row(
    base: usize,
    table: usize,
    bytes: &[u8],
    index: usize,
) -> String {
    let offset = index.saturating_mul(BATTLE_BONUS_ROW_STRIDE);
    let reward_type =
        snapshot_i32(bytes, offset.saturating_add(BATTLE_BONUS_TYPE_OFFSET)).unwrap_or(i32::MIN);
    let amount =
        snapshot_i32(bytes, offset.saturating_add(BATTLE_BONUS_AMOUNT_OFFSET)).unwrap_or(i32::MIN);
    let row = table.saturating_add(offset);
    let item_id = snapshot_i32(bytes, offset.saturating_add(ITEM_INSTANCE_ID_OFFSET))
        .map(|value| value as u32)
        .unwrap_or(u32::MAX);
    let item_label = if matches!(reward_type, 0 | 4) {
        item_instance_menu_label(base, row, false).map(|(label, _)| label)
    } else {
        None
    };
    format!(
        "{}:type={} amount={} item_id={} label={:?} row_hash=0x{:016X}",
        index,
        reward_type,
        amount,
        item_id,
        item_label,
        snapshot_bytes_hash(&bytes[offset..offset.saturating_add(BATTLE_BONUS_ROW_STRIDE)])
    )
}

pub(crate) unsafe fn poll_battle_bonus_table_probe(frame: u64) {
    if !battle_ui_trace_active() || frame % BATTLE_GLOBAL_PROBE_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let table = base.saturating_add(BATTLE_BONUS_TABLE_OFFSET);
    let size = BATTLE_BONUS_ROW_STRIDE.saturating_mul(BATTLE_BONUS_MAX_ROWS);
    let Some(bytes) = read_memory_snapshot(table, size) else {
        return;
    };
    let hash = snapshot_bytes_hash(&bytes);
    if BATTLE_BONUS_TABLE_PROBE_HASH.swap(hash, Ordering::SeqCst) == hash {
        return;
    }
    let rows = (0..BATTLE_BONUS_MAX_ROWS)
        .map(|index| battle_bonus_probe_row(base, table, &bytes, index))
        .collect::<Vec<_>>()
        .join(" | ");
    log_line(&format!(
        "battle_bonus_table_probe frame={} table=0x{:X} hash=0x{:016X} rows=[{}]",
        frame, table, hash, rows
    ));
}

pub(crate) unsafe fn poll_battle_bonus_progress_probe(frame: u64) {
    if !battle_ui_trace_active() || frame % BATTLE_GLOBAL_PROBE_POLL_INTERVAL_FRAMES != 0 {
        return;
    }
    let Ok(module) = module_base() else {
        return;
    };
    let manager = read_usize(module.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        return;
    }
    let Some(live_rank) = read_i32(manager.saturating_add(BATTLE_BONUS_LIVE_RANK_OFFSET)) else {
        return;
    };
    let Some(live_progress) = read_i32(manager.saturating_add(BATTLE_BONUS_LIVE_PROGRESS_OFFSET))
    else {
        return;
    };
    let destroy_bonus_global =
        read_u64(module.saturating_add(BATTLE_BONUS_DESTROY_HL_GLOBAL_OFFSET)).unwrap_or(u64::MAX);
    let panel = manager
        .saturating_add(BATTLE_UI_ROOT_OFFSET)
        .saturating_add(BATTLE_BONUS_LIST_PANEL_OFFSET);
    let panel_vtable = read_usize(panel).unwrap_or(0);
    let panel_state =
        read_i32(panel.saturating_add(BATTLE_BONUS_LIST_PANEL_STATE_OFFSET)).unwrap_or(i32::MIN);
    let panel_rank =
        read_i32(panel.saturating_add(BATTLE_BONUS_LIST_CURRENT_RANK_OFFSET)).unwrap_or(i32::MIN);
    let panel_one_time_flag =
        read_u8(panel.saturating_add(BATTLE_BONUS_LIST_CURRENT_RANK_OFFSET - 4)).unwrap_or(u8::MAX);
    let panel_destroy_bonus_hl =
        read_u64(panel.saturating_add(BATTLE_BONUS_LIST_DESTROY_HL_OFFSET)).unwrap_or(u64::MAX);
    let renderer_valid =
        panel_vtable == module.saturating_add(BATTLE_BONUS_LIST_PANEL_VTABLE_OFFSET);
    let panel_active = renderer_valid && panel_state == BATTLE_BONUS_LIST_PANEL_ACTIVE_STATE;
    let rank_matches = panel_rank == live_rank;
    let destroy_matches = panel_destroy_bonus_hl == destroy_bonus_global;

    let values = [
        manager as u64,
        live_rank as i64 as u64,
        live_progress as i64 as u64,
        destroy_bonus_global,
        panel_vtable as u64,
        panel_state as i64 as u64,
        panel_rank as i64 as u64,
        panel_one_time_flag as u64,
        panel_destroy_bonus_hl,
    ];
    let mut bytes = Vec::with_capacity(values.len() * 8);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    let hash = snapshot_bytes_hash(&bytes);
    if BATTLE_BONUS_PROGRESS_PROBE_HASH.swap(hash, Ordering::SeqCst) == hash {
        return;
    }
    log_line(&format!(
        "battle_bonus_progress_probe frame={} manager=0x{:X} live_rank@+0x9060={} progress_within_rank@+0x9064={} destroy_global@module+0x4FCD528={} panel=0x{:X} vtable=0x{:X} renderer_valid={} active={} state={} current_rank={} one_time_flag={} destroy_bonus_hl={} rank_matches={} destroy_matches={}",
        frame,
        manager,
        live_rank,
        live_progress,
        destroy_bonus_global,
        panel,
        panel_vtable,
        renderer_valid,
        panel_active,
        panel_state,
        panel_rank,
        panel_one_time_flag,
        panel_destroy_bonus_hl,
        rank_matches,
        destroy_matches
    ));
}

pub(crate) fn battle_hud_probe_last() -> &'static Mutex<Option<BattleHudProbeSnapshot>> {
    BATTLE_HUD_PROBE_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn battle_bonus_commit_ready(delay: i32, frame_tick: i32) -> bool {
    delay <= 0 || (frame_tick > 0 && delay <= frame_tick)
}

pub(crate) fn decode_battle_bonus_awards(
    snapshot: &[u8],
    earned_index: i32,
) -> Vec<BattleBonusAward> {
    if earned_index < 0 {
        return Vec::new();
    }

    let last_index = (earned_index as usize).min(BATTLE_BONUS_MAX_ROWS - 1);
    let mut awards = Vec::with_capacity(last_index + 1);
    for index in 0..=last_index {
        let Some(row_offset) = index.checked_mul(BATTLE_BONUS_ROW_STRIDE) else {
            break;
        };
        let Some(reward_type) = snapshot_i32(
            snapshot,
            row_offset.saturating_add(BATTLE_BONUS_TYPE_OFFSET),
        ) else {
            break;
        };
        let amount = snapshot_i32(
            snapshot,
            row_offset.saturating_add(BATTLE_BONUS_AMOUNT_OFFSET),
        );
        let kind = match reward_type {
            0 | 4 => BattleBonusAwardKind::Item,
            1 if amount.is_some_and(|value| value > 0) => {
                BattleBonusAwardKind::Hl(amount.unwrap_or_default())
            }
            2 if amount.is_some_and(|value| value > 0) => {
                BattleBonusAwardKind::Exp(amount.unwrap_or_default())
            }
            3 if amount.is_some_and(|value| value > 0) => {
                BattleBonusAwardKind::ItemLevel(amount.unwrap_or_default())
            }
            _ => continue,
        };
        awards.push(BattleBonusAward { bonus: index, kind });
    }
    awards
}

pub(crate) fn format_battle_bonus_award<F>(award: &BattleBonusAward, item_name: &mut F) -> String
where
    F: FnMut(usize) -> Option<String>,
{
    match award.kind {
        BattleBonusAwardKind::Item => item_name(award.bonus)
            .map(|name| normalize_dialogue_message(&name))
            .filter(|name| is_speakable_text(name))
            .unwrap_or_else(|| "item".to_string()),
        BattleBonusAwardKind::Hl(amount) => format!("{} HL", amount),
        BattleBonusAwardKind::Exp(amount) => format!("{} EXP", amount),
        BattleBonusAwardKind::ItemLevel(amount) => format!("Item level plus {amount}"),
    }
}

pub(crate) fn format_battle_bonus_rewards<F>(
    awards: &[BattleBonusAward],
    mut item_name: F,
) -> Option<String>
where
    F: FnMut(usize) -> Option<String>,
{
    if awards.is_empty() {
        return None;
    }

    let mut entries = Vec::with_capacity(awards.len());
    for award in awards {
        let reward = format_battle_bonus_award(award, &mut item_name);
        entries.push(format!("Bonus {}, {}.", award.bonus, reward));
    }
    Some(format!("Battle rewards. {}", entries.join(" ")))
}

pub(crate) fn format_battle_bonus_screen<F>(
    awards: &[BattleBonusAward],
    earned_index: i32,
    destroy_bonus_hl: u64,
    mut item_name: F,
) -> Option<String>
where
    F: FnMut(usize) -> Option<String>,
{
    if awards.is_empty() {
        return None;
    }

    let earned = if earned_index < 0 {
        "No bonuses earned.".to_string()
    } else if earned_index as usize >= BATTLE_BONUS_MAX_ROWS - 1 {
        "All bonuses earned.".to_string()
    } else if earned_index == 0 {
        "Bonus 0 earned.".to_string()
    } else {
        format!("Bonuses 0 through {} earned.", earned_index)
    };
    let entries = awards
        .iter()
        .rev()
        .map(|award| {
            let reward = format_battle_bonus_award(award, &mut item_name);
            format!("Bonus {}, {}.", award.bonus, reward)
        })
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "Stage clear. Bonus List. {} {} Destroy Bonus, {} HL.",
        earned, entries, destroy_bonus_hl
    ))
}

pub(crate) fn claim_battle_bonus_screen_speech(
    state: &mut BattleBonusScreenSpeechState,
    generation: u64,
    controller: usize,
    frame: u64,
    message_hash: u64,
) -> bool {
    if generation == 0 || controller < 0x10000 {
        return false;
    }
    if state.generation != generation || state.controller != controller {
        *state = BattleBonusScreenSpeechState {
            generation,
            controller,
            candidate_hash: message_hash,
            candidate_frame: frame,
            has_candidate: true,
            spoken: false,
        };
        return false;
    }
    if state.spoken {
        return false;
    }
    if !state.has_candidate || state.candidate_hash != message_hash {
        state.candidate_hash = message_hash;
        state.candidate_frame = frame;
        state.has_candidate = true;
        return false;
    }
    if frame <= state.candidate_frame {
        return false;
    }
    state.spoken = true;
    true
}

pub(crate) unsafe fn extract_battle_bonus_screen_speech(
    controller: usize,
) -> Option<(usize, i32, u64, usize, String)> {
    if controller < 0x10000 {
        return None;
    }
    let base = module_base().ok()?;
    let manager = read_usize(controller.checked_add(BATTLE_BONUS_CONTROLLER_MANAGER_PTR_OFFSET)?)?;
    if manager < 0x10000 {
        return None;
    }
    let earned_index = read_i32(manager.checked_add(BATTLE_BONUS_EARNED_INDEX_OFFSET)?)?;
    if !(-1..BATTLE_BONUS_MAX_ROWS as i32).contains(&earned_index) {
        return None;
    }
    let destroy_bonus_hl = read_u64(manager.checked_add(BATTLE_BONUS_DESTROY_HL_OFFSET)?)?;
    let table = base.checked_add(BATTLE_BONUS_TABLE_OFFSET)?;
    let snapshot = read_memory_snapshot(
        table,
        BATTLE_BONUS_MAX_ROWS.checked_mul(BATTLE_BONUS_ROW_STRIDE)?,
    )?;
    let awards = decode_battle_bonus_awards(&snapshot, (BATTLE_BONUS_MAX_ROWS - 1) as i32);
    let message = format_battle_bonus_screen(&awards, earned_index, destroy_bonus_hl, |index| {
        let record = table.checked_add(index.checked_mul(BATTLE_BONUS_ROW_STRIDE)?)?;
        item_instance_display_name(base, record)
    })?;
    Some((
        manager,
        earned_index,
        destroy_bonus_hl,
        awards.len(),
        message,
    ))
}

pub(crate) unsafe fn poll_battle_bonus_screen_speech(frame: u64) {
    let generation = BATTLE_BONUS_SCREEN_GENERATION.load(Ordering::SeqCst);
    let controller = BATTLE_BONUS_SCREEN_CONTROLLER.load(Ordering::SeqCst);
    if generation == 0 || controller < 0x10000 {
        return;
    }
    let Some((manager, earned_index, destroy_bonus_hl, row_count, message)) =
        extract_battle_bonus_screen_speech(controller)
    else {
        return;
    };
    let message_hash = hash_text(&message);
    let state = BATTLE_BONUS_SCREEN_SPEECH_STATE
        .get_or_init(|| Mutex::new(BattleBonusScreenSpeechState::default()));
    let should_speak = state.lock().is_ok_and(|mut state| {
        claim_battle_bonus_screen_speech(&mut state, generation, controller, frame, message_hash)
    });
    if !should_speak {
        return;
    }

    log_line(&format!(
        "battle_bonus_screen frame={} generation={} controller=0x{:X} manager=0x{:X} earned_index={} rows={} destroy_bonus_hl={} text={:?}",
        frame,
        generation,
        controller,
        manager,
        earned_index,
        row_count,
        destroy_bonus_hl,
        message
    ));
    queue_text_queue_speech(NoticeSpeechSource::BattleBonusList, message);
    BATTLE_BONUS_SCREEN_SPOKEN_GENERATION.store(generation, Ordering::SeqCst);
}

pub(crate) fn battle_bonus_capture_is_duplicate(
    previous: Option<BattleBonusCaptureStamp>,
    controller: usize,
    frame: u64,
    message_hash: u64,
) -> bool {
    previous.is_some_and(|previous| {
        previous.controller == controller
            && previous.message_hash == message_hash
            && previous.frame.abs_diff(frame) <= BATTLE_BONUS_CAPTURE_DEDUP_FRAMES
    })
}

pub(crate) fn claim_battle_bonus_capture(controller: usize, frame: u64, message_hash: u64) -> bool {
    let cache = BATTLE_BONUS_LAST_CAPTURE.get_or_init(|| Mutex::new(None));
    let Ok(mut previous) = cache.lock() else {
        return true;
    };
    if battle_bonus_capture_is_duplicate(*previous, controller, frame, message_hash) {
        return false;
    }
    *previous = Some(BattleBonusCaptureStamp {
        controller,
        frame,
        message_hash,
    });
    true
}

pub(crate) unsafe fn extract_battle_bonus_speech(
    controller: usize,
) -> Option<(i32, usize, String)> {
    if controller < 0x10000 {
        return None;
    }
    let base = module_base().ok()?;
    let delay = read_i32(controller.checked_add(BATTLE_BONUS_DELAY_OFFSET)?)?;
    let frame_tick = read_i32(base.checked_add(BATTLE_FRAME_TICK_OFFSET)?)?;
    if !battle_bonus_commit_ready(delay, frame_tick) {
        return None;
    }

    let manager = read_usize(controller.checked_add(BATTLE_BONUS_CONTROLLER_MANAGER_PTR_OFFSET)?)?;
    let earned_index = read_i32(manager.checked_add(BATTLE_BONUS_EARNED_INDEX_OFFSET)?)?;
    if earned_index < 0 {
        return None;
    }

    let table = base.checked_add(BATTLE_BONUS_TABLE_OFFSET)?;
    let snapshot = read_memory_snapshot(
        table,
        BATTLE_BONUS_MAX_ROWS.checked_mul(BATTLE_BONUS_ROW_STRIDE)?,
    )?;
    let awards = decode_battle_bonus_awards(&snapshot, earned_index);
    let message = format_battle_bonus_rewards(&awards, |index| {
        let record = table.checked_add(index.checked_mul(BATTLE_BONUS_ROW_STRIDE)?)?;
        item_instance_display_name(base, record)
    })?;
    Some((
        earned_index.min((BATTLE_BONUS_MAX_ROWS - 1) as i32),
        awards.len(),
        message,
    ))
}

pub(crate) fn install_battle_bonus_screen_init_hook() -> Result<(), String> {
    if BATTLE_BONUS_SCREEN_INIT_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + BATTLE_BONUS_SCREEN_INIT_OFFSET) as *mut u8;
        let actual = read_byte_block::<BATTLE_BONUS_SCREEN_INIT_PATCH_LEN>(target as usize)
            .ok_or_else(|| "battle Bonus List screen prologue is unreadable".to_string())?;
        if actual != BATTLE_BONUS_SCREEN_INIT_PROLOGUE {
            return Err("battle Bonus List screen prologue did not match".to_string());
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_battle_bonus_screen_init as *mut c_void,
            BATTLE_BONUS_SCREEN_INIT_PATCH_LEN,
        )?;
        BATTLE_BONUS_SCREEN_INIT_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        BATTLE_BONUS_SCREEN_INIT_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "battle Bonus List screen hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_battle_bonus_screen_init(controller: usize) {
    let call = BATTLE_BONUS_SCREEN_INIT_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = BATTLE_BONUS_SCREEN_INIT_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: BattleBonusScreenInitFn = std::mem::transmute(original);
        original_fn(controller);
    }
    if controller < 0x10000 {
        return;
    }

    BATTLE_BONUS_SCREEN_CONTROLLER.store(controller, Ordering::SeqCst);
    let generation = BATTLE_BONUS_SCREEN_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let manager = read_usize(controller.saturating_add(BATTLE_BONUS_CONTROLLER_MANAGER_PTR_OFFSET))
        .unwrap_or(0);
    let destroy_bonus_hl = if manager >= 0x10000 {
        read_u64(manager.saturating_add(BATTLE_BONUS_DESTROY_HL_OFFSET))
    } else {
        None
    };
    log_line(&format!(
        "battle_bonus_screen_init call={} frame={} generation={} controller=0x{:X} manager=0x{:X} destroy_bonus_hl={:?}",
        call,
        PRESENT_FRAMES.load(Ordering::SeqCst),
        generation,
        controller,
        manager,
        destroy_bonus_hl
    ));
}

pub(crate) fn install_battle_bonus_commit_hook() -> Result<(), String> {
    if BATTLE_BONUS_COMMIT_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + BATTLE_BONUS_COMMIT_OFFSET) as *mut u8;
        let actual = read_byte_block::<BATTLE_BONUS_COMMIT_PATCH_LEN>(target as usize)
            .ok_or_else(|| "battle Bonus List commit prologue is unreadable".to_string())?;
        if actual != BATTLE_BONUS_COMMIT_PROLOGUE {
            return Err("battle Bonus List commit prologue did not match".to_string());
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_battle_bonus_commit as *mut c_void,
            BATTLE_BONUS_COMMIT_PATCH_LEN,
        )?;
        BATTLE_BONUS_COMMIT_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        BATTLE_BONUS_COMMIT_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "battle Bonus List commit hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_battle_bonus_commit(controller: usize) {
    let call = BATTLE_BONUS_COMMIT_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let screen_generation = BATTLE_BONUS_SCREEN_GENERATION.load(Ordering::SeqCst);
    let screen_already_spoken = screen_generation != 0
        && BATTLE_BONUS_SCREEN_CONTROLLER.load(Ordering::SeqCst) == controller
        && BATTLE_BONUS_SCREEN_SPOKEN_GENERATION.load(Ordering::SeqCst) == screen_generation;
    let capture = if screen_already_spoken {
        None
    } else {
        extract_battle_bonus_speech(controller)
    };

    let original = BATTLE_BONUS_COMMIT_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: BattleBonusCommitFn = std::mem::transmute(original);
        original_fn(controller);
    }

    if screen_already_spoken {
        log_line(&format!(
            "battle_bonus_rewards_commit_suppressed call={} frame={} generation={} controller=0x{:X} reason=screen_already_spoken",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            screen_generation,
            controller
        ));
        return;
    }

    let Some((earned_index, award_count, message)) = capture else {
        return;
    };
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let message_hash = hash_text(&message);
    if !claim_battle_bonus_capture(controller, frame, message_hash) {
        log_line(&format!(
            "battle_bonus_rewards_duplicate_suppressed call={} frame={} controller=0x{:X} text={:?}",
            call, frame, controller, message
        ));
        return;
    }
    log_line(&format!(
        "battle_bonus_rewards call={} frame={} controller=0x{:X} earned_index={} awards={} text={:?}",
        call, frame, controller, earned_index, award_count, message
    ));
    queue_text_queue_speech(NoticeSpeechSource::BattleBonusList, message);
}

pub(crate) fn install_battle_deploy_update_hook() -> Result<(), String> {
    if BATTLE_DEPLOY_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + BATTLE_DEPLOY_UPDATE_OFFSET) as *mut u8;
        let trampoline = install_battle_deploy_update_relocated_hook(
            target,
            hooked_battle_deploy_update as *mut c_void,
        )?;
        BATTLE_DEPLOY_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        BATTLE_DEPLOY_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "battle deploy update hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

/// How long the gauge has to rest before it is read, so that one attack is one
/// message.
const GAUGE_SETTLE_FRAMES: u64 = 30;
const GAUGE_PER_BONUS: i32 = 100;
const TOP_BONUS: i32 = BATTLE_BONUS_MAX_ROWS as i32 - 1;

/// The Bonus Gauge as one number: 100 for each Bonus, plus what is on the way
/// to the next.
#[derive(Default)]
struct BonusGauge {
    manager: usize,
    spoken: i32,
    latest: i32,
    changed_frame: u64,
}

impl BonusGauge {
    /// The old and new value, once a change is ready to be read.
    fn update(
        &mut self,
        frame: u64,
        manager: usize,
        value: i32,
        executing: bool,
    ) -> Option<(i32, i32)> {
        // An empty gauge is a new battle or a new Item World floor.
        if self.manager != manager || value == 0 {
            *self = Self {
                manager,
                spoken: value,
                latest: value,
                changed_frame: frame,
            };
            return None;
        }
        if self.latest != value {
            self.latest = value;
            self.changed_frame = frame;
        }
        // While orders are carried out, only a new Bonus is worth a message
        // of its own. The rest is added up until they are done.
        let new_bonus = value / GAUGE_PER_BONUS != self.spoken / GAUGE_PER_BONUS;
        if self.spoken == value
            || frame.saturating_sub(self.changed_frame) < GAUGE_SETTLE_FRAMES
            || (executing && !new_bonus)
        {
            return None;
        }
        Some((std::mem::replace(&mut self.spoken, value), value))
    }
}

/// `prize` names what the Bonus at a position gives.
fn bonus_gauge_text(old: i32, new: i32, prize: impl Fn(i32) -> Option<String>) -> String {
    let (old_bonus, bonus) = (old / GAUGE_PER_BONUS, new / GAUGE_PER_BONUS);
    let progress = new % GAUGE_PER_BONUS;
    if new < old {
        return format!("Bonus Gauge down to Bonus {bonus}, {progress} of {GAUGE_PER_BONUS}.");
    }
    if bonus == old_bonus {
        return format!(
            "Bonus Gauge up {} to {progress} of {GAUGE_PER_BONUS}.",
            new - old
        );
    }
    let mut text = (old_bonus + 1..=bonus)
        .map(|reached| match prize(reached) {
            Some(prize) => format!("Bonus {reached} reached: {prize}."),
            None => format!("Bonus {reached} reached."),
        })
        .collect::<Vec<_>>()
        .join(" ");
    text.push_str(&if bonus >= TOP_BONUS {
        " That is the highest.".to_string()
    } else {
        format!(" Bonus Gauge {progress} of {GAUGE_PER_BONUS}.")
    });
    text
}

unsafe fn bonus_prize(base: usize, bonus: i32) -> Option<String> {
    let table = base.checked_add(BATTLE_BONUS_TABLE_OFFSET)?;
    let rows = read_memory_snapshot(table, BATTLE_BONUS_MAX_ROWS * BATTLE_BONUS_ROW_STRIDE)?;
    let awards = decode_battle_bonus_awards(&rows, bonus);
    let award = awards.iter().find(|award| award.bonus as i32 == bonus)?;
    Some(format_battle_bonus_award(award, &mut |index: usize| {
        item_instance_display_name(base, table + index * BATTLE_BONUS_ROW_STRIDE)
    }))
}

static BONUS_GAUGE: Mutex<Option<BonusGauge>> = Mutex::new(None);

pub(crate) unsafe fn poll_bonus_gauge(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let Ok(mut gauge) = BONUS_GAUGE.lock() else {
        return;
    };
    let Some((manager, kind)) = active_battle_manager(base).filter(|_| battle_is_running(base))
    else {
        *gauge = None;
        return;
    };
    let (Some(bonus), Some(progress)) = (
        read_i32(manager + BATTLE_BONUS_LIVE_RANK_OFFSET)
            .filter(|bonus| (0..=TOP_BONUS).contains(bonus)),
        read_i32(manager + BATTLE_BONUS_LIVE_PROGRESS_OFFSET)
            .filter(|progress| (0..GAUGE_PER_BONUS).contains(progress)),
    ) else {
        return;
    };
    // Nothing more can be won at the top.
    let progress = if bonus == TOP_BONUS { 0 } else { progress };
    let executing = kind == BATTLE_EXECUTE_MANAGER_KIND;
    let Some((old, new)) = gauge.get_or_insert_with(BonusGauge::default).update(
        frame,
        manager,
        bonus * GAUGE_PER_BONUS + progress,
        executing,
    ) else {
        return;
    };
    drop(gauge);
    let message = bonus_gauge_text(old, new, |bonus| bonus_prize(base, bonus));
    remember_battle_results(std::slice::from_ref(&message));
    let spoken = speak(&message, false);
    log_line(&format!(
        "bonus_gauge_speak frame={frame} kind={kind} old={old} new={new} speech={spoken} message={message:?}"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gauge_is_read_once_it_rests() {
        let mut gauge = BonusGauge::default();
        assert_eq!(gauge.update(0, 1, 20, false), None);
        assert_eq!(gauge.update(100, 1, 30, false), None);
        assert_eq!(gauge.update(120, 1, 40, false), None);
        assert_eq!(gauge.update(149, 1, 40, false), None);
        assert_eq!(gauge.update(150, 1, 40, false), Some((20, 40)));
        assert_eq!(gauge.update(200, 1, 40, false), None);
    }

    #[test]
    fn small_steps_wait_until_the_orders_are_done() {
        let mut gauge = BonusGauge::default();
        gauge.update(0, 1, 20, false);
        gauge.update(10, 1, 30, true);
        assert_eq!(gauge.update(90, 1, 30, true), None);
        gauge.update(100, 1, 45, true);
        assert_eq!(gauge.update(200, 1, 45, false), Some((20, 45)));
        // A new Bonus is read at once.
        gauge.update(210, 1, 110, true);
        assert_eq!(gauge.update(240, 1, 110, true), Some((45, 110)));
    }

    #[test]
    fn a_new_battle_or_floor_starts_silently() {
        let mut gauge = BonusGauge::default();
        gauge.update(0, 1, 350, false);
        assert_eq!(gauge.update(100, 1, 0, false), None);
        assert_eq!(gauge.update(200, 1, 0, false), None);
        assert_eq!(gauge.update(300, 2, 40, false), None);
        assert_eq!(gauge.update(400, 2, 40, false), None);
    }

    #[test]
    fn a_change_says_what_was_reached() {
        let prize = |bonus| (bonus != 2).then(|| "1250 HL".to_string());
        assert_eq!(
            bonus_gauge_text(20, 45, prize),
            "Bonus Gauge up 25 to 45 of 100."
        );
        assert_eq!(
            bonus_gauge_text(20, 215, prize),
            "Bonus 1 reached: 1250 HL. Bonus 2 reached. Bonus Gauge 15 of 100."
        );
        assert_eq!(
            bonus_gauge_text(880, 900, prize),
            "Bonus 9 reached: 1250 HL. That is the highest."
        );
        assert_eq!(
            bonus_gauge_text(250, 150, prize),
            "Bonus Gauge down to Bonus 1, 50 of 100."
        );
    }

    #[test]
    fn item_world_battles_count_as_battles() {
        assert!(is_battle_scene(1));
        assert!(is_battle_scene(3));
        assert!(!is_battle_scene(0));
        assert!(!is_battle_scene(u8::MAX));
    }
}
