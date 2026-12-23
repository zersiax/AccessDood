#![allow(non_snake_case)]

use core::ffi::{c_char, c_void};
use std::ffi::CString;
use std::fs::OpenOptions;
use std::io::Write;
use std::mem;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::OnceLock;

const DLL_PROCESS_ATTACH: u32 = 1;
const MAX_PATH: usize = 260;
const DI_OK: Hresult = 0;
const E_NOTIMPL: Hresult = 0x8000_4001u32 as i32;
const E_POINTER: Hresult = 0x8000_4003u32 as i32;
const E_INVALIDARG: Hresult = 0x8007_0057u32 as i32;
const DIRECT_INPUT8_VTABLE_LEN: usize = 11;
const DIRECT_INPUT_DEVICE8_VTABLE_LEN: usize = 32;
const DIRECT_INPUT_CREATE_DEVICE_INDEX: usize = 3;
const FAKE_MOUSE_DEFAULT_STATE_SIZE: u32 = 20;
const FAKE_MOUSE_MAX_STATE_SIZE: u32 = 256;

type Bool = i32;
type Dword = u32;
type Hinst = *mut c_void;
type Hmodule = *mut c_void;
type Hresult = i32;
type Lpvoid = *mut c_void;
type Lpcvoid = *const c_void;
type Lpcstr = *const c_char;
type Lpcwstr = *const u16;
type Refiid = *const c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const GUID_SYS_MOUSE: Guid = Guid {
    data1: 0x6F1D_2B60,
    data2: 0xD5A0,
    data3: 0x11CF,
    data4: [0xBF, 0xC7, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00],
};
const GUID_SYS_KEYBOARD: Guid = Guid {
    data1: 0x6F1D_2B61,
    data2: 0xD5A0,
    data3: 0x11CF,
    data4: [0xBF, 0xC7, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00],
};
const IID_IUNKNOWN: Guid = Guid {
    data1: 0,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
const IID_IDIRECT_INPUT8_A: Guid = Guid {
    data1: 0xBF79_8030,
    data2: 0x483A,
    data3: 0x4DA2,
    data4: [0xAA, 0x99, 0x5D, 0x64, 0xED, 0x36, 0x97, 0x00],
};
const IID_IDIRECT_INPUT8_W: Guid = Guid {
    data1: 0xBF79_8031,
    data2: 0x483A,
    data3: 0x4DA2,
    data4: [0xAA, 0x99, 0x5D, 0x64, 0xED, 0x36, 0x97, 0x00],
};
const IID_IDIRECT_INPUT_DEVICE8_A: Guid = Guid {
    data1: 0x54D4_1080,
    data2: 0xDC15,
    data3: 0x4833,
    data4: [0xA4, 0x1B, 0x74, 0x8F, 0x73, 0xA3, 0x81, 0x79],
};
const IID_IDIRECT_INPUT_DEVICE8_W: Guid = Guid {
    data1: 0x54D4_1081,
    data2: 0xDC15,
    data3: 0x4833,
    data4: [0xA4, 0x1B, 0x74, 0x8F, 0x73, 0xA3, 0x81, 0x79],
};

type DirectInput8CreateFn =
    unsafe extern "system" fn(Hinst, Dword, Refiid, *mut Lpvoid, Lpvoid) -> Hresult;
type DirectInputCreateDeviceFn =
    unsafe extern "system" fn(Lpvoid, *const Guid, *mut Lpvoid, Lpvoid) -> Hresult;
type PayloadInitFn = unsafe extern "system" fn(Hmodule);

#[repr(C)]
struct DirectInput8Proxy {
    vtable: *const usize,
    inner: Lpvoid,
    references: AtomicU32,
    interface_iid: Guid,
}

#[repr(C)]
struct FakeMouseDevice {
    vtable: *const usize,
    references: AtomicU32,
    acquired: AtomicBool,
    state_size: AtomicU32,
}

#[link(name = "kernel32")]
extern "system" {
    fn CloseHandle(hObject: *mut c_void) -> Bool;
    fn CreateThread(
        lpThreadAttributes: *mut c_void,
        dwStackSize: usize,
        lpStartAddress: unsafe extern "system" fn(*mut c_void) -> Dword,
        lpParameter: *mut c_void,
        dwCreationFlags: Dword,
        lpThreadId: *mut Dword,
    ) -> *mut c_void;
    fn DisableThreadLibraryCalls(hLibModule: Hmodule) -> Bool;
    fn GetModuleFileNameW(hModule: Hmodule, lpFilename: *mut u16, nSize: Dword) -> Dword;
    fn GetProcAddress(hModule: Hmodule, lpProcName: Lpcstr) -> *mut c_void;
    fn GetSystemDirectoryW(lpBuffer: *mut u16, uSize: Dword) -> Dword;
    fn LoadLibraryW(lpLibFileName: Lpcwstr) -> Hmodule;
}

static REAL_DINPUT8: OnceLock<usize> = OnceLock::new();
static DIRECT_INPUT8_PROXY_VTABLE: OnceLock<[usize; DIRECT_INPUT8_VTABLE_LEN]> = OnceLock::new();
static FAKE_MOUSE_VTABLE: OnceLock<[usize; DIRECT_INPUT_DEVICE8_VTABLE_LEN]> = OnceLock::new();

#[no_mangle]
/// Windows loader entry point.
///
/// # Safety
///
/// The operating-system loader must supply the module handle and notification
/// arguments described by the `DllMain` contract.
pub unsafe extern "system" fn DllMain(module: Hmodule, reason: Dword, _reserved: Lpvoid) -> Bool {
    if reason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(module);
        let thread = CreateThread(ptr::null_mut(), 0, init_thread, module, 0, ptr::null_mut());
        if !thread.is_null() {
            CloseHandle(thread);
        }
    }
    1
}

