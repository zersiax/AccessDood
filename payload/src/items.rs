//! Equipment screen and Items commands.

use super::*;

pub(crate) const ITEMS_SCREEN_INITIALIZE_OFFSET: usize = 0x28_A3C0;

pub(crate) const ITEMS_SCREEN_INITIALIZE_PATCH_LEN: usize = 14;

pub(crate) const ITEM_COMMAND_ACTIVE_OFFSET: usize = 0x91;

pub(crate) const ITEM_COMMAND_ENTRIES_PTR_OFFSET: usize = 0xB0;

pub(crate) const ITEM_COMMAND_COUNT_OFFSET: usize = 0xB8;

pub(crate) const ITEM_COMMAND_CAPACITY_OFFSET: usize = 0xBC;

pub(crate) const ITEM_COMMAND_SELECTED_OFFSET: usize = 0xC4;

pub(crate) const ITEM_COMMAND_ENTRY_STRIDE: usize = 0x10;

pub(crate) const ITEM_COMMAND_ENTRY_DISABLED_OFFSET: usize = 0x05;

pub(crate) const ITEM_COMMAND_ENTRY_LABEL_ID_OFFSET: usize = 0x08;

pub(crate) const ITEM_COMMAND_ENTRY_HELP_ID_OFFSET: usize = 0x0C;

pub(crate) const ITEM_COMMAND_COUNT: i32 = 4;

pub(crate) const EQUIPMENT_MAIN_MENU_STATE_OFFSET: usize = 0x14;

pub(crate) const EQUIPMENT_MAIN_MENU_ACTIVE_STATE: i32 = 6;

pub(crate) const EQUIPMENT_MAIN_MENU_CHILD_OFFSET: usize = 0x98;

pub(crate) const EQUIPMENT_VTABLE_OFFSET: usize = 0x98_9A50;

const BATTLE_EQUIPMENT_CONTROLLER_KIND: i32 = 4;

const BATTLE_EQUIPMENT_CHILD_OFFSET: usize = 0x4230;

const BATTLE_EQUIPMENT_IDLE_FRAMES: u64 = 10;

pub(crate) const EQUIPMENT_STATE_OFFSET: usize = 0x14;

pub(crate) const EQUIPMENT_SLOT_STATE: i32 = 0;

pub(crate) const EQUIPMENT_ITEM_LIST_STATE: i32 = 1;

const MAIN_MENU_ITEMS_STATE: i32 = 2;

pub(crate) const EQUIPMENT_SELECTED_SLOT_OFFSET: usize = 0xA0;

pub(crate) const EQUIPMENT_ITEM_LIST_CONTROL_OFFSET: usize = 0xA8;

pub(crate) const EQUIPMENT_SLOT_ITEM_BASE_OFFSET: usize = 0x29228;

pub(crate) static ITEMS_SCREEN_INITIALIZE_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static ITEMS_SCREEN_INITIALIZE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static ITEMS_SCREEN_INITIALIZE_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static ITEMS_SCREEN_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static ITEM_COMMAND_SPEECH_LAST: OnceLock<Mutex<Option<ItemCommandSpeechSnapshot>>> =
    OnceLock::new();

/// Set while the cursor is in the list of items to equip.
const EQUIPMENT_LIST_FOCUSED_OFFSET: usize = 0x3_6810;
const EQUIPMENT_LIST_SETTLE_FRAMES: u32 = 2;
/// The character as they are now, and as they would be with the focused item.
const EQUIPMENT_CURRENT_CHARACTER_OFFSET: usize = 0x2_9218;
const EQUIPMENT_PREVIEW_CHARACTER_OFFSET: usize = 0x3_20B8;

/// The list last read, and how long it has stayed the same.
static EQUIPMENT_LIST_WATCH: Mutex<EquipmentListWatch> = Mutex::new(EquipmentListWatch {
    focus: None,
    frames: 0,
    order: None,
});

/// Where the cursor is in the list of items for a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EquipmentListFocus {
    pub(crate) root: usize,
    pub(crate) slot: i32,
    pub(crate) worn_id: u32,
    /// Item record, position and count. `None` when the list is empty.
    pub(crate) item: Option<(usize, i32, i32)>,
    /// How the list is ordered, and 1 or -1 for the direction.
    pub(crate) sort: Option<(i32, i32)>,
}

