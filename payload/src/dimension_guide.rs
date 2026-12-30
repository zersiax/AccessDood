//! Dimension Guide destination and stage narration.

use super::*;

pub(crate) const DIMENSION_GUIDE_DESTINATION_UPDATE_OFFSET: usize = 0x63_F140;

pub(crate) const DIMENSION_GUIDE_DESTINATION_UPDATE_PATCH_LEN: usize = 16;

pub(crate) const DIMENSION_GUIDE_STAGE_UPDATE_OFFSET: usize = 0x63_C6F0;

pub(crate) const DIMENSION_GUIDE_STAGE_UPDATE_PATCH_LEN: usize = 14;

pub(crate) const DIMENSION_GUIDE_SESSION_GAP_FRAMES: u64 = 4;

pub(crate) const DIMENSION_GUIDE_MAX_RESOLVE_ATTEMPTS: usize = 8;

pub(crate) const DIMENSION_GUIDE_MAX_DESTINATIONS: i32 = 31;

pub(crate) const DIMENSION_GUIDE_MAX_STAGES: i32 = 10;

pub(crate) const DIMENSION_GUIDE_DESTINATION_COUNT_OFFSET: usize = 0x1600;

pub(crate) const DIMENSION_GUIDE_DESTINATION_PAGE_OFFSET: usize = 0x162C;

pub(crate) const DIMENSION_GUIDE_DESTINATION_CURSOR_OFFSET: usize = 0x1628;

pub(crate) const DIMENSION_GUIDE_DESTINATION_ROWS_OFFSET: usize = 0x980;

pub(crate) const DIMENSION_GUIDE_DESTINATION_ROW_STRIDE: usize = 0x20;

pub(crate) const DIMENSION_GUIDE_DESTINATION_NAME_PTR_OFFSET: usize = 0x18;

pub(crate) const DIMENSION_GUIDE_STAGE_COUNT_OFFSET: usize = 0x978;

pub(crate) const DIMENSION_GUIDE_STAGE_PAGE_OFFSET: usize = 0x1634;

pub(crate) const DIMENSION_GUIDE_STAGE_CURSOR_OFFSET: usize = 0x1630;

pub(crate) const DIMENSION_GUIDE_STAGE_INDEXES_OFFSET: usize = 0x950;

pub(crate) const DIMENSION_GUIDE_STAGE_INDEX_STRIDE: usize = 4;

pub(crate) const DIMENSION_GUIDE_DUNGEON_CATALOG_OFFSET: usize = 0x0544_32D8;

pub(crate) const DIMENSION_GUIDE_DUNGEON_NAME_CAPACITY: usize =
    DIMENSION_GUIDE_DUNGEON_CATALOG_STRIDE - DIMENSION_GUIDE_DUNGEON_NAME_OFFSET;

pub(crate) const DIMENSION_GUIDE_DUNGEON_CATALOG_COUNT: usize = 400;

pub(crate) static DIMENSION_GUIDE_DESTINATION_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static DIMENSION_GUIDE_DESTINATION_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static DIMENSION_GUIDE_STAGE_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static DIMENSION_GUIDE_STAGE_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static DIMENSION_GUIDE_LAST_OBSERVED_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static DIMENSION_GUIDE_LAST_CONTROL: AtomicUsize = AtomicUsize::new(0);

pub(crate) static DIMENSION_GUIDE_LAST_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) static DIMENSION_GUIDE_LAST_INNER: AtomicBool = AtomicBool::new(false);

pub(crate) static DIMENSION_GUIDE_PENDING_CONTROL: AtomicUsize = AtomicUsize::new(0);

pub(crate) static DIMENSION_GUIDE_PENDING_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) static DIMENSION_GUIDE_PENDING_INNER: AtomicBool = AtomicBool::new(false);

pub(crate) static DIMENSION_GUIDE_SELECTION_GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) static DIMENSION_GUIDE_PROCESSED_GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) static DIMENSION_GUIDE_RESOLVE_ATTEMPTS: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn dimension_guide_session_is_new(frame: u64, previous_frame: u64) -> bool {
    previous_frame == 0 || frame.saturating_sub(previous_frame) > DIMENSION_GUIDE_SESSION_GAP_FRAMES
}

pub(crate) fn dimension_guide_selection_index(
    page: i32,
    cursor: i32,
    count: i32,
    maximum: i32,
) -> Option<i32> {
    if count <= 0 || count > maximum || page < 0 || cursor < 0 {
        return None;
    }
    let selected = page.checked_add(cursor)?;
    (selected < count).then_some(selected)
}

