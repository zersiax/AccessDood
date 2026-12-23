//! Main and System menus.

use super::*;

pub(crate) const MAIN_MENU_HELP_OFFSET: usize = 0x257280;

pub(crate) const MAIN_MENU_HELP_PATCH_LEN: usize = 17;

pub(crate) const SYSTEM_MENU_BUILD_OFFSET: usize = 0x253C30;

pub(crate) const SYSTEM_MENU_BUILD_PATCH_LEN: usize = 15;

pub(crate) const SYSTEM_MENU_MAIN_MENU_STATE_OFFSET: usize = 0x14;

pub(crate) const SYSTEM_MENU_MAIN_MENU_ACTIVE_STATE: i32 = 5;

pub(crate) const SYSTEM_MENU_SELECTED_OFFSET: usize = 0xD4;

pub(crate) const MAIN_MENU_STATE_DISPATCH_OFFSET: usize = 0x25_85B0;

pub(crate) const MAIN_MENU_STATE_DISPATCH_PROLOGUE: [u8; MAIN_MENU_STATE_DISPATCH_PATCH_LEN] = [
    0x48, 0x89, 0x5C, 0x24, 0x10, 0x55, 0x48, 0x8D, 0xAC, 0x24, 0xD0, 0xFE, 0xFF, 0xFF,
];

pub(crate) type MainMenuStateDispatchFn = unsafe extern "system" fn(usize, u32);

pub(crate) type MainMenuHelpFn = unsafe extern "system" fn(usize) -> usize;

pub(crate) type SystemMenuBuildFn = unsafe extern "system" fn(usize) -> usize;

pub(crate) static MAIN_MENU_HELP_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MAIN_MENU_HELP_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static MAIN_MENU_LAST_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) static MAIN_MENU_STATE_DISPATCH_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static MAIN_MENU_STATE_DISPATCH_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SYSTEM_MENU_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static SYSTEM_MENU_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static SYSTEM_MENU_CONTEXT_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) static SYSTEM_MENU_LAST_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) fn install_main_menu_help_hook() -> Result<(), String> {
    if MAIN_MENU_HELP_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + MAIN_MENU_HELP_OFFSET) as *mut u8;
        let trampoline =
            install_main_menu_help_relocated_hook(target, hooked_main_menu_help as *mut c_void)?;
        MAIN_MENU_HELP_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MAIN_MENU_HELP_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "main menu help hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe fn install_main_menu_help_relocated_hook(
    target: *mut u8,
    detour: *mut c_void,
) -> Result<*mut c_void, String> {
    let expected_prefix = [0x4Cu8, 0x8B, 0xDC, 0x48, 0x81, 0xEC];
    for (index, byte) in expected_prefix.iter().enumerate() {
        if ptr::read(target.add(index)) != *byte {
            return Err(format!(
                "main-menu prologue mismatch at +0x{:X}: expected 0x{:02X}",
                index, byte
            ));
        }
    }
    if ptr::read(target.add(10)) != 0x48
        || ptr::read(target.add(11)) != 0x8B
        || ptr::read(target.add(12)) != 0x05
    {
        return Err("main-menu RIP-relative load pattern not found".to_string());
    }

    let trampoline_size = 10 + 10 + 14;
    let trampoline = VirtualAlloc(
        ptr::null_mut(),
        trampoline_size,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_EXECUTE_READWRITE,
    ) as *mut u8;
    if trampoline.is_null() {
        return Err("VirtualAlloc failed for main-menu trampoline".to_string());
    }

    ptr::copy_nonoverlapping(target, trampoline, 10);

    let disp = ptr::read_unaligned(target.add(13) as *const i32) as isize;
    let rip_after_mov = target.add(17) as isize;
    let absolute_source = rip_after_mov.wrapping_add(disp) as usize;
    ptr::write(trampoline.add(10), 0x48u8);
    ptr::write(trampoline.add(11), 0xA1u8);
    ptr::write_unaligned(trampoline.add(12) as *mut usize, absolute_source);
    write_abs_jmp(
        trampoline.add(20),
        target.add(MAIN_MENU_HELP_PATCH_LEN) as *mut c_void,
    );
    FlushInstructionCache(
        GetCurrentProcess(),
        trampoline as *const c_void,
        trampoline_size,
    );

    let mut old_protect: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        MAIN_MENU_HELP_PATCH_LEN,
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return Err("VirtualProtect enable-write failed for main-menu hook".to_string());
    }

    write_abs_jmp(target, detour);
    for i in 14..MAIN_MENU_HELP_PATCH_LEN {
        ptr::write(target.add(i), 0x90u8);
    }
    FlushInstructionCache(
        GetCurrentProcess(),
        target as *const c_void,
        MAIN_MENU_HELP_PATCH_LEN,
    );

    let mut ignored: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        MAIN_MENU_HELP_PATCH_LEN,
        old_protect,
        &mut ignored,
    ) == 0
    {
        return Err("VirtualProtect restore failed for main-menu hook".to_string());
    }

    log_line(&format!(
        "main-menu relocated trampoline absolute_source=0x{:X}",
        absolute_source
    ));
    Ok(trampoline as *mut c_void)
}

