//! Game string-table lookup.

use super::*;

pub(crate) const STRING_BRIDGE_OFFSET: usize = 0x1C6E60;

pub(crate) const STRING_BRIDGE_PATCH_LEN: usize = 15;

pub(crate) const STRING_ID_SELECT_OFFSET: usize = 0x139660;

pub(crate) const STRING_ID_SELECT_PATCH_LEN: usize = 15;

pub(crate) type TextWidgetFn =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> usize;

pub(crate) type StringBridgeFn = unsafe extern "system" fn(usize) -> u8;

pub(crate) type StringIdSelectFn = unsafe extern "system" fn(usize, usize) -> u32;

pub(crate) static TEXT_WIDGET_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRING_BRIDGE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static STRING_BRIDGE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRING_BRIDGE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRING_ID_SELECT_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static STRING_ID_SELECT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRING_ID_SELECT_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) fn install_string_bridge_hook() -> Result<(), String> {
    if STRING_BRIDGE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + STRING_BRIDGE_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_string_bridge as *mut c_void,
            STRING_BRIDGE_PATCH_LEN,
        )?;
        STRING_BRIDGE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        STRING_BRIDGE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "string bridge hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_string_bridge(text_obj: usize) -> u8 {
    let diagnostic = text_diagnostics_active() || battle_ui_trace_active();
    let (call, id) = if diagnostic {
        (
            STRING_BRIDGE_CALLS.fetch_add(1, Ordering::Relaxed) + 1,
            if text_obj > 0x10000 {
                ptr::read_unaligned(text_obj as *const u32)
            } else {
                0
            },
        )
    } else {
        (0, 0)
    };
    let result = {
        let original = STRING_BRIDGE_TRAMPOLINE.load(Ordering::SeqCst);
        if original == 0 {
            0
        } else {
            let original_fn: StringBridgeFn = std::mem::transmute(original);
            original_fn(text_obj)
        }
    };

    if diagnostic {
        log_line(&format!(
            "trace_string_bridge call={} text_obj=0x{:X} id={} result={} obj={} lookup={}",
            call,
            text_obj,
            id,
            result,
            summarize_possible_ptr(text_obj),
            lookup_string_by_id(id)
        ));
    }

    result
}

pub(crate) fn install_string_id_select_hook() -> Result<(), String> {
    if STRING_ID_SELECT_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + STRING_ID_SELECT_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_string_id_select as *mut c_void,
            STRING_ID_SELECT_PATCH_LEN,
        )?;
        STRING_ID_SELECT_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        STRING_ID_SELECT_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "string ID selector hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_string_id_select(a1: usize, text_obj: usize) -> u32 {
    let original = STRING_ID_SELECT_TRAMPOLINE.load(Ordering::SeqCst);
    let result = if original == 0 {
        0
    } else {
        let original_fn: StringIdSelectFn = std::mem::transmute(original);
        original_fn(a1, text_obj)
    };

    let manual_trace = string_trace_active();
    if manual_trace || battle_ui_trace_active() {
        let call = STRING_ID_SELECT_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        let selector = if text_obj > 0x10000 && is_readable_range(text_obj + 0x146, 1) {
            ptr::read_unaligned((text_obj + 0x146) as *const u8)
        } else {
            0
        };
        let subselector = if text_obj > 0x10000 && is_readable_range(text_obj + 0x145, 1) {
            ptr::read_unaligned((text_obj + 0x145) as *const u8)
        } else {
            0
        };
        let candidate = lookup_english_text_by_id(result);
        log_line(&format!(
            "trace_string_id_select frame={} call={} a1=0x{:X} text_obj=0x{:X} selector={} subselector={} result_id={} text={:?} lookup={}",
            frame,
            call,
            a1,
            text_obj,
            selector,
            subselector,
            result,
            candidate,
            lookup_string_by_id(result)
        ));
        if manual_trace {
            if let Some(text) = candidate {
                if is_dialogue_candidate_text(&text) {
                    log_line(&format!(
                        "string_id_candidate_queue frame={} result_id={} text={:?}",
                        frame, result, text
                    ));
                    queue_text_queue_speech(NoticeSpeechSource::StringIdTrace, text);
                }
            }
        }
    }

    result
}

pub(crate) unsafe fn dump_string_lookup_tables(
    count: usize,
    base_ptr: usize,
    id_ptr: usize,
    offset_ptr: usize,
) {
    if count == 0 || count > 100_000 || base_ptr == 0 || id_ptr == 0 || offset_ptr == 0 {
        log_line(&format!(
            "lookup table skipped: count={} base=0x{:X} ids=0x{:X} offsets=0x{:X}",
            count, base_ptr, id_ptr, offset_ptr
        ));
        return;
    }

    for index in 0..count.min(24) {
        let id = ptr::read_unaligned((id_ptr + index * 4) as *const u32);
        let record = offset_ptr + index * STRING_LOOKUP_RECORD_STRIDE;
        let offsets = [
            ptr::read_unaligned((record + 0x8) as *const i32),
            ptr::read_unaligned((record + 0x10) as *const i32),
            ptr::read_unaligned((record + 0x18) as *const i32),
            ptr::read_unaligned((record + 0x20) as *const i32),
            ptr::read_unaligned((record + 0x28) as *const i32),
        ];
        let en_offset = offsets[0];
        let text = if en_offset >= 0 {
            summarize_memory((base_ptr + en_offset as usize) as *const u8, 128, 2)
        } else {
            "<negative offset>".to_string()
        };
        log_line(&format!(
            "lookup[{}] id={} offsets={:?} en={}",
            index, id, offsets, text
        ));
    }
}

