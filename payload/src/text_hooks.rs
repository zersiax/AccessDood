//! Text, notice and skill-learn hooks.

use super::*;

pub(crate) const TEXT_WIDGET_OFFSET: usize = 0x1C7990;

pub(crate) const TEXT_WIDGET_PATCH_LEN: usize = 15;

pub(crate) const TEXT_ASSIGN_OFFSET: usize = 0x0988E0;

pub(crate) const TEXT_ASSIGN_PATCH_LEN: usize = 15;

pub(crate) const DRAW_TEXT_OFFSET: usize = 0x2B44B0;

pub(crate) const DRAW_TEXT_PATCH_LEN: usize = 16;

pub(crate) const TEXT_QUEUE_OFFSET: usize = 0x2B3F50;

pub(crate) const TEXT_QUEUE_PATCH_LEN: usize = 20;

pub(crate) const NOTICE_ENQUEUE_OFFSET: usize = 0x2B3E30;

pub(crate) const NOTICE_ENQUEUE_PATCH_LEN: usize = 16;

pub(crate) const SKILL_LEARN_BUILDER_OFFSET: usize = 0x2B_2BF0;

pub(crate) const SKILL_LEARN_BUILDER_PATCH_LEN: usize = 20;

pub(crate) const NOTICE_STANDARD_VTABLE_OFFSET: usize = 0x98_A0B0;

pub(crate) const NOTICE_EVENT_VTABLE_OFFSET: usize = 0x98_A060;

pub(crate) const NOTICE_ALTERNATE_VTABLE_OFFSET: usize = 0x98_A038;

pub(crate) const NOTICE_ROW_RICH_TEXT_OFFSET: usize = 0x88;

pub(crate) const NOTICE_STANDARD_ROW_BASE: usize = 0x20;

pub(crate) const NOTICE_ALTERNATE_ROW_BASE: usize = 0x28;

pub(crate) const NOTICE_STANDARD_COUNT_OFFSET: usize = 0x2EA4;

pub(crate) const NOTICE_ALTERNATE_COUNT_OFFSET: usize = 0x5FC;

pub(crate) const NOTICE_ALTERNATE_MAX_ROWS: usize = 2;

pub(crate) const NOTIFICATION_ENTRY_CONSTRUCTOR_OFFSET: usize = 0x1A_D840;

pub(crate) const NOTIFICATION_ENTRY_CONSTRUCTOR_PATCH_LEN: usize = 14;

pub(crate) const NOTIFICATION_ENTRY_PRIMARY_TEXT_OFFSET: usize = 0x20;

pub(crate) const NOTIFICATION_ENTRY_SECONDARY_TEXT_OFFSET: usize = 0xA0;

pub(crate) const NOTIFICATION_ENTRY_PRIMARY_PRESENT_OFFSET: usize = 0x1A0;

pub(crate) const NOTIFICATION_ENTRY_SECONDARY_PRESENT_OFFSET: usize = 0x1A1;

pub(crate) const NOTIFICATION_ENTRY_SNAPSHOT_LEN: usize = 0x1A2;

pub(crate) const NOTICE_SPEECH_SETTLE_MILLIS: u64 = 450;

pub(crate) const NOTICE_SPEECH_MAX_BATCH_MILLIS: u64 = 1_500;

pub(crate) const SKILL_LEARN_EVENT_MAX_AGE_FRAMES: u64 = 1_800;

pub(crate) const SKILL_LEARN_EVENT_MAX_PENDING: usize = 64;

pub(crate) const BATTLE_DRAW_TEXT_SAMPLE_INTERVAL_FRAMES: u64 = 6;

pub(crate) const BATTLE_DRAW_TEXT_MAX_UNIQUE: usize = 512;

pub(crate) const GAME_RECORD_TABLE_COUNT_OFFSET: usize = 0xA03810;

pub(crate) const GAME_RECORD_STRIDE: usize = 0x430;

pub(crate) type TextAssignFn = unsafe extern "system" fn(usize, usize, usize, usize) -> usize;

pub(crate) type DrawTextFn =
    unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> usize;

pub(crate) type TextQueueFn = unsafe extern "system" fn(
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) -> usize;

pub(crate) type NoticeEnqueueFn = unsafe extern "system" fn(usize, usize);

pub(crate) type SkillLearnBuilderFn = unsafe extern "system" fn(usize, usize, usize);

pub(crate) type NotificationEntryConstructorFn =
    unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize) -> usize;

pub(crate) static TEXT_WIDGET_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static TEXT_ASSIGN_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static TEXT_ASSIGN_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static TEXT_ASSIGN_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static TEXT_ASSIGN_RECENT: OnceLock<Mutex<Vec<TextAssignEvent>>> = OnceLock::new();

pub(crate) static DRAW_TEXT_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static DRAW_TEXT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static DRAW_TEXT_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static DRAW_TEXT_RECENT_LINES: OnceLock<Mutex<Vec<RenderedTextLine>>> = OnceLock::new();

pub(crate) static TEXT_QUEUE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static TEXT_QUEUE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static TEXT_QUEUE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static TEXT_QUEUE_LAST_SPOKEN_HASH: AtomicU64 = AtomicU64::new(0);

/// When the notice behind `TEXT_QUEUE_LAST_SPOKEN_HASH` was last seen.
static NOTICE_LAST_SEEN: Mutex<Option<Instant>> = Mutex::new(None);

/// The same words again after this long are a new message, not an echo.
const NOTICE_ECHO_MILLIS: u64 = 1_500;

pub(crate) fn notice_is_echo(same_text: bool, since_last: Option<Duration>) -> bool {
    same_text && since_last.is_some_and(|since| since < Duration::from_millis(NOTICE_ECHO_MILLIS))
}

pub(crate) static NOTICE_ENQUEUE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static NOTICE_ENQUEUE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static NOTICE_ENQUEUE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static SKILL_LEARN_BUILDER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SKILL_LEARN_BUILDER_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SKILL_LEARN_BUILDER_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static SKILL_LEARN_EVENTS: OnceLock<Mutex<Vec<SkillLearnEvent>>> = OnceLock::new();