/// Slots often offer the same item at the same position, so opening a list
/// always counts as a change, whatever it held last time.
#[derive(Default)]
pub(crate) struct EquipmentListWatch {
    focus: Option<EquipmentListFocus>,
    frames: u32,
    /// The order that was in use when the list was last read.
    order: Option<(i32, i32)>,
}

impl EquipmentListWatch {
    /// True once per change, when the list has settled.
    pub(crate) fn observe(&mut self, focus: Option<EquipmentListFocus>) -> bool {
        self.frames = if focus == self.focus {
            self.frames.saturating_add(1)
        } else {
            1
        };
        self.focus = focus;
        self.focus.is_some() && self.frames == EQUIPMENT_LIST_SETTLE_FRAMES
    }

    /// How the list is sorted, if that changed since it was last read.
    pub(crate) fn take_new_order(&mut self) -> Option<String> {
        let order = self.focus.as_ref()?.sort?;
        let previous = self.order.replace(order);
        (previous.is_some() && previous != Some(order))
            .then(|| equipment_sort_label(order))
            .flatten()
    }
}

pub(crate) static EQUIPMENT_SPEECH_LAST: OnceLock<Mutex<Option<EquipmentSpeechSnapshot>>> =
    OnceLock::new();

pub(crate) unsafe fn equipment_item_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    let root = active_equipment_root()?;
    let state = read_i32(root.checked_add(EQUIPMENT_STATE_OFFSET)?)?;
    let slot = read_i32(root.checked_add(EQUIPMENT_SELECTED_SLOT_OFFSET)?)?;
    let slot_label = equipment_slot_label(slot)?;
    let (item_record, item_master, label) = if state == EQUIPMENT_SLOT_STATE {
        let item_record = equipment_slot_item_record(root, slot)?;
        let item_id = read_u32(item_record.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
        if item_id == 0 {
            return Some(ContextDetailAnnouncement {
                provider: ContextDetailProvider::EquipmentItem,
                message: format!("{}, none. No item details are available.", slot_label),
            });
        }
        let (label, item_master) = item_instance_menu_label(module, item_record, false)?;
        (item_record, item_master, label)
    } else if let Some(snapshot) = empty_equipment_list_snapshot(module, root) {
        let message = empty_equipment_list_announcement(module, slot_label, &snapshot);
        let detail = equipment_slot_item_record(root, slot)
            .filter(|_| snapshot.item_id != 0)
            .and_then(|record| {
                let (label, item_master) = item_instance_menu_label(module, record, false)?;
                let detail = item_context_detail(module, record, item_master)?;
                Some(item_context_detail_message(&label, &detail))
            });
        return Some(ContextDetailAnnouncement {
            provider: ContextDetailProvider::EquipmentItem,
            message: match detail {
                Some(detail) => format!("{} {}", message, detail),
                None => message,
            },
        });
    } else if state == EQUIPMENT_ITEM_LIST_STATE {
        compact_control_selected_item(
            module,
            root.checked_add(EQUIPMENT_ITEM_LIST_CONTROL_OFFSET)?,
        )?
    } else {
        return None;
    };
    let detail = item_context_detail(module, item_record, item_master)?;
    let title = if state == EQUIPMENT_ITEM_LIST_STATE {
        format!("Candidate for {}: {}", slot_label, label)
    } else {
        format!("{}: {}", slot_label, label)
    };
    let message = item_context_detail_message(&title, &detail);
    let comparison = (state == EQUIPMENT_ITEM_LIST_STATE)
        .then(|| equipment_comparison(module, root, Some(item_record)))
        .flatten();
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::EquipmentItem,
        message: match comparison {
            Some(comparison) => format!("{} If equipped: {}", message, comparison),
            None => message,
        },
    })
}

