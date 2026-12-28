//! Generic menu tracking shared by most screens.

use super::*;

pub(crate) const MENU_ADD_OFFSET: usize = 0x08B6B0;

pub(crate) const MENU_ADD_PATCH_LEN: usize = 15;

pub(crate) const MENU_SELECTED_SETTER_OFFSET: usize = 0x439D80;

pub(crate) const MENU_SELECTED_SETTER_PATCH_LEN: usize = 15;

pub(crate) const MENU_CONTROL_UPDATE_OFFSET: usize = 0x43_9E90;

pub(crate) const MENU_CONTROL_UPDATE_PATCH_LEN: usize = 18;

pub(crate) const MENU_SELECTED_ROW_OFFSET: usize = 0x098230;

pub(crate) const MENU_SELECTED_ROW_PATCH_LEN: usize = 15;

pub(crate) const MENU_SELECTED_WIDE_ROW_OFFSET: usize = 0x093580;

pub(crate) const MENU_SELECTED_WIDE_ROW_PATCH_LEN: usize = 15;

pub(crate) const MENU_ROW_GROUP_SELECT_OFFSET: usize = 0x76C790;

pub(crate) const MENU_ROW_GROUP_SELECT_PATCH_LEN: usize = 15;

pub(crate) const CHARACTER_RECORD_POOL_OFFSET: usize = 0x0520_7DB8;

pub(crate) const CHARACTER_RECORD_COUNT_OFFSET: usize = 0x0557_4A9C;

pub(crate) const CHARACTER_RECORD_STRIDE: usize = 0x4750;

pub(crate) const ITEM_PRICE_OFFSET: usize = 0x2B_DA00;

pub(crate) const MENU_ROW_GROUP_SELECTED_OFFSET: usize = 0x4C1C;

pub(crate) const MENU_ROW_GROUP_LABEL_COUNT_OFFSET: usize = 0x4C24;

pub(crate) const MENU_ROW_GROUP_LABELS_OFFSET: usize = 0x39F8;

pub(crate) const MENU_ROW_GROUP_LABEL_STRIDE: usize = 0x204;

pub(crate) const MAX_MENU_ROW_GROUP_LABELS: i32 = 9;

pub(crate) const MENU_CONTROL_ACCESS_GRACE_FRAMES: u64 = 4;

pub(crate) const MENU_CONTROL_RECLASSIFY_FRAMES: u64 = 600;

pub(crate) const MAX_MENU_CONTROL_ACCESSES: usize = 64;

pub(crate) const MAX_MENU_ROW_GROUP_ACCESSES: usize = 32;

pub(crate) const MAX_TRACKED_MENUS: usize = 32;

pub(crate) const MAX_TRACKED_MENU_ROW_GROUPS: usize = 16;

pub(crate) const MAX_TRACKED_ITEMS_PER_MENU: usize = 32;

pub(crate) const SAVE_SLOT_MENU_CONTROL_OFFSET: usize = 0x80;

pub(crate) const SAVE_SLOT_MENU_ENTRY_BASE_OFFSET: usize = 0xD8;

pub(crate) const SAVE_SLOT_MENU_ENTRY_STRIDE: usize = 0x10;

pub(crate) const SAVE_SLOT_RECORD_SUMMARY_OFFSET: usize = 0xC0;

pub(crate) const SAVE_SLOT_RECORD_SUMMARY_CAPACITY: usize = 0x100;

pub(crate) const SAVE_SLOT_RECORD_ID_OFFSET: usize = 0x1C4;

pub(crate) const SAVE_SLOT_RECORD_MIN_SIZE: usize = 0x1C8;

pub(crate) const DELETE_SLOT_MENU_VTABLE_OFFSET: usize = 0x98_E600;

pub(crate) const LOAD_SLOT_MENU_VTABLE_OFFSET: usize = 0x98_E650;

pub(crate) const SAVE_SLOT_MENU_VTABLE_OFFSET: usize = 0x98_E6A0;

pub(crate) const MAX_SAVE_SLOT_ROWS: i32 = 100;

pub(crate) const FACILITY_COMMON_HELP_OFFSET: usize = 0x1C2C;

pub(crate) const FACILITY_COMMON_HELP_CAPACITY: usize = 0x100;

pub(crate) const FACILITY_COMMON_HELP_VISIBLE_OFFSET: usize = 0x1D2C;

pub(crate) const SHOP_ITEM_LIST_VTABLE_OFFSET: usize = 0x98_9AA0;

pub(crate) const SHOP_ITEM_ENTRY_STRIDE: usize = 0x30;

pub(crate) const SHOP_LIST_FILTER_ACTIVE_OFFSET: usize = 0x29140;

pub(crate) const SHOP_LIST_FILTER_SECONDARY_FLAG_OFFSET: usize = 0x29148;

pub(crate) const SHOP_LIST_FILTERED_COUNT_OFFSET: usize = 0x26258;

pub(crate) const SHOP_LIST_FILTERED_INDEXES_OFFSET: usize = 0x23378;

pub(crate) const SHOP_MAX_ITEM_ROWS: i32 = 3_000;

pub(crate) const BATTLE_DEPLOY_LIST_CONTROL_OFFSET: usize = 0x130;

pub(crate) type MenuAddFn = unsafe extern "system" fn(usize, usize, u32, u32) -> usize;

pub(crate) type MenuSelectedSetterFn = unsafe extern "system" fn(usize, i32) -> i32;

pub(crate) type MenuControlUpdateFn = unsafe extern "system" fn(usize);

pub(crate) type MenuRowGroupSelectFn = unsafe extern "system" fn(usize, i32);

pub(crate) type ItemPriceFn = unsafe extern "system" fn(usize, u8) -> i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveSlotMenuKind {
    Delete,
    Load,
    Save,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MenuRowSnapshot {
    pub(crate) stored_index: i32,
    pub(crate) flags: u32,
    pub(crate) label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShopListSelection {
    pub(crate) selected: i32,
    pub(crate) count: i32,
    pub(crate) physical_index: i32,
    pub(crate) row: usize,
    pub(crate) item_record: usize,
    pub(crate) item_master: usize,
}

pub(crate) static MENU_ADD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MENU_ADD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static MENU_ADD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static MENU_SELECTED_SETTER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MENU_SELECTED_SETTER_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static MENU_SELECTED_SETTER_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static MENU_CONTROL_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MENU_CONTROL_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static MENU_CONTROL_UPDATE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static MENU_SELECTED_ROW_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MENU_SELECTED_ROW_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static MENU_SELECTED_WIDE_ROW_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MENU_SELECTED_WIDE_ROW_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static MENU_SELECTED_WIDE_ROW_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static MENU_ROW_GROUP_SELECT_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MENU_ROW_GROUP_SELECT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static MENU_ROW_GROUP_SELECT_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static MENU_CONTROL_ACCESSES: OnceLock<Mutex<Vec<MenuControlAccess>>> = OnceLock::new();

pub(crate) static MENU_ROW_GROUP_ACCESSES: OnceLock<Mutex<Vec<MenuRowGroupAccess>>> =
    OnceLock::new();

pub(crate) static MENU_ROW_GROUP_CACHES: OnceLock<Mutex<Vec<MenuRowGroupCache>>> = OnceLock::new();

pub(crate) static MENU_REGISTRY: OnceLock<Mutex<Vec<MenuCache>>> = OnceLock::new();

pub(crate) static MENU_DETAIL_LAST_ANNOUNCED: OnceLock<Mutex<Option<MenuDetailAnnouncement>>> =
    OnceLock::new();

pub(crate) static BATTLE_ITEM_FOCUS: OnceLock<Mutex<Option<BattleItemFocus>>> = OnceLock::new();

pub(crate) static FACILITY_COMMON_HELP_OBSERVATION: OnceLock<Mutex<FacilityCommonHelpObservation>> =
    OnceLock::new();

pub(crate) fn install_menu_add_hook() -> Result<(), String> {
    if MENU_ADD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MENU_ADD_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_menu_add as *mut c_void,
            MENU_ADD_PATCH_LEN,
        )?;
        MENU_ADD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MENU_ADD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "menu add hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_menu_selected_setter_hook() -> Result<(), String> {
    if MENU_SELECTED_SETTER_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MENU_SELECTED_SETTER_OFFSET) as *mut u8;
        let expected = [
            0x48u8, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xEC,
            0x20,
        ];
        for (index, expected_byte) in expected.iter().enumerate() {
            let actual = ptr::read(target.add(index));
            if actual != *expected_byte {
                return Err(format!(
                    "menu-selected setter mismatch at +0x{:X}: expected 0x{:02X}, got 0x{:02X}",
                    index, expected_byte, actual
                ));
            }
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_menu_selected_setter as *mut c_void,
            MENU_SELECTED_SETTER_PATCH_LEN,
        )?;
        MENU_SELECTED_SETTER_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MENU_SELECTED_SETTER_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "menu selected setter hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_menu_control_update_hook() -> Result<(), String> {
    if MENU_CONTROL_UPDATE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MENU_CONTROL_UPDATE_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "menu controller update",
            target,
            &[
                0x48, 0x8B, 0xC4, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00, 0x00, 0x00, 0xF6, 0x81, 0xA8,
                0x00, 0x00, 0x00, 0x01,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_menu_control_update as *mut c_void,
            MENU_CONTROL_UPDATE_PATCH_LEN,
        )?;
        MENU_CONTROL_UPDATE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MENU_CONTROL_UPDATE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "menu controller update hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_menu_selected_row_hook() -> Result<(), String> {
    if MENU_SELECTED_ROW_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MENU_SELECTED_ROW_OFFSET) as *mut u8;
        let expected = [
            0x40u8, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x8B, 0x81, 0x90, 0x00, 0x00, 0x00, 0x48, 0x8B,
            0xD9,
        ];
        for (index, expected_byte) in expected.iter().enumerate() {
            let actual = ptr::read(target.add(index));
            if actual != *expected_byte {
                return Err(format!(
                    "menu selected-row mismatch at +0x{:X}: expected 0x{:02X}, got 0x{:02X}",
                    index, expected_byte, actual
                ));
            }
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_menu_selected_row as *mut c_void,
            MENU_SELECTED_ROW_PATCH_LEN,
        )?;
        MENU_SELECTED_ROW_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MENU_SELECTED_ROW_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "menu compact selected-row hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_menu_selected_wide_row_hook() -> Result<(), String> {
    if MENU_SELECTED_WIDE_ROW_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MENU_SELECTED_WIDE_ROW_OFFSET) as *mut u8;
        let expected = [
            0x40u8, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x8B, 0x81, 0x90, 0x00, 0x00, 0x00, 0x48, 0x8B,
            0xD9,
        ];
        for (index, expected_byte) in expected.iter().enumerate() {
            let actual = ptr::read(target.add(index));
            if actual != *expected_byte {
                return Err(format!(
                    "menu wide selected-row mismatch at +0x{:X}: expected 0x{:02X}, got 0x{:02X}",
                    index, expected_byte, actual
                ));
            }
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_menu_selected_wide_row as *mut c_void,
            MENU_SELECTED_WIDE_ROW_PATCH_LEN,
        )?;
        MENU_SELECTED_WIDE_ROW_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MENU_SELECTED_WIDE_ROW_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "menu wide selected-row hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn install_menu_row_group_select_hook() -> Result<(), String> {
    if MENU_ROW_GROUP_SELECT_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MENU_ROW_GROUP_SELECT_OFFSET) as *mut u8;
        let expected = [
            0x48u8, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xEC,
            0x20,
        ];
        for (index, expected_byte) in expected.iter().enumerate() {
            let actual = ptr::read(target.add(index));
            if actual != *expected_byte {
                return Err(format!(
                    "menu row-group selector mismatch at +0x{:X}: expected 0x{:02X}, got 0x{:02X}",
                    index, expected_byte, actual
                ));
            }
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_menu_row_group_select as *mut c_void,
            MENU_ROW_GROUP_SELECT_PATCH_LEN,
        )?;
        MENU_ROW_GROUP_SELECT_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MENU_ROW_GROUP_SELECT_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "menu row-group selector hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) fn menu_control_access_cache() -> &'static Mutex<Vec<MenuControlAccess>> {
    MENU_CONTROL_ACCESSES.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn menu_row_group_access_cache() -> &'static Mutex<Vec<MenuRowGroupAccess>> {
    MENU_ROW_GROUP_ACCESSES.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn menu_row_group_cache() -> &'static Mutex<Vec<MenuRowGroupCache>> {
    MENU_ROW_GROUP_CACHES.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn record_menu_control_access(
    call: u64,
    control: usize,
    selected: i32,
    row: usize,
    source: MenuControlAccessSource,
) {
    let frame = PRESENT_FRAMES.load(Ordering::Relaxed);
    let generation = MENU_CONTROL_INTERACTION_GENERATION.load(Ordering::Relaxed);
    let Ok(mut accesses) = menu_control_access_cache().try_lock() else {
        return;
    };
    let access = MenuControlAccess {
        frame,
        call,
        control,
        selected,
        generation,
        row,
        source,
    };
    if let Some(existing) = accesses.iter_mut().find(|access| access.control == control) {
        *existing = access;
    } else {
        accesses.push(access);
        if accesses.len() > MAX_MENU_CONTROL_ACCESSES {
            accesses.remove(0);
        }
    }
}

