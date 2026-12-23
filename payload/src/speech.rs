//! Speech and braille through Prism.
//!
//! Prism runs on its own thread, so a slow screen reader never holds up the
//! game, and every Prism call comes from the thread that created the backend.
//! Under Wine and Proton the same `prism.dll` reaches Orca through the bridge
//! modules shipped beside it.

use super::*;
use std::sync::mpsc::{self, Receiver, Sender};

const PRISM_OK: i32 = 0;
const PRISM_ERROR_ALREADY_INITIALIZED: i32 = 15;
const PRISM_BACKEND_INVALID: u64 = 0;
const PRISM_BACKEND_NO_SPEECH: u64 = 0xC2C0_EAB0_BF97_A5F0;
const PRISM_BACKEND_NVDA: u64 = 0x89CC_19C5_C4AC_1A56;
/// What to try under Wine, best first. SAPI comes last because Wine accepts
/// its speech even when no voice is installed.
const WINE_BACKENDS: [u64; 4] = [
    0x10AA_1FC0_5A17_F96C, // Orca
    0xE3D6_F895_D949_EBFE, // Speech Dispatcher
    0x478B_44F1_4AD3_D89C, // Spiel
    0x1D6D_F724_22CE_EE66, // SAPI
];
const ERROR_FILE_NOT_FOUND: Dword = 2;
const PRISM_BACKEND_IS_SCREEN_READER: u64 = 1 << 56;
/// Picks a Prism backend by name instead of the best one. "none" is silent.
const BACKEND_VARIABLE: &str = "ACCESSDOOD_SPEECH";
/// How often a missing or stand-in voice is checked for something better.
const RESELECT_INTERVAL: Duration = Duration::from_secs(10);

/// `PrismConfig` version 4.
#[repr(C)]
#[derive(Clone, Copy)]
struct PrismConfig {
    version: u8,
    registry: *mut c_void,
    availability_callback: *mut c_void,
    availability_userdata: *mut c_void,
    availability_poll_interval_ms: u32,
    availability_debounce_samples: u32,
    availability_backoff_max_ms: u32,
    availability_auto_power_manage: bool,
    availability_baseline_callback: *mut c_void,
}

#[link(name = "kernel32")]
extern "system" {
    fn WaitNamedPipeW(name: *const u16, timeout: Dword) -> i32;
    fn ProcessIdToSessionId(process: Dword, session: *mut Dword) -> i32;
    fn GetLastError() -> Dword;
}

type Context = *mut c_void;
type Backend = *mut c_void;

struct Prism {
    context: Context,
    registry_id: unsafe extern "C" fn(Context, *const c_char) -> u64,
    registry_exists: unsafe extern "C" fn(Context, u64) -> bool,
    registry_create: unsafe extern "C" fn(Context, u64) -> Backend,
    registry_create_best: unsafe extern "C" fn(Context) -> Backend,
    initialize: unsafe extern "C" fn(Backend) -> i32,
    name: unsafe extern "C" fn(Backend) -> *const c_char,
    features: unsafe extern "C" fn(Backend) -> u64,
    braille: unsafe extern "C" fn(Backend, *const c_char) -> i32,
    speak: unsafe extern "C" fn(Backend, *const c_char, bool) -> i32,
    free: unsafe extern "C" fn(Backend),
}

impl Prism {
    unsafe fn load(path: &Path) -> Result<Self, String> {
        let library = load_library(path).ok_or("prism.dll could not be loaded")?;
        macro_rules! import {
            ($name:literal) => {
                get_proc(library, $name).ok_or(concat!($name, " is missing from prism.dll"))?
            };
        }
        let config_init: unsafe extern "C" fn() -> PrismConfig = import!("prism_config_init");
        let init: unsafe extern "C" fn(*mut PrismConfig) -> Context = import!("prism_init");
        let version: unsafe extern "C" fn() -> *const c_char = import!("prism_version_string");
        let mut prism = Self {
            context: ptr::null_mut(),
            registry_id: import!("prism_registry_id"),
            registry_exists: import!("prism_registry_exists"),
            registry_create: import!("prism_registry_create"),
            registry_create_best: import!("prism_registry_create_best"),
            initialize: import!("prism_backend_initialize"),
            name: import!("prism_backend_name"),
            features: import!("prism_backend_get_features"),
            braille: import!("prism_backend_braille"),
            speak: import!("prism_backend_speak"),
            free: import!("prism_backend_free"),
        };
        let mut config = config_init();
        prism.context = init(&mut config);
        if prism.context.is_null() {
            return Err("prism_init failed".to_string());
        }
        log_line(&format!("Prism {} loaded", text_at(version())));
        Ok(prism)
    }