pub(crate) unsafe extern "system" fn hooked_main_menu_help(this: usize) -> usize {
    MAIN_MENU_PTR.store(this, Ordering::SeqCst);
    let original = MAIN_MENU_HELP_TRAMPOLINE.load(Ordering::SeqCst);
    let result = if original == 0 {
        0
    } else {
        let original_fn: MainMenuHelpFn = std::mem::transmute(original);
        original_fn(this)
    };

    let selected = if this >= 0x10000 {
        ptr::read_unaligned(this.saturating_add(0xBC) as *const i32)
    } else {
        -1
    };

    if selected >= 0 {
        MAIN_MENU_CURRENT_SELECTED.store(selected as usize, Ordering::SeqCst);
    }

    if let Some(label) = main_menu_label(selected) {
        let selected_usize = selected as usize;
        let previous = MAIN_MENU_LAST_SELECTED.swap(selected_usize, Ordering::SeqCst);
        if previous != selected_usize {
            let message = format!("{}, {} of 5", label, selected + 1);
            log_line(&format!(
                "main_menu_queue selected={} text={:?}",
                selected, message
            ));
            queue_main_menu_speech(message);
        }
    }

    result
}

pub(crate) fn install_main_menu_state_dispatch_hook() -> Result<(), String> {
    if MAIN_MENU_STATE_DISPATCH_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + MAIN_MENU_STATE_DISPATCH_OFFSET) as *mut u8;
        let actual = read_byte_block::<MAIN_MENU_STATE_DISPATCH_PATCH_LEN>(target as usize)
            .ok_or_else(|| "Main Menu ownership prologue is unreadable".to_string())?;
        if actual != MAIN_MENU_STATE_DISPATCH_PROLOGUE {
            return Err("Main Menu ownership prologue did not match".to_string());
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_main_menu_state_dispatch as *mut c_void,
            MAIN_MENU_STATE_DISPATCH_PATCH_LEN,
        )?;
        MAIN_MENU_STATE_DISPATCH_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        MAIN_MENU_STATE_DISPATCH_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Main Menu ownership hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_main_menu_state_dispatch(root: usize, phase: u32) {
    if root >= 0x10000 {
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        let state = ptr::read_unaligned(
            root.saturating_add(SYSTEM_MENU_MAIN_MENU_STATE_OFFSET) as *const i32
        );
        let previous_root = MAIN_MENU_STATE_DISPATCH_ROOT.swap(root, Ordering::SeqCst);
        let previous_state = MAIN_MENU_STATE_DISPATCH_STATE.swap(state, Ordering::SeqCst);
        MAIN_MENU_STATE_DISPATCH_LAST_FRAME.store(frame, Ordering::SeqCst);
        MAIN_MENU_PTR.store(root, Ordering::SeqCst);
        if previous_root != root || previous_state != state {
            log_line(&format!(
                "main_menu_owner_transition frame={} root=0x{:X} state={} phase={}",
                frame, root, state, phase
            ));
        }
    }

    let original = MAIN_MENU_STATE_DISPATCH_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: MainMenuStateDispatchFn = std::mem::transmute(original);
        original_fn(root, phase);
    }
}