pub(crate) unsafe extern "system" fn hooked_menu_selected_setter(
    control: usize,
    requested: i32,
) -> i32 {
    let original = MENU_SELECTED_SETTER_TRAMPOLINE.load(Ordering::Relaxed);
    let result = if original == 0 {
        requested
    } else {
        let original_fn: MenuSelectedSetterFn = std::mem::transmute(original);
        original_fn(control, requested)
    };

    if control < 0x10000 {
        return result;
    }
    let selected =
        ptr::read_unaligned(control.saturating_add(MENU_SELECTED_FIELD_OFFSET) as *const i32);
    if !(-1..=1024).contains(&selected) {
        return result;
    }

    let call = MENU_SELECTED_SETTER_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    record_menu_control_access(call, control, selected, 0, MenuControlAccessSource::Setter);
    result
}

pub(crate) unsafe extern "system" fn hooked_menu_control_update(control: usize) {
    let original = MENU_CONTROL_UPDATE_TRAMPOLINE.load(Ordering::Relaxed);
    if original != 0 {
        let original_fn: MenuControlUpdateFn = std::mem::transmute(original);
        original_fn(control);
    }

    if control < 0x10000 {
        return;
    }
    let selected =
        ptr::read_unaligned(control.saturating_add(MENU_SELECTED_FIELD_OFFSET) as *const i32);
    if !(-1..=1024).contains(&selected) {
        return;
    }
    let call = MENU_CONTROL_UPDATE_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    record_menu_control_access(call, control, selected, 0, MenuControlAccessSource::Update);
}

pub(crate) unsafe extern "system" fn hooked_menu_selected_row(control: usize) -> usize {
    let original = MENU_SELECTED_ROW_TRAMPOLINE.load(Ordering::Relaxed);
    let row = if original == 0 {
        0
    } else {
        let original_fn: MenuSelectedRowFn = std::mem::transmute(original);
        original_fn(control)
    };

    if control >= 0x10000 {
        let selected =
            ptr::read_unaligned(control.saturating_add(MENU_SELECTED_FIELD_OFFSET) as *const i32);
        if !(-1..=1024).contains(&selected) {
            return row;
        }
        let call = MENU_SELECTED_ROW_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        record_menu_control_access(
            call,
            control,
            selected,
            row,
            MenuControlAccessSource::SelectedCompactRow,
        );
    }
    row
}

pub(crate) unsafe extern "system" fn hooked_menu_selected_wide_row(control: usize) -> usize {
    let original = MENU_SELECTED_WIDE_ROW_TRAMPOLINE.load(Ordering::Relaxed);
    let row = if original == 0 {
        0
    } else {
        let original_fn: MenuSelectedRowFn = std::mem::transmute(original);
        original_fn(control)
    };

    if control >= 0x10000 {
        let selected =
            ptr::read_unaligned(control.saturating_add(MENU_SELECTED_FIELD_OFFSET) as *const i32);
        if !(-1..=1024).contains(&selected) {
            return row;
        }
        LAST_WIDE_MENU_CONTROL.store(control, Ordering::Relaxed);
        LAST_WIDE_MENU_CONTROL_FRAME
            .store(PRESENT_FRAMES.load(Ordering::Relaxed), Ordering::Relaxed);
        let call = MENU_SELECTED_WIDE_ROW_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        record_menu_control_access(
            call,
            control,
            selected,
            row,
            MenuControlAccessSource::SelectedWideRow,
        );
    }
    row
}

pub(crate) unsafe extern "system" fn hooked_menu_row_group_select(group: usize, requested: i32) {
    let original = MENU_ROW_GROUP_SELECT_TRAMPOLINE.load(Ordering::Relaxed);
    if original != 0 {
        let original_fn: MenuRowGroupSelectFn = std::mem::transmute(original);
        original_fn(group, requested);
    }

    let call = MENU_ROW_GROUP_SELECT_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    if group < 0x10000 {
        return;
    }
    let selected =
        ptr::read_unaligned(group.saturating_add(MENU_ROW_GROUP_SELECTED_OFFSET) as *const i32);
    let count =
        ptr::read_unaligned(group.saturating_add(MENU_ROW_GROUP_LABEL_COUNT_OFFSET) as *const i32);
    if count <= 0 || count > MAX_MENU_ROW_GROUP_LABELS || selected < 0 || selected >= count {
        return;
    }
    let label_address = group
        .saturating_add(MENU_ROW_GROUP_LABELS_OFFSET)
        .saturating_add((selected as usize).saturating_mul(MENU_ROW_GROUP_LABEL_STRIDE));
    let label = read_utf8_c_string(label_address, MENU_ROW_GROUP_LABEL_STRIDE)
        .unwrap_or_else(|| "<unreadable>".to_string());
    let access = MenuRowGroupAccess {
        frame: PRESENT_FRAMES.load(Ordering::Relaxed),
        call,
        group,
        selected,
        count,
        label,
        generation: MENU_CONTROL_INTERACTION_GENERATION.load(Ordering::Relaxed),
    };
    let Ok(mut accesses) = menu_row_group_access_cache().try_lock() else {
        return;
    };
    if let Some(existing) = accesses.iter_mut().find(|access| access.group == group) {
        *existing = access;
    } else {
        accesses.push(access);
        if accesses.len() > MAX_MENU_ROW_GROUP_ACCESSES {
            accesses.remove(0);
        }
    }
}