#[no_mangle]
/// Forwards DirectInput creation to the system DLL and installs the guarded
/// no-mouse fallback on the returned DirectInput interface.
///
/// # Safety
///
/// All handles and pointers must satisfy the system `DirectInput8Create`
/// contract. In particular, `out` must be null or writable for one interface
/// pointer.
pub unsafe extern "system" fn DirectInput8Create(
    hinst: Hinst,
    version: Dword,
    riidltf: Refiid,
    out: *mut Lpvoid,
    outer: Lpvoid,
) -> Hresult {
    log_line("DirectInput8Create called");
    match real_proc("DirectInput8Create") {
        Some(proc) => {
            let f: DirectInput8CreateFn = mem::transmute(proc);
            let hr = f(hinst, version, riidltf, out, outer);
            let out_value = if out.is_null() { ptr::null_mut() } else { *out };
            log_line(&format!(
                "DirectInput8Create returned hr=0x{:08X}, out={:p}, version=0x{:X}",
                hr as u32, out_value, version
            ));
            if hr >= 0 && !out_value.is_null() && outer.is_null() {
                match new_direct_input8_proxy(out_value, read_guid(riidltf.cast())) {
                    Ok(proxy) => {
                        *out = proxy;
                        log_line(&format!(
                            "DirectInput8 transparent proxy installed inner={:p} proxy={:p}",
                            out_value, proxy
                        ));
                    }
                    Err(error) => log_line(&format!(
                        "ERROR: DirectInput8 transparent proxy unavailable: {}",
                        error
                    )),
                }
            } else if hr >= 0 && !out_value.is_null() && !outer.is_null() {
                log_line("DirectInput8 transparent proxy skipped for COM aggregation");
            }
            hr
        }
        None => {
            log_line("ERROR: DirectInput8Create could not resolve from system DINPUT8.dll");
            0x8000_4005u32 as i32
        }
    }
}

fn direct_input8_proxy_vtable() -> &'static [usize; DIRECT_INPUT8_VTABLE_LEN] {
    DIRECT_INPUT8_PROXY_VTABLE.get_or_init(|| {
        [
            direct_input8_proxy_query_interface as *const () as usize,
            direct_input8_proxy_add_ref as *const () as usize,
            direct_input8_proxy_release as *const () as usize,
            direct_input8_proxy_create_device as *const () as usize,
            direct_input8_proxy_enum_devices as *const () as usize,
            direct_input8_proxy_get_device_status as *const () as usize,
            direct_input8_proxy_run_control_panel as *const () as usize,
            direct_input8_proxy_initialize as *const () as usize,
            direct_input8_proxy_find_device as *const () as usize,
            direct_input8_proxy_enum_devices_by_semantics as *const () as usize,
            direct_input8_proxy_configure_devices as *const () as usize,
        ]
    })
}