/// The focused item in the main menu's Items screen.
pub(crate) unsafe fn items_screen_context_detail(
    module: usize,
    frame: u64,
) -> Option<ContextDetailAnnouncement> {
    if live_hub_query_ui_owner(frame) != Some(HubQueryUiOwner::MainMenu)
        || MAIN_MENU_STATE_DISPATCH_STATE.load(Ordering::SeqCst) != MAIN_MENU_ITEMS_STATE
    {
        return None;
    }
    let control = menu_detail_last_announced().lock().ok()?.as_ref()?.control;
    let selection = shop_list_selection(module, control)?;
    let (label, _) = item_instance_menu_label(module, selection.item_record, false)?;
    let detail = item_context_detail(module, selection.item_record, selection.item_master)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::ItemsScreen,
        message: item_context_detail_message(&label, &detail),
    })
}

pub(crate) fn install_items_screen_initialize_hook() -> Result<(), String> {
    if ITEMS_SCREEN_INITIALIZE_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + ITEMS_SCREEN_INITIALIZE_OFFSET) as *mut u8;
        verify_inline_hook_prefix(
            "Items screen initializer",
            target,
            &[
                0x4C, 0x8B, 0xDC, 0x49, 0x89, 0x5B, 0x20, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x56,
            ],
        )?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_items_screen_initialize as *mut c_void,
            ITEMS_SCREEN_INITIALIZE_PATCH_LEN,
        )?;
        ITEMS_SCREEN_INITIALIZE_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        ITEMS_SCREEN_INITIALIZE_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Items screen initializer hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_items_screen_initialize(root: usize) {
    let original = ITEMS_SCREEN_INITIALIZE_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let call = ITEMS_SCREEN_INITIALIZE_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let previous = ITEMS_SCREEN_ROOT.swap(root, Ordering::SeqCst);
    if call <= 3 || previous != root {
        log_line(&format!(
            "Items screen captured call={} frame={} root=0x{:X}",
            call,
            PRESENT_FRAMES.load(Ordering::SeqCst),
            root
        ));
    }
}

pub(crate) fn item_command_speech_last() -> &'static Mutex<Option<ItemCommandSpeechSnapshot>> {
    ITEM_COMMAND_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn equipment_speech_last() -> &'static Mutex<Option<EquipmentSpeechSnapshot>> {
    EQUIPMENT_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn item_command_catalog_entry(
    selected: i32,
) -> Option<(u32, u32, &'static str, &'static str)> {
    match selected {
        0 => Some((0x292E, 0x2931, "Use", "Item will be used.")),
        1 => Some((0x292F, 0x2932, "Discard", "Item will be discarded.")),
        2 => Some((0x2930, 0x2933, "Hold", "Item will be held.")),
        3 => Some((
            0x2D44,
            0x2948,
            "Innocents",
            "Check the Innocents inside the item.",
        )),
        _ => None,
    }
}

pub(crate) fn format_item_command_selection(
    label: &str,
    help: &str,
    selected: i32,
    count: i32,
    unavailable: bool,
) -> Option<String> {
    if selected < 0 || count <= 0 || selected >= count {
        return None;
    }
    let label = label
        .trim()
        .trim_end_matches(|character: char| matches!(character, '.' | '!' | '?'));
    if label.is_empty() {
        return None;
    }
    let mut message = format!("{}, {} of {}.", label, selected + 1, count);
    if unavailable {
        message.push_str(" Unavailable.");
    }
    let help = help.trim();
    if !help.is_empty() {
        message.push(' ');
        message.push_str(help);
        if !help.ends_with('.') && !help.ends_with('!') && !help.ends_with('?') {
            message.push('.');
        }
    }
    Some(message)
}

pub(crate) fn reset_item_command_speech() {
    if let Ok(mut last) = item_command_speech_last().lock() {
        *last = None;
    }
}