pub(crate) unsafe extern "system" fn hooked_menu_add(
    menu: usize,
    text: usize,
    index: u32,
    flags: u32,
) -> usize {
    let count_before = read_i32(menu.saturating_add(0x0C)).unwrap_or(-1);
    let resolved_index = resolve_menu_item_index(index, count_before);
    let sequential = index == u32::MAX && resolved_index != u32::MAX;
    let label = read_menu_item_label(text, 96).unwrap_or_else(|| {
        if sequential {
            format!("Option {}", resolved_index + 1)
        } else {
            "<unreadable>".to_string()
        }
    });
    let is_title_item = matches!(label.as_str(), "Start" | "Continue" | "Settings" | "Quit");
    if is_title_item {
        TITLE_MENU_PTR.store(menu, Ordering::SeqCst);
    }
    record_menu_item(
        menu,
        resolved_index,
        flags,
        &label,
        sequential && resolved_index == 0,
    );
    if string_trace_active() || is_title_item {
        let call = MENU_ADD_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
        let summary = summarize_possible_ptr(text);
        log_line(&format!(
            "menu_add call={} menu=0x{:X} text=0x{:X} raw_index={} resolved_index={} count_before={} flags={} label={:?} title_candidate={} item={}",
            call,
            menu,
            text,
            index,
            resolved_index,
            count_before,
            flags,
            label,
            is_title_item,
            summary
        ));
    }

    let original = MENU_ADD_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original_fn: MenuAddFn = std::mem::transmute(original);
    original_fn(menu, text, index, flags)
}

pub(crate) fn menu_registry() -> &'static Mutex<Vec<MenuCache>> {
    MENU_REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn menu_detail_last_announced() -> &'static Mutex<Option<MenuDetailAnnouncement>> {
    MENU_DETAIL_LAST_ANNOUNCED.get_or_init(|| Mutex::new(None))
}

pub(crate) fn facility_common_help_observation() -> &'static Mutex<FacilityCommonHelpObservation> {
    FACILITY_COMMON_HELP_OBSERVATION
        .get_or_init(|| Mutex::new(FacilityCommonHelpObservation::default()))
}

pub(crate) fn resolve_menu_item_index(index: u32, count_before: i32) -> u32 {
    if index == u32::MAX && (0..MAX_TRACKED_ITEMS_PER_MENU as i32).contains(&count_before) {
        count_before as u32
    } else {
        index
    }
}

pub(crate) fn embedded_menu_item_label(buffer: &[u8]) -> Option<String> {
    embedded_menu_item_label_with_min(buffer, 3)
}

pub(crate) fn embedded_menu_item_label_with_min(buffer: &[u8], min_len: usize) -> Option<String> {
    let last_offset = std::cmp::min(8, buffer.len().saturating_sub(1));
    (0..=last_offset)
        .filter_map(|offset| {
            let end_limit = std::cmp::min(buffer.len(), offset.saturating_add(96));
            let relative_end = buffer[offset..end_limit]
                .iter()
                .position(|byte| *byte == 0)?;
            let bytes = &buffer[offset..offset + relative_end];
            let label = std::str::from_utf8(bytes).ok()?.trim();
            if label.is_empty() || label.chars().any(|character| character.is_control()) {
                return None;
            }
            let alphanumeric = label
                .chars()
                .filter(|character| character.is_alphanumeric())
                .count();
            (alphanumeric >= min_len).then(|| (offset, label.to_string(), alphanumeric))
        })
        .max_by_key(|(offset, label, alphanumeric)| {
            (
                *alphanumeric,
                label.chars().count(),
                std::cmp::Reverse(*offset),
            )
        })
        .map(|(_, label, _)| label)
}

pub(crate) unsafe fn read_menu_item_label(address: usize, max_len: usize) -> Option<String> {
    if let Some(label) = read_utf8_c_string(address, max_len).filter(|label| {
        !label.chars().any(|character| character.is_control())
            && label.chars().any(|character| character.is_alphanumeric())
    }) {
        return Some(label);
    }
    if address < 0x10000 || !is_readable_range(address, max_len) {
        return None;
    }
    let bytes = std::slice::from_raw_parts(address as *const u8, max_len);
    embedded_menu_item_label(bytes)
}

pub(crate) unsafe fn record_menu_item(
    menu: usize,
    index: u32,
    flags: u32,
    label: &str,
    reset_items: bool,
) {
    if menu < 0x10000 || label.is_empty() || label == "<unreadable>" {
        return;
    }

    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let identity = menu_control_identity(menu);
    let selected = read_i32(menu.saturating_add(MENU_SELECTED_FIELD_OFFSET)).unwrap_or(0);
    let mut snapshot_line: Option<String> = None;
    if let Ok(mut menus) = menu_registry().lock() {
        let pos = menus
            .iter()
            .position(|entry| entry.menu == menu)
            .or_else(|| {
                if menus.len() >= MAX_TRACKED_MENUS {
                    if let Some(oldest) = menus
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, cache)| cache.last_seen_frame)
                        .map(|(index, _)| index)
                    {
                        menus.remove(oldest);
                    }
                }
                menus.push(MenuCache::captured(menu, frame, identity, selected));
                Some(menus.len() - 1)
            });

        if let Some(pos) = pos {
            let cache = &mut menus[pos];
            if cache.identity != 0 && identity != 0 && cache.identity != identity {
                cache.reset_for_identity(identity, frame);
            } else if cache.identity == 0 {
                cache.identity = identity;
            }
            cache.last_seen_frame = frame;
            cache.captured_by_add = true;
            if cache.layout != MenuControlLayout::Standard {
                cache.layout = MenuControlLayout::Captured;
            }
            if reset_items {
                cache.items.clear();
            }
            if let Some(item) = cache.items.iter_mut().find(|item| item.index == index) {
                item.label.clear();
                item.label.push_str(label);
                item.flags = flags;
            } else if cache.items.len() < MAX_TRACKED_ITEMS_PER_MENU {
                cache.items.push(MenuItem {
                    index,
                    label: label.to_string(),
                    flags,
                });
                cache.items.sort_by_key(|item| item.index);
            }

            ensure_title_exit_item(cache);
            ensure_known_anonymous_menu_labels(cache);

            if matches!(label, "Start" | "Continue" | "Settings") {
                snapshot_line = Some(format!(
                    "menu_registry title_candidate menu=0x{:X} items={}",
                    menu,
                    describe_menu_items(cache)
                ));
            }
        }
    }

    if let Some(line) = snapshot_line {
        log_line(&line);
    }
}

pub(crate) fn ensure_title_exit_item(cache: &mut MenuCache) {
    if is_title_menu_cache(cache) && !cache.items.iter().any(|item| item.index == 3) {
        cache.items.push(MenuItem {
            index: 3,
            label: "Exit Game".to_string(),
            flags: 0,
        });
        cache.items.sort_by_key(|item| item.index);
    }
}

pub(crate) fn ensure_known_anonymous_menu_labels(cache: &mut MenuCache) {
    let has_prefix = [(0, "Fist"), (1, "Sword"), (2, "Spear")]
        .iter()
        .all(|(index, expected)| {
            cache
                .items
                .iter()
                .any(|item| item.index == *index && item.label == *expected)
        });
    if !has_prefix {
        return;
    }

    for (index, label) in [
        (0, "Fist"),
        (1, "Sword"),
        (2, "Spear"),
        (3, "Bow"),
        (4, "Gun"),
        (5, "Axe"),
        (6, "Staff"),
        (7, "Back"),
    ] {
        if let Some(item) = cache.items.iter_mut().find(|item| item.index == index) {
            item.label.clear();
            item.label.push_str(label);
        }
    }
}

pub(crate) fn is_placeholder_menu_label(label: &str) -> bool {
    let trimmed = label.trim();
    trimmed.starts_with('<')
        || trimmed
            .strip_prefix("Option ")
            .is_some_and(|suffix| suffix.parse::<usize>().is_ok())
}

pub(crate) fn is_useful_menu_label(label: &str) -> bool {
    let trimmed = label.trim();
    !trimmed.is_empty()
        && !is_placeholder_menu_label(trimmed)
        && trimmed.chars().any(|character| character.is_alphanumeric())
}

pub(crate) fn save_slot_menu_kind_from_vtable_offset(offset: usize) -> Option<SaveSlotMenuKind> {
    match offset {
        DELETE_SLOT_MENU_VTABLE_OFFSET => Some(SaveSlotMenuKind::Delete),
        LOAD_SLOT_MENU_VTABLE_OFFSET => Some(SaveSlotMenuKind::Load),
        SAVE_SLOT_MENU_VTABLE_OFFSET => Some(SaveSlotMenuKind::Save),
        _ => None,
    }
}

pub(crate) fn format_save_slot_label(
    kind: SaveSlotMenuKind,
    slot_id: i32,
    summary: Option<&str>,
) -> Option<String> {
    if !(0..MAX_SAVE_SLOT_ROWS).contains(&slot_id) {
        return None;
    }
    let action = match kind {
        SaveSlotMenuKind::Delete => "Delete",
        SaveSlotMenuKind::Load => "Load",
        SaveSlotMenuKind::Save => "Save",
    };
    let mut label = if slot_id == 0 {
        format!("{} autosave", action)
    } else {
        format!("{} slot {}", action, slot_id)
    };
    if let Some(summary) = summary.and_then(normalize_record_panel_text) {
        if !summary.eq_ignore_ascii_case(&label) {
            label.push_str(", ");
            label.push_str(&summary);
        }
    }
    Some(label)
}

pub(crate) unsafe fn save_slot_menu_kind_for_control(
    base: usize,
    control: usize,
) -> Option<SaveSlotMenuKind> {
    let outer = control.checked_sub(SAVE_SLOT_MENU_CONTROL_OFFSET)?;
    let outer_vtable = read_usize(outer)?;
    save_slot_menu_kind_from_vtable_offset(outer_vtable.checked_sub(base)?)
}

