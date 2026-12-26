//! Guarded reads of game data.

use super::*;

pub(crate) unsafe fn read_byte_block<const N: usize>(address: usize) -> Option<[u8; N]> {
    if !is_readable_range(address, N) {
        return None;
    }
    let mut result = [0u8; N];
    ptr::copy_nonoverlapping(address as *const u8, result.as_mut_ptr(), N);
    Some(result)
}

pub(crate) fn battle_world_to_tile(value: f32, tile_size: f32) -> i32 {
    if !value.is_finite() || !tile_size.is_finite() || tile_size.abs() < 0.001 {
        i32::MIN
    } else {
        (value / tile_size) as i32
    }
}

pub(crate) unsafe fn build_battle_manager_grid_probe(root: usize) -> BattleGridProbe {
    let pointer = root.saturating_add(BATTLE_MANAGER_GRID_OFFSET);
    let cell_count = BATTLE_GRID_SIDE * BATTLE_GRID_SIDE;
    let byte_count = cell_count * std::mem::size_of::<i16>();
    if root < 0x10000 || !is_readable_range(pointer, byte_count) {
        return BattleGridProbe {
            pointer: 0,
            hash: 0,
            histogram: Vec::new(),
            samples: Vec::new(),
        };
    }

    let cells = std::slice::from_raw_parts(pointer as *const i16, cell_count);
    let mut hash = 0xcbf29ce484222325u64;
    let mut counts = HashMap::<i32, usize>::new();
    for value in cells {
        let value = *value as i32;
        hash ^= value as u16 as u64;
        hash = hash.wrapping_mul(0x100000001b3);
        *counts.entry(value).or_insert(0) += 1;
    }
    let mut histogram = counts.into_iter().collect::<Vec<_>>();
    histogram.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let dominant = histogram.first().map(|entry| entry.0).unwrap_or(0);
    histogram.truncate(24);

    let mut samples = Vec::new();
    for (index, value) in cells.iter().enumerate() {
        let value = *value as i32;
        if value == dominant {
            continue;
        }
        samples.push((
            (index / BATTLE_GRID_SIDE) as i16,
            (index % BATTLE_GRID_SIDE) as i16,
            value,
        ));
        if samples.len() >= 48 {
            break;
        }
    }

    BattleGridProbe {
        pointer,
        hash,
        histogram,
        samples,
    }
}

pub(crate) unsafe fn build_battle_tile_flags_grid_probe(base: usize) -> BattleGridProbe {
    let pointer = base.saturating_add(BATTLE_TILE_FLAGS_OFFSET);
    let cell_count = BATTLE_GRID_SIDE * BATTLE_GRID_SIDE;
    if !is_readable_range(pointer, cell_count) {
        return BattleGridProbe {
            pointer: 0,
            hash: 0,
            histogram: Vec::new(),
            samples: Vec::new(),
        };
    }

    let cells = std::slice::from_raw_parts(pointer as *const u8, cell_count);
    let mut hash = 0xcbf29ce484222325u64;
    let mut counts = HashMap::<i32, usize>::new();
    for value in cells {
        let value = *value as i32;
        hash ^= value as u64;
        hash = hash.wrapping_mul(0x100000001b3);
        *counts.entry(value).or_insert(0) += 1;
    }
    let mut histogram = counts.into_iter().collect::<Vec<_>>();
    histogram.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let dominant = histogram.first().map(|entry| entry.0).unwrap_or(0);
    histogram.truncate(24);

    let mut samples = Vec::new();
    for (index, value) in cells.iter().enumerate() {
        let value = *value as i32;
        if value == dominant {
            continue;
        }
        samples.push((
            (index / BATTLE_GRID_SIDE) as i16,
            (index % BATTLE_GRID_SIDE) as i16,
            value,
        ));
        if samples.len() >= 512 {
            break;
        }
    }

    BattleGridProbe {
        pointer,
        hash,
        histogram,
        samples,
    }
}

pub(crate) unsafe fn read_usize(address: usize) -> Option<usize> {
    if !is_readable_range(address, std::mem::size_of::<usize>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const usize))
}

pub(crate) unsafe fn read_i32(address: usize) -> Option<i32> {
    if !is_readable_range(address, std::mem::size_of::<i32>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const i32))
}

pub(crate) unsafe fn read_u8(address: usize) -> Option<u8> {
    if !is_readable_range(address, std::mem::size_of::<u8>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const u8))
}

pub(crate) unsafe fn read_i16(address: usize) -> Option<i16> {
    if !is_readable_range(address, std::mem::size_of::<i16>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const i16))
}

pub(crate) unsafe fn read_u32(address: usize) -> Option<u32> {
    if !is_readable_range(address, std::mem::size_of::<u32>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const u32))
}

pub(crate) unsafe fn read_u64(address: usize) -> Option<u64> {
    if !is_readable_range(address, std::mem::size_of::<u64>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const u64))
}

pub(crate) unsafe fn read_i64(address: usize) -> Option<i64> {
    if !is_readable_range(address, std::mem::size_of::<i64>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const i64))
}

const PAGE_SIZE: usize = 0x1000;

/// One page as Windows reports it: its address and a set of flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WorkingSetPage {
    address: usize,
    flags: usize,
}