    /// Creates and starts the wanted backend, or the best one.
    unsafe fn select(&self, wanted: Option<&str>) -> Option<Voice> {
        let named = wanted.and_then(|name| {
            if name.eq_ignore_ascii_case("none") {
                return Some(PRISM_BACKEND_NO_SPEECH);
            }
            let id = (self.registry_id)(self.context, CString::new(name).ok()?.as_ptr());
            (id != PRISM_BACKEND_INVALID && (self.registry_exists)(self.context, id)).then_some(id)
        });
        if let Some(id) = named {
            return self.begin((self.registry_create)(self.context, id), true);
        }
        if !under_wine() {
            return self.begin((self.registry_create_best)(self.context), false);
        }
        // Prism 1.0.0-rc1 finds an NVDA under Wine whether or not one answers,
        // and prefers it to Orca.
        nvda_answers_under_wine()
            .then_some(PRISM_BACKEND_NVDA)
            .into_iter()
            .chain(WINE_BACKENDS)
            .find_map(|id| self.begin((self.registry_create)(self.context, id), false))
    }

    unsafe fn begin(&self, backend: Backend, chosen: bool) -> Option<Voice> {
        if backend.is_null() {
            return None;
        }
        let result = (self.initialize)(backend);
        if result != PRISM_OK && result != PRISM_ERROR_ALREADY_INITIALIZED {
            (self.free)(backend);
            return None;
        }
        Some(Voice {
            backend,
            name: text_at((self.name)(backend)),
            // Leave a voice that was asked for by name alone.
            settled: chosen || (self.features)(backend) & PRISM_BACKEND_IS_SCREEN_READER != 0,
        })
    }

    unsafe fn output(&self, voice: &Voice, text: &CString, interrupt: bool) -> i32 {
        // Not every voice has braille; speech decides whether this worked.
        (self.braille)(voice.backend, text.as_ptr());
        (self.speak)(voice.backend, text.as_ptr(), interrupt)
    }
}

struct Voice {
    backend: Backend,
    name: String,
    /// False for a stand-in used only because no screen reader was found.
    settled: bool,
}

struct Utterance {
    text: String,
    interrupt: bool,
}

static QUEUE: OnceLock<Mutex<Sender<Utterance>>> = OnceLock::new();
static AVAILABLE: AtomicBool = AtomicBool::new(false);

unsafe fn text_at(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    CStr::from_ptr(text).to_string_lossy().into_owned()
}

unsafe fn under_wine() -> bool {
    load_system_library("ntdll.dll")
        .and_then(|ntdll| get_proc::<*const c_void>(ntdll, "wine_get_version"))
        .is_some()
}

/// Wine carries local RPC over a named pipe, which exists only while something
/// such as Linda's bridge answers as NVDA.
unsafe fn nvda_answers_under_wine() -> bool {
    let mut session = 0;
    if ProcessIdToSessionId(GetCurrentProcessId(), &mut session) == 0 {
        return false;
    }
    let pipe = wide_null_str(&format!(r"\\.\pipe\lrpc\NvdaCtlr.{session}.Default"));
    WaitNamedPipeW(pipe.as_ptr(), 1) != 0 || GetLastError() != ERROR_FILE_NOT_FOUND
}