pub(crate) static NOTIFICATION_ENTRY_CONSTRUCTOR_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static NOTIFICATION_ENTRY_CONSTRUCTOR_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static NOTIFICATION_ENTRY_CONSTRUCTOR_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static PENDING_MAIN_MENU_SPEECH: OnceLock<Mutex<Option<String>>> = OnceLock::new();

pub(crate) const NOTICE_STANDARD_LAYOUT: NoticeTextLayout = NoticeTextLayout {
    row_base: NOTICE_STANDARD_ROW_BASE,
    row_stride: NOTICE_ROW_STRIDE,
    count_offset: NOTICE_STANDARD_COUNT_OFFSET,
    max_rows: NOTICE_STANDARD_MAX_ROWS,
    snapshot_len: NOTICE_STANDARD_COUNT_OFFSET + std::mem::size_of::<i16>(),
};

pub(crate) const NOTICE_ALTERNATE_LAYOUT: NoticeTextLayout = NoticeTextLayout {
    row_base: NOTICE_ALTERNATE_ROW_BASE,
    row_stride: NOTICE_ROW_STRIDE,
    count_offset: NOTICE_ALTERNATE_COUNT_OFFSET,
    max_rows: NOTICE_ALTERNATE_MAX_ROWS,
    snapshot_len: NOTICE_ALTERNATE_COUNT_OFFSET + std::mem::size_of::<i16>(),
};

pub(crate) fn drain_text_queue_speech() {
    let pending = {
        let Ok(mut pending) = pending_text_queue_speech().lock() else {
            return;
        };
        let Some(batch) = pending.as_ref() else {
            return;
        };
        let settled =
            batch.updated_at.elapsed() >= Duration::from_millis(NOTICE_SPEECH_SETTLE_MILLIS);
        let maximum_wait_reached =
            batch.started_at.elapsed() >= Duration::from_millis(NOTICE_SPEECH_MAX_BATCH_MILLIS);
        if !settled && !maximum_wait_reached {
            return;
        }
        pending.take()
    };

    let Some(pending) = pending else {
        return;
    };
    let message_count = pending.messages.len();
    let message = pending
        .messages
        .iter()
        .map(|queued| queued.text.trim())
        .filter(|message| !message.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let hash = hash_text(&message);
    if DIALOGUE_LAST_SPOKEN_HASH.load(Ordering::SeqCst) == hash {
        TEXT_QUEUE_LAST_SPOKEN_HASH.store(hash, Ordering::SeqCst);
        return;
    }
    let previous = TEXT_QUEUE_LAST_SPOKEN_HASH.swap(hash, Ordering::SeqCst);
    let since_last = NOTICE_LAST_SEEN
        .lock()
        .ok()
        .and_then(|mut seen| seen.replace(pending.started_at))
        .map(|seen| pending.started_at.saturating_duration_since(seen));
    if !notice_is_echo(previous == hash, since_last) {
        let spoken = speak(&message, false);
        log_line(&format!(
            "notice_speak_deferred messages={} text={:?} returned {}",
            message_count, message, spoken
        ));
    }
}

pub(crate) fn pending_main_menu_speech() -> &'static Mutex<Option<String>> {
    PENDING_MAIN_MENU_SPEECH.get_or_init(|| Mutex::new(None))
}

pub(crate) fn queue_main_menu_speech(message: String) {
    if let Ok(mut pending) = pending_main_menu_speech().lock() {
        *pending = Some(message);
    }
}

pub(crate) fn drain_main_menu_speech() {
    let pending = {
        let Ok(mut pending) = pending_main_menu_speech().lock() else {
            return;
        };
        pending.take()
    };

    let Some(message) = pending else {
        return;
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "main_menu_speak text={:?} returned {}",
        message, spoken
    ));
}

pub(crate) fn install_text_widget_hook() -> Result<(), String> {
    if TEXT_WIDGET_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + TEXT_WIDGET_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_text_widget as *mut c_void,
            TEXT_WIDGET_PATCH_LEN,
        )?;
        TEXT_WIDGET_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        TEXT_WIDGET_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "text widget hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn text_assign_cache() -> &'static Mutex<Vec<TextAssignEvent>> {
    TEXT_ASSIGN_RECENT.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn install_text_assign_hook() -> Result<(), String> {
    if TEXT_ASSIGN_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + TEXT_ASSIGN_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_text_assign as *mut c_void,
            TEXT_ASSIGN_PATCH_LEN,
        )?;
        TEXT_ASSIGN_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        TEXT_ASSIGN_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "text assignment hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_text_assign(
    destination: usize,
    source: usize,
    style: usize,
    index: usize,
) -> usize {
    if text_diagnostics_active() {
        let call = TEXT_ASSIGN_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        cache_text_assignment(call, destination, source);
    }

    let original = TEXT_ASSIGN_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original_fn: TextAssignFn = std::mem::transmute(original);
    original_fn(destination, source, style, index)
}

pub(crate) unsafe fn cache_text_assignment(call: u64, destination: usize, source: usize) {
    let Some(text) = read_text_assign_source(source, 512) else {
        return;
    };
    let text = normalize_dialogue_message(&text);
    if text.len() < 2 || !text.chars().any(|c| c.is_alphabetic()) {
        return;
    }

    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let Ok(mut cache) = text_assign_cache().try_lock() else {
        return;
    };
    if let Some(existing) = cache
        .iter_mut()
        .rev()
        .find(|event| event.destination == destination && event.text == text)
    {
        existing.frame = frame;
        existing.call = call;
        existing.source = source;
        return;
    }

    cache.push(TextAssignEvent {
        frame,
        call,
        destination,
        source,
        text,
    });
    let min_frame = frame.saturating_sub(900);
    cache.retain(|event| event.frame >= min_frame);
    if cache.len() > 1024 {
        let keep_from = cache.len() - 1024;
        cache.drain(0..keep_from);
    }
}