unsafe fn new_direct_input8_proxy(
    inner: Lpvoid,
    interface_iid: Option<Guid>,
) -> Result<Lpvoid, &'static str> {
    if inner.is_null() {
        return Err("inner interface is null");
    }
    let Some(interface_iid @ (IID_IDIRECT_INPUT8_A | IID_IDIRECT_INPUT8_W)) = interface_iid else {
        return Err("requested interface is not IDirectInput8A or IDirectInput8W");
    };
    let original_vtable = *inner.cast::<*const usize>();
    if original_vtable.is_null() {
        return Err("inner interface vtable is null");
    }
    if *original_vtable.add(DIRECT_INPUT_CREATE_DEVICE_INDEX) == 0 {
        return Err("inner CreateDevice method is null");
    }

    Ok(Box::into_raw(Box::new(DirectInput8Proxy {
        vtable: direct_input8_proxy_vtable().as_ptr(),
        inner,
        references: AtomicU32::new(1),
        interface_iid,
    }))
    .cast())
}

unsafe fn direct_input8_proxy_from_this<'a>(this: Lpvoid) -> Option<&'a DirectInput8Proxy> {
    this.cast::<DirectInput8Proxy>().as_ref()
}

unsafe fn direct_input8_method(inner: Lpvoid, index: usize) -> Option<usize> {
    if inner.is_null() || index >= DIRECT_INPUT8_VTABLE_LEN {
        return None;
    }
    let vtable = *inner.cast::<*const usize>();
    if vtable.is_null() {
        return None;
    }
    let method = *vtable.add(index);
    (method != 0).then_some(method)
}

unsafe extern "system" fn direct_input8_proxy_query_interface(
    this: Lpvoid,
    iid: Refiid,
    out: *mut Lpvoid,
) -> Hresult {
    if out.is_null() {
        return E_POINTER;
    }
    *out = ptr::null_mut();
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let requested = read_guid(iid.cast());
    if requested == Some(IID_IUNKNOWN) || requested == Some(proxy.interface_iid) {
        *out = this;
        let _ = direct_input8_proxy_add_ref(this);
        return DI_OK;
    }

    let Some(method) = direct_input8_method(proxy.inner, 0) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, Refiid, *mut Lpvoid) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, iid, out)
}

unsafe extern "system" fn direct_input8_proxy_add_ref(this: Lpvoid) -> u32 {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return 0;
    };
    let Some(method) = direct_input8_method(proxy.inner, 1) else {
        return 0;
    };
    let original: unsafe extern "system" fn(Lpvoid) -> u32 = mem::transmute(method);
    let _ = original(proxy.inner);
    proxy.references.fetch_add(1, Ordering::SeqCst) + 1
}

unsafe extern "system" fn direct_input8_proxy_release(this: Lpvoid) -> u32 {
    if this.is_null() {
        return 0;
    }
    let proxy_pointer = this.cast::<DirectInput8Proxy>();
    let inner = (*proxy_pointer).inner;
    let previous = (*proxy_pointer).references.fetch_sub(1, Ordering::SeqCst);
    if let Some(method) = direct_input8_method(inner, 2) {
        let original: unsafe extern "system" fn(Lpvoid) -> u32 = mem::transmute(method);
        let _ = original(inner);
    }
    if previous <= 1 {
        drop(Box::from_raw(proxy_pointer));
        0
    } else {
        previous - 1
    }
}

unsafe extern "system" fn direct_input8_proxy_create_device(
    this: Lpvoid,
    guid: *const Guid,
    out: *mut Lpvoid,
    outer: Lpvoid,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, DIRECT_INPUT_CREATE_DEVICE_INDEX) else {
        return E_POINTER;
    };
    let original: DirectInputCreateDeviceFn = mem::transmute(method);
    let requested = read_guid(guid);
    let hr = original(proxy.inner, guid, out, outer);
    let returned_device = if out.is_null() { ptr::null_mut() } else { *out };
    log_line(&format!(
        "DirectInput8 CreateDevice kind={} hr=0x{:08X} out={:p} outer={:p}",
        direct_input_guid_label(requested),
        hr as u32,
        returned_device,
        outer
    ));

    if out.is_null()
        || !should_substitute_fake_mouse(requested, hr, !returned_device.is_null(), outer.is_null())
    {
        return hr;
    }

    *out = new_fake_mouse_device();
    log_line(&format!(
        "DirectInput8 mouse fallback activated original_hr=0x{:08X} fake={:p}",
        hr as u32, *out
    ));
    DI_OK
}