pub(crate) unsafe fn lookup_english_text_by_id(id: u32) -> Option<String> {
    if id == 0 {
        return None;
    }
    let Ok(base) = module_base() else {
        return None;
    };
    let count = ptr::read_unaligned((base + STRING_LOOKUP_COUNT_OFFSET) as *const u16) as usize;
    let text_base = ptr::read_unaligned((base + STRING_LOOKUP_BASE_PTR_OFFSET) as *const usize);
    let ids = ptr::read_unaligned((base + STRING_LOOKUP_ID_TABLE_OFFSET) as *const usize);
    let offsets = ptr::read_unaligned((base + STRING_LOOKUP_OFFSET_TABLE_OFFSET) as *const usize);
    if count == 0 || count > 100_000 || text_base == 0 || ids == 0 || offsets == 0 {
        return None;
    }

    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let mid_id = ptr::read_unaligned((ids + mid * 4) as *const u32);
        if mid_id == id {
            let record = offsets + mid * STRING_LOOKUP_RECORD_STRIDE;
            let en_offset = ptr::read_unaligned((record + 0x8) as *const i32);
            if en_offset < 0 {
                return None;
            }
            return read_ascii_text(text_base + en_offset as usize, 512);
        }
        if mid_id < id {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

pub(crate) unsafe fn read_ascii_text(address: usize, max_len: usize) -> Option<String> {
    if address < 0x10000 || !is_readable_range(address, 1) {
        return None;
    }

    let mut bytes = Vec::new();
    for offset in 0..max_len {
        let at = address + offset;
        if !is_readable_range(at, 1) {
            break;
        }
        let byte = ptr::read_unaligned(at as *const u8);
        if byte == 0 {
            break;
        }
        if is_printable_ascii(byte) || matches!(byte, b'\n' | b'\r' | b'\t') {
            bytes.push(byte);
        } else {
            break;
        }
    }

    if bytes.is_empty() {
        return None;
    }
    let mut text = String::from_utf8_lossy(&bytes).trim().to_string();
    text = text.replace("\\n", " ");
    text = text.replace(['\r', '\n', '\t'], " ");
    while text.contains("  ") {
        text = text.replace("  ", " ");
    }
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub(crate) unsafe fn lookup_string_by_id(id: u32) -> String {
    if id == 0 {
        return "<id 0>".to_string();
    }
    let Ok(base) = module_base() else {
        return "<no base>".to_string();
    };
    let count = ptr::read_unaligned((base + STRING_LOOKUP_COUNT_OFFSET) as *const u16) as usize;
    let text_base = ptr::read_unaligned((base + STRING_LOOKUP_BASE_PTR_OFFSET) as *const usize);
    let ids = ptr::read_unaligned((base + STRING_LOOKUP_ID_TABLE_OFFSET) as *const usize);
    let offsets = ptr::read_unaligned((base + STRING_LOOKUP_OFFSET_TABLE_OFFSET) as *const usize);
    if count == 0 || count > 100_000 || text_base == 0 || ids == 0 || offsets == 0 {
        return "<lookup unavailable>".to_string();
    }

    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let mid_id = ptr::read_unaligned((ids + mid * 4) as *const u32);
        if mid_id == id {
            let record = offsets + mid * STRING_LOOKUP_RECORD_STRIDE;
            let en_offset = ptr::read_unaligned((record + 0x8) as *const i32);
            if en_offset < 0 {
                return format!("<id {} negative offset {}>", id, en_offset);
            }
            return summarize_memory((text_base + en_offset as usize) as *const u8, 192, 3);
        }
        if mid_id < id {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    "<id not found>".to_string()
}

pub(crate) unsafe extern "system" fn hooked_text_widget(
    container: *mut c_void,
    text_obj: *mut c_void,
    mode: u32,
    weight: u32,
) -> usize {
    let diagnostic = text_diagnostics_active();
    let call = if diagnostic {
        TEXT_WIDGET_CALLS.fetch_add(1, Ordering::Relaxed) + 1
    } else {
        0
    };
    if diagnostic {
        log_text_widget_call("pre", call, container, text_obj, mode, weight, 0);
    }

    let original = TEXT_WIDGET_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original_fn: TextWidgetFn = std::mem::transmute(original);
    let result = original_fn(container, text_obj, mode, weight);

    if diagnostic {
        log_text_widget_call("post", call, container, text_obj, mode, weight, result);
    }

    result
}
