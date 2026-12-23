//! Hook installation.

use super::*;

pub(crate) const HOSPITAL_UI_BUILD_OFFSET: usize = 0x77_71B0;

pub(crate) const HOSPITAL_UI_BUILD_PATCH_LEN: usize = 15;

pub(crate) static HOSPITAL_UI_BUILD_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static HOSPITAL_UI_BUILD_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static HOSPITAL_UI_BUILD_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) unsafe fn verify_inline_hook_prefix(
    name: &str,
    target: *mut u8,
    expected: &[u8],
) -> Result<(), String> {
    for (index, expected_byte) in expected.iter().enumerate() {
        let actual = ptr::read(target.add(index));
        if actual != *expected_byte {
            return Err(format!(
                "{} prologue mismatch at +0x{:X}: expected 0x{:02X}, got 0x{:02X}",
                name, index, expected_byte, actual
            ));
        }
    }
    Ok(())
}

pub(crate) fn install_hospital_ui_build_hook() -> Result<(), String> {
    if HOSPITAL_UI_BUILD_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + HOSPITAL_UI_BUILD_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "hospital UI build",
            target,
            &[
                0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x6C, 0x24, 0x18, 0x48, 0x89, 0x74, 0x24,
                0x20,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_hospital_ui_build as *mut c_void,
            HOSPITAL_UI_BUILD_PATCH_LEN,
        )?;
        HOSPITAL_UI_BUILD_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        HOSPITAL_UI_BUILD_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "hospital UI build hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_hospital_ui_build(root: usize) {
    let call = HOSPITAL_UI_BUILD_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = HOSPITAL_UI_BUILD_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let previous_root = HOSPITAL_UI_ROOT.load(Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    set_facility_ui_context(FACILITY_HOSPITAL, root);
    if previous_root != root || previous_kind != FACILITY_HOSPITAL || call <= 3 {
        log_line(&format!(
            "hospital_ui_build captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) unsafe fn install_inline_abs_jmp_hook(
    target: *mut u8,
    detour: *mut c_void,
    patch_len: usize,
) -> Result<*mut c_void, String> {
    if patch_len < 14 {
        return Err("inline hook patch length too short".to_string());
    }
    game_build::verify_hook_target(module_base()?, target)?;

    let trampoline_size = patch_len + 14;
    let trampoline = VirtualAlloc(
        ptr::null_mut(),
        trampoline_size,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_EXECUTE_READWRITE,
    ) as *mut u8;
    if trampoline.is_null() {
        return Err("VirtualAlloc failed for trampoline".to_string());
    }

    ptr::copy_nonoverlapping(target, trampoline, patch_len);
    write_abs_jmp(
        trampoline.add(patch_len),
        target.add(patch_len) as *mut c_void,
    );
    FlushInstructionCache(
        GetCurrentProcess(),
        trampoline as *const c_void,
        trampoline_size,
    );

    let mut old_protect: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        patch_len,
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return Err("VirtualProtect enable-write failed for inline hook".to_string());
    }

    write_abs_jmp(target, detour);
    for i in 14..patch_len {
        ptr::write(target.add(i), 0x90u8);
    }
    FlushInstructionCache(GetCurrentProcess(), target as *const c_void, patch_len);

    let mut ignored: Dword = 0;
    if VirtualProtect(target as *mut c_void, patch_len, old_protect, &mut ignored) == 0 {
        return Err("VirtualProtect restore failed for inline hook".to_string());
    }

    Ok(trampoline as *mut c_void)
}

pub(crate) unsafe fn write_abs_jmp(address: *mut u8, destination: *mut c_void) {
    ptr::write(address, 0xFFu8);
    ptr::write(address.add(1), 0x25u8);
    ptr::write_unaligned(address.add(2) as *mut u32, 0);
    ptr::write_unaligned(address.add(6) as *mut usize, destination as usize);
}
