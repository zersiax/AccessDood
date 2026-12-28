//! Dialogue, cutscene subtitle and TALK scene narration.

use super::*;

pub(crate) const DIALOGUE_ACTIVE_READ_SIZE: usize = DIALOGUE_LINE_STRIDE * DIALOGUE_ROW_COUNT;

pub(crate) const DIALOGUE_LOOKUP_TO_WINDOW_CENTER: usize = 0x01E0_0000;

pub(crate) const DIALOGUE_RUNTIME_WINDOW_SIZE: usize = 0x0010_0000;

pub(crate) const DIALOGUE_AUTO_DISCOVERY_INITIAL_FRAME: u64 = 30;

pub(crate) const DIALOGUE_AUTO_DISCOVERY_IDLE_INTERVAL_FRAMES: u64 = 600;

pub(crate) const DIALOGUE_DISCOVERY_REQUEST_DELAY_FRAMES: u64 = 6;

pub(crate) const DIALOGUE_DISCOVERY_REQUEST_MIN_INTERVAL_FRAMES: u64 = 6;

pub(crate) const DIALOGUE_DISCOVERY_REQUEST_MAX_AGE_FRAMES: u64 = 120;

pub(crate) const DIALOGUE_DISCOVERY_MIN_DYNAMIC_SCORE: i32 = 180;

pub(crate) const DIALOGUE_SCRIPT_CONFIRM_FRAMES: u64 = 2;

pub(crate) const DIALOGUE_FALLBACK_STABLE_FRAMES: u64 = 18;

pub(crate) const SKIT_STATE_OFFSET: usize = 0x0699_FD64;

pub(crate) const SKIT_TEXT_GROUP_BASE_OFFSETS: [usize; 2] = [0x0699_FDC9, 0x0699_FEE9];

pub(crate) const SKIT_TEXT_ROW_STRIDE: usize = 0x60;

pub(crate) const SKIT_TEXT_ROW_SIZE: usize = 0x60;

pub(crate) const DIALOGUE_VOICE_CONTROLLER_PTR_OFFSET: usize = 0x00BD_7B68;

pub(crate) static MEMORY_SCAN_RUNNING: AtomicBool = AtomicBool::new(false);

pub(crate) static DIALOGUE_ACTIVE_STATE: OnceLock<Mutex<ActiveDialogueState>> = OnceLock::new();

pub(crate) static DIALOGUE_FAST_DISCOVERY_RUNNING: AtomicBool = AtomicBool::new(false);

pub(crate) static DIALOGUE_FAST_DISCOVERY_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static DIALOGUE_DISCOVERY_REQUEST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static DIALOGUE_DISCOVERY_REQUEST_ATTEMPTS: AtomicU64 = AtomicU64::new(0);

pub(crate) static DIALOGUE_DISCOVERY_BASELINED: AtomicBool = AtomicBool::new(false);

pub(crate) static DIALOGUE_DISCOVERY_SNAPSHOT: OnceLock<Mutex<Vec<(usize, u64)>>> = OnceLock::new();

pub(crate) static SUBTITLE_SPEECH_STATE: OnceLock<Mutex<SubtitleSpeechState>> = OnceLock::new();

pub(crate) static SKIT_DIALOGUE_ACTIVE: AtomicBool = AtomicBool::new(false);

pub(crate) static SKIT_DIALOGUE_STATES: OnceLock<Mutex<[ActiveDialogueState; 2]>> = OnceLock::new();

#[derive(Clone)]
pub(crate) struct DialogueDiscoveryCandidate {
    pub(crate) address: usize,
    pub(crate) score: i32,
    pub(crate) marker_score: i32,
    pub(crate) script_resolved: bool,
    pub(crate) message: String,
}

pub(crate) struct DialogueLineGroup {
    pub(crate) lines: Vec<String>,
    pub(crate) message: String,
    pub(crate) score: i32,
}

pub(crate) fn subtitle_speech_state() -> &'static Mutex<SubtitleSpeechState> {
    SUBTITLE_SPEECH_STATE.get_or_init(|| {
        let mut state = SubtitleSpeechState::new();
        state.enabled = settings::load_voiced_subtitles(&module_dir());
        log_line(&format!("voiced subtitles enabled={}", state.enabled));
        Mutex::new(state)
    })
}

static DIALOGUE_SPEAKER: Mutex<Option<String>> = Mutex::new(None);
/// The queued line is the rest of a text box whose start may still be spoken.
static DIALOGUE_CONTINUES: AtomicBool = AtomicBool::new(false);

/// Queues what was added to a text box after its start was read.
pub(crate) fn queue_continued_line(message: String, voiced: bool) {
    queue_dialogue_speech(message, voiced);
    DIALOGUE_CONTINUES.store(true, Ordering::SeqCst);
}

/// Queues a line together with the name of the character who says it.
pub(crate) fn queue_speaker_line(speaker: Option<String>, message: String, voiced: bool) {
    queue_dialogue_speech(message, voiced);
    if let Ok(mut pending) = DIALOGUE_SPEAKER.lock() {
        *pending = speaker;
    }
}

pub(crate) fn queue_dialogue_speech(message: String, voiced: bool) {
    if let Ok(mut speaker) = DIALOGUE_SPEAKER.lock() {
        *speaker = None;
    }
    DIALOGUE_CONTINUES.store(false, Ordering::SeqCst);
    if let Ok(mut state) = subtitle_speech_state().lock() {
        state.pending = Some((message, voiced));
    }
}

pub(crate) fn dialogue_voice_ids(message: &str) -> &'static [u32] {
    let voiced = &dialogue_index().voiced;
    voiced
        .binary_search_by(|(text, _)| text.as_str().cmp(message))
        .map_or(&[], |position| voiced[position].1.as_slice())
}

pub(crate) unsafe fn dialogue_has_matching_voice(message: &str) -> bool {
    let ids = dialogue_voice_ids(message);
    if ids.is_empty() {
        return false;
    }
    let Some(controller) = module_base()
        .ok()
        .and_then(|base| read_usize(base.saturating_add(DIALOGUE_VOICE_CONTROLLER_PTR_OFFSET)))
        .filter(|controller| *controller >= 0x10000)
    else {
        return false;
    };
    dialogue_voice_matches_controller(controller, ids)
}

/// Logs a line that has a clip in the game's files which isn't playing now.
pub(crate) unsafe fn log_unconfirmed_voice(message: &str) {
    let Some(controller) = module_base()
        .ok()
        .and_then(|base| read_usize(base.saturating_add(DIALOGUE_VOICE_CONTROLLER_PTR_OFFSET)))
        .filter(|controller| *controller >= 0x10000)
    else {
        return;
    };
    let channels = [0, 1].map(|channel| {
        (
            read_i32(controller.saturating_add(0x28 + channel * 4)),
            read_usize(controller.saturating_add(8 + channel * 16))
                .filter(|entry| *entry >= 0x10000)
                .and_then(|entry| read_u32(entry.saturating_add(0x10))),
        )
    });
    log_line(&format!(
        "dialogue_voice_unconfirmed frame={} clips={:?} volume={:?} channels={:?}",
        PRESENT_FRAMES.load(Ordering::SeqCst),
        dialogue_voice_ids(message),
        read_f32_scalar_at(controller),
        channels
    ));
}

pub(crate) unsafe fn dialogue_voice_matches_controller(controller: usize, ids: &[u32]) -> bool {
    // If voices are muted or another clip is playing, preserve text narration.
    if !read_f32_scalar_at(controller).is_some_and(|volume| volume.is_finite() && volume > 0.0) {
        return false;
    }
    (0..2).any(|channel| {
        // 1: the clip is still loading and plays as soon as it is ready.
        let state = read_i32(controller.saturating_add(0x28 + channel * 4));
        if !matches!(state, Some(1 | 2)) {
            return false;
        }
        let Some(entry) = read_usize(controller.saturating_add(8 + channel * 16))
            .filter(|entry| *entry >= 0x10000)
        else {
            return false;
        };
        read_usize(entry).is_some_and(|resource| resource >= 0x10000)
            && (state == Some(1)
                || read_usize(entry.saturating_add(8)).is_some_and(|playback| playback >= 0x10000))
            && read_u32(entry.saturating_add(0x10)).is_some_and(|clip| ids.contains(&clip))
    })
}

pub(crate) fn drain_dialogue_speech() {
    let pending = {
        let Ok(mut state) = subtitle_speech_state().lock() else {
            return;
        };
        state.take()
    };

    let Some((message, enabled, voiced)) = pending else {
        return;
    };
    DIALOGUE_LAST_SPOKEN_HASH.store(hash_text(&message), Ordering::SeqCst);
    if !enabled {
        log_line(&format!(
            "dialogue_speech_suppressed frame={} reason=voiced_subtitles_disabled clips={:?} text={:?}",
            PRESENT_FRAMES.load(Ordering::SeqCst),
            dialogue_voice_ids(&message),
            message
        ));
        return;
    }
    let speaker = DIALOGUE_SPEAKER
        .lock()
        .ok()
        .and_then(|mut speaker| speaker.take());
    let message = format_spoken_line(speaker.as_deref(), &message);
    let after_page = take_page_being_read(PRESENT_FRAMES.load(Ordering::SeqCst));
    let continues = DIALOGUE_CONTINUES.swap(false, Ordering::SeqCst);
    let spoken = speak(&message, !after_page && !continues);
    if spoken {
        LAST_SPEECH_WAS_VOICED_DIALOGUE.store(voiced, Ordering::SeqCst);
    }
    log_line(&format!(
        "dialogue_speak_auto frame={} voiced={} text={:?} returned {}",
        PRESENT_FRAMES.load(Ordering::SeqCst),
        voiced,
        message,
        spoken
    ));
}