pub(crate) unsafe fn read_text_assign_source(source: usize, max_len: usize) -> Option<String> {
    if source < 0x10000 {
        return None;
    }

    let mut bytes = Vec::new();
    let mut terminated = false;
    for offset in 0..max_len {
        let byte = ptr::read_unaligned((source + offset) as *const u8);
        if byte == 0 {
            terminated = true;
            break;
        }
        bytes.push(byte);
    }
    if !terminated || bytes.is_empty() {
        return None;
    }

    let decoded = std::str::from_utf8(&bytes).ok()?;
    if decoded
        .chars()
        .any(|character| character.is_control() && !character.is_whitespace())
    {
        return None;
    }
    let text = decoded.replace(['\r', '\n', '\t'], " ").trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub(crate) fn install_draw_text_hook() -> Result<(), String> {
    if DRAW_TEXT_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + DRAW_TEXT_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_draw_text as *mut c_void,
            DRAW_TEXT_PATCH_LEN,
        )?;
        DRAW_TEXT_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        DRAW_TEXT_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "draw text hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_draw_text(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
) -> usize {
    let mut xmm3 = [0u8; 16];
    asm!(
        "movups [{0}], xmm3",
        in(reg) xmm3.as_mut_ptr(),
        options(nostack, preserves_flags)
    );

    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if battle_ui_trace_active() && frame % BATTLE_DRAW_TEXT_SAMPLE_INTERVAL_FRAMES == 0 {
        capture_battle_draw_text_probe(frame, a8);
    }

    if text_diagnostics_active() {
        let call = DRAW_TEXT_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        cache_draw_text_lines(call, a8);
        let summary = if a8 > 0x10000 {
            summarize_memory(a8 as *const u8, 256, 5)
        } else {
            "<null-or-low-pointer>".to_string()
        };
        log_line(&format!(
            "trace_draw_text call={} a1=0x{:X} a2=0x{:X} a3=0x{:X} a4=0x{:X} a5=0x{:X} a6=0x{:X} a7=0x{:X} text_arg=0x{:X} text={}",
            call, a1, a2, a3, a4, a5, a6, a7, a8, summary
        ));
    }

    let original = DRAW_TEXT_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original_fn: DrawTextFn = std::mem::transmute(original);
    asm!(
        "movups xmm3, [{0}]",
        in(reg) xmm3.as_ptr(),
        options(nostack, preserves_flags)
    );
    original_fn(a1, a2, a3, a4, a5, a6, a7, a8)
}

pub(crate) unsafe fn cache_draw_text_lines(call: u64, text_arg: usize) {
    if text_arg < 0x10000 {
        return;
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let candidates = extract_draw_text_candidates(text_arg);
    if candidates.is_empty() {
        return;
    }

    if let Ok(mut cache) = rendered_text_cache().lock() {
        for candidate in candidates {
            if !is_cacheable_rendered_text(&candidate) {
                continue;
            }
            let duplicate = cache
                .last()
                .map(|last| last.text == candidate && last.source == text_arg)
                .unwrap_or(false);
            if duplicate {
                continue;
            }
            if string_trace_active() || is_target_dialogue_debug_match(&candidate) {
                log_line(&format!(
                    "draw_text_cache frame={} call={} ptr=0x{:X} text={:?}",
                    frame, call, text_arg, candidate
                ));
            }
            cache.push(RenderedTextLine {
                frame,
                call,
                source: text_arg,
                text: candidate,
            });
        }
        let min_frame = frame.saturating_sub(300);
        cache.retain(|entry| entry.frame >= min_frame);
        if cache.len() > 256 {
            let keep_from = cache.len() - 256;
            cache.drain(0..keep_from);
        }
    }
}

pub(crate) fn rendered_text_cache() -> &'static Mutex<Vec<RenderedTextLine>> {
    DRAW_TEXT_RECENT_LINES.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) unsafe fn extract_draw_text_candidates(text_arg: usize) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(text) = read_ascii_text(text_arg, 220) {
        out.push(normalize_dialogue_message(&text));
    }

    if is_readable_range(text_arg, 512) {
        let bytes = std::slice::from_raw_parts(text_arg as *const u8, 512);
        for (_offset, run) in ascii_runs_with_offsets(bytes, 3, 180) {
            out.push(normalize_dialogue_message(&run));
        }
    }

    if is_readable_range(text_arg, 0x80) {
        for offset in (0..0x80usize).step_by(8) {
            if let Some(ptr_value) = read_usize(text_arg + offset) {
                if ptr_value >= 0x10000 && ptr_value < 0x0000_8000_0000_0000 {
                    if let Some(text) = read_ascii_text(ptr_value, 220) {
                        out.push(normalize_dialogue_message(&text));
                    }
                }
            }
        }
    }

    let mut unique = Vec::new();
    for text in out {
        let text = text.trim().to_string();
        if text.is_empty() || unique.iter().any(|old: &String| old == &text) {
            continue;
        }
        unique.push(text);
    }
    unique
}

pub(crate) fn is_cacheable_rendered_text(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.len() < 3 || trimmed.len() > 180 {
        return false;
    }
    if !trimmed.chars().any(|c| c.is_alphabetic()) {
        return false;
    }
    if is_rejected_dialogue_line(trimmed) {
        return false;
    }
    true
}

pub(crate) fn is_battle_draw_text_probe_candidate(text: &str) -> bool {
    let trimmed = text.trim();
    if is_cacheable_rendered_text(trimmed) {
        return true;
    }
    if trimmed.is_empty() || trimmed.len() > 24 || !trimmed.chars().any(|c| c.is_ascii_digit()) {
        return false;
    }
    trimmed.chars().all(|c| {
        c.is_ascii_digit()
            || c.is_ascii_whitespace()
            || matches!(c, '%' | '/' | '+' | '-' | '.' | ',' | ':' | '(' | ')')
    })
}

pub(crate) unsafe fn capture_battle_draw_text_probe(frame: u64, text_arg: usize) {
    if text_arg < 0x10000 {
        return;
    }
    let candidates = extract_draw_text_candidates(text_arg);
    if candidates.is_empty() {
        return;
    }
    let Ok(mut seen) = BATTLE_DRAW_TEXT_SEEN
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
    else {
        return;
    };
    for candidate in candidates {
        let candidate = candidate.trim();
        if !is_battle_draw_text_probe_candidate(candidate) || seen.contains(candidate) {
            continue;
        }
        if seen.len() >= BATTLE_DRAW_TEXT_MAX_UNIQUE {
            return;
        }
        seen.insert(candidate.to_string());
        log_line(&format!(
            "battle_draw_text frame={} ptr=0x{:X} text={:?}",
            frame, text_arg, candidate
        ));
    }
}