unsafe extern "system" fn direct_input8_proxy_enum_devices(
    this: Lpvoid,
    device_type: Dword,
    callback: Lpvoid,
    reference: Lpvoid,
    flags: Dword,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 4) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, Dword, Lpvoid, Lpvoid, Dword) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, device_type, callback, reference, flags)
}

unsafe extern "system" fn direct_input8_proxy_get_device_status(
    this: Lpvoid,
    guid: *const Guid,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 5) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, *const Guid) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, guid)
}

unsafe extern "system" fn direct_input8_proxy_run_control_panel(
    this: Lpvoid,
    window: Lpvoid,
    flags: Dword,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 6) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, Lpvoid, Dword) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, window, flags)
}

unsafe extern "system" fn direct_input8_proxy_initialize(
    this: Lpvoid,
    instance: Hinst,
    version: Dword,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 7) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, Hinst, Dword) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, instance, version)
}

unsafe extern "system" fn direct_input8_proxy_find_device(
    this: Lpvoid,
    class_guid: *const Guid,
    name: Lpcvoid,
    instance_guid: *mut Guid,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 8) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, *const Guid, Lpcvoid, *mut Guid) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, class_guid, name, instance_guid)
}

unsafe extern "system" fn direct_input8_proxy_enum_devices_by_semantics(
    this: Lpvoid,
    user_name: Lpcvoid,
    action_format: Lpvoid,
    callback: Lpvoid,
    reference: Lpvoid,
    flags: Dword,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 9) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(
        Lpvoid,
        Lpcvoid,
        Lpvoid,
        Lpvoid,
        Lpvoid,
        Dword,
    ) -> Hresult = mem::transmute(method);
    original(
        proxy.inner,
        user_name,
        action_format,
        callback,
        reference,
        flags,
    )
}

unsafe extern "system" fn direct_input8_proxy_configure_devices(
    this: Lpvoid,
    callback: Lpvoid,
    parameters: Lpvoid,
    flags: Dword,
    reference: Lpvoid,
) -> Hresult {
    let Some(proxy) = direct_input8_proxy_from_this(this) else {
        return E_POINTER;
    };
    let Some(method) = direct_input8_method(proxy.inner, 10) else {
        return E_POINTER;
    };
    let original: unsafe extern "system" fn(Lpvoid, Lpvoid, Lpvoid, Dword, Lpvoid) -> Hresult =
        mem::transmute(method);
    original(proxy.inner, callback, parameters, flags, reference)
}

unsafe fn read_guid(guid: *const Guid) -> Option<Guid> {
    (!guid.is_null()).then(|| ptr::read_unaligned(guid))
}

fn direct_input_guid_label(guid: Option<Guid>) -> &'static str {
    match guid {
        Some(GUID_SYS_MOUSE) => "system_mouse",
        Some(GUID_SYS_KEYBOARD) => "system_keyboard",
        Some(_) => "other",
        None => "null",
    }
}

fn should_substitute_fake_mouse(
    guid: Option<Guid>,
    result: Hresult,
    device_returned: bool,
    aggregation_disabled: bool,
) -> bool {
    guid == Some(GUID_SYS_MOUSE) && (result < 0 || !device_returned) && aggregation_disabled
}

fn fake_mouse_vtable() -> &'static [usize; DIRECT_INPUT_DEVICE8_VTABLE_LEN] {
    FAKE_MOUSE_VTABLE.get_or_init(|| {
        let unsupported = fake_mouse_unsupported as *const () as usize;
        [
            fake_mouse_query_interface as *const () as usize,
            fake_mouse_add_ref as *const () as usize,
            fake_mouse_release as *const () as usize,
            unsupported,
            unsupported,
            unsupported,
            fake_mouse_set_property as *const () as usize,
            fake_mouse_acquire as *const () as usize,
            fake_mouse_unacquire as *const () as usize,
            fake_mouse_get_device_state as *const () as usize,
            fake_mouse_get_device_data as *const () as usize,
            fake_mouse_set_data_format as *const () as usize,
            fake_mouse_set_event_notification as *const () as usize,
            fake_mouse_set_cooperative_level as *const () as usize,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
            unsupported,
        ]
    })
}

fn new_fake_mouse_device() -> Lpvoid {
    Box::into_raw(Box::new(FakeMouseDevice {
        vtable: fake_mouse_vtable().as_ptr(),
        references: AtomicU32::new(1),
        acquired: AtomicBool::new(false),
        state_size: AtomicU32::new(FAKE_MOUSE_DEFAULT_STATE_SIZE),
    }))
    .cast()
}