pub(crate) unsafe fn current_item_command_snapshot(
    root: usize,
) -> Option<ItemCommandSpeechSnapshot> {
    if root < 0x10000 || read_u8(root.checked_add(ITEM_COMMAND_ACTIVE_OFFSET)?)? != 1 {
        return None;
    }
    let entries = read_usize(root.checked_add(ITEM_COMMAND_ENTRIES_PTR_OFFSET)?)?;
    let count = read_i32(root.checked_add(ITEM_COMMAND_COUNT_OFFSET)?)?;
    let capacity = read_i32(root.checked_add(ITEM_COMMAND_CAPACITY_OFFSET)?)?;
    let selected = read_i32(root.checked_add(ITEM_COMMAND_SELECTED_OFFSET)?)?;
    if entries < 0x10000
        || count != ITEM_COMMAND_COUNT
        || capacity < count
        || capacity > 32
        || !(0..count).contains(&selected)
        || !is_readable_range(
            entries,
            (count as usize).checked_mul(ITEM_COMMAND_ENTRY_STRIDE)?,
        )
    {
        return None;
    }

    for index in 0..count {
        let (expected_label, expected_help, _, _) = item_command_catalog_entry(index)?;
        let entry = entries.checked_add(index as usize * ITEM_COMMAND_ENTRY_STRIDE)?;
        if read_u32(entry.checked_add(ITEM_COMMAND_ENTRY_LABEL_ID_OFFSET)?)? != expected_label
            || read_u32(entry.checked_add(ITEM_COMMAND_ENTRY_HELP_ID_OFFSET)?)? != expected_help
        {
            return None;
        }
    }

    let entry = entries.checked_add(selected as usize * ITEM_COMMAND_ENTRY_STRIDE)?;
    let label_id = read_u32(entry.checked_add(ITEM_COMMAND_ENTRY_LABEL_ID_OFFSET)?)?;
    let help_id = read_u32(entry.checked_add(ITEM_COMMAND_ENTRY_HELP_ID_OFFSET)?)?;
    let unavailable = match read_u8(entry.checked_add(ITEM_COMMAND_ENTRY_DISABLED_OFFSET)?)? {
        0 => false,
        1 => true,
        _ => return None,
    };
    Some(ItemCommandSpeechSnapshot {
        root,
        selected,
        label_id,
        help_id,
        unavailable,
    })
}

pub(crate) fn poll_item_command_speech(frame: u64) {
    let root = ITEMS_SCREEN_ROOT.load(Ordering::SeqCst);
    let snapshot = unsafe { current_item_command_snapshot(root) };
    let Some(snapshot) = snapshot else {
        reset_item_command_speech();
        return;
    };
    let changed = if let Ok(mut last) = item_command_speech_last().lock() {
        let changed = last.as_ref() != Some(&snapshot);
        *last = Some(snapshot.clone());
        changed
    } else {
        false
    };
    if !changed {
        return;
    }

    let Some((_, _, fallback_label, fallback_help)) = item_command_catalog_entry(snapshot.selected)
    else {
        return;
    };
    let (label, help) = unsafe {
        (
            lookup_english_text_by_id(snapshot.label_id)
                .unwrap_or_else(|| fallback_label.to_string()),
            lookup_english_text_by_id(snapshot.help_id)
                .map(|text| normalize_dialogue_message(&text))
                .unwrap_or_else(|| fallback_help.to_string()),
        )
    };
    let Some(message) = format_item_command_selection(
        &label,
        &help,
        snapshot.selected,
        ITEM_COMMAND_COUNT,
        snapshot.unavailable,
    ) else {
        return;
    };
    if let Ok(mut pending) = pending_main_menu_speech().lock() {
        *pending = None;
    }
    let spoken = speak(&message, true);
    log_line(&format!(
        "item_command_speak frame={} root=0x{:X} selected={} count={} label_id=0x{:X} help_id=0x{:X} unavailable={} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.selected,
        ITEM_COMMAND_COUNT,
        snapshot.label_id,
        snapshot.help_id,
        snapshot.unavailable,
        spoken,
        message
    ));
}

pub(crate) fn equipment_slot_label(slot: i32) -> Option<&'static str> {
    match slot {
        0 => Some("Main weapon"),
        1 => Some("Sub weapon"),
        2 => Some("Armor 1"),
        3 => Some("Armor 2"),
        4 => Some("Armor 3"),
        _ => None,
    }
}

unsafe fn main_menu_equipment_root() -> Option<usize> {
    let main_menu = MAIN_MENU_PTR.load(Ordering::SeqCst);
    if main_menu < 0x10000
        || read_i32(main_menu.checked_add(EQUIPMENT_MAIN_MENU_STATE_OFFSET)?)
            != Some(EQUIPMENT_MAIN_MENU_ACTIVE_STATE)
    {
        return None;
    }
    read_usize(main_menu.checked_add(EQUIPMENT_MAIN_MENU_CHILD_OFFSET)?)
}