/// Starts the speech thread and queues the first message.
pub(crate) fn start(first_message: &str) {
    let path = module_dir().join("prism.dll");
    if !path.exists() {
        log_line("ERROR: prism.dll is missing; nothing will be spoken");
        return;
    }
    let (sender, receiver) = mpsc::channel();
    if QUEUE.set(Mutex::new(sender)).is_err() {
        return;
    }
    AVAILABLE.store(true, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("speech".to_string())
        .spawn(move || unsafe { run(&path, &receiver) });
    if let Err(error) = spawned {
        AVAILABLE.store(false, Ordering::SeqCst);
        log_line(&format!("ERROR: speech thread did not start: {error}"));
        return;
    }
    speak(first_message, true);
}

/// Hands text to the speech thread. False when there is no speech at all.
pub(crate) fn queue(text: &str, interrupt: bool) -> bool {
    if !AVAILABLE.load(Ordering::SeqCst) || text.trim().is_empty() {
        return false;
    }
    let Some(Ok(sender)) = QUEUE.get().map(Mutex::lock) else {
        return false;
    };
    let text = text.replace('\0', " ");
    sender.send(Utterance { text, interrupt }).is_ok()
}

/// Drops messages that a later interrupting message would cut off anyway.
fn without_superseded(mut pending: Vec<Utterance>) -> Vec<Utterance> {
    if let Some(last) = pending.iter().rposition(|utterance| utterance.interrupt) {
        pending.drain(..last);
    }
    pending
}

unsafe fn run(path: &Path, receiver: &Receiver<Utterance>) {
    let prism = match Prism::load(path) {
        Ok(prism) => prism,
        Err(error) => {
            AVAILABLE.store(false, Ordering::SeqCst);
            log_line(&format!("ERROR: {error}; nothing will be spoken"));
            return;
        }
    };
    let wanted = std::env::var(BACKEND_VARIABLE)
        .ok()
        .filter(|name| !name.trim().is_empty());
    let mut voice: Option<Voice> = None;
    let mut selected_at: Option<Instant> = None;

    while let Ok(first) = receiver.recv() {
        let mut pending = vec![first];
        pending.extend(receiver.try_iter());
        for utterance in without_superseded(pending) {
            let settled = voice.as_ref().is_some_and(|voice| voice.settled);
            let due = selected_at.is_none_or(|at| at.elapsed() >= RESELECT_INTERVAL);
            if !settled && due {
                selected_at = Some(Instant::now());
                reselect(&prism, wanted.as_deref(), &mut voice);
            }
            let Ok(text) = CString::new(utterance.text) else {
                continue;
            };
            let Some(current) = &voice else {
                continue;
            };
            let result = prism.output(current, &text, utterance.interrupt);
            if result == PRISM_OK {
                continue;
            }
            // The screen reader was probably closed; look for another voice.
            log_line(&format!("Prism {} failed: {result}", current.name));
            (prism.free)(current.backend);
            voice = None;
            selected_at = Some(Instant::now());
            reselect(&prism, wanted.as_deref(), &mut voice);
            if let Some(current) = &voice {
                let result = prism.output(current, &text, utterance.interrupt);
                log_line(&format!("Prism {} retry: {result}", current.name));
            }
        }
    }
}

/// Switches to the best voice, keeping the present one when nothing changed.
unsafe fn reselect(prism: &Prism, wanted: Option<&str>, voice: &mut Option<Voice>) {
    let Some(best) = prism.select(wanted) else {
        if voice.is_none() {
            log_line("Prism found no screen reader or voice");
        }
        return;
    };
    if voice
        .as_ref()
        .is_some_and(|current| current.name == best.name)
    {
        (prism.free)(best.backend);
        return;
    }
    log_line(&format!(
        "Prism speaks through {} screen_reader_or_chosen={}",
        best.name, best.settled
    ));
    if let Some(previous) = voice.replace(best) {
        (prism.free)(previous.backend);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prism_config_matches_version_4() {
        assert_eq!(std::mem::size_of::<PrismConfig>(), 56);
        assert_eq!(
            std::mem::offset_of!(PrismConfig, availability_baseline_callback),
            48
        );
    }

    #[test]
    fn only_messages_that_would_be_cut_off_are_dropped() {
        let say = |text: &str, interrupt| Utterance {
            text: text.to_string(),
            interrupt,
        };
        let kept = |pending| {
            without_superseded(pending)
                .into_iter()
                .map(|utterance| utterance.text)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kept(vec![
                say("a", true),
                say("b", false),
                say("c", true),
                say("d", false)
            ]),
            ["c", "d"]
        );
        assert_eq!(kept(vec![say("a", false), say("b", false)]), ["a", "b"]);
    }
}