/// Whether every page of the range is in memory and readable. `false` only
/// means that this quick check cannot tell.
///
/// `VirtualQuery` walks to the end of the memory block to find its size, which
/// takes milliseconds in a large block that is in use. This looks at the
/// wanted pages only.
pub(crate) unsafe fn is_resident_range(address: usize, len: usize) -> bool {
    const MAX_PAGES: usize = 256;
    let Some(last) = address.checked_add(len.saturating_sub(1)) else {
        return false;
    };
    let first_page = address / PAGE_SIZE;
    let count = last / PAGE_SIZE - first_page + 1;
    if count > MAX_PAGES {
        return false;
    }
    let mut pages = [WorkingSetPage {
        address: 0,
        flags: 0,
    }; MAX_PAGES];
    let pages = &mut pages[..count];
    for (index, page) in pages.iter_mut().enumerate() {
        page.address = (first_page + index) * PAGE_SIZE;
    }
    K32QueryWorkingSetEx(
        GetCurrentProcess(),
        pages.as_mut_ptr(),
        std::mem::size_of_val(pages) as Dword,
    ) != 0
        && pages.iter().all(|page| {
            let protection = (page.flags >> 4) as Dword & 0x7FF;
            page.flags & 1 != 0 && protection != 0 && protection & (PAGE_NOACCESS | PAGE_GUARD) == 0
        })
}

pub(crate) unsafe fn readable_prefix_len(address: usize, max_len: usize) -> usize {
    if address < 0x10000 || max_len == 0 {
        return 0;
    }
    if is_resident_range(address, max_len) {
        return max_len;
    }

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
    if queried == 0
        || mbi.State != MEM_COMMIT
        || mbi.RegionSize == 0
        || (mbi.Protect & PAGE_NOACCESS) != 0
        || (mbi.Protect & PAGE_GUARD) != 0
    {
        return 0;
    }

    let region_start = mbi.BaseAddress as usize;
    let Some(region_end) = region_start.checked_add(mbi.RegionSize) else {
        return 0;
    };
    if address < region_start || address >= region_end {
        return 0;
    }
    region_end.saturating_sub(address).min(max_len)
}

pub(crate) unsafe fn read_c_string(address: usize, max_len: usize) -> Option<String> {
    read_utf8_c_string(address, max_len)
}

pub(crate) unsafe fn read_utf8_c_string(address: usize, max_len: usize) -> Option<String> {
    let readable_len = readable_prefix_len(address, max_len);
    if readable_len == 0 {
        return None;
    }

    let source = std::slice::from_raw_parts(address as *const u8, readable_len);
    let end = source
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(source.len());
    let bytes = &source[..end];
    if bytes.is_empty() {
        return None;
    }
    std::str::from_utf8(bytes)
        .ok()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

pub(crate) unsafe fn is_readable_range(address: usize, len: usize) -> bool {
    len != 0 && readable_prefix_len(address, len) >= len
}

pub(crate) unsafe fn is_writable_range(address: usize, len: usize) -> bool {
    if address < 0x10000 || len == 0 {
        return false;
    }
    let Some(end) = address.checked_add(len) else {
        return false;
    };
    let mut cursor = address;
    while cursor < end {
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
            return false;
        }
        let region_start = mbi.BaseAddress as usize;
        let Some(region_end) = region_start.checked_add(mbi.RegionSize) else {
            return false;
        };
        if cursor < region_start
            || cursor >= region_end
            || mbi.State != MEM_COMMIT
            || (mbi.Protect & PAGE_NOACCESS) != 0
            || (mbi.Protect & PAGE_GUARD) != 0
            || !is_writable_hub_region_protection(mbi.Protect)
        {
            return false;
        }
        cursor = region_end.min(end);
    }
    true
}

pub(crate) unsafe fn summarize_memory(ptr_value: *const u8, len: usize, max_runs: usize) -> String {
    if ptr_value.is_null() || len == 0 {
        return "<empty>".to_string();
    }
    let readable_len = if is_readable_range(ptr_value as usize, len) {
        len
    } else if is_readable_range(ptr_value as usize, 1) {
        64.min(len)
    } else {
        return "<unreadable>".to_string();
    };

    let bytes = std::slice::from_raw_parts(ptr_value, readable_len);
    let mut runs: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() && runs.len() < max_runs {
        while i < bytes.len() && !is_printable_ascii(bytes[i]) {
            i += 1;
        }
        let start = i;
        while i < bytes.len() && is_printable_ascii(bytes[i]) {
            i += 1;
        }
        if i.saturating_sub(start) >= 4 {
            let mut text = String::from_utf8_lossy(&bytes[start..i]).to_string();
            if text.len() > 80 {
                text.truncate(80);
            }
            runs.push(format!("+0x{:X}:{}", start, text));
        }
    }

    if runs.is_empty() {
        "<no ascii runs>".to_string()
    } else {
        runs.join(" | ")
    }
}

pub(crate) fn is_printable_ascii(byte: u8) -> bool {
    matches!(byte, 0x20..=0x7E)
}

pub(crate) fn module_base() -> Result<usize, String> {
    let module = unsafe { GetModuleHandleW(ptr::null()) };
    if module.is_null() {
        Err("GetModuleHandleW(NULL) failed".to_string())
    } else {
        Ok(module as usize)
    }
}

pub(crate) unsafe fn com_release(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let vtbl = *(ptr as *mut *mut *mut c_void);
    let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
    release(ptr);
}