pub(crate) fn install_text_queue_hook() -> Result<(), String> {
    if TEXT_QUEUE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + TEXT_QUEUE_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_text_queue as *mut c_void,
            TEXT_QUEUE_PATCH_LEN,
        )?;
        TEXT_QUEUE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        TEXT_QUEUE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "text queue hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_notice_enqueue_hook() -> Result<(), String> {
    if NOTICE_ENQUEUE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + NOTICE_ENQUEUE_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_notice_enqueue as *mut c_void,
            NOTICE_ENQUEUE_PATCH_LEN,
        )?;
        NOTICE_ENQUEUE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        NOTICE_ENQUEUE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "notice enqueue hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_skill_learn_builder_hook() -> Result<(), String> {
    if SKILL_LEARN_BUILDER_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + SKILL_LEARN_BUILDER_OFFSET) as *mut u8;
        let trampoline = install_skill_learn_builder_relocated_hook(
            target,
            hooked_skill_learn_builder as *mut c_void,
        )?;
        SKILL_LEARN_BUILDER_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SKILL_LEARN_BUILDER_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "skill learn builder hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe fn install_skill_learn_builder_relocated_hook(
    target: *mut u8,
    detour: *mut c_void,
) -> Result<*mut c_void, String> {
    let expected_prefix = [
        0x4Cu8, 0x8B, 0xDC, 0x55, 0x41, 0x57, 0x48, 0x81, 0xEC, 0x48, 0x01, 0x00, 0x00, 0x48, 0x8B,
        0x05,
    ];
    for (index, byte) in expected_prefix.iter().enumerate() {
        if ptr::read(target.add(index)) != *byte {
            return Err(format!(
                "skill-learn prologue mismatch at +0x{:X}: expected 0x{:02X}",
                index, byte
            ));
        }
    }

    let displacement = ptr::read_unaligned(target.add(16) as *const i32) as isize;
    let absolute_source =
        (target.add(SKILL_LEARN_BUILDER_PATCH_LEN) as isize).wrapping_add(displacement) as usize;
    let trampoline_size = 13 + 10 + 14;
    let trampoline = VirtualAlloc(
        ptr::null_mut(),
        trampoline_size,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_EXECUTE_READWRITE,
    ) as *mut u8;
    if trampoline.is_null() {
        return Err("VirtualAlloc failed for skill-learn trampoline".to_string());
    }

    ptr::copy_nonoverlapping(target, trampoline, 13);
    ptr::write(trampoline.add(13), 0x48u8);
    ptr::write(trampoline.add(14), 0xA1u8);
    ptr::write_unaligned(trampoline.add(15) as *mut usize, absolute_source);
    write_abs_jmp(
        trampoline.add(23),
        target.add(SKILL_LEARN_BUILDER_PATCH_LEN) as *mut c_void,
    );
    FlushInstructionCache(
        GetCurrentProcess(),
        trampoline as *const c_void,
        trampoline_size,
    );

    let mut old_protect: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        SKILL_LEARN_BUILDER_PATCH_LEN,
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return Err("VirtualProtect enable-write failed for skill-learn hook".to_string());
    }

    write_abs_jmp(target, detour);
    for index in 14..SKILL_LEARN_BUILDER_PATCH_LEN {
        ptr::write(target.add(index), 0x90u8);
    }
    FlushInstructionCache(
        GetCurrentProcess(),
        target as *const c_void,
        SKILL_LEARN_BUILDER_PATCH_LEN,
    );

    let mut ignored: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        SKILL_LEARN_BUILDER_PATCH_LEN,
        old_protect,
        &mut ignored,
    ) == 0
    {
        return Err("VirtualProtect restore failed for skill-learn hook".to_string());
    }

    log_line(&format!(
        "skill-learn relocated trampoline absolute_source=0x{:X}",
        absolute_source
    ));
    Ok(trampoline as *mut c_void)
}

pub(crate) unsafe fn skill_learn_aggregate_count(root: usize) -> Option<usize> {
    const ENTRY_COUNT_OFFSET: usize = 0x53000;
    const ENTRY_STRIDE: usize = 0xA60;
    const ENTRY_SKILL_COUNT_OFFSET: usize = 0xA58;
    const MAX_ENTRIES: usize = 128;
    const MAX_SKILLS_PER_ENTRY: i32 = 10;

    let count = read_i32(root.checked_add(ENTRY_COUNT_OFFSET)?)?;
    if count < 0 || count as usize > MAX_ENTRIES {
        return None;
    }
    let mut total = 0usize;
    for index in 0..count as usize {
        let entry = root.checked_add(index.checked_mul(ENTRY_STRIDE)?)?;
        let skills = read_i32(entry.checked_add(ENTRY_SKILL_COUNT_OFFSET)?)?;
        if !(0..=MAX_SKILLS_PER_ENTRY).contains(&skills) {
            return None;
        }
        total = total.checked_add(skills as usize)?;
    }
    Some(total)
}

pub(crate) fn push_skill_learn_event(event: SkillLearnEvent) {
    let Ok(mut events) = SKILL_LEARN_EVENTS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
    else {
        return;
    };
    events.retain(|existing| {
        event.frame.saturating_sub(existing.frame) <= SKILL_LEARN_EVENT_MAX_AGE_FRAMES
    });
    if events.last().is_some_and(|existing| {
        existing.learner == event.learner
            && existing.skill == event.skill
            && event.frame.saturating_sub(existing.frame) <= 2
    }) {
        return;
    }
    if events.len() >= SKILL_LEARN_EVENT_MAX_PENDING {
        events.remove(0);
    }
    events.push(event);
}

pub(crate) fn take_skill_learn_event(frame: u64) -> Option<SkillLearnEvent> {
    let Ok(mut events) = SKILL_LEARN_EVENTS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
    else {
        return None;
    };
    events.retain(|event| frame.saturating_sub(event.frame) <= SKILL_LEARN_EVENT_MAX_AGE_FRAMES);
    (!events.is_empty()).then(|| events.remove(0))
}