pub(crate) unsafe fn save_slot_menu_selected_label(
    base: usize,
    control: usize,
    selected: i32,
    count: i32,
) -> Option<String> {
    if count <= 0
        || count > MAX_SAVE_SLOT_ROWS
        || selected < 0
        || selected >= count
        || control < SAVE_SLOT_MENU_CONTROL_OFFSET
    {
        return None;
    }
    let kind = save_slot_menu_kind_for_control(base, control)?;
    let entry = control
        .checked_add(SAVE_SLOT_MENU_ENTRY_BASE_OFFSET)?
        .checked_add((selected as usize).checked_mul(SAVE_SLOT_MENU_ENTRY_STRIDE)?)?;
    let record = read_usize(entry)?;
    if record < 0x10000 || !is_readable_range(record, SAVE_SLOT_RECORD_MIN_SIZE) {
        return None;
    }
    let slot_id = read_i32(record.checked_add(SAVE_SLOT_RECORD_ID_OFFSET)?)?;
    let summary = read_utf8_c_string(
        record.checked_add(SAVE_SLOT_RECORD_SUMMARY_OFFSET)?,
        SAVE_SLOT_RECORD_SUMMARY_CAPACITY,
    );
    format_save_slot_label(kind, slot_id, summary.as_deref())
}

pub(crate) fn standard_menu_items_from_rows(
    count: i32,
    rows: &[MenuRowSnapshot],
) -> Result<Vec<MenuItem>, &'static str> {
    if count <= 0 {
        return Err("empty_count");
    }
    let count = count as usize;
    if count > MAX_TRACKED_ITEMS_PER_MENU {
        return Err("count_exceeds_standard_limit");
    }
    if rows.len() != count {
        return Err("row_count_mismatch");
    }

    let mut seen = vec![false; count];
    let mut items = Vec::new();
    for row in rows {
        if row.stored_index < 0 || row.stored_index as usize >= count {
            return Err("stored_index_out_of_range");
        }
        let index = row.stored_index as usize;
        if seen[index] {
            return Err("duplicate_stored_index");
        }
        seen[index] = true;
        if let Some(label) = row
            .label
            .as_deref()
            .filter(|label| is_useful_menu_label(label))
        {
            items.push(MenuItem {
                index: index as u32,
                label: label.trim().to_string(),
                flags: row.flags,
            });
        }
    }
    if seen.iter().any(|seen| !seen) {
        return Err("stored_indices_not_a_permutation");
    }

    let required_labels = if count <= 2 { count } else { 2 };
    if items.len() < required_labels {
        return Err("too_few_readable_labels");
    }
    items.sort_by_key(|item| item.index);
    Ok(items)
}

pub(crate) unsafe fn read_standard_menu_items(
    control: usize,
    count: i32,
) -> Result<Vec<MenuItem>, &'static str> {
    if count <= 0 || count as usize > MAX_TRACKED_ITEMS_PER_MENU {
        return Err("count_exceeds_standard_limit");
    }
    let mut rows = Vec::with_capacity(count as usize);
    for ordinal in 0..count as usize {
        let Some(entry_offset) = ordinal
            .checked_mul(MENU_ENTRY_STRIDE)
            .and_then(|offset| MENU_ENTRY_BASE_OFFSET.checked_add(offset))
        else {
            return Err("row_address_overflow");
        };
        let Some(entry) = control.checked_add(entry_offset) else {
            return Err("row_address_overflow");
        };
        if !is_readable_range(entry, MENU_ENTRY_STRIDE) {
            return Err("unreadable_standard_row");
        }
        let bytes = std::slice::from_raw_parts(entry as *const u8, 0x100);
        rows.push(MenuRowSnapshot {
            stored_index: ptr::read_unaligned((entry + 0x104) as *const i32),
            flags: ptr::read_unaligned((entry + 0x108) as *const u32),
            label: embedded_menu_item_label_with_min(bytes, 2),
        });
    }
    standard_menu_items_from_rows(count, &rows)
}

pub(crate) unsafe fn compact_menu_row_label(row: usize) -> Option<String> {
    if row < 0x10000 || !is_readable_range(row, MENU_COMPACT_ROW_LEN) {
        return None;
    }

    let bytes = std::slice::from_raw_parts(row as *const u8, MENU_COMPACT_ROW_LEN);
    if let Some(label) = embedded_menu_item_label_with_min(bytes, 2)
        .filter(|label| is_useful_menu_label(label))
        .filter(|label| {
            label
                .chars()
                .filter(|character| character.is_alphanumeric())
                .count()
                >= 2
        })
    {
        return Some(label);
    }

    if let Some(label) = item_record_menu_label(row) {
        return Some(label);
    }

    for offset in [0usize, 0x08, 0x10, 0x18, 0x20] {
        let Some(candidate) = read_usize(row.saturating_add(offset)) else {
            continue;
        };
        let Some(label) = read_utf8_c_string(candidate, 96) else {
            continue;
        };
        if is_useful_menu_label(&label)
            && label
                .chars()
                .filter(|character| character.is_alphanumeric())
                .count()
                >= 2
        {
            return Some(label.trim().to_string());
        }
    }
    None
}

pub(crate) fn strided_pool_record_index(
    pool: usize,
    count: usize,
    stride: usize,
    record: usize,
) -> Option<usize> {
    if count == 0 || stride == 0 {
        return None;
    }
    let delta = record.checked_sub(pool)?;
    if delta % stride != 0 {
        return None;
    }
    let index = delta / stride;
    (index < count).then_some(index)
}

pub(crate) fn bounded_character_record_count(count: i16) -> Option<usize> {
    (count > 0 && count <= CHARACTER_RECORD_MAX_COUNT).then_some(count as usize)
}

pub(crate) fn choose_character_row_label(
    name: Option<String>,
    class_name: Option<String>,
) -> Option<String> {
    name.into_iter()
        .chain(class_name)
        .map(|label| label.trim().to_string())
        .find(|label| {
            is_useful_menu_label(label)
                && label
                    .chars()
                    .filter(|character| character.is_alphanumeric())
                    .count()
                    >= 2
        })
}

pub(crate) unsafe fn wide_menu_row_label(row: usize) -> Option<String> {
    let base = module_base().ok()?;
    let record = wide_menu_row_character(base, row)?;
    choose_character_row_label(
        read_c_string(record.checked_add(BATTLE_CHARACTER_NAME_OFFSET)?, 96),
        read_c_string(record.checked_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET)?, 96),
    )
}

pub(crate) unsafe fn character_pool_record_index(base: usize, record: usize) -> Option<usize> {
    let count = bounded_character_record_count(read_i16(
        base.checked_add(CHARACTER_RECORD_COUNT_OFFSET)?,
    )?)?;
    let pool = base.checked_add(CHARACTER_RECORD_POOL_OFFSET)?;
    let index = strided_pool_record_index(pool, count, CHARACTER_RECORD_STRIDE, record)?;
    is_readable_range(
        record,
        BATTLE_CHARACTER_CLASS_NAME_OFFSET.saturating_add(96),
    )
    .then_some(index)
}

pub(crate) unsafe fn wide_menu_row_character(base: usize, row: usize) -> Option<usize> {
    if row < 0x10000 || !is_readable_range(row, MENU_WIDE_ROW_LEN) {
        return None;
    }

    let record = read_usize(row)?;
    character_pool_record_index(base, record)?;
    Some(record)
}

pub(crate) fn shop_list_position(
    raw_count: i32,
    selected: i32,
    filter_active: bool,
    filter_secondary_flag: u8,
    filtered_count: i32,
    mapped_index: Option<i32>,
) -> Option<(i32, i32)> {
    if !(1..=SHOP_MAX_ITEM_ROWS).contains(&raw_count) {
        return None;
    }
    let count = if filter_active {
        filtered_count
    } else {
        raw_count
    };
    if count <= 0 || count > raw_count || selected < 0 || selected >= count {
        return None;
    }
    let physical_index = if filter_active && filter_secondary_flag == 0 {
        mapped_index?
    } else {
        selected
    };
    if physical_index < 0 || physical_index >= raw_count {
        return None;
    }
    Some((count, physical_index))
}

pub(crate) fn shop_item_list_offset(mode: i32) -> Option<usize> {
    match mode {
        0 => Some(SHOP_BUY_ITEM_LIST_OFFSET),
        1 => Some(SHOP_SELL_ITEM_LIST_OFFSET),
        _ => None,
    }
}

pub(crate) fn active_shop_item_control(root: usize, mode: i32) -> Option<usize> {
    root.checked_add(shop_item_list_offset(mode)?)
}

pub(crate) unsafe fn current_active_shop_item_control() -> Option<usize> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_SHOP {
        return None;
    }
    let root = SHOP_UI_ROOT.load(Ordering::SeqCst);
    if root < 0x10000 {
        return None;
    }
    let mode = read_i32(root.checked_add(SHOP_MODE_OFFSET)?)?;
    active_shop_item_control(root, mode)
}

pub(crate) unsafe fn is_active_shop_item_control(control: usize) -> bool {
    current_active_shop_item_control() == Some(control)
}