pub(crate) fn active_dialogue_state() -> &'static Mutex<ActiveDialogueState> {
    DIALOGUE_ACTIVE_STATE.get_or_init(|| Mutex::new(ActiveDialogueState::empty()))
}

pub(crate) fn skit_dialogue_states() -> &'static Mutex<[ActiveDialogueState; 2]> {
    SKIT_DIALOGUE_STATES
        .get_or_init(|| Mutex::new([ActiveDialogueState::empty(), ActiveDialogueState::empty()]))
}

pub(crate) fn reset_skit_dialogue_states() {
    if let Ok(mut states) = skit_dialogue_states().try_lock() {
        *states = [ActiveDialogueState::empty(), ActiveDialogueState::empty()];
    }
}

pub(crate) unsafe fn poll_skit_dialogue_state(frame: u64) {
    if frame % 2 != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let state_address = base.saturating_add(SKIT_STATE_OFFSET);
    if !is_readable_range(state_address, std::mem::size_of::<u32>()) {
        return;
    }
    let skit_state = ptr::read_unaligned(state_address as *const u32);
    let active = (4..=9).contains(&skit_state);
    let was_active = SKIT_DIALOGUE_ACTIVE.swap(active, Ordering::SeqCst);
    if !active {
        if was_active {
            reset_skit_dialogue_states();
        }
        return;
    }
    if !was_active {
        reset_skit_dialogue_states();
    }

    let Some(groups) = read_skit_dialogue_groups(base) else {
        return;
    };
    process_skit_dialogue_groups(base, skit_state, frame, groups);
}

pub(crate) fn process_skit_dialogue_groups(
    base: usize,
    skit_state: u32,
    frame: u64,
    groups: [[String; 3]; 2],
) {
    let mut announcement = None;
    for (group_index, rows) in groups.into_iter().enumerate() {
        if let Some(message) = process_skit_dialogue_group(base, frame, group_index, rows) {
            log_line(&format!(
                "skit_dialogue_ready state={} group={} text={:?}",
                skit_state, group_index, message
            ));
            announcement = Some(message);
        }
    }
    if let Some(message) = announcement {
        let speaker = unsafe { skit_speaker_name(base) };
        queue_speaker_line(speaker, message, false);
    }
}

pub(crate) fn process_skit_dialogue_group(
    base: usize,
    frame: u64,
    group_index: usize,
    rows: [String; 3],
) -> Option<String> {
    if rows.iter().all(|row| row.is_empty()) {
        return None;
    }
    let Ok(mut states) = skit_dialogue_states().try_lock() else {
        return None;
    };
    let address = base.saturating_add(SKIT_TEXT_GROUP_BASE_OFFSETS[group_index]);
    update_active_dialogue_state(&mut states[group_index], address, frame, rows);
    take_stable_dialogue_announcement(&mut states[group_index], frame)
}

pub(crate) unsafe fn read_skit_dialogue_groups(base: usize) -> Option<[[String; 3]; 2]> {
    let first = base.checked_add(SKIT_TEXT_GROUP_BASE_OFFSETS[0])?;
    let second_delta =
        SKIT_TEXT_GROUP_BASE_OFFSETS[1].checked_sub(SKIT_TEXT_GROUP_BASE_OFFSETS[0])?;
    let read_size = second_delta
        .checked_add(SKIT_TEXT_ROW_STRIDE * 2)?
        .checked_add(SKIT_TEXT_ROW_SIZE)?;
    if !is_readable_range(first, read_size) {
        return None;
    }

    let mut buffer = vec![0u8; read_size];
    let mut bytes_read = 0usize;
    if ReadProcessMemory(
        GetCurrentProcess(),
        first as *const c_void,
        buffer.as_mut_ptr() as *mut c_void,
        buffer.len(),
        &mut bytes_read,
    ) == 0
        || bytes_read < read_size
    {
        return None;
    }

    Some(std::array::from_fn(|group_index| {
        let group_offset =
            SKIT_TEXT_GROUP_BASE_OFFSETS[group_index] - SKIT_TEXT_GROUP_BASE_OFFSETS[0];
        std::array::from_fn(|row_index| {
            read_skit_dialogue_row(&buffer, group_offset + row_index * SKIT_TEXT_ROW_STRIDE)
        })
    }))
}

pub(crate) fn read_skit_dialogue_row(buffer: &[u8], offset: usize) -> String {
    if offset >= buffer.len() || buffer[offset] == 0 {
        return String::new();
    }
    let end = std::cmp::min(buffer.len(), offset.saturating_add(SKIT_TEXT_ROW_SIZE));
    let Some(length) = buffer[offset..end].iter().position(|byte| *byte == 0) else {
        return String::new();
    };
    let bytes = &buffer[offset..offset + length];
    let Ok(text) = std::str::from_utf8(bytes) else {
        return String::new();
    };
    if text.chars().any(|character| character.is_control()) {
        return String::new();
    }

    let row = normalize_dialogue_message(text);
    let alphabetic = row
        .chars()
        .filter(|character| character.is_alphabetic())
        .count();
    if row.len() > SKIT_TEXT_ROW_SIZE || alphabetic < 2 {
        String::new()
    } else {
        row
    }
}

const EVENT_MANAGER_PTR_OFFSET: usize = 0xA7_1D00;
const EVENT_RUNNING: usize = 0x2_C6D4;
const EVENT_DIALOGUE_ROWS: usize = 0xA832;

static EVENT_DIALOGUE_ACTIVE: AtomicBool = AtomicBool::new(false);

pub(crate) unsafe fn running_event_manager(module: usize) -> Option<usize> {
    let manager = read_usize(module.checked_add(EVENT_MANAGER_PTR_OFFSET)?)?;
    (manager >= 0x10000 && read_i32(manager.checked_add(EVENT_RUNNING)?)? != 0).then_some(manager)
}

pub(crate) unsafe fn running_event_dialogue(module: usize) -> Option<usize> {
    running_event_manager(module)?.checked_add(EVENT_DIALOGUE_ROWS)
}

unsafe fn follow_event_dialogue(frame: u64) {
    let Some(address) = module_base()
        .ok()
        .and_then(|base| running_event_dialogue(base))
    else {
        EVENT_DIALOGUE_ACTIVE.store(false, Ordering::SeqCst);
        return;
    };
    if !EVENT_DIALOGUE_ACTIVE.swap(true, Ordering::SeqCst) {
        note_dialogue_event_start(frame);
        forget_line_ahead();
        // A new event may open with the line that was spoken last.
        if let Ok(mut state) = active_dialogue_state().lock() {
            *state = ActiveDialogueState::empty();
        }
        DIALOGUE_LAST_SPOKEN_HASH.store(0, Ordering::SeqCst);
        log_line(&format!(
            "dialogue_event frame={frame} rows=0x{address:X} previous=0x{:X}",
            DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst)
        ));
    }
    DIALOGUE_ACTIVE_SLOT_ADDRESS.store(address, Ordering::SeqCst);
}

pub(crate) unsafe fn poll_active_dialogue_state(frame: u64) {
    if frame % 2 != 0 {
        return;
    }
    follow_event_dialogue(frame);
    if poll_line_ahead(frame) {
        return;
    }
    let address = DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst);
    if address < 0x10000 {
        return;
    }
    if !is_readable_range(address, DIALOGUE_ACTIVE_READ_SIZE) {
        if DIALOGUE_ACTIVE_SLOT_ADDRESS
            .compare_exchange(address, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            if let Ok(mut state) = active_dialogue_state().try_lock() {
                *state = ActiveDialogueState::empty();
            }
            request_dialogue_auto_discovery(frame);
            log_line(&format!(
                "dialogue active slot became unreadable address=0x{:X}; recovery armed",
                address
            ));
        }
        return;
    }
    let Some(raw_rows) = read_active_dialogue_rows(address) else {
        return;
    };
    let recovered = if EVENT_DIALOGUE_ACTIVE.load(Ordering::SeqCst) {
        None
    } else {
        recover_active_dialogue_prefix(address, &raw_rows)
    };
    let (address, raw_rows) = if let Some((recovered_address, recovered_rows, shift)) = recovered {
        if DIALOGUE_ACTIVE_SLOT_ADDRESS
            .compare_exchange(
                address,
                recovered_address,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_err()
        {
            return;
        }
        log_line(&format!(
            "dialogue active slot prefix-rebased frame={} old=0x{:X} new=0x{:X} shift={} rows={:?}",
            frame, address, recovered_address, shift, recovered_rows
        ));
        (recovered_address, recovered_rows)
    } else {
        (address, raw_rows)
    };
    let Ok(mut state) = active_dialogue_state().try_lock() else {
        return;
    };
    update_active_dialogue_state(&mut state, address, frame, raw_rows);
    let announcement = take_stable_dialogue_announcement(&mut state, frame);
    drop(state);
    if let Some(message) = announcement {
        let voiced = dialogue_has_matching_voice(&message);
        if !voiced && !dialogue_voice_ids(&message).is_empty() {
            log_unconfirmed_voice(&message);
        }
        let speaker = module_base()
            .ok()
            .filter(|_| EVENT_DIALOGUE_ACTIVE.load(Ordering::SeqCst))
            .and_then(|base| event_speaker_name(base));
        queue_speaker_line(speaker, message, voiced);
    }
}