/// The controller keeps its last kind after closing, so it must also have run
/// just now.
pub(crate) fn battle_equipment_is_open(kind: i32, last_run_frame: u64, frame: u64) -> bool {
    kind == BATTLE_EQUIPMENT_CONTROLLER_KIND
        && last_run_frame != 0
        && frame.saturating_sub(last_run_frame) <= BATTLE_EQUIPMENT_IDLE_FRAMES
}

/// The Equipment command in battle opens the same screen as the main menu, but
/// inside the controller that also shows the skill list.
unsafe fn battle_equipment_root(module: usize) -> Option<usize> {
    active_battle_manager(module)?;
    let controller = BATTLE_SKILL_CONTROLLER.load(Ordering::SeqCst);
    if controller < 0x10000 {
        return None;
    }
    let kind = read_i32(controller.checked_add(BATTLE_SKILL_CONTROLLER_KIND_OFFSET)?)?;
    battle_equipment_is_open(
        kind,
        BATTLE_SKILL_DISPATCH_FRAME.load(Ordering::SeqCst),
        PRESENT_FRAMES.load(Ordering::SeqCst),
    )
    .then(|| controller.checked_add(BATTLE_EQUIPMENT_CHILD_OFFSET))?
}

pub(crate) unsafe fn active_equipment_root() -> Option<usize> {
    let module = module_base().ok()?;
    let root = main_menu_equipment_root().or_else(|| battle_equipment_root(module))?;
    if root < 0x10000
        || read_usize(root) != module.checked_add(EQUIPMENT_VTABLE_OFFSET)
        || !read_i32(root.checked_add(EQUIPMENT_STATE_OFFSET)?)
            .map(|state| matches!(state, EQUIPMENT_SLOT_STATE | EQUIPMENT_ITEM_LIST_STATE))
            .unwrap_or(false)
        || !read_i32(root.checked_add(EQUIPMENT_SELECTED_SLOT_OFFSET)?)
            .map(|slot| (0..CHARACTER_EQUIPMENT_SLOT_COUNT as i32).contains(&slot))
            .unwrap_or(false)
    {
        return None;
    }
    Some(root)
}

pub(crate) unsafe fn equipment_slot_item_record(root: usize, slot: i32) -> Option<usize> {
    let slot = usize::try_from(slot).ok()?;
    if slot >= CHARACTER_EQUIPMENT_SLOT_COUNT {
        return None;
    }
    let record = root
        .checked_add(EQUIPMENT_SLOT_ITEM_BASE_OFFSET)?
        .checked_add(slot.checked_mul(ITEM_INSTANCE_RECORD_SIZE)?)?;
    is_readable_range(record, ITEM_INSTANCE_RECORD_SIZE).then_some(record)
}

pub(crate) unsafe fn equipment_slot_snapshot(
    module: usize,
    root: usize,
) -> Option<EquipmentSpeechSnapshot> {
    if read_i32(root.checked_add(EQUIPMENT_STATE_OFFSET)?)? != EQUIPMENT_SLOT_STATE {
        return None;
    }
    equipped_item_snapshot(module, root)
}