pub(crate) unsafe fn shop_list_selection(base: usize, control: usize) -> Option<ShopListSelection> {
    let expected_vtable = base.checked_add(SHOP_ITEM_LIST_VTABLE_OFFSET)?;
    if read_usize(control)? != expected_vtable {
        return None;
    }

    let raw_count = read_i32(control.checked_add(0x0C)?)?;
    let selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    let filter_active = read_u8(control.checked_add(SHOP_LIST_FILTER_ACTIVE_OFFSET)?)? != 0;
    let filter_secondary_flag =
        read_u8(control.checked_add(SHOP_LIST_FILTER_SECONDARY_FLAG_OFFSET)?)?;
    let filtered_count = if filter_active {
        read_i32(control.checked_add(SHOP_LIST_FILTERED_COUNT_OFFSET)?)?
    } else {
        raw_count
    };
    let mapped_index = if filter_active
        && filter_secondary_flag == 0
        && (0..SHOP_MAX_ITEM_ROWS).contains(&selected)
    {
        let offset = (selected as usize).checked_mul(std::mem::size_of::<i32>())?;
        read_i32(
            control
                .checked_add(SHOP_LIST_FILTERED_INDEXES_OFFSET)?
                .checked_add(offset)?,
        )
    } else {
        None
    };
    let (count, physical_index) = shop_list_position(
        raw_count,
        selected,
        filter_active,
        filter_secondary_flag,
        filtered_count,
        mapped_index,
    )?;
    let row = control
        .checked_add(MENU_ENTRY_BASE_OFFSET)?
        .checked_add((physical_index as usize).checked_mul(SHOP_ITEM_ENTRY_STRIDE)?)?;
    if !is_readable_range(row, SHOP_ITEM_ENTRY_STRIDE) {
        return None;
    }
    let item_record = read_usize(row)?;
    let item_master = item_instance_master_record(base, item_record)?;
    Some(ShopListSelection {
        selected,
        count,
        physical_index,
        row,
        item_record,
        item_master,
    })
}

pub(crate) fn battle_item_focus() -> &'static Mutex<Option<BattleItemFocus>> {
    BATTLE_ITEM_FOCUS.get_or_init(|| Mutex::new(None))
}

/// Ordinary battles are one kind of scene, and the Item World and other special
/// battles have their own. The hub is 0.
pub(crate) fn is_battle_scene(scene_kind: u8) -> bool {
    (1..=6).contains(&scene_kind)
}

/// Whether a battle of any kind is on, the Item World's included.
pub(crate) unsafe fn battle_is_running(base: usize) -> bool {
    read_u8(base + GAME_SCENE_KIND_GLOBAL_OFFSET).is_some_and(is_battle_scene)
        && active_battle_manager(base).is_some()
}

pub(crate) unsafe fn active_battle_manager(base: usize) -> Option<(usize, i32)> {
    let manager = read_usize(base.checked_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)?)?;
    if manager < 0x10000 {
        return None;
    }
    let kind = read_i32(manager.checked_add(BATTLE_MANAGER_KIND_OFFSET)?)?;
    Some((manager, kind))
}

pub(crate) fn battle_deploy_list_control_matches(controller: usize, control: usize) -> bool {
    controller >= 0x10000
        && controller.checked_add(BATTLE_DEPLOY_LIST_CONTROL_OFFSET) == Some(control)
}

pub(crate) unsafe fn battle_deploy_owns_menu_control(base: usize, control: usize) -> bool {
    let Some((manager, kind)) = active_battle_manager(base) else {
        return false;
    };
    if kind != BATTLE_DEPLOY_MANAGER_KIND {
        return false;
    }
    let controller = BATTLE_DEPLOY_CONTROLLER.load(Ordering::SeqCst);
    battle_deploy_list_control_matches(controller, control)
        && read_usize(controller.saturating_add(BATTLE_DEPLOY_MANAGER_PTR_OFFSET)) == Some(manager)
        && read_usize(controller.saturating_add(BATTLE_DEPLOY_UI_PTR_OFFSET))
            == Some(manager.saturating_add(BATTLE_UI_ROOT_OFFSET))
}

pub(crate) unsafe fn observe_battle_item_focus(
    frame: u64,
    base: usize,
    control: usize,
    selection: &ShopListSelection,
) {
    let Some((manager, BATTLE_ITEM_LIST_MANAGER_KIND)) = active_battle_manager(base) else {
        return;
    };
    if let Ok(mut focus) = battle_item_focus().lock() {
        *focus = Some(BattleItemFocus {
            manager,
            control,
            last_seen_frame: frame,
        });
    }
    log_battle_item_probe(frame, manager, control, selection);
}

pub(crate) unsafe fn log_battle_item_probe(
    frame: u64,
    manager: usize,
    control: usize,
    selection: &ShopListSelection,
) {
    if !battle_ui_trace_active() {
        return;
    }
    let raw_count = read_i32(control.saturating_add(0x0C)).unwrap_or(-1);
    let filtered_count =
        read_i32(control.saturating_add(SHOP_LIST_FILTERED_COUNT_OFFSET)).unwrap_or(-1);
    log_battle_item_probe_values(
        frame,
        manager,
        control,
        raw_count,
        filtered_count,
        selection,
    );
}

pub(crate) fn log_battle_item_probe_values(
    frame: u64,
    manager: usize,
    control: usize,
    raw_count: i32,
    filtered_count: i32,
    selection: &ShopListSelection,
) {
    log_line(&format!(
        "battle_item_probe frame={} manager=0x{:X} control=0x{:X} raw={} filtered={} selected={} visible={} physical={} item=0x{:X}",
        frame, manager, control, raw_count, filtered_count, selection.selected,
        selection.count, selection.physical_index, selection.item_record
    ));
}

pub(crate) unsafe fn shop_item_price(base: usize, item_record: usize, mode: i32) -> Option<i64> {
    if !matches!(mode, 0 | 1)
        || !is_readable_range(item_record, ITEM_INSTANCE_RECORD_SIZE)
        || item_instance_master_record(base, item_record).is_none()
    {
        return None;
    }
    let function_address = base.checked_add(ITEM_PRICE_OFFSET)?;
    if !is_readable_range(function_address, 1) {
        return None;
    }
    let price_function: ItemPriceFn = std::mem::transmute(function_address);
    let price = price_function(item_record, u8::from(mode == 1));
    (0..=9_999_999_999_999i64).contains(&price).then_some(price)
}

pub(crate) fn format_shop_item_speech(snapshot: &ShopSpeechSnapshot) -> String {
    let summary = format!(
        "{}, {} of {}, {} HL",
        snapshot.label,
        snapshot.selected + 1,
        snapshot.count,
        snapshot.price
    );
    if snapshot.description.is_empty() {
        summary
    } else {
        format!("{}. {}", summary, snapshot.description)
    }
}

pub(crate) unsafe fn menu_control_identity(control: usize) -> usize {
    let Some(identity) = read_usize(control) else {
        return 0;
    };
    if identity >= 0x10000 && is_readable_range(identity, std::mem::size_of::<usize>()) {
        identity
    } else {
        0
    }
}

pub(crate) fn drain_menu_control_accesses() -> Vec<MenuControlAccess> {
    let Ok(mut accesses) = menu_control_access_cache().try_lock() else {
        return Vec::new();
    };
    std::mem::take(&mut *accesses)
}

pub(crate) fn drain_menu_row_group_accesses() -> Vec<MenuRowGroupAccess> {
    let Ok(mut accesses) = menu_row_group_access_cache().try_lock() else {
        return Vec::new();
    };
    std::mem::take(&mut *accesses)
}

pub(crate) fn menu_control_frame_is_recent(frame: u64, event_frame: u64, grace: u64) -> bool {
    event_frame != 0 && frame >= event_frame && frame.saturating_sub(event_frame) <= grace
}

pub(crate) fn menu_selection_changed(previous: i32, current: i32) -> bool {
    previous != i32::MIN && previous != current
}

pub(crate) fn menu_control_layout_name(layout: MenuControlLayout) -> &'static str {
    match layout {
        MenuControlLayout::Unknown => "unknown",
        MenuControlLayout::Captured => "captured",
        MenuControlLayout::Standard => "standard",
        MenuControlLayout::Compact => "compact",
        MenuControlLayout::Wide => "wide",
        MenuControlLayout::Custom => "custom",
    }
}

pub(crate) fn menu_control_access_source_name(source: MenuControlAccessSource) -> &'static str {
    match source {
        MenuControlAccessSource::Setter => "setter",
        MenuControlAccessSource::Update => "update",
        MenuControlAccessSource::SelectedCompactRow => "selected_compact_row",
        MenuControlAccessSource::SelectedWideRow => "selected_wide_row",
    }
}

pub(crate) unsafe fn selected_row_access_label(
    source: MenuControlAccessSource,
    row: usize,
) -> Option<(MenuControlLayout, String)> {
    match source {
        MenuControlAccessSource::SelectedCompactRow => {
            compact_menu_row_label(row).map(|label| (MenuControlLayout::Compact, label))
        }
        MenuControlAccessSource::SelectedWideRow => {
            wide_menu_row_label(row).map(|label| (MenuControlLayout::Wide, label))
        }
        MenuControlAccessSource::Setter | MenuControlAccessSource::Update => None,
    }
}

pub(crate) fn menu_speech_candidate_is_preferred(
    candidate: &MenuSpeechCandidate,
    current: Option<&MenuSpeechCandidate>,
) -> bool {
    let Some(current) = current else {
        return true;
    };
    (
        candidate.priority,
        candidate.access_call,
        candidate.generation,
        candidate.control,
    ) > (
        current.priority,
        current.access_call,
        current.generation,
        current.control,
    )
}