pub(crate) unsafe fn read_active_dialogue_rows(address: usize) -> Option<[String; 3]> {
    if !is_readable_range(address, DIALOGUE_ACTIVE_READ_SIZE) {
        return None;
    }
    let mut buffer = [0u8; DIALOGUE_ACTIVE_READ_SIZE];
    let mut bytes_read = 0usize;
    let ok = ReadProcessMemory(
        GetCurrentProcess(),
        address as *const c_void,
        buffer.as_mut_ptr() as *mut c_void,
        buffer.len(),
        &mut bytes_read,
    );
    if ok == 0 || bytes_read < DIALOGUE_ACTIVE_READ_SIZE {
        return None;
    }

    let rows = std::array::from_fn(|index| {
        read_active_dialogue_row(&buffer, index * DIALOGUE_LINE_STRIDE, DIALOGUE_LINE_STRIDE)
    });
    if rows.iter().all(|row| row.is_empty()) {
        None
    } else {
        Some(rows)
    }
}

pub(crate) fn dialogue_prefix_recovery_score(
    current: &[String; 3],
    candidate: &[String; 3],
    shift: usize,
) -> Option<usize> {
    if shift == 0 {
        return None;
    }
    let mut related = 0usize;
    let mut improved = 0usize;
    let mut added_characters = 0usize;
    for (current_row, candidate_row) in current.iter().zip(candidate.iter()) {
        if current_row.is_empty() {
            continue;
        }
        if candidate_row == current_row {
            related += 1;
            continue;
        }
        if !candidate_row.ends_with(current_row) {
            return None;
        }
        let added = candidate_row.len().saturating_sub(current_row.len());
        if added == 0 || added > shift.saturating_add(1) {
            return None;
        }
        related += 1;
        improved += 1;
        added_characters += added;
    }
    if improved == 0 {
        return None;
    }

    let script_resolved = script_dialogue_message_from_rows(candidate).is_some();
    if related < 2 && !script_resolved {
        return None;
    }
    Some(added_characters + related + usize::from(script_resolved) * 1_000)
}

pub(crate) fn dialogue_rows_may_need_prefix_recovery(rows: &[String; 3]) -> bool {
    script_dialogue_message_from_rows(rows).is_none()
        && rows
            .iter()
            .find(|row| !row.is_empty())
            .and_then(|row| row.trim_start().chars().next())
            .is_some_and(|first| first.is_lowercase() || first == '.')
}

pub(crate) unsafe fn recover_active_dialogue_prefix(
    address: usize,
    current: &[String; 3],
) -> Option<(usize, [String; 3], usize)> {
    if !dialogue_rows_may_need_prefix_recovery(current) {
        return None;
    }

    let mut best: Option<(usize, usize, [String; 3])> = None;
    for shift in 1..=4usize {
        let Some(candidate_address) = address.checked_sub(shift) else {
            continue;
        };
        let Some(candidate) = read_active_dialogue_rows(candidate_address) else {
            continue;
        };
        let Some(score) = dialogue_prefix_recovery_score(current, &candidate, shift) else {
            continue;
        };
        let replace = best
            .as_ref()
            .map(|(best_score, best_shift, _)| {
                score > *best_score || (score == *best_score && shift > *best_shift)
            })
            .unwrap_or(true);
        if replace {
            best = Some((score, shift, candidate));
        }
    }
    best.map(|(_, shift, rows)| (address - shift, rows, shift))
}

pub(crate) fn joined_dialogue_rows(rows: &[String; 3]) -> Option<String> {
    let mut selected = Vec::new();
    for row in rows {
        if row.is_empty() || selected.iter().any(|old: &&String| *old == row) {
            continue;
        }
        selected.push(row);
    }
    let message = normalize_dialogue_message(
        &selected
            .iter()
            .map(|row| row.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    );
    if message.len() < 4 {
        None
    } else {
        Some(message)
    }
}

pub(crate) fn dialogue_message_from_rows(rows: &[String; 3]) -> Option<String> {
    if let Some(message) = script_dialogue_message_from_rows(rows) {
        return Some(message);
    }
    joined_dialogue_rows(rows)
}

pub(crate) fn dialogue_fragment_hash(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

pub(crate) fn expand_script_dialogue_fragment(fragment: &str) -> Option<&'static str> {
    let index = dialogue_index();
    let hash = dialogue_fragment_hash(&normalize_dialogue_message(fragment));
    let position = index
        .fragments
        .binary_search_by_key(&hash, |(key, _)| *key)
        .ok()?;
    let message = index.messages.get(index.fragments[position].1 as usize)?;
    Some(message.as_str())
}

pub(crate) fn expand_exact_script_dialogue_message(message: &str) -> Option<&'static str> {
    let messages = &dialogue_index().messages;
    let position = messages
        .binary_search(&normalize_dialogue_message(message))
        .ok()?;
    Some(messages[position].as_str())
}

pub(crate) fn strictly_resolved_script_dialogue(lines: &[String]) -> Option<String> {
    let mut unique_lines = Vec::new();
    for line in lines {
        let normalized = normalize_dialogue_message(line);
        if normalized.is_empty() {
            continue;
        }
        if unique_lines.contains(&normalized) {
            continue;
        }
        unique_lines.push(normalized);
    }
    if unique_lines.is_empty() {
        return None;
    }
    let joined = normalize_dialogue_message(&unique_lines.join(" "));
    if let Some(message) = expand_exact_script_dialogue_message(&joined) {
        return Some(message.to_string());
    }
    if let Some(message) = expand_script_dialogue_fragment(&joined) {
        return Some(message.to_string());
    }

    let mut resolved = None;
    for line in &unique_lines {
        let message = expand_script_dialogue_fragment(line)?;
        match resolved {
            None => resolved = Some(message),
            Some(previous) if previous == message => {}
            Some(_) => return None,
        }
    }
    resolved.map(str::to_string)
}

pub(crate) fn dialogue_lines_have_strict_script_evidence(lines: &[String]) -> bool {
    for end in (1..=lines.len()).rev() {
        if strictly_resolved_script_dialogue(&lines[..end]).is_some() {
            return true;
        }
    }
    false
}

pub(crate) fn script_dialogue_message_from_rows(rows: &[String; 3]) -> Option<String> {
    if let Some(message) = joined_dialogue_rows(rows)
        .as_deref()
        .and_then(expand_exact_script_dialogue_message)
    {
        return Some(message.to_string());
    }

    let mut resolved: Option<&'static str> = None;
    for (index, row) in rows.iter().enumerate() {
        let Some(message) = (!row.is_empty())
            .then(|| expand_script_dialogue_fragment(row))
            .flatten()
        else {
            continue;
        };
        match resolved {
            None => {
                // A short row can also end some other line, so the rows above
                // have to belong to the line too.
                if !rows[..index].iter().all(|row| message.contains(row.trim())) {
                    return None;
                }
                resolved = Some(message);
            }
            Some(previous) if previous == message => {}
            Some(_) => return None,
        }
    }
    resolved.map(str::to_string)
}

pub(crate) fn take_stable_dialogue_announcement(
    state: &mut ActiveDialogueState,
    frame: u64,
) -> Option<String> {
    if state.generation == 0 || state.announced_generation == state.generation {
        return None;
    }

    if let Some(message) = script_dialogue_message_from_rows(&state.rows) {
        let hash = hash_text(&message);
        if state.script_candidate_first_frame == 0 || state.script_candidate_hash != hash {
            state.script_candidate_hash = hash;
            state.script_candidate_first_frame = frame;
            return None;
        }
        if frame.saturating_sub(state.script_candidate_first_frame) < DIALOGUE_SCRIPT_CONFIRM_FRAMES
        {
            return None;
        }
        return finish_dialogue_announcement(state, message);
    }

    reset_dialogue_script_candidate(state);
    if frame.saturating_sub(state.last_change_frame) < DIALOGUE_FALLBACK_STABLE_FRAMES {
        return None;
    }
    let message = dialogue_message_from_rows(&state.rows)?;
    finish_dialogue_announcement(state, message)
}

pub(crate) fn finish_dialogue_announcement(
    state: &mut ActiveDialogueState,
    message: String,
) -> Option<String> {
    reset_dialogue_script_candidate(state);
    let hash = hash_text(&message);
    if state.last_announced_hash == hash
        || (state.announced_generation == 0
            && DIALOGUE_LAST_SPOKEN_HASH.load(Ordering::SeqCst) == hash)
    {
        state.announced_generation = state.generation;
        state.last_announced_hash = hash;
        return None;
    }
    state.announced_generation = state.generation;
    if is_dialogue_remnant(&state.rows, &state.last_announced_message) {
        return None;
    }
    state.last_announced_hash = hash;
    state.last_announced_message = message.clone();
    Some(message)
}

/// A closing window can drop one row and move the others, which looks like a new
/// line made of text that was just read. One matching row is not enough: a
/// short reply may repeat part of the line before it.
pub(crate) fn is_dialogue_remnant(rows: &[String; 3], announced: &str) -> bool {
    let filled = || rows.iter().filter(|row| !row.is_empty());
    filled().count() >= 2 && filled().all(|row| announced.contains(row.trim()))
}

pub(crate) fn reset_dialogue_script_candidate(state: &mut ActiveDialogueState) {
    state.script_candidate_hash = 0;
    state.script_candidate_first_frame = 0;
}