pub(crate) fn reset_dimension_guide_speech() {
    DIMENSION_GUIDE_LAST_OBSERVED_FRAME.store(0, Ordering::SeqCst);
    DIMENSION_GUIDE_LAST_CONTROL.store(0, Ordering::SeqCst);
    DIMENSION_GUIDE_LAST_SELECTED.store(usize::MAX, Ordering::SeqCst);
    DIMENSION_GUIDE_LAST_INNER.store(false, Ordering::SeqCst);
    DIMENSION_GUIDE_PENDING_CONTROL.store(0, Ordering::SeqCst);
    DIMENSION_GUIDE_PENDING_SELECTED.store(usize::MAX, Ordering::SeqCst);
    DIMENSION_GUIDE_PENDING_INNER.store(false, Ordering::SeqCst);
    DIMENSION_GUIDE_RESOLVE_ATTEMPTS.store(0, Ordering::SeqCst);
    DIMENSION_GUIDE_PROCESSED_GENERATION.store(
        DIMENSION_GUIDE_SELECTION_GENERATION.load(Ordering::SeqCst),
        Ordering::SeqCst,
    );
}

pub(crate) fn format_dimension_guide_speech(label: &str, selected: i32, count: i32) -> String {
    format!("{}, {} of {}", label, selected + 1, count)
}

pub(crate) unsafe fn dimension_guide_controller_selection(
    controller: usize,
    inner_stage: bool,
) -> Option<(i32, i32)> {
    if controller < 0x10000 {
        return None;
    }
    let (count_offset, page_offset, cursor_offset, maximum) = if inner_stage {
        (
            DIMENSION_GUIDE_STAGE_COUNT_OFFSET,
            DIMENSION_GUIDE_STAGE_PAGE_OFFSET,
            DIMENSION_GUIDE_STAGE_CURSOR_OFFSET,
            DIMENSION_GUIDE_MAX_STAGES,
        )
    } else {
        (
            DIMENSION_GUIDE_DESTINATION_COUNT_OFFSET,
            DIMENSION_GUIDE_DESTINATION_PAGE_OFFSET,
            DIMENSION_GUIDE_DESTINATION_CURSOR_OFFSET,
            DIMENSION_GUIDE_MAX_DESTINATIONS,
        )
    };
    let count = read_i16(controller.checked_add(count_offset)?)? as i32;
    let page = read_i32(controller.checked_add(page_offset)?)?;
    let cursor = read_i32(controller.checked_add(cursor_offset)?)?;
    let selected = dimension_guide_selection_index(page, cursor, count, maximum)?;
    Some((selected, count))
}

pub(crate) unsafe fn dimension_guide_selected_label(
    base: usize,
    controller: usize,
    selected: i32,
    inner_stage: bool,
) -> Option<(String, i32)> {
    let count_offset = if inner_stage {
        DIMENSION_GUIDE_STAGE_COUNT_OFFSET
    } else {
        DIMENSION_GUIDE_DESTINATION_COUNT_OFFSET
    };
    let maximum = if inner_stage {
        DIMENSION_GUIDE_MAX_STAGES
    } else {
        DIMENSION_GUIDE_MAX_DESTINATIONS
    };
    let count = read_i16(controller.checked_add(count_offset)?)? as i32;
    if count <= 0 || count > maximum || selected < 0 || selected >= count {
        return None;
    }

    let label = if inner_stage {
        let index_address = controller
            .checked_add(DIMENSION_GUIDE_STAGE_INDEXES_OFFSET)?
            .checked_add((selected as usize).checked_mul(DIMENSION_GUIDE_STAGE_INDEX_STRIDE)?)?;
        let catalog_index = read_i16(index_address)? as i32;
        if catalog_index < 0 || catalog_index as usize >= DIMENSION_GUIDE_DUNGEON_CATALOG_COUNT {
            return None;
        }
        let address = base
            .checked_add(DIMENSION_GUIDE_DUNGEON_CATALOG_OFFSET)?
            .checked_add(
                (catalog_index as usize).checked_mul(DIMENSION_GUIDE_DUNGEON_CATALOG_STRIDE)?,
            )?
            .checked_add(DIMENSION_GUIDE_DUNGEON_NAME_OFFSET)?;
        read_utf8_c_string(address, DIMENSION_GUIDE_DUNGEON_NAME_CAPACITY)
    } else {
        let row = controller
            .checked_add(DIMENSION_GUIDE_DESTINATION_ROWS_OFFSET)?
            .checked_add(
                (selected as usize).checked_mul(DIMENSION_GUIDE_DESTINATION_ROW_STRIDE)?,
            )?;
        let name = read_usize(row.checked_add(DIMENSION_GUIDE_DESTINATION_NAME_PTR_OFFSET)?)?;
        (name >= 0x10000)
            .then(|| read_utf8_c_string(name, 0x100))
            .flatten()
    }
    .and_then(|label| normalize_record_panel_text(&label))?;
    Some((label, count))
}