pub(crate) fn main_menu_label(selected: i32) -> Option<&'static str> {
    match selected {
        0 => Some("Characters"),
        1 => Some("Items"),
        2 => Some("Help"),
        3 => Some("Settings"),
        4 => Some("Save Menu"),
        _ => None,
    }
}

pub(crate) fn system_menu_input_is_current(
    frame: u64,
    interaction_frame: u64,
    navigation_frame: u64,
) -> bool {
    interaction_frame == frame || navigation_frame == frame
}

pub(crate) fn system_menu_context_is_active(
    current_context: usize,
    captured_context: usize,
    main_menu_state: Option<i32>,
) -> bool {
    current_context == 4
        && captured_context == 4
        && main_menu_state == Some(SYSTEM_MENU_MAIN_MENU_ACTIVE_STATE)
}

pub(crate) fn reset_system_menu_selection() {
    SYSTEM_MENU_LAST_SELECTED.store(usize::MAX, Ordering::SeqCst);
}

pub(crate) unsafe fn update_system_menu_selection(frame: u64, menu: usize) {
    if menu < 0x10000 {
        return;
    }
    let Some(selected) = read_i32(menu.saturating_add(SYSTEM_MENU_SELECTED_OFFSET)) else {
        return;
    };
    let Some(label) = system_menu_label(selected) else {
        return;
    };
    let selected_usize = selected as usize;
    let previous = SYSTEM_MENU_LAST_SELECTED.swap(selected_usize, Ordering::SeqCst);
    if previous != selected_usize {
        let message = format!("{}, {} of 5", label, selected + 1);
        log_line(&format!(
            "system_menu_queue frame={} selected={} text={:?}",
            frame, selected, message
        ));
        queue_main_menu_speech(message);
    }
}

pub(crate) unsafe fn poll_system_menu(frame: u64) {
    if !system_menu_input_is_current(
        frame,
        MENU_CONTROL_INTERACTION_FRAME.load(Ordering::SeqCst),
        MENU_CONTROL_NAVIGATION_FRAME.load(Ordering::SeqCst),
    ) {
        return;
    }

    let main_menu = MAIN_MENU_PTR.load(Ordering::SeqCst);
    if main_menu < 0x10000 {
        return;
    }
    if !system_menu_context_is_active(
        MAIN_MENU_CURRENT_SELECTED.load(Ordering::SeqCst),
        SYSTEM_MENU_CONTEXT_SELECTED.load(Ordering::SeqCst),
        read_i32(main_menu.saturating_add(SYSTEM_MENU_MAIN_MENU_STATE_OFFSET)),
    ) {
        return;
    }
    update_system_menu_selection(frame, SYSTEM_MENU_PTR.load(Ordering::SeqCst));
}

pub(crate) fn install_system_menu_build_hook() -> Result<(), String> {
    if SYSTEM_MENU_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let base = module_base()?;
        let target = (base + SYSTEM_MENU_BUILD_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_system_menu_build as *mut c_void,
            SYSTEM_MENU_BUILD_PATCH_LEN,
        )?;
        SYSTEM_MENU_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        SYSTEM_MENU_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "system menu build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }

    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_system_menu_build(this: usize) -> usize {
    let original = SYSTEM_MENU_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    let result = if original == 0 {
        0
    } else {
        let original_fn: SystemMenuBuildFn = std::mem::transmute(original);
        original_fn(this)
    };

    let context = MAIN_MENU_CURRENT_SELECTED.load(Ordering::SeqCst);
    let previous_context = SYSTEM_MENU_CONTEXT_SELECTED.swap(context, Ordering::SeqCst);

    let previous = SYSTEM_MENU_PTR.swap(this, Ordering::SeqCst);
    if previous != this || previous_context != context {
        reset_system_menu_selection();
    }

    if context == 4 {
        update_system_menu_selection(PRESENT_FRAMES.load(Ordering::Relaxed), this);
    }

    result
}

pub(crate) fn system_menu_label(selected: i32) -> Option<&'static str> {
    match selected {
        0 => Some("Save"),
        1 => Some("Load"),
        2 => Some("Delete"),
        3 => Some("Return to Title"),
        4 => Some("Quit"),
        _ => None,
    }
}