pub(crate) unsafe extern "system" fn hooked_skill_learn_builder(
    accumulator: usize,
    character: usize,
    skill_record: usize,
) {
    let call = SKILL_LEARN_BUILDER_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let before = skill_learn_aggregate_count(accumulator);
    let original = SKILL_LEARN_BUILDER_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return;
    }
    let original_fn: SkillLearnBuilderFn = std::mem::transmute(original);
    original_fn(accumulator, character, skill_record);
    let after = skill_learn_aggregate_count(accumulator);
    if !before
        .zip(after)
        .is_some_and(|(before, after)| after > before)
    {
        return;
    }

    let Ok(base) = module_base() else {
        return;
    };
    let learner = status_page_character_name(character)
        .map(|name| normalize_dialogue_message(&name))
        .filter(|name| is_speakable_text(name));
    let skill = battle_skill_name(base, skill_record).filter(|name| is_speakable_text(name));
    let (learner, skill) = match (learner, skill) {
        (Some(learner), Some(skill)) => (learner, skill),
        (learner, skill) => {
            log_line(&format!(
                "skill_learn_capture call={} frame={} character=0x{:X} skill_record=0x{:X} learner={:?} skill={:?}",
                call,
                PRESENT_FRAMES.load(Ordering::SeqCst),
                character,
                skill_record,
                learner,
                skill
            ));
            return;
        }
    };
    let event = SkillLearnEvent {
        frame: PRESENT_FRAMES.load(Ordering::SeqCst),
        learner,
        skill,
    };
    log_line(&format!(
        "skill_learn_capture call={} frame={} character=0x{:X} skill_record=0x{:X} learner={:?} skill={:?}",
        call, event.frame, character, skill_record, event.learner, event.skill
    ));
    push_skill_learn_event(event);
}

pub(crate) fn install_notification_entry_constructor_hook() -> Result<(), String> {
    if NOTIFICATION_ENTRY_CONSTRUCTOR_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + NOTIFICATION_ENTRY_CONSTRUCTOR_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_notification_entry_constructor as *mut c_void,
            NOTIFICATION_ENTRY_CONSTRUCTOR_PATCH_LEN,
        )?;
        NOTIFICATION_ENTRY_CONSTRUCTOR_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        NOTIFICATION_ENTRY_CONSTRUCTOR_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "notification entry constructor hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_notification_entry_constructor(
    entry: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    primary_text: usize,
    secondary_text: usize,
) -> usize {
    let call = NOTIFICATION_ENTRY_CONSTRUCTOR_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = NOTIFICATION_ENTRY_CONSTRUCTOR_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original_fn: NotificationEntryConstructorFn = std::mem::transmute(original);
    let result = original_fn(entry, a2, a3, a4, a5, primary_text, secondary_text);

    if let Some((row_count, message)) = extract_notification_entry_speech(result) {
        log_line(&format!(
            "notification_entry call={} rows={} text={:?}",
            call, row_count, message
        ));
        queue_text_queue_speech(NoticeSpeechSource::NotificationEntry, message);
    } else if text_diagnostics_active() {
        log_line(&format!(
            "trace_notification_entry call={} entry=0x{:X} result=0x{:X}",
            call, entry, result
        ));
    }

    result
}

pub(crate) unsafe fn extract_notification_entry_speech(entry: usize) -> Option<(usize, String)> {
    let snapshot = read_memory_snapshot(entry, NOTIFICATION_ENTRY_SNAPSHOT_LEN)?;
    extract_notification_entry_message_from_snapshot(&snapshot)
}

pub(crate) fn extract_notification_entry_message_from_snapshot(
    snapshot: &[u8],
) -> Option<(usize, String)> {
    if snapshot.len() < NOTIFICATION_ENTRY_SNAPSHOT_LEN
        || snapshot[NOTIFICATION_ENTRY_PRIMARY_PRESENT_OFFSET] == 0
    {
        return None;
    }

    let mut rows = Vec::with_capacity(2);
    let primary = snapshot.get(
        NOTIFICATION_ENTRY_PRIMARY_TEXT_OFFSET
            ..NOTIFICATION_ENTRY_PRIMARY_TEXT_OFFSET.checked_add(NOTICE_ROW_TEXT_SIZE)?,
    )?;
    if let Some(text) = normalized_notice_row(primary)? {
        rows.push(text);
    }

    if snapshot[NOTIFICATION_ENTRY_SECONDARY_PRESENT_OFFSET] != 0 {
        let secondary = snapshot.get(
            NOTIFICATION_ENTRY_SECONDARY_TEXT_OFFSET
                ..NOTIFICATION_ENTRY_SECONDARY_TEXT_OFFSET.checked_add(NOTICE_ROW_TEXT_SIZE)?,
        )?;
        if let Some(text) = normalized_notice_row(secondary)? {
            rows.push(text);
        }
    }
    if rows.is_empty() {
        return None;
    }
    Some((rows.len(), join_notice_rows(&rows)))
}

pub(crate) unsafe extern "system" fn hooked_notice_enqueue(manager: usize, notice: usize) {
    let call = NOTICE_ENQUEUE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let capture = extract_notice_speech(notice);

    let original = NOTICE_ENQUEUE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: NoticeEnqueueFn = std::mem::transmute(original);
        original_fn(manager, notice);
    }

    if let Some((kind, row_count, message)) = capture {
        log_line(&format!(
            "notice_enqueue call={} kind={} rows={} text={:?}",
            call, kind, row_count, message
        ));
        // Yes/No popups are read together with the chosen answer by
        // `poll_confirm_prompt`.
        if kind != "alternate" {
            queue_text_queue_speech(NoticeSpeechSource::NoticeObject, message);
        }
    } else if text_diagnostics_active() {
        let vtable = read_usize(notice).unwrap_or(0);
        log_line(&format!(
            "trace_notice_enqueue call={} notice=0x{:X} vtable=0x{:X}",
            call, notice, vtable
        ));
    }
}

pub(crate) fn notice_layout_for_vtable_offset(
    vtable_offset: usize,
) -> Option<(&'static str, NoticeTextLayout)> {
    match vtable_offset {
        NOTICE_STANDARD_VTABLE_OFFSET => Some(("standard", NOTICE_STANDARD_LAYOUT)),
        NOTICE_EVENT_VTABLE_OFFSET => Some(("event", NOTICE_STANDARD_LAYOUT)),
        NOTICE_ALTERNATE_VTABLE_OFFSET => Some(("alternate", NOTICE_ALTERNATE_LAYOUT)),
        _ => None,
    }
}