unsafe fn fake_mouse_from_this<'a>(this: Lpvoid) -> Option<&'a FakeMouseDevice> {
    this.cast::<FakeMouseDevice>().as_ref()
}

unsafe extern "system" fn fake_mouse_query_interface(
    this: Lpvoid,
    iid: Refiid,
    out: *mut Lpvoid,
) -> Hresult {
    if this.is_null() || out.is_null() {
        return E_POINTER;
    }
    *out = ptr::null_mut();
    let requested = read_guid(iid.cast());
    if !matches!(
        requested,
        Some(IID_IUNKNOWN | IID_IDIRECT_INPUT_DEVICE8_A | IID_IDIRECT_INPUT_DEVICE8_W)
    ) {
        return 0x8000_4002u32 as i32;
    }
    *out = this;
    let _ = fake_mouse_add_ref(this);
    DI_OK
}

unsafe extern "system" fn fake_mouse_add_ref(this: Lpvoid) -> u32 {
    fake_mouse_from_this(this)
        .map(|device| device.references.fetch_add(1, Ordering::SeqCst) + 1)
        .unwrap_or(0)
}

unsafe extern "system" fn fake_mouse_release(this: Lpvoid) -> u32 {
    let Some(device) = fake_mouse_from_this(this) else {
        return 0;
    };
    let previous = device.references.fetch_sub(1, Ordering::SeqCst);
    if previous <= 1 {
        drop(Box::from_raw(this.cast::<FakeMouseDevice>()));
        0
    } else {
        previous - 1
    }
}

unsafe extern "system" fn fake_mouse_set_property(
    _this: Lpvoid,
    _property: *const Guid,
    _header: Lpcvoid,
) -> Hresult {
    DI_OK
}

unsafe extern "system" fn fake_mouse_acquire(this: Lpvoid) -> Hresult {
    let Some(device) = fake_mouse_from_this(this) else {
        return E_POINTER;
    };
    device.acquired.store(true, Ordering::SeqCst);
    DI_OK
}

unsafe extern "system" fn fake_mouse_unacquire(this: Lpvoid) -> Hresult {
    let Some(device) = fake_mouse_from_this(this) else {
        return E_POINTER;
    };
    device.acquired.store(false, Ordering::SeqCst);
    DI_OK
}

unsafe extern "system" fn fake_mouse_get_device_state(
    this: Lpvoid,
    data_size: Dword,
    data: Lpvoid,
) -> Hresult {
    let Some(device) = fake_mouse_from_this(this) else {
        return E_POINTER;
    };
    let expected = device.state_size.load(Ordering::SeqCst);
    if data.is_null()
        || data_size == 0
        || data_size > FAKE_MOUSE_MAX_STATE_SIZE
        || data_size != expected
    {
        return E_INVALIDARG;
    }
    ptr::write_bytes(data.cast::<u8>(), 0, data_size as usize);
    DI_OK
}

unsafe extern "system" fn fake_mouse_get_device_data(
    _this: Lpvoid,
    _object_data_size: Dword,
    _data: Lpvoid,
    count: *mut Dword,
    _flags: Dword,
) -> Hresult {
    if count.is_null() {
        return E_POINTER;
    }
    *count = 0;
    DI_OK
}

unsafe extern "system" fn fake_mouse_set_data_format(this: Lpvoid, format: Lpcvoid) -> Hresult {
    let Some(device) = fake_mouse_from_this(this) else {
        return E_POINTER;
    };
    if format.is_null() {
        return E_POINTER;
    }
    let data_size = ptr::read_unaligned(format.cast::<u8>().add(12).cast::<u32>());
    if data_size == 0 || data_size > FAKE_MOUSE_MAX_STATE_SIZE {
        return E_INVALIDARG;
    }
    device.state_size.store(data_size, Ordering::SeqCst);
    DI_OK
}

unsafe extern "system" fn fake_mouse_set_event_notification(
    _this: Lpvoid,
    _event: *mut c_void,
) -> Hresult {
    DI_OK
}

unsafe extern "system" fn fake_mouse_set_cooperative_level(
    _this: Lpvoid,
    _window: *mut c_void,
    _flags: Dword,
) -> Hresult {
    DI_OK
}

unsafe extern "system" fn fake_mouse_unsupported(_this: Lpvoid) -> Hresult {
    E_NOTIMPL
}