pub(crate) fn queue_dimension_guide_selection(
    frame: u64,
    controller: usize,
    selected: i32,
    count: i32,
    inner_stage: bool,
    source: &str,
) -> bool {
    let maximum = if inner_stage {
        DIMENSION_GUIDE_MAX_STAGES
    } else {
        DIMENSION_GUIDE_MAX_DESTINATIONS
    };
    if count <= 0 || count > maximum || selected < 0 || selected >= count {
        return false;
    }
    let previous_frame = DIMENSION_GUIDE_LAST_OBSERVED_FRAME.swap(frame, Ordering::SeqCst);

    let selected_usize = selected as usize;
    let new_session = dimension_guide_session_is_new(frame, previous_frame);
    let previous_control = DIMENSION_GUIDE_LAST_CONTROL.load(Ordering::SeqCst);
    let previous_selected = DIMENSION_GUIDE_LAST_SELECTED.load(Ordering::SeqCst);
    let previous_inner = DIMENSION_GUIDE_LAST_INNER.load(Ordering::SeqCst);
    DIMENSION_GUIDE_LAST_CONTROL.store(controller, Ordering::SeqCst);
    DIMENSION_GUIDE_LAST_SELECTED.store(selected_usize, Ordering::SeqCst);
    DIMENSION_GUIDE_LAST_INNER.store(inner_stage, Ordering::SeqCst);
    if !new_session
        && previous_control == controller
        && previous_selected == selected_usize
        && previous_inner == inner_stage
    {
        return true;
    }

    DIMENSION_GUIDE_PENDING_CONTROL.store(controller, Ordering::SeqCst);
    DIMENSION_GUIDE_PENDING_SELECTED.store(selected_usize, Ordering::SeqCst);
    DIMENSION_GUIDE_PENDING_INNER.store(inner_stage, Ordering::SeqCst);
    DIMENSION_GUIDE_RESOLVE_ATTEMPTS.store(0, Ordering::SeqCst);
    let generation = DIMENSION_GUIDE_SELECTION_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    log_line(&format!(
        "dimension_guide_selection frame={} generation={} source={} layer={} controller=0x{:X} selected={} count={}",
        frame,
        generation,
        source,
        if inner_stage { "stage" } else { "destination" },
        controller,
        selected,
        count
    ));
    true
}

pub(crate) unsafe fn capture_dimension_guide_controller_selection(
    controller: usize,
    inner_stage: bool,
) {
    let Some((selected, count)) = dimension_guide_controller_selection(controller, inner_stage)
    else {
        return;
    };
    queue_dimension_guide_selection(
        PRESENT_FRAMES.load(Ordering::SeqCst),
        controller,
        selected,
        count,
        inner_stage,
        if inner_stage {
            "stage_update"
        } else {
            "destination_update"
        },
    );
}

pub(crate) fn install_dimension_guide_destination_update_hook() -> Result<(), String> {
    if DIMENSION_GUIDE_DESTINATION_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + DIMENSION_GUIDE_DESTINATION_UPDATE_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "Dimension Guide destination update",
            target,
            &[
                0x40, 0x53, 0x55, 0x56, 0x57, 0x48, 0x83, 0xEC, 0x68, 0x80, 0xB9, 0x45, 0x16, 0x00,
                0x00, 0x00,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_dimension_guide_destination_update as *mut c_void,
            DIMENSION_GUIDE_DESTINATION_UPDATE_PATCH_LEN,
        )?;
        DIMENSION_GUIDE_DESTINATION_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        DIMENSION_GUIDE_DESTINATION_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Dimension Guide destination update hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) fn install_dimension_guide_stage_update_hook() -> Result<(), String> {
    if DIMENSION_GUIDE_STAGE_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + DIMENSION_GUIDE_STAGE_UPDATE_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "Dimension Guide stage update",
            target,
            &[
                0x40, 0x53, 0x55, 0x56, 0x57, 0x41, 0x56, 0x48, 0x81, 0xEC, 0x80, 0x00, 0x00, 0x00,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_dimension_guide_stage_update as *mut c_void,
            DIMENSION_GUIDE_STAGE_UPDATE_PATCH_LEN,
        )?;
        DIMENSION_GUIDE_STAGE_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        DIMENSION_GUIDE_STAGE_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Dimension Guide stage update hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_dimension_guide_destination_update(controller: usize) {
    let original = DIMENSION_GUIDE_DESTINATION_UPDATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(controller);
    }
    capture_dimension_guide_controller_selection(controller, false);
}