pub(crate) fn mark_active_dialogue_announced(address: usize) {
    if let Ok(mut state) = active_dialogue_state().lock() {
        if state.address == address {
            state.announced_generation = state.generation;
            state.last_announced_hash = DIALOGUE_LAST_SPOKEN_HASH.load(Ordering::SeqCst);
            reset_dialogue_script_candidate(&mut state);
        }
    }
}

pub(crate) fn decode_utf8_dialogue_text(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    if text
        .chars()
        .any(|character| character.is_control() && !character.is_whitespace())
    {
        return None;
    }
    let text = normalize_dialogue_message(text);
    let alphabetic = text
        .chars()
        .filter(|character| character.is_alphabetic())
        .count();
    (alphabetic >= 2).then_some(text)
}

pub(crate) fn read_active_dialogue_row(buffer: &[u8], offset: usize, stride: usize) -> String {
    if offset >= buffer.len() || buffer[offset] == 0 {
        return String::new();
    }

    let end = std::cmp::min(
        buffer.len(),
        offset.saturating_add(std::cmp::min(stride, 160)),
    );
    let mut at = offset;
    while at < end && buffer[at] != 0 {
        at += 1;
    }
    if at >= end || buffer[at] != 0 {
        return String::new();
    }

    let Some(row) = decode_utf8_dialogue_text(&buffer[offset..at]) else {
        return String::new();
    };
    if row.len() > 150 {
        String::new()
    } else {
        row
    }
}

pub(crate) fn update_active_dialogue_state(
    state: &mut ActiveDialogueState,
    address: usize,
    frame: u64,
    raw_rows: [String; 3],
) {
    if state.address != address {
        state.address = address;
        state.rows = raw_rows.clone();
        state.baseline_rows = raw_rows.clone();
        state.last_raw_rows = raw_rows;
        state.generation = state.generation.saturating_add(1);
        state.last_change_frame = frame;
        state.announced_generation = 0;
        state.last_announced_hash = 0;
        state.last_announced_message.clear();
        reset_dialogue_script_candidate(state);
        return;
    }

    let previous_raw = state.last_raw_rows.clone();
    let new_generation = is_new_dialogue_first_row(state, &raw_rows[0])
        || is_new_dialogue_later_row(state, &previous_raw, &raw_rows);
    let mut changed = false;
    if new_generation {
        state.rows = std::array::from_fn(|_| String::new());
        state.baseline_rows = previous_raw;
        state.generation = state.generation.saturating_add(1);
        reset_dialogue_script_candidate(state);
        for index in 0..3 {
            if !raw_rows[index].is_empty() && raw_rows[index] != state.baseline_rows[index] {
                changed |=
                    merge_active_dialogue_row(&mut state.rows[index], &raw_rows[index], true);
            }
        }
    } else {
        let first_related =
            state.rows[0].is_empty() || dialogue_rows_related(&state.rows[0], &raw_rows[0]);
        if first_related {
            changed |= merge_active_dialogue_row(&mut state.rows[0], &raw_rows[0], false);
        }
        for index in 1..3 {
            if raw_rows[index].is_empty() || raw_rows[index] == state.baseline_rows[index] {
                continue;
            }
            let shifted_existing_row = state.rows.iter().enumerate().any(|(other_index, row)| {
                other_index != index
                    && !row.is_empty()
                    && dialogue_rows_related(row, &raw_rows[index])
            });
            if shifted_existing_row && !dialogue_rows_related(&state.rows[index], &raw_rows[index])
            {
                continue;
            }
            changed |= merge_active_dialogue_row(&mut state.rows[index], &raw_rows[index], true);
        }
    }

    state.last_raw_rows = raw_rows;
    if changed {
        state.last_change_frame = frame;
    }
}

pub(crate) fn is_new_dialogue_first_row(state: &ActiveDialogueState, first: &str) -> bool {
    if first.is_empty() || state.rows[0].is_empty() || dialogue_rows_related(&state.rows[0], first)
    {
        return false;
    }
    if state.rows[1..]
        .iter()
        .any(|row| !row.is_empty() && dialogue_rows_related(row, first))
    {
        return false;
    }
    // Tutorials number their pages.
    starts_like_displayed_dialogue(first) || first.starts_with(|c: char| c.is_ascii_digit())
}

pub(crate) fn is_new_dialogue_later_row(
    state: &ActiveDialogueState,
    previous_raw: &[String; 3],
    raw_rows: &[String; 3],
) -> bool {
    if state.generation == 0
        || state.announced_generation != state.generation
        || raw_rows[0] != previous_raw[0]
    {
        return false;
    }

    (1..3).any(|index| {
        !raw_rows[index].is_empty()
            && raw_rows[index] != previous_raw[index]
            && !dialogue_rows_related(&previous_raw[index], &raw_rows[index])
            && !state.rows.iter().enumerate().any(|(other_index, row)| {
                other_index != index
                    && !row.is_empty()
                    && dialogue_rows_related(row, &raw_rows[index])
            })
    })
}

pub(crate) fn dialogue_rows_related(left: &str, right: &str) -> bool {
    !left.is_empty()
        && !right.is_empty()
        && (left == right || left.starts_with(right) || right.starts_with(left))
}

pub(crate) fn merge_active_dialogue_row(
    current: &mut String,
    candidate: &str,
    replace_unrelated: bool,
) -> bool {
    if candidate.is_empty() || current == candidate || current.starts_with(candidate) {
        return false;
    }
    if current.is_empty() || candidate.starts_with(current.as_str()) || replace_unrelated {
        *current = candidate.to_string();
        return true;
    }
    false
}

pub(crate) fn current_active_dialogue(address: usize) -> Option<(String, [String; 3], u64, u64)> {
    let state = active_dialogue_state().lock().ok()?;
    if state.address != address {
        return None;
    }
    let message = dialogue_message_from_rows(&state.rows)?;
    Some((
        message,
        state.rows.clone(),
        state.generation,
        state.last_change_frame,
    ))
}

pub(crate) fn dialogue_discovery_snapshot() -> &'static Mutex<Vec<(usize, u64)>> {
    DIALOGUE_DISCOVERY_SNAPSHOT.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn dialogue_auto_discovery_due(
    frame: u64,
    has_active_slot: bool,
    was_baselined: bool,
    request_frame: u64,
    active_owned_change_frame: u64,
    last_scan_frame: u64,
) -> bool {
    if frame < DIALOGUE_AUTO_DISCOVERY_INITIAL_FRAME {
        return false;
    }
    if has_active_slot && (request_frame == 0 || active_owned_change_frame >= request_frame) {
        return false;
    }

    let since_last_scan = frame.saturating_sub(last_scan_frame);
    if request_frame != 0 {
        let request_age = frame.saturating_sub(request_frame);
        return request_age >= DIALOGUE_DISCOVERY_REQUEST_DELAY_FRAMES
            && request_age <= DIALOGUE_DISCOVERY_REQUEST_MAX_AGE_FRAMES
            && since_last_scan >= DIALOGUE_DISCOVERY_REQUEST_MIN_INTERVAL_FRAMES;
    }
    if !was_baselined {
        return since_last_scan >= DIALOGUE_AUTO_DISCOVERY_INITIAL_FRAME;
    }
    since_last_scan >= DIALOGUE_AUTO_DISCOVERY_IDLE_INTERVAL_FRAMES
}

pub(crate) fn dialogue_discovery_request_frame(existing: u64, requested: u64) -> u64 {
    if existing == 0 {
        requested.max(1)
    } else {
        existing
    }
}

pub(crate) fn request_dialogue_auto_discovery(frame: u64) {
    let requested = frame.max(1);
    let previous = DIALOGUE_DISCOVERY_REQUEST_FRAME
        .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |existing| {
            Some(dialogue_discovery_request_frame(existing, requested))
        })
        .unwrap_or(0);
    let effective = dialogue_discovery_request_frame(previous, requested);
    if previous == 0 {
        DIALOGUE_DISCOVERY_REQUEST_ATTEMPTS.store(0, Ordering::SeqCst);
    }
    if string_trace_active() {
        log_line(&format!(
            "dialogue auto-discovery requested frame={} effective_frame={}",
            frame, effective
        ));
    }
}

pub(crate) fn maybe_start_dialogue_auto_discovery(frame: u64) {
    if EVENT_DIALOGUE_ACTIVE.load(Ordering::SeqCst)
        || DIALOGUE_SCAN_RUNNING.load(Ordering::SeqCst)
        || MEMORY_SCAN_RUNNING.load(Ordering::SeqCst)
    {
        return;
    }
    let active = DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst);
    let mut request = DIALOGUE_DISCOVERY_REQUEST_FRAME.load(Ordering::SeqCst);
    if request != 0 && frame.saturating_sub(request) > DIALOGUE_DISCOVERY_REQUEST_MAX_AGE_FRAMES {
        if DIALOGUE_DISCOVERY_REQUEST_FRAME
            .compare_exchange(request, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            let attempts = DIALOGUE_DISCOVERY_REQUEST_ATTEMPTS.swap(0, Ordering::SeqCst);
            log_verbose(|| {
                format!(
                    "dialogue auto-discovery request expired frame={} request_frame={} attempts={}",
                    frame, request, attempts
                )
            });
        }
        request = 0;
    }
    let last_scan = DIALOGUE_FAST_DISCOVERY_LAST_FRAME.load(Ordering::SeqCst);
    let active_owned_change = if active >= 0x10000 {
        active_dialogue_state()
            .try_lock()
            .ok()
            .filter(|state| state.address == active)
            .filter(|state| strictly_resolved_script_dialogue(&state.rows).is_some())
            .map(|state| state.last_change_frame)
            .unwrap_or(0)
    } else {
        0
    };
    if active >= 0x10000 && request != 0 && active_owned_change >= request {
        if DIALOGUE_DISCOVERY_REQUEST_FRAME
            .compare_exchange(request, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            DIALOGUE_DISCOVERY_REQUEST_ATTEMPTS.store(0, Ordering::SeqCst);
        }
        return;
    }
    if !dialogue_auto_discovery_due(
        frame,
        active >= 0x10000,
        DIALOGUE_DISCOVERY_BASELINED.load(Ordering::SeqCst),
        request,
        active_owned_change,
        last_scan,
    ) || DIALOGUE_FAST_DISCOVERY_RUNNING.swap(true, Ordering::SeqCst)
    {
        return;
    }
    DIALOGUE_FAST_DISCOVERY_LAST_FRAME.store(frame, Ordering::SeqCst);

    unsafe {
        let handle = CreateThread(
            ptr::null_mut(),
            0,
            dialogue_fast_discovery_thread,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
        );
        if handle.is_null() {
            DIALOGUE_FAST_DISCOVERY_RUNNING.store(false, Ordering::SeqCst);
            log_line("dialogue auto-discovery thread creation failed");
        } else {
            CloseHandle(handle);
        }
    }
}