pub(crate) unsafe fn extract_notice_speech(notice: usize) -> Option<(&'static str, usize, String)> {
    if notice < 0x10000 {
        return None;
    }
    let base = module_base().ok()?;
    let vtable = read_usize(notice)?;
    let vtable_offset = vtable.checked_sub(base)?;
    let (kind, layout) = notice_layout_for_vtable_offset(vtable_offset)?;
    let snapshot = read_memory_snapshot(notice, layout.snapshot_len)?;
    let (row_count, rows) = extract_notice_rows_from_snapshot(&snapshot, layout)?;
    let raw_message = join_notice_rows(&rows);
    let is_skill_learn = is_skill_learn_notice(&raw_message);
    let has_rich_item_reward = rows.iter().any(|row| is_rich_item_obtained_notice(row));
    let row_labels = if is_skill_learn || has_rich_item_reward {
        notice_rich_row_labels(
            base,
            notice,
            layout.row_base,
            layout.row_stride,
            row_count,
            layout.max_rows,
        )
    } else {
        Vec::new()
    };
    let rich_labels = unique_notice_rich_labels(&row_labels);
    let item_enriched_rows = format_rich_item_obtained_rows(&rows, &row_labels);
    let item_enriched_message = join_notice_rows(&item_enriched_rows);
    let event = is_skill_learn
        .then(|| take_skill_learn_event(PRESENT_FRAMES.load(Ordering::SeqCst)))
        .flatten();
    let message = format_skill_learn_notice(&item_enriched_message, event.as_ref(), &rich_labels);
    if message != raw_message {
        if is_skill_learn {
            log_line(&format!(
                "notice_skill_learn_enriched raw={:?} rich={:?} event={:?} message={:?}",
                raw_message, rich_labels, event, message
            ));
        } else {
            log_line(&format!(
                "notice_item_reward_enriched raw={:?} rich={:?} message={:?}",
                raw_message, rich_labels, message
            ));
        }
    }
    Some((kind, row_count, message))
}

pub(crate) unsafe fn notice_rich_row_labels(
    base: usize,
    rows: usize,
    row_base: usize,
    row_stride: usize,
    row_count: usize,
    max_rows: usize,
) -> Vec<Option<String>> {
    (0..row_count.min(max_rows))
        .map(|index| {
            let rich = row_base
                .checked_add(index.saturating_mul(row_stride))
                .and_then(|offset| offset.checked_add(NOTICE_ROW_RICH_TEXT_OFFSET))
                .and_then(|offset| rows.checked_add(offset))?;
            item_instance_display_name(base, rich)
                .map(|label| normalize_dialogue_message(&label))
                .filter(|label| is_speakable_text(label))
        })
        .collect()
}

pub(crate) fn unique_notice_rich_labels(row_labels: &[Option<String>]) -> Vec<String> {
    let mut labels = Vec::new();
    for label in row_labels.iter().flatten() {
        if !labels
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&label))
        {
            labels.push(label.clone());
        }
    }
    labels
}

pub(crate) fn is_rich_item_obtained_notice(message: &str) -> bool {
    message
        .chars()
        .filter(|character| character.is_ascii_alphabetic())
        .collect::<String>()
        .eq_ignore_ascii_case("obtained")
}

pub(crate) fn format_rich_item_obtained_rows(
    rows: &[String],
    row_labels: &[Option<String>],
) -> Vec<String> {
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            if !is_rich_item_obtained_notice(row) {
                return row.clone();
            }
            row_labels
                .get(index)
                .and_then(Option::as_ref)
                .map(|label| format!("{} obtained!", label))
                .unwrap_or_else(|| row.clone())
        })
        .collect()
}

pub(crate) fn is_skill_learn_notice(message: &str) -> bool {
    message
        .trim()
        .trim_end_matches(|character: char| matches!(character, '.' | '!' | '?'))
        .to_ascii_lowercase()
        .ends_with(" learned")
}

pub(crate) fn raw_skill_learner(message: &str) -> Option<String> {
    let lower = message.to_ascii_lowercase();
    let boundary = lower.rfind(" learned")?;
    let prefix = message.get(..boundary)?.trim();
    let learner = prefix
        .split_whitespace()
        .skip_while(|word| {
            !word
                .chars()
                .any(|character| character.is_ascii_alphabetic())
        })
        .collect::<Vec<_>>()
        .join(" ");
    is_speakable_text(&learner).then_some(learner)
}

pub(crate) fn format_skill_learn_notice(
    raw_message: &str,
    event: Option<&SkillLearnEvent>,
    rich_labels: &[String],
) -> String {
    if !is_skill_learn_notice(raw_message) {
        return raw_message.to_string();
    }
    if let Some(event) = event {
        return format!("{} learned {}.", event.learner, event.skill);
    }

    let Some(learner) = raw_skill_learner(raw_message) else {
        return raw_message.to_string();
    };
    let skills = rich_labels
        .iter()
        .filter(|label| {
            !label.eq_ignore_ascii_case(&learner)
                && !raw_message
                    .to_ascii_lowercase()
                    .contains(&label.to_ascii_lowercase())
        })
        .cloned()
        .collect::<Vec<_>>();
    if skills.is_empty() {
        return format!("{} learned!", learner);
    }
    format!("{} learned {}.", learner, skills.join(", "))
}

pub(crate) fn extract_notice_message_from_snapshot(
    snapshot: &[u8],
    layout: NoticeTextLayout,
) -> Option<(usize, String)> {
    let (row_count, rows) = extract_notice_rows_from_snapshot(snapshot, layout)?;
    Some((row_count, join_notice_rows(&rows)))
}