unsafe fn equipped_item_snapshot(module: usize, root: usize) -> Option<EquipmentSpeechSnapshot> {
    let slot = read_i32(root.checked_add(EQUIPMENT_SELECTED_SLOT_OFFSET)?)?;
    let record = equipment_slot_item_record(root, slot)?;
    let item_id = read_u32(record.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
    let label = if item_id == 0 {
        "none".to_string()
    } else {
        item_instance_menu_label(module, record, false)
            .map(|(label, _)| label)
            .unwrap_or_else(|| format!("Item {}", item_id))
    };
    Some(EquipmentSpeechSnapshot {
        root,
        slot,
        item_id,
        label,
    })
}

/// The slot whose list of items to equip is open but has nothing in it.
unsafe fn empty_equipment_list_snapshot(
    module: usize,
    root: usize,
) -> Option<EquipmentSpeechSnapshot> {
    if read_i32(root.checked_add(EQUIPMENT_STATE_OFFSET)?)? != EQUIPMENT_ITEM_LIST_STATE
        || read_u8(root.checked_add(EQUIPMENT_LIST_FOCUSED_OFFSET)?)? != 1
    {
        return None;
    }
    let control = root.checked_add(EQUIPMENT_ITEM_LIST_CONTROL_OFFSET)?;
    if read_usize(control)? != module.checked_add(SHOP_ITEM_LIST_VTABLE_OFFSET)? {
        return None;
    }
    let filtered = read_u8(control.checked_add(SHOP_LIST_FILTER_ACTIVE_OFFSET)?)? != 0;
    let count = read_i32(control.checked_add(if filtered {
        SHOP_LIST_FILTERED_COUNT_OFFSET
    } else {
        0x0C
    })?)?;
    if count != 0 {
        return None;
    }
    equipped_item_snapshot(module, root)
}

/// Only the values that differ, such as "DEF 20 to 24, SPD 10 to 9".
pub(crate) fn equipment_stat_changes(
    current: &CharacterStatusDetail,
    preview: &CharacterStatusDetail,
) -> Option<String> {
    const STATS: [&str; 8] = ["HP", "SP", "ATK", "DEF", "INT", "RES", "HIT", "SPD"];
    const MOVEMENT: [&str; 6] = [
        "move",
        "jump",
        "attack range",
        "throw",
        "counters",
        "critical",
    ];
    const ELEMENTS: [&str; 4] = ["fire", "water", "wind", "star"];
    const WEAPONS: [&str; 8] = [
        "fist", "sword", "spear", "bow", "gun", "axe", "staff", "monster",
    ];
    fn push(changes: &mut Vec<String>, label: &str, suffix: &str, from: i64, to: i64) {
        if from != to {
            changes.push(format!(
                "{} {} to {}{}",
                label,
                item_spoken_number(from),
                item_spoken_number(to),
                suffix
            ));
        }
    }
    let mut changes = Vec::new();
    for (index, label) in STATS.iter().enumerate() {
        push(
            &mut changes,
            label,
            "",
            current.stats[index],
            preview.stats[index],
        );
    }
    for (index, label) in MOVEMENT.iter().enumerate() {
        push(
            &mut changes,
            label,
            if index == 5 { " percent" } else { "" },
            i64::from(current.movement[index]),
            i64::from(preview.movement[index]),
        );
    }
    for (index, label) in ELEMENTS.iter().enumerate() {
        push(
            &mut changes,
            &format!("{} resistance", label),
            " percent",
            i64::from(current.elemental_resistances[index]),
            i64::from(preview.elemental_resistances[index]),
        );
    }
    for (index, label) in WEAPONS.iter().enumerate() {
        push(
            &mut changes,
            &format!("{} resistance", label),
            " percent",
            i64::from(current.weapon_resistances[index]),
            i64::from(preview.weapon_resistances[index]),
        );
    }
    (!changes.is_empty()).then(|| changes.join(", "))
}

/// What the item list's comparison shows. `item_record` is the focused item, or
/// `None` when the list is empty and confirming would take the item off.
unsafe fn equipment_comparison(
    module: usize,
    root: usize,
    item_record: Option<usize>,
) -> Option<String> {
    if read_i32(root.checked_add(EQUIPMENT_STATE_OFFSET)?)? != EQUIPMENT_ITEM_LIST_STATE
        || read_u8(root.checked_add(EQUIPMENT_LIST_FOCUSED_OFFSET)?)? != 1
    {
        return None;
    }
    let slot = usize::try_from(read_i32(root.checked_add(EQUIPMENT_SELECTED_SLOT_OFFSET)?)?)
        .ok()
        .filter(|slot| *slot < CHARACTER_EQUIPMENT_SLOT_COUNT)?;
    let current = root.checked_add(EQUIPMENT_CURRENT_CHARACTER_OFFSET)?;
    let preview = root.checked_add(EQUIPMENT_PREVIEW_CHARACTER_OFFSET)?;
    let worn = preview
        .checked_add(CHARACTER_EQUIPMENT_BASE_OFFSET)?
        .checked_add(slot.checked_mul(ITEM_INSTANCE_RECORD_SIZE)?)?;
    // The preview keeps the old item when the character can't wear the new one.
    let identity = |record: usize| {
        Some((
            read_u32(record.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?,
            read_i16(record.checked_add(ITEM_INSTANCE_LEVEL_OFFSET)?)?,
        ))
    };
    let matches = match item_record {
        Some(record) => identity(record)? == identity(worn)?,
        None => identity(worn)?.0 == 0,
    };
    if !matches {
        return None;
    }
    let current = character_status_detail(module, current)?;
    let preview = character_status_detail(module, preview)?;
    Some(match equipment_stat_changes(&current, &preview) {
        Some(changes) => format!("{}.", changes),
        None => "No stat changes.".to_string(),
    })
}

unsafe fn empty_equipment_list_announcement(
    module: usize,
    slot_label: &str,
    snapshot: &EquipmentSpeechSnapshot,
) -> String {
    let message = empty_equipment_list_message(slot_label, snapshot);
    match (snapshot.item_id != 0)
        .then(|| equipment_comparison(module, snapshot.root, None))
        .flatten()
    {
        Some(changes) => format!("{} {}", message, changes),
        None => message,
    }
}

pub(crate) fn empty_equipment_list_message(
    slot_label: &str,
    snapshot: &EquipmentSpeechSnapshot,
) -> String {
    if snapshot.item_id == 0 {
        format!("{}. You have nothing to equip here.", slot_label)
    } else {
        format!(
            "{}. You have nothing else to equip here. Confirm takes off {}.",
            slot_label, snapshot.label
        )
    }
}

const EQUIPMENT_SORT_DIRECTION_OFFSET: usize = 0xA0_296C;
const EQUIPMENT_SORT_KIND_OFFSET: usize = 0x557_4AF8;

unsafe fn equipment_list_sort(module: usize) -> Option<(i32, i32)> {
    Some((
        read_i32(module.checked_add(EQUIPMENT_SORT_KIND_OFFSET)?)?,
        read_i32(module.checked_add(EQUIPMENT_SORT_DIRECTION_OFFSET)?)?,
    ))
}

pub(crate) fn equipment_sort_label((kind, direction): (i32, i32)) -> Option<String> {
    let label = match kind {
        0 => "type",
        1 => "rarity",
        2 => "level",
        3 => "Item World floor",
        4 => "number of Innocents",
        _ => return None,
    };
    let reversed = if direction < 0 { ", reversed" } else { "" };
    Some(format!("Sorted by {label}{reversed}."))
}

unsafe fn equipment_list_focus(module: usize, root: usize) -> Option<EquipmentListFocus> {
    if let Some(worn) = empty_equipment_list_snapshot(module, root) {
        return Some(EquipmentListFocus {
            root,
            slot: worn.slot,
            worn_id: worn.item_id,
            item: None,
            sort: None,
        });
    }
    if read_i32(root.checked_add(EQUIPMENT_STATE_OFFSET)?)? != EQUIPMENT_ITEM_LIST_STATE
        || read_u8(root.checked_add(EQUIPMENT_LIST_FOCUSED_OFFSET)?)? != 1
    {
        return None;
    }
    let slot = read_i32(root.checked_add(EQUIPMENT_SELECTED_SLOT_OFFSET)?)?;
    let worn = equipment_slot_item_record(root, slot)?;
    let selection = shop_list_selection(
        module,
        root.checked_add(EQUIPMENT_ITEM_LIST_CONTROL_OFFSET)?,
    )?;
    Some(EquipmentListFocus {
        root,
        slot,
        worn_id: read_u32(worn.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?,
        item: Some((selection.item_record, selection.selected, selection.count)),
        sort: equipment_list_sort(module),
    })
}

/// True when the Equip screen reads this list itself.
pub(crate) unsafe fn equipment_list_owns_control(module: usize, control: usize) -> bool {
    active_equipment_root().is_some_and(|root| {
        root.checked_add(EQUIPMENT_ITEM_LIST_CONTROL_OFFSET) == Some(control)
            && equipment_list_focus(module, root).is_some()
    })
}

unsafe fn equipment_list_message(module: usize, focus: &EquipmentListFocus) -> Option<String> {
    let Some((record, selected, count)) = focus.item else {
        let snapshot = empty_equipment_list_snapshot(module, focus.root)?;
        let slot_label = equipment_slot_label(snapshot.slot)?;
        return Some(empty_equipment_list_announcement(
            module, slot_label, &snapshot,
        ));
    };
    let (label, item_master) = item_instance_menu_label(module, record, false)?;
    let detail = [
        equipment_comparison(module, focus.root, Some(record)),
        item_master_localized_description(module, item_master),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    Some(format_generic_menu_speech(
        &label,
        selected,
        count,
        (!detail.is_empty()).then_some(detail.as_str()),
    ))
}

fn poll_equipment_list(frame: u64) {
    let Ok(module) = module_base() else {
        return;
    };
    let focus =
        unsafe { active_equipment_root().and_then(|root| equipment_list_focus(module, root)) };
    let (due, new_order) = EQUIPMENT_LIST_WATCH
        .lock()
        .map(|mut watch| {
            let due = watch.observe(focus.clone());
            (due, if due { watch.take_new_order() } else { None })
        })
        .unwrap_or((false, None));
    let Some(focus) = focus.filter(|_| due) else {
        return;
    };
    let Some(message) = (unsafe { equipment_list_message(module, &focus) }) else {
        log_line(&format!(
            "equipment_list_unreadable frame={} focus={:?}",
            frame, focus
        ));
        return;
    };
    let message = match new_order {
        Some(order) => format!("{order} {message}"),
        None => message,
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "equipment_list_speech frame={} root=0x{:X} slot={} item={:?} speech={} message={:?}",
        frame, focus.root, focus.slot, focus.item, spoken, message
    ));
}

pub(crate) fn poll_equipment_speech(frame: u64) {
    poll_equipment_list(frame);
    let snapshot = unsafe {
        let Some(root) = active_equipment_root() else {
            if let Ok(mut last) = equipment_speech_last().lock() {
                *last = None;
            }
            return;
        };
        let Some(module) = module_base().ok() else {
            return;
        };
        let Some(snapshot) = equipment_slot_snapshot(module, root) else {
            if let Ok(mut last) = equipment_speech_last().lock() {
                *last = None;
            }
            return;
        };
        snapshot
    };

    let changed = if let Ok(mut last) = equipment_speech_last().lock() {
        let changed = last.as_ref() != Some(&snapshot);
        *last = Some(snapshot.clone());
        changed
    } else {
        false
    };
    if !changed {
        return;
    }

    let Some(slot_label) = equipment_slot_label(snapshot.slot) else {
        return;
    };
    let message = format!("{}, {}.", slot_label, snapshot.label);
    if let Ok(mut pending) = pending_main_menu_speech().lock() {
        *pending = None;
    }
    let spoken = speak(&message, true);
    log_line(&format!(
        "equipment_slot_speech frame={} root=0x{:X} slot={} item_id={} speech={} message={:?}",
        frame, snapshot.root, snapshot.slot, snapshot.item_id, spoken, message
    ));
}

pub(crate) fn summarize_snapshot_ascii(
    bytes: &[u8],
    base_offset: usize,
    max_runs: usize,
    max_run_len: usize,
) -> String {
    let mut runs = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() && runs.len() < max_runs {
        while index < bytes.len() && !is_printable_ascii(bytes[index]) {
            index += 1;
        }
        let run_start = index;
        while index < bytes.len() && is_printable_ascii(bytes[index]) {
            index += 1;
        }
        let run_end = index;
        let Some(first_non_space) = bytes[run_start..run_end]
            .iter()
            .position(|byte| *byte != b' ')
        else {
            continue;
        };
        let trimmed_start = run_start + first_non_space;
        let trimmed_end = bytes[trimmed_start..run_end]
            .iter()
            .rposition(|byte| *byte != b' ')
            .map(|relative| trimmed_start + relative + 1)
            .unwrap_or(trimmed_start);
        if trimmed_end.saturating_sub(trimmed_start) < 4 {
            continue;
        }
        let text_end = trimmed_start.saturating_add(max_run_len).min(trimmed_end);
        let text = String::from_utf8_lossy(&bytes[trimmed_start..text_end]);
        let suffix = if text_end < trimmed_end { "..." } else { "" };
        runs.push(format!(
            "+0x{:X}:{:?}{}",
            base_offset.saturating_add(trimmed_start),
            text,
            suffix
        ));
    }

    if runs.is_empty() {
        "<no ascii runs>".to_string()
    } else {
        runs.join(" | ")
    }
}