#[no_mangle]
/// Forwards the COM unload query to the system DirectInput DLL.
///
/// # Safety
///
/// This must be invoked using the standard `DllCanUnloadNow` ABI.
pub unsafe extern "system" fn DllCanUnloadNow() -> Hresult {
    match real_proc("DllCanUnloadNow") {
        Some(proc) => {
            let f: unsafe extern "system" fn() -> Hresult = mem::transmute(proc);
            f()
        }
        None => 1,
    }
}

#[no_mangle]
/// Forwards COM class-object lookup to the system DirectInput DLL.
///
/// # Safety
///
/// The pointers must satisfy the system `DllGetClassObject` contract.
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: Lpcvoid,
    riid: Lpcvoid,
    ppv: *mut Lpvoid,
) -> Hresult {
    match real_proc("DllGetClassObject") {
        Some(proc) => {
            let f: unsafe extern "system" fn(Lpcvoid, Lpcvoid, *mut Lpvoid) -> Hresult =
                mem::transmute(proc);
            f(rclsid, riid, ppv)
        }
        None => 0x8000_4002u32 as i32,
    }
}

#[no_mangle]
/// Forwards server registration to the system DirectInput DLL.
///
/// # Safety
///
/// This must be invoked using the standard `DllRegisterServer` ABI.
pub unsafe extern "system" fn DllRegisterServer() -> Hresult {
    match real_proc("DllRegisterServer") {
        Some(proc) => {
            let f: unsafe extern "system" fn() -> Hresult = mem::transmute(proc);
            f()
        }
        None => 0x8000_4001u32 as i32,
    }
}

#[no_mangle]
/// Forwards server unregistration to the system DirectInput DLL.
///
/// # Safety
///
/// This must be invoked using the standard `DllUnregisterServer` ABI.
pub unsafe extern "system" fn DllUnregisterServer() -> Hresult {
    match real_proc("DllUnregisterServer") {
        Some(proc) => {
            let f: unsafe extern "system" fn() -> Hresult = mem::transmute(proc);
            f()
        }
        None => 0x8000_4001u32 as i32,
    }
}

unsafe extern "system" fn init_thread(module: *mut c_void) -> Dword {
    log_line("dinput8 proxy loaded");
    log_line(&format!("proxy path: {}", module_dir().display()));

    if load_real_dinput8().is_some() {
        log_line("system DINPUT8.dll loaded");
    } else {
        log_line("ERROR: failed to load system DINPUT8.dll");
    }

    let payload = module_dir().join("d5_accessibility_payload.dll");
    if payload.exists() {
        let wide = wide_null(&payload);
        let handle = LoadLibraryW(wide.as_ptr());
        if handle.is_null() {
            log_line("ERROR: failed to load d5_accessibility_payload.dll");
        } else {
            log_line("payload DLL loaded");
            if let Some(proc) = get_proc(handle, "D5AccessibilityInit") {
                let init: PayloadInitFn = mem::transmute(proc);
                init(module as Hmodule);
                log_line("payload init returned");
            } else {
                log_line("payload has no D5AccessibilityInit export");
            }
        }
    } else {
        log_line("payload DLL not present; loader only mode");
    }

    0
}

fn real_proc(name: &str) -> Option<*mut c_void> {
    let module = load_real_dinput8()?;
    unsafe { get_proc(module, name) }
}

fn load_real_dinput8() -> Option<Hmodule> {
    if let Some(module) = REAL_DINPUT8.get() {
        return Some(*module as Hmodule);
    }

    let path = system_dinput8_path();
    let wide = wide_null(&path);
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        None
    } else {
        let _ = REAL_DINPUT8.set(module as usize);
        Some(module)
    }
}

unsafe fn get_proc(module: Hmodule, name: &str) -> Option<*mut c_void> {
    let cname = CString::new(name).ok()?;
    let proc = GetProcAddress(module, cname.as_ptr());
    if proc.is_null() {
        None
    } else {
        Some(proc)
    }
}

fn system_dinput8_path() -> PathBuf {
    let mut buf = [0u16; MAX_PATH];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as Dword) } as usize;
    let mut path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    path.push("dinput8.dll");
    path
}

fn module_dir() -> PathBuf {
    let mut buf = [0u16; MAX_PATH];
    let len = unsafe { GetModuleFileNameW(ptr::null_mut(), buf.as_mut_ptr(), buf.len() as Dword) }
        as usize;
    let exe = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
}