pub(crate) unsafe fn hospital_treatment_detail_for_candidate(
    candidate: &MenuSpeechCandidate,
) -> Option<String> {
    let base = module_base().ok()?;
    let selection = hospital_treatment_selection(base)?;
    if candidate.control != selection.control
        || candidate.selected != selection.selected
        || candidate.count != selection.count
    {
        return None;
    }
    Some(format_hospital_treatment_detail(&hospital_treatment_quote(
        base, &selection,
    )?))
}

pub(crate) fn menu_item_labels_match(candidate_label: &str, item_label: &str) -> bool {
    candidate_label
        .trim()
        .eq_ignore_ascii_case(item_label.trim())
}

pub(crate) unsafe fn menu_item_description_for_candidate(
    candidate: &MenuSpeechCandidate,
) -> Option<String> {
    if !candidate.compact {
        return None;
    }
    let base = module_base().ok()?;
    let filtered_selection = shop_list_selection(base, candidate.control);
    let (item_master, item_label) = if let Some(selection) = filtered_selection {
        if selection.count != candidate.count || selection.selected != candidate.selected {
            return None;
        }
        let (item_label, item_master) =
            item_instance_menu_label(base, selection.item_record, false)?;
        (item_master, item_label)
    } else {
        let count = read_i32(candidate.control.checked_add(0x0C)?)?;
        let selected = read_i32(candidate.control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
        if count != candidate.count || selected != candidate.selected {
            return None;
        }
        let (_, item_master, item_label) = compact_control_selected_item(base, candidate.control)?;
        (item_master, item_label)
    };
    if !menu_item_labels_match(&candidate.label, &item_label) {
        return None;
    }
    item_master_localized_description(base, item_master)
}

pub(crate) unsafe fn facility_common_help_snapshot() -> (usize, Option<String>) {
    let Ok(base) = module_base() else {
        return (0, None);
    };
    let Some(common_root) = read_usize(base.saturating_add(FACILITY_COMMON_ROOT_PTR_OFFSET)) else {
        return (0, None);
    };
    if common_root < 0x10000 {
        return (0, None);
    }
    let visible = read_u8(common_root.saturating_add(FACILITY_COMMON_HELP_VISIBLE_OFFSET))
        .is_some_and(|value| value != 0);
    let text = if visible {
        read_utf8_c_string(
            common_root.saturating_add(FACILITY_COMMON_HELP_OFFSET),
            FACILITY_COMMON_HELP_CAPACITY,
        )
        .and_then(|text| normalize_record_panel_text(&text))
    } else {
        None
    };
    (common_root, text)
}

pub(crate) unsafe fn facility_common_help_text() -> Option<String> {
    facility_common_help_snapshot().1
}

pub(crate) unsafe fn poll_facility_common_help_observation(frame: u64) {
    let (common_root, text) = facility_common_help_snapshot();
    let Ok(mut observation) = facility_common_help_observation().lock() else {
        return;
    };
    if observation.common_root == common_root && observation.text == text {
        return;
    }
    observation.common_root = common_root;
    observation.text = text;
    observation.last_change_frame = frame;
}

pub(crate) fn generic_facility_help_is_owned(
    facility_kind: usize,
    context_start_frame: u64,
    help_change_frame: u64,
    frame: u64,
    input_frame: u64,
    common_list_matches: bool,
    battle_active: bool,
    other_ui_owner_active: bool,
) -> bool {
    if facility_kind == FACILITY_NONE
        || context_start_frame == 0
        || help_change_frame < context_start_frame
        || battle_active
        || other_ui_owner_active
    {
        return false;
    }
    if common_list_matches {
        return true;
    }
    input_frame != 0
        && help_change_frame <= frame
        && frame.saturating_sub(help_change_frame) <= MENU_CONTROL_ACCESS_GRACE_FRAMES
        && help_change_frame.abs_diff(input_frame) <= MENU_CONTROL_ACCESS_GRACE_FRAMES
}

pub(crate) unsafe fn facility_common_list_owns_candidate(
    common_root: usize,
    candidate: &MenuSpeechCandidate,
) -> bool {
    if common_root.checked_add(FACILITY_COMMON_LIST_OFFSET) != Some(candidate.control) {
        return false;
    }
    let count = read_i32(candidate.control.saturating_add(0x0C));
    let selected = read_i32(candidate.control.saturating_add(MENU_SELECTED_FIELD_OFFSET));
    if count != Some(candidate.count) || selected != Some(candidate.selected) {
        return false;
    }
    let label_count = read_i32(common_root.saturating_add(FACILITY_COMMON_LABEL_COUNT_OFFSET));
    if label_count != Some(candidate.count) || candidate.selected < 0 {
        return false;
    }
    let label_address = common_root
        .saturating_add(FACILITY_COMMON_LABELS_OFFSET)
        .saturating_add(candidate.selected as usize * FACILITY_COMMON_LABEL_STRIDE);
    let Some(label) = read_utf8_c_string(label_address, FACILITY_COMMON_LABEL_STRIDE) else {
        return false;
    };
    menu_item_labels_match(&candidate.label, &label)
}

pub(crate) unsafe fn generic_facility_common_help_text(
    frame: u64,
    candidate: &MenuSpeechCandidate,
) -> Option<String> {
    let facility_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    let context_start_frame = FACILITY_UI_CONTEXT_START_FRAME.load(Ordering::SeqCst);
    let base = module_base().ok()?;
    let battle_active = active_battle_manager(base).is_some();
    let other_ui_owner_active = live_hub_query_ui_owner(frame).is_some();
    let (common_root, text) = facility_common_help_snapshot();
    let text = text?;
    let observation = facility_common_help_observation().lock().ok()?.clone();
    if observation.common_root != common_root || observation.text.as_deref() != Some(text.as_str())
    {
        return None;
    }
    let common_list_matches = facility_common_list_owns_candidate(common_root, candidate);
    generic_facility_help_is_owned(
        facility_kind,
        context_start_frame,
        observation.last_change_frame,
        frame,
        candidate.input_frame,
        common_list_matches,
        battle_active,
        other_ui_owner_active,
    )
    .then_some(text)
}

pub(crate) fn menu_detail_is_distinct(label: &str, detail: &str) -> bool {
    !detail.trim().eq_ignore_ascii_case(label.trim())
}

pub(crate) fn menu_detail_should_be_appended(
    previous: Option<&MenuDetailAnnouncement>,
    control: usize,
    detail: &str,
) -> bool {
    match previous {
        Some(previous) => previous.control != control || previous.detail != detail,
        None => true,
    }
}

/// Explanation menus start each row with a bullet, and one of them draws the z
/// in "Citizen" with another symbol.
pub(crate) fn spoken_menu_label(label: &str) -> String {
    label
        .trim_start_matches('\u{30FB}')
        .replace("Citi}en", "Citizen")
}

pub(crate) fn format_generic_menu_speech(
    label: &str,
    selected: i32,
    count: i32,
    detail: Option<&str>,
) -> String {
    let summary = format!(
        "{}, {} of {}",
        spoken_menu_label(label),
        selected + 1,
        count
    );
    match detail {
        Some(detail) => format!("{}. {}", summary, detail),
        None => summary,
    }
}

pub(crate) unsafe fn poll_menu_registry(frame: u64, suppress_speech: bool) {
    let accesses = drain_menu_control_accesses();
    let row_group_accesses = drain_menu_row_group_accesses();
    let interaction_frame = MENU_CONTROL_INTERACTION_FRAME.load(Ordering::SeqCst);
    let navigation_frame = MENU_CONTROL_NAVIGATION_FRAME.load(Ordering::SeqCst);
    let mut generation = MENU_CONTROL_INTERACTION_GENERATION.load(Ordering::SeqCst);
    let interaction_recent =
        menu_control_frame_is_recent(frame, interaction_frame, MENU_CONTROL_INPUT_GRACE_FRAMES);
    let navigation_recent =
        menu_control_frame_is_recent(frame, navigation_frame, MENU_CONTROL_INPUT_GRACE_FRAMES);

    let unsampled_controls = if interaction_recent {
        HashSet::new()
    } else {
        menu_registry()
            .lock()
            .map(|menus| {
                accesses
                    .iter()
                    .filter_map(|access| {
                        menus
                            .iter()
                            .find(|cache| cache.menu == access.control)
                            .filter(|cache| {
                                menu_selection_changed(cache.last_selected, access.selected)
                            })
                            .map(|_| access.control)
                    })
                    .collect::<HashSet<_>>()
            })
            .unwrap_or_default()
    };
    let unsampled_row_groups = if interaction_recent {
        HashSet::new()
    } else {
        menu_row_group_cache()
            .lock()
            .map(|groups| {
                row_group_accesses
                    .iter()
                    .filter_map(|access| {
                        groups
                            .iter()
                            .find(|cache| cache.group == access.group)
                            .filter(|cache| {
                                menu_selection_changed(cache.last_selected, access.selected)
                            })
                            .map(|_| access.group)
                    })
                    .collect::<HashSet<_>>()
            })
            .unwrap_or_default()
    };
    let recovered_navigation = !unsampled_controls.is_empty() || !unsampled_row_groups.is_empty();
    let game_base = module_base().ok();
    let opened_list = game_base.and_then(|base| {
        opened_list_candidate(base, frame, &accesses, interaction_frame, generation)
    });
    if !interaction_recent && !recovered_navigation {
        if let Some(candidate) = opened_list {
            speak_menu_candidate(frame, game_base, candidate, suppress_speech);
        }
        return;
    }
    if recovered_navigation {
        generation = MENU_CONTROL_INTERACTION_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        log_line(&format!(
            "menu_navigation_recovered frame={} generation={} controls={} row_groups={} reason=hook_selection_change",
            frame,
            generation,
            unsampled_controls.len(),
            unsampled_row_groups.len()
        ));
    }

    let mut lines = Vec::new();
    let mut best_candidate: Option<MenuSpeechCandidate> = None;
    if let Ok(mut groups) = menu_row_group_cache().lock() {
        for access in row_group_accesses {
            if !menu_control_frame_is_recent(frame, access.frame, MENU_CONTROL_ACCESS_GRACE_FRAMES)
                || !is_useful_menu_label(&access.label)
            {
                continue;
            }
            let position = if let Some(position) =
                groups.iter().position(|cache| cache.group == access.group)
            {
                position
            } else {
                if groups.len() >= MAX_TRACKED_MENU_ROW_GROUPS {
                    if let Some(oldest) = groups
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, cache)| cache.last_seen_frame)
                        .map(|(index, _)| index)
                    {
                        groups.remove(oldest);
                    }
                }
                groups.push(MenuRowGroupCache {
                    group: access.group,
                    last_selected: i32::MIN,
                    last_announced_selected: i32::MIN,
                    last_label: String::new(),
                    last_announced_label: String::new(),
                    last_seen_frame: frame,
                });
                groups.len() - 1
            };

            let cache = &mut groups[position];
            let previous_selected = cache.last_selected;
            let first_observation = previous_selected == i32::MIN;
            let selection_changed = menu_selection_changed(previous_selected, access.selected);
            let recovered_group_navigation = unsampled_row_groups.contains(&access.group);
            let content_changed = cache.last_label != access.label;
            let pending_announcement = cache.last_announced_selected != access.selected
                || cache.last_announced_label != access.label;
            let priority = if selection_changed && (navigation_recent || recovered_group_navigation)
            {
                Some(6)
            } else if pending_announcement
                && (first_observation || content_changed)
                && interaction_recent
            {
                Some(5)
            } else {
                None
            };

            if pending_announcement {
                if let Some(priority) = priority {
                    let candidate = MenuSpeechCandidate {
                        control: access.group,
                        selected: access.selected,
                        count: access.count,
                        label: access.label.clone(),
                        compact: false,
                        priority,
                        access_call: access.call,
                        generation,
                        input_frame: if selection_changed
                            && (navigation_recent || recovered_group_navigation)
                        {
                            if recovered_group_navigation {
                                access.frame
                            } else {
                                navigation_frame
                            }
                        } else {
                            interaction_frame
                        },
                    };
                    lines.push(format!(
                        "menu_row_group_candidate frame={} generation={} group=0x{:X} old_selected={} selected={} count={} priority={} call={} label={:?}",
                        frame,
                        generation,
                        access.group,
                        previous_selected,
                        access.selected,
                        access.count,
                        priority,
                        access.call,
                        access.label
                    ));
                    if menu_speech_candidate_is_preferred(&candidate, best_candidate.as_ref()) {
                        best_candidate = Some(candidate);
                    }
                }
            }
            cache.last_selected = access.selected;
            cache.last_label = access.label.clone();
            cache.last_seen_frame = frame;
            // Consume every group observed for this input. A lower-priority
            // background group must not speak on a later frame.
            cache.last_announced_selected = access.selected;
            cache.last_announced_label = access.label;
        }
    }

    if let Ok(mut menus) = menu_registry().lock() {
        for access in accesses {
            if !menu_control_frame_is_recent(frame, access.frame, MENU_CONTROL_ACCESS_GRACE_FRAMES)
            {
                continue;
            }
            let identity = menu_control_identity(access.control);
            let position = if let Some(position) =
                menus.iter().position(|cache| cache.menu == access.control)
            {
                position
            } else {
                if menus.len() >= MAX_TRACKED_MENUS {
                    if let Some(oldest) = menus
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, cache)| cache.last_seen_frame)
                        .map(|(index, _)| index)
                    {
                        menus.remove(oldest);
                    }
                }
                menus.push(MenuCache::discovered(access.control, frame, identity));
                menus.len() - 1
            };
            let cache = &mut menus[position];
            if cache.identity != 0 && identity != 0 && cache.identity != identity {
                lines.push(format!(
                    "menu_control_reuse frame={} control=0x{:X} old_identity=0x{:X} new_identity=0x{:X}",
                    frame, access.control, cache.identity, identity
                ));
                cache.reset_for_identity(identity, frame);
            } else if cache.identity == 0 {
                cache.identity = identity;
            }
            cache.discovered_by_access_hook = true;
            cache.last_seen_frame = frame;
            cache.last_access_frame = access.frame;
            cache.last_access_call = access.call;
            cache.last_access_generation = access.generation;
            cache.last_access_row = access.row;
            cache.last_access_source = access.source;
            if access.selected < -1 {
                cache.last_selected = i32::MIN;
            }
        }

        for cache in menus.iter_mut() {
            let access_recent = menu_control_frame_is_recent(
                frame,
                cache.last_access_frame,
                MENU_CONTROL_ACCESS_GRACE_FRAMES,
            );
            let passive_navigation = cache.captured_by_add && navigation_recent;
            if !access_recent && !passive_navigation {
                continue;
            }
            if !is_readable_range(cache.menu, MENU_SELECTED_FIELD_OFFSET + 8) {
                continue;
            }

            let identity = menu_control_identity(cache.menu);
            if cache.identity != 0 && identity != 0 && cache.identity != identity {
                lines.push(format!(
                    "menu_control_reuse frame={} control=0x{:X} old_identity=0x{:X} new_identity=0x{:X}",
                    frame, cache.menu, cache.identity, identity
                ));
                cache.reset_for_identity(identity, frame);
                continue;
            }
            let count = read_i32(cache.menu.saturating_add(0x0C)).unwrap_or(-1);
            let selected =
                read_i32(cache.menu.saturating_add(MENU_SELECTED_FIELD_OFFSET)).unwrap_or(-1);
            cache.last_seen_frame = frame;

            if is_active_shop_item_control(cache.menu)
                || is_active_skill_shop_enhancement_control(cache.menu)
                || innocent_shop_owns_control(cache.menu)
            {
                cache.last_selected = selected;
                cache.last_announced_selected = selected;
                cache.last_row_refresh_generation = generation;
                continue;
            }

            let filtered_item_selection =
                game_base.and_then(|base| shop_list_selection(base, cache.menu));
            if let (Some(base), Some(selection)) = (game_base, filtered_item_selection.as_ref()) {
                observe_battle_item_focus(frame, base, cache.menu, selection);
            }
            let visible_count = filtered_item_selection
                .as_ref()
                .map(|selection| selection.count)
                .unwrap_or(count);

            let invalid_selection = if filtered_item_selection.is_some() {
                false
            } else {
                count <= 0
                    || (count > 128 && !is_long_record_list(game_base, cache.menu, selected, count))
                    || selected < 0
                    || selected >= count
            };
            if invalid_selection {
                if access_recent
                    && (cache.last_layout_log_count != count
                        || frame.saturating_sub(cache.last_layout_log_frame)
                            >= MENU_CONTROL_RECLASSIFY_FRAMES)
                {
                    lines.push(format!(
                        "menu_control_classify frame={} generation={} control=0x{:X} identity=0x{:X} count={} selected={} source={} row=0x{:X} layout=unknown reason=invalid_count_or_selection",
                        frame,
                        generation,
                        cache.menu,
                        cache.identity,
                        count,
                        selected,
                        menu_control_access_source_name(cache.last_access_source),
                        cache.last_access_row
                    ));
                    cache.last_layout_log_frame = frame;
                    cache.last_layout_log_count = count;
                }
                cache.last_selected = selected;
                continue;
            }

            let mut content_changed = false;
            let mut selected_access_label = if access_recent {
                game_base.and_then(|base| {
                    save_slot_menu_selected_label(base, cache.menu, selected, count)
                })
            } else {
                None
            };
            if let Some(label) = selected_access_label.as_ref() {
                let previous_items = cache.items.clone();
                cache.items.clear();
                cache.items.push(MenuItem {
                    index: selected as u32,
                    label: label.clone(),
                    flags: 0,
                });
                cache.layout = MenuControlLayout::Custom;
                content_changed = cache.items != previous_items;
                cache.last_row_refresh_generation = generation;
            } else if access_recent && cache.last_row_refresh_generation != generation {
                match read_standard_menu_items(cache.menu, count) {
                    Ok(items) => {
                        let previous_items = cache.items.clone();
                        cache.items = items;
                        cache.layout = MenuControlLayout::Standard;
                        ensure_title_exit_item(cache);
                        ensure_known_anonymous_menu_labels(cache);
                        content_changed = cache.items != previous_items;
                    }
                    Err(_) => {
                        let mut selected_row_resolved = false;
                        if let Some((layout, label)) = selected_row_access_label(
                            cache.last_access_source,
                            cache.last_access_row,
                        )
                        .or_else(|| {
                            game_base.and_then(|base| {
                                record_row_access_label(base, cache.menu, selected)
                            })
                        }) {
                            let previous_items = cache.items.clone();
                            if let Some(item) = cache
                                .items
                                .iter_mut()
                                .find(|item| item.index == selected as u32)
                            {
                                item.label.clear();
                                item.label.push_str(&label);
                                item.flags = 0;
                            } else if cache.items.len() < MAX_TRACKED_ITEMS_PER_MENU {
                                cache.items.push(MenuItem {
                                    index: selected as u32,
                                    label: label.clone(),
                                    flags: 0,
                                });
                                cache.items.sort_by_key(|item| item.index);
                            }
                            cache.layout = layout;
                            content_changed = cache.items != previous_items;
                            selected_access_label = Some(label);
                            selected_row_resolved = true;
                        }
                        if !selected_row_resolved
                            && cache.captured_by_add
                            && cache
                                .items
                                .iter()
                                .any(|item| is_useful_menu_label(&item.label))
                        {
                            cache.layout = MenuControlLayout::Captured;
                        } else if !selected_row_resolved {
                            cache.layout = MenuControlLayout::Custom;
                        }
                    }
                }
                cache.last_row_refresh_generation = generation;
            }

            if selected_access_label.is_none()
                && access_recent
                && menu_selection_changed(cache.last_selected, selected)
            {
                if let Some((layout, label)) =
                    game_base.and_then(|base| record_row_access_label(base, cache.menu, selected))
                {
                    cache.layout = layout;
                    selected_access_label = Some(label);
                }
            }

            let previous_selected = cache.last_selected;
            let first_observation = previous_selected == i32::MIN;
            let selection_changed = menu_selection_changed(previous_selected, selected);
            let recovered_control_navigation = unsampled_controls.contains(&cache.menu);
            let pending_announcement = cache.last_announced_selected != selected || content_changed;
            let label = selected_access_label.or_else(|| {
                label_for_index(cache, selected as u32)
                    .filter(|label| is_useful_menu_label(label))
                    .map(str::to_string)
            });
            let candidate_priority = if access_recent
                && selection_changed
                && (navigation_recent || recovered_control_navigation)
            {
                Some(4)
            } else if access_recent
                && pending_announcement
                && (first_observation || content_changed)
                && interaction_recent
            {
                Some(3)
            } else if passive_navigation && selection_changed {
                Some(2)
            } else {
                None
            };

            if pending_announcement {
                if let (Some(priority), Some(label)) = (candidate_priority, label) {
                    let input_frame = if selection_changed
                        && (navigation_recent || recovered_control_navigation)
                    {
                        if recovered_control_navigation {
                            cache.last_access_frame
                        } else {
                            navigation_frame
                        }
                    } else {
                        interaction_frame
                    };
                    let candidate = MenuSpeechCandidate {
                        control: cache.menu,
                        selected,
                        count: visible_count,
                        label,
                        compact: cache.layout == MenuControlLayout::Compact,
                        priority,
                        access_call: if access_recent {
                            cache.last_access_call
                        } else {
                            0
                        },
                        generation,
                        input_frame,
                    };
                    lines.push(format!(
                        "menu_control_candidate frame={} generation={} control=0x{:X} layout={} source={} row=0x{:X} old_selected={} selected={} raw_count={} visible_count={} priority={} call={} label={:?}",
                        frame,
                        generation,
                        cache.menu,
                        menu_control_layout_name(cache.layout),
                        menu_control_access_source_name(cache.last_access_source),
                        cache.last_access_row,
                        previous_selected,
                        selected,
                        count,
                        visible_count,
                        priority,
                        candidate.access_call,
                        candidate.label
                    ));
                    if menu_speech_candidate_is_preferred(&candidate, best_candidate.as_ref()) {
                        best_candidate = Some(candidate);
                    }
                }
            }
            cache.last_selected = selected;
            if access_recent || passive_navigation {
                // Consume all controls observed for this input. Only the best
                // one may speak, so a background list cannot trail behind it.
                cache.last_announced_selected = selected;
            }
        }
    }

    for line in lines {
        log_line(&line);
    }
    if let Some(candidate) = best_candidate.or(opened_list) {
        speak_menu_candidate(frame, game_base, candidate, suppress_speech);
    }
}