pub(crate) unsafe extern "system" fn dialogue_fast_discovery_thread(_param: *mut c_void) -> Dword {
    refresh_live_dialogue_discovery();
    DIALOGUE_FAST_DISCOVERY_RUNNING.store(false, Ordering::SeqCst);
    0
}

pub(crate) unsafe fn refresh_live_dialogue_discovery() {
    let request = DIALOGUE_DISCOVERY_REQUEST_FRAME.load(Ordering::SeqCst);
    let request_attempts = if request == 0 {
        0
    } else {
        DIALOGUE_DISCOVERY_REQUEST_ATTEMPTS.fetch_add(1, Ordering::SeqCst) + 1
    };
    let Some((window_base, buffer)) = read_runtime_dialogue_window() else {
        return;
    };
    let selected_language = module_base()
        .ok()
        .and_then(|base| selected_game_language(base));
    let allow_initial_marked_candidate = selected_language.is_some();
    let candidates = collect_runtime_dialogue_candidates(&buffer, window_base);
    let current = DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst);
    let was_baselined = DIALOGUE_DISCOVERY_BASELINED.swap(true, Ordering::SeqCst);
    let Ok(mut previous) = dialogue_discovery_snapshot().lock() else {
        return;
    };
    let selection = select_dialogue_discovery_candidate(
        &candidates,
        &previous,
        current,
        was_baselined,
        allow_initial_marked_candidate,
    );
    previous.clear();
    previous.extend(
        candidates
            .iter()
            .map(|candidate| (candidate.address, hash_text(&candidate.message))),
    );
    drop(previous);

    let Some((address, mode)) = selection else {
        return;
    };
    let Some(candidate) = candidates
        .iter()
        .find(|candidate| candidate.address == address)
    else {
        return;
    };
    if address == current {
        return;
    }
    if DIALOGUE_ACTIVE_SLOT_ADDRESS
        .compare_exchange(current, address, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        if request != 0
            && DIALOGUE_DISCOVERY_REQUEST_FRAME
                .compare_exchange(request, 0, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        {
            DIALOGUE_DISCOVERY_REQUEST_ATTEMPTS.store(0, Ordering::SeqCst);
        }
        log_line(&format!(
            "dialogue auto-discovery mode={} window=0x{:X} address=0x{:X} score={} marker_score={} script_resolved={} request_attempts={} text={:?}",
            mode,
            window_base,
            address,
            candidate.score,
            candidate.marker_score,
            candidate.script_resolved,
            request_attempts,
            candidate.message
        ));
    }
}

pub(crate) fn select_dialogue_discovery_candidate(
    candidates: &[DialogueDiscoveryCandidate],
    previous: &[(usize, u64)],
    current: usize,
    was_baselined: bool,
    allow_initial_marked_candidate: bool,
) -> Option<(usize, &'static str)> {
    let changed_since_previous = |candidate: &DialogueDiscoveryCandidate| {
        previous
            .iter()
            .find(|(address, _)| *address == candidate.address)
            .map(|(_, old_hash)| *old_hash != hash_text(&candidate.message))
            .unwrap_or(true)
    };

    if current < 0x10000 {
        let evidence_rank = |candidate: &DialogueDiscoveryCandidate| {
            if is_likely_active_dialogue(&candidate.message) {
                3u8
            } else if was_baselined
                && changed_since_previous(candidate)
                && candidate.script_resolved
                && candidate.score >= DIALOGUE_DISCOVERY_MIN_DYNAMIC_SCORE
            {
                2u8
            } else if allow_initial_marked_candidate
                && candidate.marker_score >= 320
                && candidate.score >= 300
            {
                1u8
            } else {
                0u8
            }
        };
        let candidate = candidates
            .iter()
            .filter(|candidate| evidence_rank(candidate) != 0)
            .max_by_key(|candidate| (evidence_rank(candidate), candidate.score))?;
        let mode = match evidence_rank(candidate) {
            3 => "initial-known",
            2 => "initial-script",
            _ => "initial-marked",
        };
        return Some((candidate.address, mode));
    }

    let candidate = candidates
        .iter()
        .filter(|candidate| {
            candidate.address != current
                && candidate.address.abs_diff(current) >= DIALOGUE_LINE_STRIDE * 4
                && was_baselined
                && changed_since_previous(candidate)
                && candidate.score >= DIALOGUE_DISCOVERY_MIN_DYNAMIC_SCORE
                && (candidate.script_resolved || candidate.marker_score >= 320)
        })
        .max_by_key(|candidate| (u8::from(candidate.script_resolved), candidate.score))?;
    let mode = if candidate.script_resolved {
        "changed-script"
    } else {
        "changed-marked"
    };
    Some((candidate.address, mode))
}

pub(crate) fn runtime_dialogue_window_base(lookup_base: usize) -> Option<usize> {
    lookup_base.checked_sub(DIALOGUE_LOOKUP_TO_WINDOW_CENTER + DIALOGUE_RUNTIME_WINDOW_SIZE / 2)
}

pub(crate) unsafe fn read_runtime_dialogue_window() -> Option<(usize, Vec<u8>)> {
    let base = module_base().ok()?;
    let lookup_base = read_usize(base + STRING_LOOKUP_BASE_PTR_OFFSET)?;
    let window_base = runtime_dialogue_window_base(lookup_base)?;
    let window_end = window_base.checked_add(DIALOGUE_RUNTIME_WINDOW_SIZE)?;
    let mut buffer = vec![0u8; DIALOGUE_RUNTIME_WINDOW_SIZE];
    let mut total_read = 0usize;
    let mut cursor = window_base;

    while cursor < window_end {
        let mut mbi = MemoryBasicInformation {
            BaseAddress: ptr::null_mut(),
            AllocationBase: ptr::null_mut(),
            AllocationProtect: 0,
            PartitionId: 0,
            RegionSize: 0,
            State: 0,
            Protect: 0,
            Type: 0,
        };
        if VirtualQuery(
            cursor as *const c_void,
            &mut mbi,
            std::mem::size_of::<MemoryBasicInformation>(),
        ) == 0
        {
            cursor = cursor.saturating_add(0x1000);
            continue;
        }

        let region_base = mbi.BaseAddress as usize;
        let region_end = region_base.saturating_add(mbi.RegionSize);
        let chunk_start = cursor.max(region_base);
        let chunk_end = region_end.min(window_end);
        if chunk_end <= chunk_start {
            cursor = cursor.saturating_add(0x1000);
            continue;
        }

        if mbi.State == MEM_COMMIT
            && (mbi.Protect & PAGE_NOACCESS) == 0
            && (mbi.Protect & PAGE_GUARD) == 0
        {
            let buffer_offset = chunk_start.saturating_sub(window_base);
            let chunk_len = chunk_end.saturating_sub(chunk_start);
            let mut bytes_read = 0usize;
            if ReadProcessMemory(
                GetCurrentProcess(),
                chunk_start as *const c_void,
                buffer.as_mut_ptr().add(buffer_offset) as *mut c_void,
                chunk_len,
                &mut bytes_read,
            ) != 0
            {
                total_read = total_read.saturating_add(bytes_read);
            }
        }
        cursor = chunk_end;
    }

    if total_read <= DIALOGUE_LINE_STRIDE * DIALOGUE_ROW_COUNT {
        None
    } else {
        Some((window_base, buffer))
    }
}

pub(crate) fn collect_runtime_dialogue_candidates(
    buffer: &[u8],
    window_base: usize,
) -> Vec<DialogueDiscoveryCandidate> {
    let mut candidates = Vec::new();
    let limit = buffer
        .len()
        .saturating_sub(DIALOGUE_LINE_STRIDE * DIALOGUE_ROW_COUNT + 1);
    let mut offset = 0usize;
    while offset < limit {
        if is_dialogue_line_start(buffer, offset) {
            if let Some(group) =
                read_dialogue_line_group_details(buffer, offset, DIALOGUE_LINE_STRIDE, 96, false)
            {
                candidates.push(DialogueDiscoveryCandidate {
                    address: window_base.saturating_add(offset),
                    score: group.score,
                    marker_score: nearby_dialogue_marker_score(
                        buffer,
                        offset,
                        DIALOGUE_LINE_STRIDE,
                    ),
                    script_resolved: dialogue_lines_have_strict_script_evidence(&group.lines),
                    message: group.message,
                });
            }
        }
        offset += 1;
    }
    candidates
}