pub(crate) fn extract_notice_rows_from_snapshot(
    snapshot: &[u8],
    layout: NoticeTextLayout,
) -> Option<(usize, Vec<String>)> {
    if snapshot.len() < layout.snapshot_len {
        return None;
    }
    let count_bytes: [u8; 2] = snapshot
        .get(layout.count_offset..layout.count_offset.checked_add(2)?)?
        .try_into()
        .ok()?;
    let row_count = i16::from_le_bytes(count_bytes);
    if row_count <= 0 || row_count as usize > layout.max_rows {
        return None;
    }

    let mut rows = Vec::with_capacity(row_count as usize);
    for index in 0..row_count as usize {
        let start = layout
            .row_base
            .checked_add(index.checked_mul(layout.row_stride)?)?;
        let row = snapshot.get(start..start.checked_add(NOTICE_ROW_TEXT_SIZE)?)?;
        if let Some(text) = normalized_notice_row(row)? {
            rows.push(text);
        }
    }
    if rows.is_empty() {
        return None;
    }
    Some((row_count as usize, rows))
}

pub(crate) fn normalized_notice_row(row: &[u8]) -> Option<Option<String>> {
    let end = row.iter().position(|byte| *byte == 0)?;
    if end == 0 {
        return Some(None);
    }
    let text_bytes = &row[..end];
    if text_bytes
        .iter()
        .any(|byte| *byte < 0x20 && !matches!(*byte, b'\n' | b'\r' | b'\t'))
    {
        return None;
    }
    let text = normalize_dialogue_message(&String::from_utf8_lossy(text_bytes));
    Some(is_speakable_text(&text).then_some(text))
}