unsafe fn speak_menu_candidate(
    frame: u64,
    game_base: Option<usize>,
    candidate: MenuSpeechCandidate,
    suppress_speech: bool,
) {
    if let Ok(mut lists) = OPENED_LISTS.lock() {
        lists.mark_read(candidate.control);
    }
    if game_base.is_some_and(|base| battle_deploy_owns_menu_control(base, candidate.control)) {
        log_line(&format!(
            "menu_control_suppress frame={} generation={} control=0x{:X} selected={} reason=battle_deploy_owner",
            frame, candidate.generation, candidate.control, candidate.selected
        ));
        return;
    }
    if assembly_screens_own_control(candidate.control)
        || game_base.is_some_and(|base| {
            equipment_list_owns_control(base, candidate.control)
                || interrogation_owns_menu(base, candidate.control, &candidate.label)
        })
    {
        return;
    }
    if suppress_speech {
        log_line(&format!(
            "menu_control_suppress frame={} generation={} control=0x{:X} selected={} reason=resource_query",
            frame, candidate.generation, candidate.control, candidate.selected
        ));
        return;
    }
    let last_speech_frame = ACCESSIBILITY_LAST_SPEECH_FRAME.load(Ordering::SeqCst);
    if candidate.input_frame != 0 && last_speech_frame >= candidate.input_frame {
        log_line(&format!(
            "menu_control_suppress frame={} generation={} control=0x{:X} selected={} last_speech_frame={} input_frame={} reason=other_adapter_spoke",
            frame,
            candidate.generation,
            candidate.control,
            candidate.selected,
            last_speech_frame,
            candidate.input_frame
        ));
        return;
    }

    let save_slot_candidate = module_base()
        .ok()
        .and_then(|base| save_slot_menu_kind_for_control(base, candidate.control))
        .is_some();
    let hospital_detail = if save_slot_candidate {
        None
    } else {
        hospital_treatment_detail_for_candidate(&candidate)
    };
    let record_detail = if save_slot_candidate || hospital_detail.is_some() {
        None
    } else {
        record_row_detail_for_candidate(&candidate)
            .or_else(|| skill_shop_character_mana_for_candidate(&candidate))
    };
    let item_detail = if save_slot_candidate || hospital_detail.is_some() {
        None
    } else {
        menu_item_description_for_candidate(&candidate)
    };
    let dynamic_detail =
        hospital_detail.is_some() || record_detail.is_some() || item_detail.is_some();
    let combined_item_detail = match (record_detail, item_detail) {
        (Some(record), Some(item)) => Some(format!("{} {}", record, item)),
        (Some(record), None) => Some(record),
        (None, Some(item)) => Some(item),
        (None, None) => None,
    };
    let detail = if save_slot_candidate {
        None
    } else {
        hospital_detail.or(combined_item_detail).or_else(|| {
            generic_facility_common_help_text(frame, &candidate)
                .filter(|detail| menu_detail_is_distinct(&candidate.label, detail))
        })
    };
    let append_detail = detail.as_ref().is_some_and(|detail| {
        dynamic_detail
            || menu_detail_last_announced()
                .lock()
                .map(|previous| {
                    menu_detail_should_be_appended(previous.as_ref(), candidate.control, detail)
                })
                .unwrap_or(false)
    });
    let spoken_detail = append_detail.then_some(detail.as_deref()).flatten();
    let message = format_generic_menu_speech(
        &candidate.label,
        candidate.selected,
        candidate.count,
        spoken_detail,
    );
    let spoken = speak(&message, true);
    if let Ok(mut previous) = menu_detail_last_announced().lock() {
        *previous = detail.map(|detail| MenuDetailAnnouncement {
            control: candidate.control,
            detail,
        });
    }
    log_line(&format!(
        "menu_control_speak frame={} generation={} control=0x{:X} selected={} detail_appended={} dynamic_detail={} text={:?} returned={}",
        frame,
        candidate.generation,
        candidate.control,
        candidate.selected,
        append_detail,
        dynamic_detail,
        message,
        spoken
    ));
}