pub(crate) unsafe fn snapshot_runtime_dialogue_window() -> usize {
    let Some((window_base, buffer)) = read_runtime_dialogue_window() else {
        log_line("F8 runtime dialogue snapshot unavailable; runtime data region is not ready");
        return 0;
    };
    let mut candidates = collect_runtime_dialogue_candidates(&buffer, window_base);
    candidates.sort_by(|left, right| right.score.cmp(&left.score));
    log_line(&format!(
        "F8 runtime dialogue snapshot window=0x{:X}+0x{:X} candidates={}",
        window_base,
        buffer.len(),
        candidates.len()
    ));
    for (rank, candidate) in candidates.iter().take(48).enumerate() {
        log_line(&format!(
            "F8 runtime candidate rank={} address=0x{:X} score={} marker_score={} script_resolved={} text={:?}",
            rank + 1,
            candidate.address,
            candidate.score,
            candidate.marker_score,
            candidate.script_resolved,
            candidate.message
        ));
    }

    let active = DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst);
    let expected_focus = DIALOGUE_RUNTIME_WINDOW_SIZE / 2;
    let focus = active
        .checked_sub(window_base)
        .filter(|offset| *offset < buffer.len())
        .unwrap_or(expected_focus);
    let mut runs = ascii_runs_with_offsets(&buffer, 12, 160)
        .into_iter()
        .filter_map(|(offset, raw)| {
            let text = normalize_dialogue_message(&raw);
            if starts_like_displayed_dialogue(&text)
                && is_dialogue_candidate_text(&text)
                && !is_rejected_dialogue_line(&text)
            {
                Some((offset, text))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    runs.sort_by(|left, right| {
        left.0
            .abs_diff(focus)
            .cmp(&right.0.abs_diff(focus))
            .then_with(|| right.1.len().cmp(&left.1.len()))
    });
    log_line(&format!(
        "F8 runtime ascii snapshot focus=0x{:X} plausible_runs={}",
        window_base.saturating_add(focus),
        runs.len()
    ));
    for (rank, (offset, text)) in runs.iter().take(120).enumerate() {
        log_line(&format!(
            "F8 runtime ascii rank={} address=0x{:X} distance=0x{:X} text={:?}",
            rank + 1,
            window_base.saturating_add(*offset),
            offset.abs_diff(focus),
            text
        ));
    }
    candidates.len()
}

pub(crate) fn start_dialogue_scan_thread() {
    if DIALOGUE_SCAN_RUNNING.swap(true, Ordering::SeqCst) {
        log_line("F7 dialogue scan ignored; previous scan still running");
        let _ = speak("Dialogue scan already running.", true);
        return;
    }

    unsafe {
        let handle = CreateThread(
            ptr::null_mut(),
            0,
            dialogue_scan_thread,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
        );
        if handle.is_null() {
            DIALOGUE_SCAN_RUNNING.store(false, Ordering::SeqCst);
            log_line("ERROR: failed to create F7 dialogue scan thread");
            let _ = speak("Dialogue scan could not start.", true);
        } else {
            CloseHandle(handle);
            log_line("F7 dialogue scan thread started");
        }
    }
}

pub(crate) unsafe extern "system" fn dialogue_scan_thread(_param: *mut c_void) -> Dword {
    match scan_current_dialogue_lines() {
        Some((message, score, address)) => {
            let hash = hash_text(&message);
            DIALOGUE_LAST_SPOKEN_HASH.store(hash, Ordering::SeqCst);
            mark_active_dialogue_announced(address);
            log_line(&format!(
                "F7 dialogue scan best address=0x{:X} score={} text={:?}",
                address, score, message
            ));
            let voiced = dialogue_has_matching_voice(&message);
            queue_dialogue_speech(message, voiced);
        }
        None => {
            log_line("F7 dialogue scan found no candidate");
            let _ = speak("No dialogue found.", true);
        }
    }
    DIALOGUE_SCAN_RUNNING.store(false, Ordering::SeqCst);
    0
}

pub(crate) unsafe fn read_active_dialogue_slot(
    address: usize,
    _stride: usize,
    _max_line_len: usize,
) -> Option<String> {
    let rows = read_active_dialogue_rows(address)?;
    let message = normalize_dialogue_message(
        &rows
            .iter()
            .filter(|row| !row.is_empty())
            .map(|row| row.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    );
    if message.len() < 4 {
        None
    } else {
        Some(message)
    }
}

pub(crate) unsafe fn resolve_active_dialogue(address: usize) -> Option<String> {
    let mut latest = None;
    for attempt in 0..24usize {
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        poll_active_dialogue_state(frame & !1);
        if let Some(current) = current_active_dialogue(address) {
            let settled = frame.saturating_sub(current.3) >= 5;
            latest = Some(current);
            if settled || attempt == 23 {
                break;
            }
        }
        Sleep(25);
    }

    let (message, rows, generation, last_change_frame) = latest?;
    log_line(&format!(
        "F7 active_dialogue_state address=0x{:X} generation={} last_change_frame={} rows={:?}",
        address, generation, last_change_frame, rows
    ));
    if let Some(source_text) = match_recent_text_assignment(&rows, &message) {
        return Some(source_text);
    }
    Some(message)
}

pub(crate) fn match_recent_text_assignment(rows: &[String; 3], message: &str) -> Option<String> {
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let events = text_assign_cache().lock().ok()?.clone();
    let recent: Vec<TextAssignEvent> = events
        .into_iter()
        .filter(|event| frame.saturating_sub(event.frame) <= 900)
        .collect();
    log_line(&format!(
        "F7 text_assign_recent frame={} count={}",
        frame,
        recent.len()
    ));
    for event in recent.iter().rev().take(8).rev() {
        log_line(&format!(
            "F7 text_assign_recent call={} frame={} dest=0x{:X} source=0x{:X} text={:?}",
            event.call, event.frame, event.destination, event.source, event.text
        ));
    }

    let mut best: Option<(String, usize, TextAssignEvent)> = None;
    for event in recent {
        let candidate = normalize_dialogue_message(&event.text);
        if candidate.len() < 12 || candidate.len() > 500 {
            continue;
        }

        let mut score = 0usize;
        for row in rows {
            if row.len() < 10 {
                continue;
            }
            if candidate.contains(row) {
                score = score.saturating_add(row.len() * 4);
            } else if row.contains(&candidate) && candidate.len() >= 16 {
                score = score.saturating_add(candidate.len() * 2);
            } else {
                let prefix = common_ascii_prefix_len(&candidate, row);
                if prefix >= 16 {
                    score = score.saturating_add(prefix * 2);
                }
            }
        }
        if candidate.contains(message) {
            score = score.saturating_add(message.len() * 3);
        }
        if score < 40 {
            continue;
        }

        let replace = best
            .as_ref()
            .map(|(_, best_score, best_event)| {
                score > *best_score || (score == *best_score && event.frame >= best_event.frame)
            })
            .unwrap_or(true);
        if replace {
            best = Some((candidate, score, event));
        }
    }

    let (candidate, score, event) = best?;
    log_line(&format!(
        "F7 text_assign_match call={} frame={} dest=0x{:X} source=0x{:X} score={} text={:?}",
        event.call, event.frame, event.destination, event.source, score, candidate
    ));
    Some(candidate)
}

pub(crate) fn common_ascii_prefix_len(left: &str, right: &str) -> usize {
    left.as_bytes()
        .iter()
        .zip(right.as_bytes())
        .take_while(|(left_byte, right_byte)| left_byte == right_byte)
        .count()
}

pub(crate) unsafe fn scan_current_dialogue_lines() -> Option<(String, i32, usize)> {
    const MAX_ADDRESS: usize = 0x0000_8000_0000_0000;
    const MAX_CHUNK: usize = 16 * 1024 * 1024;
    const LINE_STRIDE: usize = 0xC0;
    const MAX_LINE_LEN: usize = 96;

    let active_slot = DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst);
    if active_slot >= 0x10000 {
        if let Some(message) = resolve_active_dialogue(active_slot) {
            log_line(&format!(
                "F7 active_dialogue_resolved address=0x{:X} text={:?}",
                active_slot, message
            ));
            return Some((message, 10_000, active_slot));
        }
        if let Some(message) = read_active_dialogue_slot(active_slot, LINE_STRIDE, MAX_LINE_LEN) {
            log_line(&format!(
                "F7 active_dialogue_slot_fallback address=0x{:X} text={:?}",
                active_slot, message
            ));
            return Some((message, 9_000, active_slot));
        }
    }
    let payload_allocation = current_payload_allocation_base();
    let process = GetCurrentProcess();
    let mut address = 0usize;
    let mut best: Option<(String, i32, usize)> = None;
    let mut active_best: Option<(String, i32, usize)> = None;
    let mut top_candidates: Vec<(String, i32, usize)> = Vec::new();
    let mut candidates = 0usize;

    while address < MAX_ADDRESS {
        let mut mbi = MemoryBasicInformation {
            BaseAddress: ptr::null_mut(),
            AllocationBase: ptr::null_mut(),
            AllocationProtect: 0,
            PartitionId: 0,
            RegionSize: 0,
            State: 0,
            Protect: 0,
            Type: 0,
        };
        let queried = VirtualQuery(
            address as *const c_void,
            &mut mbi,
            std::mem::size_of::<MemoryBasicInformation>(),
        );
        if queried == 0 {
            address = address.saturating_add(0x10000);
            continue;
        }

        let base = mbi.BaseAddress as usize;
        let size = mbi.RegionSize;
        let next = base
            .saturating_add(size)
            .max(address.saturating_add(0x1000));
        let protect = mbi.Protect;
        let allocation = mbi.AllocationBase as usize;
        let readable = mbi.State == MEM_COMMIT
            && mbi.Type == MEM_PRIVATE
            && base < 0x0000_7000_0000_0000
            && size > LINE_STRIDE * 2
            && (protect & PAGE_NOACCESS) == 0
            && (protect & PAGE_GUARD) == 0
            && allocation != payload_allocation;

        if readable {
            let mut chunk_offset = 0usize;
            while chunk_offset < size {
                let chunk_size = std::cmp::min(MAX_CHUNK, size - chunk_offset);
                let chunk_base = base.saturating_add(chunk_offset);
                let mut buffer = vec![0u8; chunk_size];
                let mut bytes_read = 0usize;
                let ok = ReadProcessMemory(
                    process,
                    chunk_base as *const c_void,
                    buffer.as_mut_ptr() as *mut c_void,
                    chunk_size,
                    &mut bytes_read,
                );
                if ok != 0 && bytes_read > LINE_STRIDE * 2 {
                    buffer.truncate(bytes_read);
                    let limit = buffer.len().saturating_sub(LINE_STRIDE * 2 + 1);
                    let mut i = 0usize;
                    while i < limit {
                        if !is_dialogue_line_start(&buffer, i) {
                            i += 1;
                            continue;
                        }
                        if let Some((message, score)) =
                            read_dialogue_line_group(&buffer, i, LINE_STRIDE, MAX_LINE_LEN, true)
                        {
                            candidates += 1;
                            let absolute = chunk_base + i;
                            if is_target_dialogue_debug_match(&message) {
                                log_line(&format!(
                                    "F7 dialogue target_match address=0x{:X} score={} text={:?}",
                                    absolute, score, message
                                ));
                            }
                            if is_likely_active_dialogue(&message) {
                                let replace_active = active_best
                                    .as_ref()
                                    .map(|(_, best_score, _)| score > *best_score)
                                    .unwrap_or(true);
                                if replace_active {
                                    active_best = Some((message.clone(), score, absolute));
                                }
                            }
                            track_top_dialogue_candidate(
                                &mut top_candidates,
                                message.clone(),
                                score,
                                absolute,
                            );
                            let replace = best
                                .as_ref()
                                .map(|(_, best_score, _)| score > *best_score)
                                .unwrap_or(true);
                            if replace {
                                best = Some((message, score, absolute));
                            }
                        }
                        i += 1;
                    }
                }
                chunk_offset = chunk_offset.saturating_add(MAX_CHUNK);
            }
        }
        address = next;
    }

    if let Some((message, _score, address)) = active_best.as_ref() {
        DIALOGUE_ACTIVE_SLOT_ADDRESS.store(*address, Ordering::SeqCst);
        log_line(&format!(
            "F7 active_dialogue_slot address=0x{:X} text={:?}",
            address, message
        ));
    }

    log_line(&format!("F7 dialogue scan candidates={}", candidates));
    for (index, (message, score, address)) in top_candidates.iter().enumerate() {
        log_line(&format!(
            "F7 dialogue candidate rank={} address=0x{:X} score={} text={:?}",
            index + 1,
            address,
            score,
            message
        ));
    }
    if active_best.is_some() {
        active_best
    } else {
        log_line("F7 dialogue scan suppressing non-active database candidates");
        None
    }
}

pub(crate) fn track_top_dialogue_candidate(
    top_candidates: &mut Vec<(String, i32, usize)>,
    message: String,
    score: i32,
    address: usize,
) {
    top_candidates.push((message, score, address));
    top_candidates.sort_by(|left, right| right.1.cmp(&left.1));
    if top_candidates.len() > 16 {
        top_candidates.truncate(16);
    }
}

pub(crate) fn is_likely_active_dialogue(message: &str) -> bool {
    let normalized = normalize_dialogue_message(message);
    dialogue_index().initial.binary_search(&normalized).is_ok()
        || is_initial_english_dialogue(&normalized)
}

pub(crate) fn is_initial_english_dialogue(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("welcome to my pocket netherworld")
        || lower.contains("when you want to talk")
        || lower.contains("this is the netherworld hospital")
        || lower.contains("when you're injured")
        || lower.contains("your wounds")
        || lower.contains("change the zoom")
        || lower.contains("spin the camera")
}

pub(crate) fn is_target_dialogue_debug_match(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("hospital")
        || lower.contains("injured")
        || lower.contains("wounds")
        || lower.contains("change the view")
        || lower.contains("spin the camera")
        || lower.contains("camera")
}

pub(crate) fn is_dialogue_line_start(buffer: &[u8], offset: usize) -> bool {
    if offset >= buffer.len() || !is_possible_utf8_lead_byte(buffer[offset]) {
        return false;
    }
    if offset > 0 && (is_printable_ascii(buffer[offset - 1]) || buffer[offset - 1] >= 0x80) {
        return false;
    }
    true
}

pub(crate) fn is_possible_utf8_lead_byte(byte: u8) -> bool {
    is_printable_ascii(byte) || (0xC2..=0xF4).contains(&byte)
}

pub(crate) fn read_dialogue_line_group_details(
    buffer: &[u8],
    offset: usize,
    stride: usize,
    max_line_len: usize,
    reject_static_localizations: bool,
) -> Option<DialogueLineGroup> {
    let mut lines = Vec::new();
    for line_index in 0..4usize {
        let line_offset = offset + line_index * stride;
        if line_offset >= buffer.len() {
            break;
        }
        if let Some(line) = read_candidate_dialogue_line(buffer, line_offset, stride, max_line_len)
        {
            if is_rejected_dialogue_line(&line)
                || (reject_static_localizations && is_static_dialogue_archive_line(&line))
            {
                return None;
            }
            lines.push(line);
        } else if line_index == 0 {
            return None;
        } else {
            break;
        }
    }

    if lines.is_empty() {
        return None;
    }
    if !starts_like_displayed_dialogue(&lines[0]) {
        return None;
    }
    let message = normalize_dialogue_message(&lines.join(" "));
    if message.len() < 18 || message.len() > 280 || !has_dialogue_phrase_shape(&message) {
        return None;
    }
    if is_rejected_dialogue_line(&message)
        || (reject_static_localizations && is_static_dialogue_archive_line(&message))
    {
        return None;
    }

    let mut score = message.len() as i32;
    if lines.len() >= 2 {
        score += 120;
    }
    if lines.len() >= 3 {
        score += 80;
    }
    if message.ends_with('.') || message.ends_with('!') || message.ends_with('?') {
        score += 30;
    }
    if message.contains(" K ") || message.contains(" button") {
        score += 200;
    }
    if message.contains(" talk ") || message.contains("citizens") {
        score += 80;
    }
    if is_target_dialogue_debug_match(&message)
        || message.contains("This is the Netherworld Hospital")
        || message.contains("When you're injured")
        || message.contains("your wounds")
        || message.contains("change the zoom")
    {
        score += 650;
    }
    if message.contains("Welcome to my pocket Netherworld")
        || message.contains("When you want to talk")
    {
        score += 250;
    }
    score += nearby_dialogue_marker_score(buffer, offset, stride);
    if has_repeated_dialogue_phrase(&message) {
        score -= 350;
    }
    if message.contains("memory_scan") || message.contains("preview=") {
        score -= 500;
    }
    Some(DialogueLineGroup {
        lines,
        message,
        score,
    })
}

pub(crate) fn read_dialogue_line_group(
    buffer: &[u8],
    offset: usize,
    stride: usize,
    max_line_len: usize,
    reject_static_localizations: bool,
) -> Option<(String, i32)> {
    read_dialogue_line_group_details(
        buffer,
        offset,
        stride,
        max_line_len,
        reject_static_localizations,
    )
    .map(|group| (group.message, group.score))
}

pub(crate) fn nearby_dialogue_marker_score(buffer: &[u8], offset: usize, stride: usize) -> i32 {
    let start = offset.saturating_sub(0x800);
    let end = std::cmp::min(
        buffer.len(),
        offset.saturating_add(stride * 4).saturating_add(0x800),
    );
    let context = String::from_utf8_lossy(&buffer[start..end]).to_ascii_lowercase();
    let mut score = 0;
    const SPEAKERS: [&str; 10] = [
        "seraphina",
        "killia",
        "red magnus",
        "christo",
        "usalia",
        "zeroken",
        "majorita",
        "void dark",
        "prinnies",
        "prinny",
    ];
    if SPEAKERS.iter().any(|speaker| context.contains(speaker)) {
        score += 320;
    }
    if context.contains("next") {
        score += 40;
    }
    if context.contains("skip") {
        score += 40;
    }
    score
}

pub(crate) fn has_repeated_dialogue_phrase(message: &str) -> bool {
    let words: Vec<String> = message
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .filter(|word| word.len() >= 2)
        .collect();
    if words.len() < 6 {
        return false;
    }
    for size in 3..=5usize {
        if words.len() < size * 2 {
            continue;
        }
        for first in 0..=words.len() - size {
            for second in first + size..=words.len() - size {
                if words[first..first + size] == words[second..second + size] {
                    return true;
                }
            }
        }
    }
    false
}

pub(crate) fn read_candidate_dialogue_line(
    buffer: &[u8],
    offset: usize,
    stride: usize,
    max_line_len: usize,
) -> Option<String> {
    if offset >= buffer.len() || !is_possible_utf8_lead_byte(buffer[offset]) {
        return None;
    }
    let max_end = std::cmp::min(buffer.len(), offset + max_line_len);
    let mut at = offset;
    while at < max_end {
        let byte = buffer[at];
        if byte == 0 {
            break;
        }
        at += 1;
    }
    if at.saturating_sub(offset) < 4 || at >= buffer.len() || buffer[at] != 0 {
        return None;
    }
    if !has_rendered_line_slot_padding(buffer, at, offset.saturating_add(stride)) {
        return None;
    }
    let line = decode_utf8_dialogue_text(&buffer[offset..at])?;
    if line.len() < 4 || line.len() > 82 || !has_dialogue_phrase_shape(&line) {
        return None;
    }
    Some(line)
}

pub(crate) fn has_dialogue_phrase_shape(text: &str) -> bool {
    let alphanumeric = text
        .chars()
        .filter(|character| character.is_alphanumeric())
        .count();
    alphanumeric >= 4
        && (text.chars().any(|character| character.is_whitespace())
            || text.chars().any(|character| !character.is_ascii()))
}

pub(crate) fn has_rendered_line_slot_padding(
    buffer: &[u8],
    terminator: usize,
    slot_end: usize,
) -> bool {
    let padding_start = terminator.saturating_add(1);
    let padding_end = std::cmp::min(buffer.len(), std::cmp::min(slot_end, padding_start + 48));
    if padding_end <= padding_start {
        return false;
    }

    let mut nonzero = 0usize;
    let mut printable = 0usize;
    for byte in &buffer[padding_start..padding_end] {
        if *byte != 0 {
            nonzero += 1;
            if is_printable_ascii(*byte) {
                printable += 1;
            }
        }
    }

    nonzero <= 12 && printable <= 4
}

pub(crate) fn starts_like_displayed_dialogue(line: &str) -> bool {
    let trimmed = line.trim_start();
    let Some(first) = trimmed.chars().next() else {
        return false;
    };
    first.is_uppercase()
        || (!first.is_ascii() && first.is_alphabetic())
        || first == '"'
        || first == '\''
        || first == '('
        || first == '['
        || first == '.'
        || first == '?'
        || first == '!'
        || first == '\u{00AB}'
        || first == '\u{201C}'
        || first == '\u{2018}'
        || first == '\u{2026}'
}

pub(crate) fn is_script_language_fragment(line: &str) -> bool {
    let trimmed = line.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    let mut chars = trimmed.chars();
    let first = chars.next();
    let second = chars.next();
    if matches!(first, Some('x' | 'y' | 'z' | '{' | '|' | '}'))
        && second
            .map(|c| c.is_ascii_alphabetic() || c == '<' || c == '"')
            .unwrap_or(false)
    {
        return true;
    }
    lower.contains(";;")
}

pub(crate) fn normalize_dialogue_message(message: &str) -> String {
    let source = strip_dialogue_color_tags(
        &message
            .replace('￥', " ")
            .replace(";010;;011;", " camera controls ")
            .replace("\\n", " "),
    );
    let bytes = source.as_bytes();
    let mut output = String::new();
    let mut cursor = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b';' {
            let search_end = std::cmp::min(bytes.len(), index.saturating_add(8));
            if let Some(relative_end) = bytes[index + 1..search_end]
                .iter()
                .position(|byte| *byte == b';')
            {
                let end = index + 1 + relative_end;
                let code = &bytes[index + 1..end];
                if !code.is_empty() && code.iter().all(|byte| byte.is_ascii_digit()) {
                    output.push_str(&source[cursor..index]);
                    let replacement = match code {
                        b"004" => " K ",
                        b"005" => " L ",
                        b"900" => " movement controls ",
                        b"010" | b"011" => " camera control ",
                        _ => " button ",
                    };
                    output.push_str(replacement);
                    index = end + 1;
                    cursor = index;
                    continue;
                }
            }
        }
        index += 1;
    }
    output.push_str(&source[cursor..]);

    let mut normalized = output.split_whitespace().collect::<Vec<_>>().join(" ");
    while normalized.contains("button button") {
        normalized = normalized.replace("button button", "buttons");
    }
    normalized
}

pub(crate) fn strip_dialogue_color_tags(message: &str) -> String {
    let mut output = String::with_capacity(message.len());
    let mut cursor = 0usize;
    while cursor < message.len() {
        let remaining = &message[cursor..];
        let Some(relative_open) = remaining.find('<') else {
            output.push_str(remaining);
            break;
        };
        let open = cursor + relative_open;
        output.push_str(&message[cursor..open]);
        let tag = &message[open..];
        if ["</c>", "</a>", "</s>"]
            .iter()
            .any(|end| tag.starts_with(end))
        {
            cursor = open + 4;
            continue;
        }
        // Text size and shaking.
        if matches!(tag.as_bytes(), [b'<', b'a' | b's', b'0'..=b'3', b'>', ..]) {
            cursor = open + 4;
            continue;
        }
        if tag.starts_with("<c") {
            if let Some(relative_close) = tag.find('>') {
                if relative_close <= 16 {
                    cursor = open + relative_close + 1;
                    continue;
                }
            }
        }
        output.push('<');
        cursor = open + 1;
    }
    output
}

pub(crate) fn is_rejected_dialogue_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("memory_scan")
        || lower.contains("dialogue_scan")
        || lower.contains("preview=")
        || lower.contains("address=0x")
        || lower.contains("http")
        || lower.contains("c:\\")
        || lower.contains("program files")
        || lower.contains("steamapps")
        || lower.contains("processor_identifier")
        || lower.contains("specific operands")
        || lower.contains("phis in the module")
        || lower.contains("coalesced")
        || lower.contains("%s")
        || lower.contains("%d")
        || lower.contains("kernel32")
        || lower.contains("disgaea5.exe")
        || line.starts_with("lookup[")
        || line.starts_with("menu_")
}