pub(crate) fn join_notice_rows(rows: &[String]) -> String {
    rows.iter()
        .map(|row| row.trim())
        .filter(|row| !row.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn extract_materialized_notice_rows_from_snapshot(
    snapshot: &[u8],
    row_count: usize,
) -> Option<Vec<String>> {
    if row_count == 0 || row_count > NOTICE_STANDARD_MAX_ROWS {
        return None;
    }
    let mut rows = Vec::with_capacity(row_count);
    for index in 0..row_count {
        let start = index.checked_mul(NOTICE_ROW_STRIDE)?;
        let row = snapshot.get(start..start.checked_add(NOTICE_ROW_TEXT_SIZE)?)?;
        if let Some(text) = normalized_notice_row(row)? {
            rows.push(text);
        }
    }
    (!rows.is_empty()).then_some(rows)
}

pub(crate) unsafe extern "system" fn hooked_text_queue(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: usize,
    a10: usize,
) -> usize {
    let call = TEXT_QUEUE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    if text_diagnostics_active() {
        log_line(&format!(
            "trace_text_queue_rows call={} a1=0x{:X} a2=0x{:X} a3=0x{:X} a4=0x{:X} a5=0x{:X} a6=0x{:X} a7=0x{:X} a8=0x{:X} rows=0x{:X} count={} p5={} p6={} p8={} p9={}",
            call,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6,
            a7,
            a8,
            a9,
            a10 as u32,
            summarize_possible_ptr(a5),
            summarize_possible_ptr(a6),
            summarize_possible_ptr(a8),
            summarize_possible_ptr(a9)
        ));
    }

    if let Some((row_count, message)) = extract_materialized_notice_speech(a9, a10) {
        if is_skill_learn_notice(&message) {
            log_line(&format!(
                "text_queue_rows_deferred call={} rows={} text={:?}",
                call, row_count, message
            ));
        } else {
            log_line(&format!(
                "text_queue_rows call={} rows={} text={:?}",
                call, row_count, message
            ));
            queue_text_queue_speech(NoticeSpeechSource::MaterializedRows, message);
        }
    }
    let original = TEXT_QUEUE_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original_fn: TextQueueFn = std::mem::transmute(original);
    original_fn(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
}

pub(crate) unsafe fn extract_materialized_notice_speech(
    rows_pointer: usize,
    raw_row_count: usize,
) -> Option<(usize, String)> {
    let row_count = raw_row_count as u32 as usize;
    if rows_pointer < 0x10000 || row_count == 0 || row_count > NOTICE_STANDARD_MAX_ROWS {
        return None;
    }

    let snapshot_len = row_count
        .checked_sub(1)?
        .checked_mul(NOTICE_ROW_STRIDE)?
        .checked_add(NOTICE_ROW_TEXT_SIZE)?;
    let snapshot = read_memory_snapshot(rows_pointer, snapshot_len)?;
    let rows = extract_materialized_notice_rows_from_snapshot(&snapshot, row_count)?;

    if !rows.iter().any(|row| is_rich_item_obtained_notice(row)) {
        return Some((row_count, join_notice_rows(&rows)));
    }
    let row_labels = module_base()
        .ok()
        .map(|base| {
            notice_rich_row_labels(
                base,
                rows_pointer,
                0,
                NOTICE_ROW_STRIDE,
                row_count,
                NOTICE_STANDARD_MAX_ROWS,
            )
        })
        .unwrap_or_default();
    let enriched_rows = format_rich_item_obtained_rows(&rows, &row_labels);
    Some((row_count, join_notice_rows(&enriched_rows)))
}

pub(crate) fn is_speakable_text(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.len() < 4 {
        return false;
    }
    trimmed.chars().any(|c| c.is_ascii_alphabetic())
}

pub(crate) fn hash_text(text: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    if hash == 0 {
        1
    } else {
        hash
    }
}

pub(crate) unsafe fn summarize_possible_ptr(value: usize) -> String {
    if value < 0x10000 {
        return "<low>".to_string();
    }
    if !is_readable_range(value, 1) {
        return "<unreadable>".to_string();
    }
    summarize_memory(value as *const u8, 192, 4)
}

pub(crate) fn text_diagnostics_active() -> bool {
    string_trace_active() || DIALOGUE_SCAN_RUNNING.load(Ordering::Relaxed)
}

pub(crate) fn battle_ui_trace_active() -> bool {
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let until = BATTLE_UI_TRACE_UNTIL_FRAME.load(Ordering::SeqCst);
    until != 0 && frame <= until
}

pub(crate) unsafe fn log_runtime_string_table_summary(reason: &str) {
    let Ok(base) = module_base() else {
        log_line(&format!("{}: no exe base", reason));
        return;
    };
    let lookup_count = ptr::read_unaligned((base + STRING_LOOKUP_COUNT_OFFSET) as *const u16);
    let lookup_base = ptr::read_unaligned((base + STRING_LOOKUP_BASE_PTR_OFFSET) as *const usize);
    let lookup_ids = ptr::read_unaligned((base + STRING_LOOKUP_ID_TABLE_OFFSET) as *const usize);
    let lookup_offsets =
        ptr::read_unaligned((base + STRING_LOOKUP_OFFSET_TABLE_OFFSET) as *const usize);
    log_line(&format!(
        "{}: lookup_count={} lookup_base=0x{:X} lookup_ids=0x{:X} lookup_offsets=0x{:X}",
        reason, lookup_count, lookup_base, lookup_ids, lookup_offsets
    ));
}

pub(crate) fn is_battle_direction_key(name: &str) -> bool {
    matches!(
        name,
        "Left"
            | "Up"
            | "Right"
            | "Down"
            | "A"
            | "D"
            | "S"
            | "W"
            | "GamepadDpadUp"
            | "GamepadDpadDown"
            | "GamepadDpadLeft"
            | "GamepadDpadRight"
    )
}

pub(crate) unsafe fn log_text_widget_call(
    phase: &str,
    call: u64,
    container: *mut c_void,
    text_obj: *mut c_void,
    mode: u32,
    weight: u32,
    result: usize,
) {
    if text_obj.is_null() {
        log_line(&format!(
            "trace_text_widget {} call={} container={:p} text_obj=null mode={} weight={} result=0x{:X}",
            phase, call, container, mode, weight, result
        ));
        return;
    }

    let id = ptr::read_unaligned(text_obj as *const u32);
    let field4 = ptr::read_unaligned((text_obj as *const u8).add(0x4) as *const u32);
    let field8 = ptr::read_unaligned((text_obj as *const u8).add(0x8) as *const u32);
    let fieldc = ptr::read_unaligned((text_obj as *const u8).add(0xC) as *const u32);
    let field10 = ptr::read_unaligned((text_obj as *const u8).add(0x10) as *const u16);
    let field12 = ptr::read_unaligned((text_obj as *const u8).add(0x12) as *const u16);
    let record_summary = find_game_record(id)
        .map(|record| summarize_memory(record as *const u8, GAME_RECORD_STRIDE, 5))
        .unwrap_or_else(|| "<record not found>".to_string());

    log_line(&format!(
        "trace_text_widget {} call={} context={} context_label={:?} container={:p} text_obj={:p} id={} f4={} f8={} fC={} f10={} f12={} mode={} weight={} result=0x{:X} lookup={} record={}",
        phase,
        call,
        MAIN_MENU_CURRENT_SELECTED.load(Ordering::SeqCst),
        main_menu_label(MAIN_MENU_CURRENT_SELECTED.load(Ordering::SeqCst) as i32),
        container,
        text_obj,
        id,
        field4,
        field8,
        fieldc,
        field10,
        field12,
        mode,
        weight,
        result,
        lookup_string_by_id(id),
        record_summary
    ));
}

pub(crate) unsafe fn dump_runtime_tables() {
    let Ok(base) = module_base() else {
        log_line("F9 table dump failed: exe base not found");
        return;
    };

    let game_ptr = ptr::read_unaligned((base + GAME_RECORD_TABLE_PTR_OFFSET) as *const usize);
    let game_count = ptr::read_unaligned((base + GAME_RECORD_TABLE_COUNT_OFFSET) as *const u32);
    let string_ptr = ptr::read_unaligned((base + STRINGLIST_TABLE_PTR_OFFSET) as *const usize);
    let string_count = ptr::read_unaligned((base + STRINGLIST_TABLE_COUNT_OFFSET) as *const u16);
    let lookup_count = ptr::read_unaligned((base + STRING_LOOKUP_COUNT_OFFSET) as *const u16);
    let lookup_base = ptr::read_unaligned((base + STRING_LOOKUP_BASE_PTR_OFFSET) as *const usize);
    let lookup_ids = ptr::read_unaligned((base + STRING_LOOKUP_ID_TABLE_OFFSET) as *const usize);
    let lookup_offsets =
        ptr::read_unaligned((base + STRING_LOOKUP_OFFSET_TABLE_OFFSET) as *const usize);

    log_line(&format!(
        "F9 table dump: base=0x{:X} game_table=0x{:X} game_count={} stringlist=0x{:X} string_count={} lookup_count={} lookup_base=0x{:X} lookup_ids=0x{:X} lookup_offsets=0x{:X}",
        base, game_ptr, game_count, string_ptr, string_count, lookup_count, lookup_base, lookup_ids, lookup_offsets
    ));
    dump_string_lookup_tables(
        lookup_count as usize,
        lookup_base,
        lookup_ids,
        lookup_offsets,
    );

    dump_table_records("game", game_ptr, game_count as usize, GAME_RECORD_STRIDE, 6);
    dump_table_records(
        "stringlist",
        string_ptr,
        string_count as usize,
        STRINGLIST_RECORD_STRIDE,
        10,
    );
}

pub(crate) unsafe fn dump_table_records(
    name: &str,
    ptr_value: usize,
    count: usize,
    stride: usize,
    limit: usize,
) {
    if ptr_value == 0 || count == 0 || count > 1_000_000 {
        log_line(&format!(
            "{} table skipped: ptr=0x{:X} count={}",
            name, ptr_value, count
        ));
        return;
    }

    for index in 0..count.min(limit) {
        let record = (ptr_value + index * stride) as *const u8;
        let id = ptr::read_unaligned(record as *const u32);
        log_line(&format!(
            "{}[{}] id={} summary={}",
            name,
            index,
            id,
            summarize_memory(record, stride, 8)
        ));
    }
}

pub(crate) unsafe fn find_game_record(id: u32) -> Option<usize> {
    let base = module_base().ok()?;
    let table = ptr::read_unaligned((base + GAME_RECORD_TABLE_PTR_OFFSET) as *const usize);
    let count = ptr::read_unaligned((base + GAME_RECORD_TABLE_COUNT_OFFSET) as *const u32) as usize;
    if table == 0 || count == 0 || count > 1_000_000 {
        return None;
    }

    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let record = (table + mid * GAME_RECORD_STRIDE) as *const u8;
        let record_id = ptr::read_unaligned(record as *const u32);
        if record_id == id {
            return Some(record as usize);
        }
        if record_id < id {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}