fn log_path() -> PathBuf {
    module_dir().join("d5_accessibility_loader.log")
}

fn log_line(message: &str) {
    static SESSION_START: std::sync::Once = std::sync::Once::new();
    let path = log_path();
    // One file per session, keeping the one before it.
    SESSION_START.call_once(|| {
        let _ = std::fs::rename(&path, path.with_extension("previous.log"));
    });
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", message);
    }
}

fn wide_null(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    const MOCK_CREATE_FAILURE: Hresult = 0x8004_0154u32 as i32;
    const MOCK_REAL_MOUSE: usize = 0x1234;

    static MOCK_MOUSE_AVAILABLE: AtomicBool = AtomicBool::new(false);
    static MOCK_EXPECTED_INNER: AtomicUsize = AtomicUsize::new(0);

    #[repr(C)]
    struct TestDirectInput {
        vtable: *const usize,
        references: AtomicU32,
    }

    #[repr(C)]
    struct TestDataFormat {
        size: u32,
        object_size: u32,
        flags: u32,
        data_size: u32,
        object_count: u32,
        objects: *const c_void,
    }

    unsafe extern "system" fn mock_direct_input_add_ref(this: Lpvoid) -> u32 {
        this.cast::<TestDirectInput>()
            .as_ref()
            .map(|inner| inner.references.fetch_add(1, Ordering::SeqCst) + 1)
            .unwrap_or(0)
    }

    unsafe extern "system" fn mock_direct_input_release(this: Lpvoid) -> u32 {
        let Some(inner) = this.cast::<TestDirectInput>().as_ref() else {
            return 0;
        };
        inner.references.fetch_sub(1, Ordering::SeqCst) - 1
    }

    unsafe extern "system" fn mock_create_device(
        this: Lpvoid,
        guid: *const Guid,
        out: *mut Lpvoid,
        _outer: Lpvoid,
    ) -> Hresult {
        if out.is_null() {
            return E_POINTER;
        }
        *out = ptr::null_mut();
        if this as usize != MOCK_EXPECTED_INNER.load(Ordering::SeqCst) {
            return E_INVALIDARG;
        }
        if read_guid(guid) == Some(GUID_SYS_MOUSE) && MOCK_MOUSE_AVAILABLE.load(Ordering::SeqCst) {
            *out = MOCK_REAL_MOUSE as Lpvoid;
            DI_OK
        } else {
            MOCK_CREATE_FAILURE
        }
    }

    #[test]
    fn transparent_proxy_preserves_the_inner_object_and_substitutes_only_missing_mouse() {
        unsafe {
            let mut original_vtable =
                [fake_mouse_unsupported as *const () as usize; DIRECT_INPUT8_VTABLE_LEN];
            original_vtable[1] = mock_direct_input_add_ref as *const () as usize;
            original_vtable[2] = mock_direct_input_release as *const () as usize;
            original_vtable[DIRECT_INPUT_CREATE_DEVICE_INDEX] =
                mock_create_device as *const () as usize;
            let mut direct_input = TestDirectInput {
                vtable: original_vtable.as_ptr(),
                references: AtomicU32::new(1),
            };
            let inner = (&mut direct_input as *mut TestDirectInput).cast();
            MOCK_EXPECTED_INNER.store(inner as usize, Ordering::SeqCst);
            let proxy = new_direct_input8_proxy(inner, Some(IID_IDIRECT_INPUT8_A)).unwrap();
            assert_eq!(direct_input.vtable, original_vtable.as_ptr());
            assert_eq!(direct_input8_proxy_from_this(proxy).unwrap().inner, inner);

            let create: DirectInputCreateDeviceFn = mem::transmute(
                *direct_input8_proxy_vtable()
                    .as_ptr()
                    .add(DIRECT_INPUT_CREATE_DEVICE_INDEX),
            );

            MOCK_MOUSE_AVAILABLE.store(false, Ordering::SeqCst);
            let mut device = ptr::null_mut();
            assert_eq!(
                create(proxy, &GUID_SYS_MOUSE, &mut device, ptr::null_mut()),
                DI_OK
            );
            assert!(!device.is_null());
            assert_ne!(device as usize, MOCK_REAL_MOUSE);
            assert_eq!(fake_mouse_release(device), 0);

            device = ptr::null_mut();
            assert_eq!(
                create(proxy, &GUID_SYS_KEYBOARD, &mut device, ptr::null_mut()),
                MOCK_CREATE_FAILURE
            );
            assert!(device.is_null());

            device = ptr::null_mut();
            assert_eq!(
                create(proxy, &GUID_SYS_MOUSE, &mut device, 1usize as Lpvoid),
                MOCK_CREATE_FAILURE
            );
            assert!(device.is_null());

            MOCK_MOUSE_AVAILABLE.store(true, Ordering::SeqCst);
            device = ptr::null_mut();
            assert_eq!(
                create(proxy, &GUID_SYS_MOUSE, &mut device, ptr::null_mut()),
                DI_OK
            );
            assert_eq!(device as usize, MOCK_REAL_MOUSE);

            let mut queried = ptr::null_mut();
            assert_eq!(
                direct_input8_proxy_query_interface(
                    proxy,
                    (&IID_IUNKNOWN as *const Guid).cast(),
                    &mut queried
                ),
                DI_OK
            );
            assert_eq!(queried, proxy);
            assert_eq!(direct_input.references.load(Ordering::SeqCst), 2);
            assert_eq!(direct_input8_proxy_release(queried), 1);
            assert_eq!(direct_input8_proxy_release(proxy), 0);
            assert_eq!(direct_input.references.load(Ordering::SeqCst), 0);
        }
    }

    #[test]
    fn mouse_fallback_is_limited_to_failed_unaggregated_system_mouse_creation() {
        assert!(should_substitute_fake_mouse(
            Some(GUID_SYS_MOUSE),
            -1,
            false,
            true
        ));
        assert!(should_substitute_fake_mouse(
            Some(GUID_SYS_MOUSE),
            DI_OK,
            false,
            true
        ));
        assert!(!should_substitute_fake_mouse(
            Some(GUID_SYS_MOUSE),
            DI_OK,
            true,
            true
        ));
        assert!(!should_substitute_fake_mouse(
            Some(GUID_SYS_MOUSE),
            -1,
            false,
            false
        ));
        assert!(!should_substitute_fake_mouse(
            Some(GUID_SYS_KEYBOARD),
            -1,
            false,
            true
        ));
        assert!(!should_substitute_fake_mouse(None, -1, false, true));
    }

    #[test]
    fn fake_mouse_reports_neutral_immediate_and_buffered_state() {
        unsafe {
            let mouse = new_fake_mouse_device();
            let format = TestDataFormat {
                size: mem::size_of::<TestDataFormat>() as u32,
                object_size: 0,
                flags: 0,
                data_size: FAKE_MOUSE_DEFAULT_STATE_SIZE,
                object_count: 0,
                objects: ptr::null(),
            };
            assert_eq!(
                fake_mouse_set_data_format(mouse, (&format as *const TestDataFormat).cast()),
                DI_OK
            );
            assert_eq!(
                fake_mouse_set_cooperative_level(mouse, ptr::null_mut(), 6),
                DI_OK
            );
            assert_eq!(
                fake_mouse_set_property(mouse, ptr::null(), ptr::null()),
                DI_OK
            );
            assert_eq!(fake_mouse_acquire(mouse), DI_OK);

            let mut state = [0xA5u8; FAKE_MOUSE_DEFAULT_STATE_SIZE as usize];
            assert_eq!(
                fake_mouse_get_device_state(mouse, state.len() as u32, state.as_mut_ptr().cast()),
                DI_OK
            );
            assert!(state.iter().all(|value| *value == 0));

            let mut buffered_count = 8;
            assert_eq!(
                fake_mouse_get_device_data(mouse, 0, ptr::null_mut(), &mut buffered_count, 0),
                DI_OK
            );
            assert_eq!(buffered_count, 0);
            assert_eq!(fake_mouse_unacquire(mouse), DI_OK);
            assert_eq!(fake_mouse_release(mouse), 0);
        }
    }

    #[test]
    fn fake_mouse_implements_com_reference_lifetime() {
        unsafe {
            let mouse = new_fake_mouse_device();
            let mut queried = ptr::null_mut();
            assert_eq!(
                fake_mouse_query_interface(
                    mouse,
                    (&IID_IDIRECT_INPUT_DEVICE8_A as *const Guid).cast(),
                    &mut queried
                ),
                DI_OK
            );
            assert_eq!(queried, mouse);
            assert_eq!(fake_mouse_release(queried), 1);
            assert_eq!(fake_mouse_release(mouse), 0);
        }
    }
}