pub(crate) unsafe extern "system" fn hooked_dimension_guide_stage_update(controller: usize) {
    let original = DIMENSION_GUIDE_STAGE_UPDATE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(controller);
    }
    capture_dimension_guide_controller_selection(controller, true);
}

/// Whether the guide shows its first list, before any stage can be chosen.
pub(crate) fn dimension_guide_lists_netherworlds(frame: u64) -> bool {
    let last = DIMENSION_GUIDE_LAST_OBSERVED_FRAME.load(Ordering::SeqCst);
    last != 0
        && !dimension_guide_session_is_new(frame, last)
        && !DIMENSION_GUIDE_LAST_INNER.load(Ordering::SeqCst)
}

/// The map number and name of the highlighted stage while the list is open.
pub(crate) unsafe fn selected_dimension_guide_stage(
    base: usize,
    frame: u64,
) -> Option<(u16, String)> {
    let last = DIMENSION_GUIDE_LAST_OBSERVED_FRAME.load(Ordering::SeqCst);
    if last == 0
        || dimension_guide_session_is_new(frame, last)
        || !DIMENSION_GUIDE_LAST_INNER.load(Ordering::SeqCst)
    {
        return None;
    }
    let controller = DIMENSION_GUIDE_LAST_CONTROL.load(Ordering::SeqCst);
    let (selected, _) = dimension_guide_controller_selection(controller, true)?;
    let (name, _) = dimension_guide_selected_label(base, controller, selected, true)?;
    let index = read_i16(
        controller
            + DIMENSION_GUIDE_STAGE_INDEXES_OFFSET
            + selected as usize * DIMENSION_GUIDE_STAGE_INDEX_STRIDE,
    )?;
    let map = read_i16(
        base + DIMENSION_GUIDE_DUNGEON_CATALOG_OFFSET
            + usize::try_from(index).ok()? * DIMENSION_GUIDE_DUNGEON_CATALOG_STRIDE,
    )?;
    Some((map as u16, name))
}

pub(crate) unsafe fn poll_dimension_guide_speech(frame: u64) {
    let generation = DIMENSION_GUIDE_SELECTION_GENERATION.load(Ordering::SeqCst);
    if generation == 0 || DIMENSION_GUIDE_PROCESSED_GENERATION.load(Ordering::SeqCst) == generation
    {
        return;
    }
    let controller = DIMENSION_GUIDE_PENDING_CONTROL.load(Ordering::SeqCst);
    let selected = DIMENSION_GUIDE_PENDING_SELECTED.load(Ordering::SeqCst);
    if controller < 0x10000 || selected > i32::MAX as usize {
        DIMENSION_GUIDE_PROCESSED_GENERATION.store(generation, Ordering::SeqCst);
        return;
    }
    let inner_stage = DIMENSION_GUIDE_PENDING_INNER.load(Ordering::SeqCst);
    let selection = module_base().ok().and_then(|base| {
        dimension_guide_selected_label(base, controller, selected as i32, inner_stage)
    });
    let Some((label, count)) = selection else {
        let attempts = DIMENSION_GUIDE_RESOLVE_ATTEMPTS.fetch_add(1, Ordering::SeqCst) + 1;
        if attempts >= DIMENSION_GUIDE_MAX_RESOLVE_ATTEMPTS {
            DIMENSION_GUIDE_PROCESSED_GENERATION.store(generation, Ordering::SeqCst);
            DIMENSION_GUIDE_LAST_SELECTED.store(usize::MAX, Ordering::SeqCst);
            log_line(&format!(
                "dimension_guide_selection_unresolved frame={} generation={} layer={} controller=0x{:X} selected={}",
                frame,
                generation,
                if inner_stage { "stage" } else { "destination" },
                controller,
                selected
            ));
        }
        return;
    };

    DIMENSION_GUIDE_PROCESSED_GENERATION.store(generation, Ordering::SeqCst);
    let message = format_dimension_guide_speech(&label, selected as i32, count);
    let spoken = speak(&message, true);
    log_line(&format!(
        "dimension_guide_speak frame={} generation={} layer={} selected={} speech={} message={:?}",
        frame,
        generation,
        if inner_stage { "stage" } else { "destination" },
        selected,
        spoken,
        message
    ));
}