pub(crate) fn is_static_dialogue_archive_line(line: &str) -> bool {
    if is_script_language_fragment(line) {
        return true;
    }
    let lower = line.to_ascii_lowercase();
    lower.contains("texture")
        || lower.contains("register")
        || lower.contains("instruction")
        || lower.contains("co-issued")
        || lower.contains("shader")
        || lower.contains("wpn-")
        || lower.contains("armor:")
        || lower.contains("weapon:")
        || lower.contains("a taste of curry")
        || lower.contains("curry, i want curry")
        || lower.contains("carnfinity")
        || lower.contains("dimensional devastation")
        || lower.contains("some kind of gale")
        || lower.contains("crisis averted")
        || lower.contains("among the flowers")
        || lower.contains("the first alliance")
        || lower.contains("becomes an ally")
        || lower.contains("empereur maudit")
        || lower.contains("nous comptons")
        || lower.contains("on their first show")
        || lower.contains("martian prinny")
        || lower.contains("bankai prinny")
        || lower.contains("%s")
        || lower.contains("combo (")
        || lower.contains("unique:%")
        || lower.contains("dual magichange:%")
        || lower.contains("magichange:%")
        || lower.contains("monde des objets")
        || lower.contains("sous-monde")
        || lower.contains("rien que pour toi")
        || lower.contains("flammes")
        || lower.contains("item world floors")
        || lower.contains("exclusive stage")
        || lower.contains("hellfire infused")
        || lower.contains("ultimate demon technique")
        || lower.contains("levels whole towns when angry")
        || lower.contains("doesn't go with the flow")
        || lower.contains(" appuyant")
        || lower.contains("vous ")
        || lower.contains("l'un ")
        || lower.contains("habitants")
        || lower.contains(" touche ")
}