pub(crate) fn is_title_menu_cache(cache: &MenuCache) -> bool {
    cache
        .items
        .iter()
        .any(|item| item.index == 0 && item.label == "Start")
        && cache
            .items
            .iter()
            .any(|item| item.index == 1 && item.label == "Continue")
        && cache
            .items
            .iter()
            .any(|item| item.index == 2 && item.label == "Settings")
}

pub(crate) fn town_destination_catalog() -> &'static [TownDestination] {
    &game_database().town_destinations
}

pub(crate) fn hub_destination_accessible_name(destination: &TownDestination) -> &str {
    match (destination.shop_type, destination.character_id) {
        (402, 190) => "Yellow Prinny",
        (2_100_000, 3101) => "Gen-chan",
        (2_110_000, 3102) => "Resident Prinny 1",
        (2_110_025, 3103) => "Resident Prinny 2",
        (2_110_050, 3104) => "Resident Prinny 3",
        (2_110_075, 3105) => "Resident Prinny 4",
        (2_110_100, 3106) => "Resident Prinny 5",
        (2_110_125, 3107) => "Resident Prinny 6",
        (2_110_150, 3108) => "Resident Maid 1",
        (2_110_175, 3109) => "Resident Maid 2",
        (2_110_200, 10) => "Killia",
        (2_110_250, 40) => "Seraphina",
        (2_110_300, 50) => "Red Magnus",
        (2_110_350, 60) => "Christo",
        (2_110_400, 70) => "Usalia",
        (2_110_450, 100) => "Zeroken",
        (2_110_500, 180) => "Liezerota",
        (2_110_550, 240) => "Asagi",
        (2_110_600, 140) => "Majorita",
        (2_110_650, 160) => "Void Dark",
        (2_110_700, 120) => "Goldion",
        (2_023_000, 3030) => "Captain",
        (2_200_000, 3031) => "Knowledgeable Lady",
        _ => destination.name_en.as_str(),
    }
}