pub(crate) fn start_memory_scan_thread() {
    if MEMORY_SCAN_RUNNING.swap(true, Ordering::SeqCst) {
        log_line("F8 dialogue snapshot ignored; previous snapshot still running");
        let _ = speak("Dialogue snapshot already running.", true);
        return;
    }

    unsafe {
        let handle = CreateThread(
            ptr::null_mut(),
            0,
            memory_scan_thread,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
        );
        if handle.is_null() {
            MEMORY_SCAN_RUNNING.store(false, Ordering::SeqCst);
            log_line("ERROR: failed to create F8 dialogue snapshot thread");
            let _ = speak("Dialogue snapshot could not start.", true);
        } else {
            CloseHandle(handle);
            log_line("F8 dialogue snapshot thread started");
            let _ = speak("Dialogue snapshot started.", true);
        }
    }
}

pub(crate) unsafe extern "system" fn memory_scan_thread(_param: *mut c_void) -> Dword {
    let candidates = snapshot_runtime_dialogue_window();
    let message = format!("Dialogue snapshot complete. {} candidates.", candidates);
    log_line(&format!(
        "F8 dialogue snapshot complete candidates={}",
        candidates
    ));
    let _ = speak(&message, true);
    MEMORY_SCAN_RUNNING.store(false, Ordering::SeqCst);
    0
}

pub(crate) fn is_dialogue_candidate_text(text: &str) -> bool {
    let trimmed = text.trim();
    if !is_speakable_text(trimmed) || trimmed.len() > 240 {
        return false;
    }
    if matches!(
        trimmed,
        "Start"
            | "Continue"
            | "Settings"
            | "Help"
            | "Items"
            | "Characters"
            | "Save"
            | "Load"
            | "Delete"
    ) {
        return false;
    }
    trimmed.contains(' ') || trimmed.contains('.') || trimmed.contains('?') || trimmed.contains('!')
}
