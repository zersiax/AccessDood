//! Strategy Assembly: topics, Senator List, room navigation, bribes and votes.

use super::*;

pub(crate) const STRATEGY_ASSEMBLY_EVENT_ID: i32 = 2_006_000;

pub(crate) const STRATEGY_ASSEMBLY_VTABLE_OFFSET: usize = 0x98_D1F8;

pub(crate) const STRATEGY_ASSEMBLY_CHARACTER_CONTROL_OFFSET: usize = 0x2_91E8;

/// The Assembly's own screen holds the same lists as the shared layout, but
/// this much earlier.
pub(crate) const STRATEGY_ASSEMBLY_LAYOUT_SHIFT: usize = 0x2_9148;

pub(crate) const STRATEGY_ASSEMBLY_LIVE_SIZE: usize = 0x4_0250;

pub(crate) const STRATEGY_ASSEMBLY_LIVE_CHARACTER_OFFSET: usize = 0x4_01E8;

pub(crate) const STRATEGY_ASSEMBLY_LIVE_COST_FACTOR_OFFSET: usize = 0x4_0208;

pub(crate) const STRATEGY_ASSEMBLY_COST_OFFSET: usize = 0xB_0040;

pub(crate) const STRATEGY_ASSEMBLY_COST_PROLOGUE: [u8; 16] = [
    0x44, 0x8B, 0x09, 0x4C, 0x8B, 0xD2, 0x41, 0x81, 0xF9, 0x18, 0x04, 0x00, 0x00, 0x0F, 0x84, 0xB6,
];

pub(crate) type StrategyAssemblyCostFn = unsafe extern "system" fn(usize, usize, usize) -> u32;

pub(crate) const STRATEGY_ASSEMBLY_BILL_RENDER_OFFSET: usize = 0x68_5360;

pub(crate) const STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN: usize = 17;

pub(crate) const STRATEGY_ASSEMBLY_WISH_TEXT_BASE_OFFSET: usize = 0xA0_4E90;

pub(crate) const STRATEGY_ASSEMBLY_WISH_NAME_BASE_OFFSET: usize = 0x04;

pub(crate) const STRATEGY_ASSEMBLY_WISH_TEXT_LANGUAGE_STRIDE: usize = 0x04;

pub(crate) const STRATEGY_ASSEMBLY_MAX_BILLS: i32 = 512;

pub(crate) const STRATEGY_ASSEMBLY_MAX_COST: u32 = 999_999;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_RENDER_OFFSET: usize = 0x43_FDF0;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_RENDER_PROLOGUE: [u8;
    STRATEGY_ASSEMBLY_SENATOR_RENDER_PATCH_LEN] = [
    0x48, 0x8B, 0xC4, 0x48, 0x89, 0x58, 0x10, 0x48, 0x89, 0x70, 0x18, 0x48, 0x89, 0x78, 0x20,
];

pub(crate) const STRATEGY_ASSEMBLY_RELATED_SENATOR_CONTROL_OFFSET: usize = 0xB_1628;

pub(crate) const STRATEGY_ASSEMBLY_RELATED_SENATOR_COUNT_OFFSET: usize = 0xB_1634;

pub(crate) const STRATEGY_ASSEMBLY_RELATED_SENATOR_SELECTED_OFFSET: usize = 0xB_16B8;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_MASTER_TABLE_PTR_OFFSET: usize = 0xA0_3958;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_MASTER_COUNT_OFFSET: usize = 0xA0_3960;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_MASTER_NAME_KIND_OFFSET: usize = 0x10E;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_MASTER_CLASS_OFFSET: usize = 0x10F;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_MASTER_PREFERENCE_OFFSET: usize = 0x128;

pub(crate) const STRATEGY_ASSEMBLY_SENATOR_PREFERENCE_FORMAT_STRING_ID: u32 = 0x2C8D;

pub(crate) const STRATEGY_ASSEMBLY_MAX_SENATORS: i32 = 512;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_MANAGER_PTR_OFFSET: usize = 0x07B5_8E40;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE: i32 = 1;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE: i32 = 2;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE: i32 = 4;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE: i32 = 9;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PAYMENT_STATE: i32 = 12;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_STATE_TRANSITION_OFFSET: usize = 0x49_D590;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_STATE_TRANSITION_PROLOGUE: [u8; 15] = [
    0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xEC, 0x20,
];

pub(crate) const STRATEGY_ASSEMBLY_ROOM_APPROVAL_RATE_OFFSET: usize = 0x48_A490;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_APPROVAL_RATE_PROLOGUE: [u8; 16] = [
    0x40, 0x53, 0x57, 0x41, 0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8B, 0x05, 0xA8, 0xE9, 0x6C, 0x07,
];

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PROGRESS_COUNT_OFFSET: usize = 0x1D_3990;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PROGRESS_COUNT_PROLOGUE: [u8; 16] = [
    0x48, 0x83, 0xEC, 0x08, 0x83, 0xF9, 0x18, 0x0F, 0x87, 0xF6, 0x01, 0x00, 0x00, 0x44, 0x0F, 0xB7,
];

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PROGRESS_LEVEL_OFFSET: usize = 0x1D_45A0;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PROGRESS_LEVEL_PROLOGUE: [u8; 16] = [
    0x48, 0x83, 0xEC, 0x08, 0x83, 0xF9, 0x18, 0x0F, 0x87, 0x9D, 0x00, 0x00, 0x00, 0x48, 0x63, 0xC9,
];

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PAYMENT_SCALE_OFFSET: usize = 0x99_1634;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PAY_UP_USED_OFFSET: usize = 0x07B5_8E54;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_BRIBE_CONTROL_OFFSET: usize = 0xA0C8;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_SENATOR_ROWS_OFFSET: usize = 0x1388;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_SENATOR_ROW_STRIDE: usize = 0x20;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_SENATOR_COUNT_OFFSET: usize = 0x1988;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PLAYER_SENATOR_INDEX_OFFSET: usize = 0x198C;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_VIEWPOINT_OFFSET: usize = 0x0BC0;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_SENATOR_RECORD_PTR_OFFSET: usize = 0x0408;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_EFFECTS_PTR_OFFSET: usize = 0x1380;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_EFFECT_LAST_INDEX_OFFSET: usize = 0x3030;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_EFFECT_IDS_OFFSET: usize = 0x2F30;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_DOUBLE_BRIBE_EFFECT_ID: i32 = 0x0873;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_ID_OFFSET: usize = 0x4348;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_TABLE_OFFSET: usize = 0x1067_DC8;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_RECORD_STRIDE: usize = 0x0E98;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_SLEEP_OFFSET: usize = 0x04EA;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_DRUNK_OFFSET: usize = 0x04EC;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_SPEAKERS_OFFSET: usize = 0x0506;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_COUNT: u32 = 0x028A;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_MENU_SELECTED_OFFSET: usize = 0x1A78;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PAYMENT_AMOUNT_OFFSET: usize = 0x19D0;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_PAYMENT_DIGIT_OFFSET: usize = 0x19D8;

pub(crate) const STRATEGY_ASSEMBLY_BRIBE_REACTION_STRING_IDS: [u32; 13] = [
    0x2CAE, 0x2CAF, 0x2CB0, 0x2CB1, 0x2CB2, 0x2CB3, 0x2CB4, 0x2CB5, 0x2CB6, 0x2CB7, 0x2CB8, 0x2CD1,
    0x2CD2,
];

pub(crate) const STRATEGY_ASSEMBLY_ROOM_MIN_SIZE: usize =
    STRATEGY_ASSEMBLY_ROOM_TARGET_SLOT_OFFSET + size_of::<i32>();

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_STALL_FRAMES: u64 = 45;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_COMMAND_GAP_FRAMES: u64 = 6;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_RELEASE_SETTLE_FRAMES: u64 = 6;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_WRONG_INPUT_GRACE_FRAMES: u64 = 8;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_PROGRESS_GAP_FRAMES: u64 = 30;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_PROGRESS_GRIDS: i32 = 2;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_NAVIGATION_WAYPOINT_PROGRESS_EPSILON: f32 = 0.25;

pub(crate) const STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE: usize = 24;

pub(crate) const BATTLE_TILE_SECONDARY_I16_OFFSET: usize = 0x00B6_EA30;

pub(crate) const MAP_MANAGER_PTR_GLOBAL_OFFSET: usize = 0x00BD_7B48;

pub(crate) const MAP_MANAGER_RESOURCE_ID_OFFSET: usize = 0x62E4;

pub(crate) const MAP_MANAGER_RESOURCE_STATE_OFFSET: usize = 0x67DC;

pub(crate) const ROOM_COLLISION_ACTIVE_OFFSET: usize = 0x04BD_9750;

pub(crate) const ROOM_COLLISION_WIDTH_OFFSET: usize = 0x04BD_9780;

pub(crate) const ROOM_COLLISION_HEIGHT_OFFSET: usize = 0x04BD_9784;

pub(crate) const ROOM_COLLISION_GRID_OFFSET: usize = 0x04BD_D790;

pub(crate) type StrategyAssemblyRoomStateTransitionFn = unsafe extern "system" fn(usize, i32);

pub(crate) type StrategyAssemblyRoomApprovalRateFn = unsafe extern "system" fn(usize, i64) -> u64;

pub(crate) type StrategyAssemblyRoomProgressQueryFn = unsafe extern "system" fn(i32) -> i32;

pub(crate) fn strategy_assembly_senator_automatic_row_unchanged(
    previous: &StrategyAssemblySenatorSpeechSnapshot,
    current: &StrategyAssemblySenatorSpeechSnapshot,
) -> bool {
    previous.root == current.root
        && previous.state == current.state
        && previous.control == current.control
        && previous.selected == current.selected
        && previous.count == current.count
        && previous.roster_record == current.roster_record
        && previous.senator_id == current.senator_id
        && previous.master_record == current.master_record
        && previous.name_kind == current.name_kind
        && previous.class_rank == current.class_rank
        && previous.preference == current.preference
        && previous.label == current.label
        && previous.class_label == current.class_label
        && previous.preference_text == current.preference_text
}

pub(crate) static STRATEGY_ASSEMBLY_ROOM_ACTORS: OnceLock<Mutex<Vec<StrategyAssemblyRoomActor>>> =
    OnceLock::new();

pub(crate) static STRATEGY_ASSEMBLY_ROOM_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(crate) static STRATEGY_ASSEMBLY_ROOM_NAVIGATION: OnceLock<
    Mutex<Option<StrategyAssemblyRoomNavigationState>>,
> = OnceLock::new();

pub(crate) static STRATEGY_ASSEMBLY_ROOM_ACTION_SPEECH_LAST: OnceLock<
    Mutex<Option<StrategyAssemblyRoomActionSpeechSnapshot>>,
> = OnceLock::new();

pub(crate) static STRATEGY_ASSEMBLY_BILL_RENDER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static STRATEGY_ASSEMBLY_BILL_RENDER_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRATEGY_ASSEMBLY_BILL_RENDER_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRATEGY_ASSEMBLY_SENATOR_RENDER_INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) static STRATEGY_ASSEMBLY_SENATOR_RENDER_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRATEGY_ASSEMBLY_SENATOR_RENDER_CALLS: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRATEGY_ASSEMBLY_SENATOR_RENDER_LAST_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRATEGY_ASSEMBLY_SENATOR_RENDER_LAST_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRATEGY_ASSEMBLY_RUNTIME_VTABLE: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRATEGY_ASSEMBLY_FALLBACK_ACTIVATION_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRATEGY_ASSEMBLY_FALLBACK_ROOT: AtomicUsize = AtomicUsize::new(0);

pub(crate) static STRATEGY_ASSEMBLY_FALLBACK_CONTROL_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRATEGY_ASSEMBLY_FALLBACK_BILL_COUNT: AtomicI32 = AtomicI32::new(i32::MIN);

pub(crate) static STRATEGY_ASSEMBLY_FALLBACK_BILL_SELECTED: AtomicI32 = AtomicI32::new(i32::MIN);

pub(crate) static STRATEGY_ASSEMBLY_FALLBACK_CONSUMED_CONFIRM_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static STRATEGY_ASSEMBLY_SPEECH_LAST: OnceLock<
    Mutex<Option<StrategyAssemblySpeechSnapshot>>,
> = OnceLock::new();

pub(crate) static STRATEGY_ASSEMBLY_SENATOR_SPEECH_LAST: OnceLock<
    Mutex<Option<StrategyAssemblySenatorSpeechSnapshot>>,
> = OnceLock::new();

pub(crate) fn strategy_assembly_room_actors() -> &'static Mutex<Vec<StrategyAssemblyRoomActor>> {
    STRATEGY_ASSEMBLY_ROOM_ACTORS.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn strategy_assembly_room_navigation(
) -> &'static Mutex<Option<StrategyAssemblyRoomNavigationState>> {
    STRATEGY_ASSEMBLY_ROOM_NAVIGATION.get_or_init(|| Mutex::new(None))
}

pub(crate) fn clear_strategy_assembly_room_navigation() {
    if let Ok(mut navigation) = strategy_assembly_room_navigation().lock() {
        *navigation = None;
    }
}

pub(crate) fn clear_strategy_assembly_room_actor_selection() {
    STRATEGY_ASSEMBLY_ROOM_SELECTED.store(usize::MAX, Ordering::SeqCst);
    clear_strategy_assembly_room_navigation();
    if let Ok(mut actors) = strategy_assembly_room_actors().lock() {
        actors.clear();
    }
}

pub(crate) fn cycled_strategy_assembly_room_actor_index(
    candidates: &[StrategyAssemblyRoomActor],
    previous: Option<&StrategyAssemblyRoomActor>,
    step: i8,
) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }
    if step == 0 {
        return previous
            .and_then(|previous| {
                candidates.iter().position(|candidate| {
                    candidate.slot == previous.slot
                        && candidate.character_id == previous.character_id
                })
            })
            .or(Some(0));
    }
    let current = previous.and_then(|previous| {
        candidates.iter().position(|candidate| {
            candidate.slot == previous.slot && candidate.character_id == previous.character_id
        })
    });
    current
        .map(|index| {
            if step < 0 {
                (index + candidates.len() - 1) % candidates.len()
            } else {
                (index + 1) % candidates.len()
            }
        })
        .or_else(|| {
            if step < 0 {
                Some(candidates.len() - 1)
            } else {
                Some(0)
            }
        })
}

pub(crate) fn is_strategy_assembly_room_senator_name(name: &str) -> bool {
    name.strip_prefix("Sen.").is_some_and(|suffix| {
        suffix
            .trim()
            .chars()
            .any(|character| character.is_alphanumeric())
    })
}

pub(crate) fn strategy_assembly_room_viewpoint_band(viewpoint: i16) -> u8 {
    match viewpoint {
        i16::MIN..=-40 => 0,
        -39..=-26 => 1,
        -25..=-16 => 2,
        -15..=-11 => 3,
        -10..=-5 => 4,
        -4..=4 => 5,
        5..=10 => 6,
        11..=15 => 7,
        16..=25 => 8,
        26..=39 => 9,
        40..=i16::MAX => 10,
    }
}

pub(crate) fn strategy_assembly_room_viewpoint_string_id(viewpoint: i16) -> u32 {
    0x2C81 + u32::from(strategy_assembly_room_viewpoint_band(viewpoint))
}

pub(crate) fn strategy_assembly_room_viewpoint_fallback_label(viewpoint: i16) -> &'static str {
    const LABELS: [&str; 11] = [
        "Loathe",
        "Total Opposition",
        "Strongly Against",
        "Against",
        "Leaning No",
        "Either Way",
        "Leaning Yes",
        "In Favor Of",
        "Strongly For",
        "Total Support",
        "Love",
    ];
    LABELS[strategy_assembly_room_viewpoint_band(viewpoint) as usize]
}

pub(crate) fn strategy_assembly_room_base_yes_chance(viewpoint: i16) -> u8 {
    (i32::from(viewpoint) + 50).clamp(2, 97) as u8
}

pub(crate) fn strategy_assembly_bribe_item_category(item_type: u8) -> u8 {
    const NORMALIZED_ITEM_CATEGORY_MASK: u64 = 0x0000_0002_3840_0000;
    if item_type == 9 {
        8
    } else if item_type < 0x22 && ((NORMALIZED_ITEM_CATEGORY_MASK >> u32::from(item_type)) & 1) != 0
    {
        0x14
    } else {
        item_type
    }
}

pub(crate) fn strategy_assembly_bribe_preference_category(preference: u8) -> u8 {
    if preference == 9 {
        8
    } else {
        preference
    }
}

pub(crate) fn strategy_assembly_bribe_base_delta(rarity: u8, preference_matches: bool) -> i32 {
    let tier = match rarity {
        0..=24 => 0,
        25..=49 => 1,
        50..=99 => 2,
        100..=u8::MAX => 3,
    };
    if preference_matches {
        [3, 5, 10, 20][tier]
    } else {
        [-3, 3, 5, 10][tier]
    }
}

pub(crate) fn strategy_assembly_bribe_reaction_index(
    item_id: u32,
    delta: Option<i32>,
    sobering_item_applies: bool,
) -> Option<usize> {
    match item_id {
        0x824 => Some(7),
        0x821 => Some(8),
        0x823 => Some(9),
        0x822 if sobering_item_applies => Some(10),
        0x81A => Some(11),
        0x825 => Some(12),
        _ => delta.map(|delta| match delta {
            10..=i32::MAX => 4,
            5..=9 => 3,
            3..=4 => 2,
            -3..=2 => 1,
            i32::MIN..=-4 => 0,
        }),
    }
}

pub(crate) fn strategy_assembly_bribe_reaction_fallback(index: usize) -> String {
    const LABELS: [&str; 13] = [
        "Does Not Want",
        "Not Very Interested",
        "Slightly Interested",
        "Interested",
        "Must Have!",
        "Not Interested",
        "Exactly What They Wanted",
        "Putting to Sleep",
        "Throwing Bomb",
        "Getting Drunk",
        "Sobering Up",
        "You won't know until you open it.",
        "Double your voice.",
    ];
    LABELS
        .get(index)
        .copied()
        .unwrap_or("Unknown reaction")
        .to_string()
}

pub(crate) fn format_strategy_assembly_bribe_delta(delta: i32) -> String {
    match delta.cmp(&0) {
        std::cmp::Ordering::Greater => format!(" Opinion plus {}.", delta),
        std::cmp::Ordering::Less => {
            format!(" Opinion minus {}.", delta.unsigned_abs())
        }
        std::cmp::Ordering::Equal => " Opinion unchanged.".to_string(),
    }
}

pub(crate) fn format_strategy_assembly_signed_delta(delta: i32) -> String {
    match delta.cmp(&0) {
        std::cmp::Ordering::Greater => format!("plus {}", delta),
        std::cmp::Ordering::Less => format!("minus {}", delta.unsigned_abs()),
        std::cmp::Ordering::Equal => "none".to_string(),
    }
}

pub(crate) fn format_strategy_assembly_drunk_bribe_deltas(normal: i32, reversed: i32) -> String {
    format!(
        " Drunkenness gives equal chances of viewpoint change {} or {}.",
        format_strategy_assembly_signed_delta(normal),
        format_strategy_assembly_signed_delta(reversed)
    )
}

pub(crate) unsafe fn strategy_assembly_room_progress_state(module: usize) -> Option<(i32, i32)> {
    let count_address = module.checked_add(STRATEGY_ASSEMBLY_ROOM_PROGRESS_COUNT_OFFSET)?;
    let level_address = module.checked_add(STRATEGY_ASSEMBLY_ROOM_PROGRESS_LEVEL_OFFSET)?;
    if read_byte_block::<16>(count_address)? != STRATEGY_ASSEMBLY_ROOM_PROGRESS_COUNT_PROLOGUE
        || read_byte_block::<16>(level_address)? != STRATEGY_ASSEMBLY_ROOM_PROGRESS_LEVEL_PROLOGUE
    {
        return None;
    }
    let progress_count: StrategyAssemblyRoomProgressQueryFn = std::mem::transmute(count_address);
    let progress_level: StrategyAssemblyRoomProgressQueryFn = std::mem::transmute(level_address);
    let progress_count = progress_count(0x11);
    let progress_level = if progress_count < 1 {
        0
    } else {
        progress_level(0x11)
    };
    Some((progress_count, progress_level))
}

pub(crate) fn strategy_assembly_room_apply_positive_bribe_progress(
    delta: i32,
    progress_count: i32,
    progress_level: i32,
    scale: f32,
) -> Option<i32> {
    if delta <= 0 {
        return Some(delta);
    }
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let numerator = if progress_count > 0 && progress_level >= 3 {
        150.0
    } else {
        100.0
    };
    Some(((numerator / scale) * delta as f32) as i32)
}

pub(crate) fn strategy_assembly_bribe_item_effect(
    item_id: u32,
    sobering_item_applies: bool,
) -> Option<&'static str> {
    match item_id {
        0x81A => Some(
            "Effect: the base result is randomly plus 10 or minus 10 viewpoint. Active positive-bribe bonuses can increase the positive result.",
        ),
        0x821 => Some(
            "Effect: clears basic conditions, including sleep and drunkenness, then lowers viewpoint by 10. Same-party senators receive a smaller viewpoint penalty. It is the only item a sleeping senator accepts.",
        ),
        0x822 if sobering_item_applies => Some(
            "Effect: clears drunkenness and the other basic conditions from this senator.",
        ),
        0x822 => Some(
            "Effect: this senator is not drunk, so Medicine acts as an ordinary bribe.",
        ),
        0x823 => Some(
            "Effect: clears other basic conditions and makes this senator drunk. Drunkenness gives a 50 percent chance to reverse each later ordinary bribe reaction and the vote determined from viewpoint.",
        ),
        0x824 => Some(
            "Effect: clears other basic conditions and puts this senator to sleep. Sleeping senators do not vote and accept no item except a Bomb.",
        ),
        0x825 => Some("Effect: doubles this senator's voting power."),
        _ => None,
    }
}

pub(crate) unsafe fn strategy_assembly_room_doubles_positive_bribes(root: usize) -> Option<bool> {
    let effects = read_usize(root.checked_add(STRATEGY_ASSEMBLY_ROOM_EFFECTS_PTR_OFFSET)?)?;
    if effects == 0 {
        return Some(false);
    }
    if effects < 0x10000 {
        return None;
    }
    let mut low = 0i32;
    let mut high = read_i32(effects.checked_add(STRATEGY_ASSEMBLY_ROOM_EFFECT_LAST_INDEX_OFFSET)?)?;
    if high < 0 {
        return Some(false);
    }
    if high > 2_048 {
        return None;
    }
    while low <= high {
        let middle = low + (high - low) / 2;
        let effect_id = read_i32(
            effects
                .checked_add(STRATEGY_ASSEMBLY_ROOM_EFFECT_IDS_OFFSET)?
                .checked_add((middle as usize).checked_mul(size_of::<i32>())?)?,
        )?;
        match effect_id.cmp(&STRATEGY_ASSEMBLY_ROOM_DOUBLE_BRIBE_EFFECT_ID) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle - 1,
            std::cmp::Ordering::Equal => return Some(true),
        }
    }
    Some(false)
}

pub(crate) unsafe fn strategy_assembly_room_character_status_active(
    base: usize,
    character: usize,
    status_offset: usize,
) -> Option<bool> {
    if character == 0 {
        return Some(false);
    }
    if character < 0x10000 {
        return None;
    }
    let trait_id = read_u32(character.checked_add(STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_ID_OFFSET)?)?;
    if trait_id >= STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_COUNT {
        return Some(false);
    }
    let flag = base
        .checked_add(STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_TABLE_OFFSET)?
        .checked_add(
            (trait_id as usize).checked_mul(STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_RECORD_STRIDE)?,
        )?
        .checked_add(status_offset)?;
    read_u8(flag).map(|value| (value as i8) > 0)
}

pub(crate) unsafe fn strategy_assembly_room_actor_status_active(
    base: usize,
    actor: usize,
    status_offset: usize,
) -> Option<bool> {
    let character = read_usize(actor.checked_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)?)?;
    strategy_assembly_room_character_status_active(base, character, status_offset)
}

pub(crate) unsafe fn strategy_assembly_sobering_item_applies(
    base: usize,
    actor: usize,
) -> Option<bool> {
    strategy_assembly_room_actor_status_active(
        base,
        actor,
        STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_DRUNK_OFFSET,
    )
}

pub(crate) unsafe fn strategy_assembly_bribe_item_delta(
    base: usize,
    root: usize,
    actor: usize,
    item: usize,
) -> Option<i32> {
    let item_id = read_u32(item.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
    if item_id == 0x81A {
        // The game randomly chooses plus or minus ten only when this box is opened.
        return None;
    }
    let item_category = strategy_assembly_bribe_item_category(read_u8(
        item.checked_add(ITEM_INSTANCE_TYPE_OFFSET)?,
    )?);
    let senator_record =
        read_usize(actor.checked_add(STRATEGY_ASSEMBLY_ROOM_SENATOR_RECORD_PTR_OFFSET)?)?;
    let preference_matches = if senator_record == 0 {
        false
    } else {
        if senator_record < 0x10000 {
            return None;
        }
        let senator_id = read_i16(senator_record)? as u16;
        let master = strategy_assembly_senator_master(base, senator_id)?;
        let preference =
            strategy_assembly_bribe_preference_category(read_u8(master.checked_add(0x128)?)?);
        preference == item_category
    };
    let mut delta = strategy_assembly_bribe_base_delta(
        read_u8(item.checked_add(ITEM_INSTANCE_RARITY_OFFSET)?)?,
        preference_matches,
    );
    delta = match item_id {
        0x817 => 5,
        0x818 => 10,
        0x819 => {
            let character = read_usize(actor.checked_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)?)?;
            if character < 0x10000 {
                return None;
            }
            if read_i16(character.checked_add(BATTLE_CHARACTER_LEVEL_OFFSET)?)? & 1 == 0 {
                5
            } else {
                -5
            }
        }
        _ => delta,
    };
    if delta > 0 && strategy_assembly_room_doubles_positive_bribes(root)? {
        delta = delta.saturating_mul(2);
    }
    Some(delta)
}

pub(crate) unsafe fn strategy_assembly_bribe_item_detail(
    base: usize,
    root: usize,
    target_slot: usize,
    item: usize,
) -> Option<String> {
    let actor = base
        .checked_add(HUB_ACTOR_POOL_OFFSET)?
        .checked_add(target_slot.checked_mul(HUB_ACTOR_STRIDE)?)?;
    if !is_readable_range(actor, HUB_ACTOR_STRIDE) {
        return None;
    }
    let item_id = read_u32(item.checked_add(ITEM_INSTANCE_ID_OFFSET)?)?;
    let delta = strategy_assembly_bribe_item_delta(base, root, actor, item);
    let target_drunk = strategy_assembly_sobering_item_applies(base, actor)?;
    let sobering_item_applies = item_id == 0x822 && target_drunk;
    let reaction_index =
        strategy_assembly_bribe_reaction_index(item_id, delta, sobering_item_applies)?;
    let reaction = localized_ui_string_by_id(
        base,
        *STRATEGY_ASSEMBLY_BRIBE_REACTION_STRING_IDS.get(reaction_index)?,
    )
    .unwrap_or_else(|| strategy_assembly_bribe_reaction_fallback(reaction_index));
    let reaction = reaction.trim().trim_end_matches('.');
    if reaction.is_empty() {
        return None;
    }
    let mut detail = String::new();
    push_sentence(&mut detail, reaction);
    if reaction_index <= 4 {
        if let Some(delta) = delta {
            let progress = strategy_assembly_room_progress_state(base).and_then(
                |(progress_count, progress_level)| {
                    read_f32_scalar_at(
                        base.checked_add(STRATEGY_ASSEMBLY_ROOM_PAYMENT_SCALE_OFFSET)?,
                    )
                    .map(|scale| (progress_count, progress_level, scale))
                },
            );
            let resolve_delta = |value| {
                progress
                    .and_then(|(progress_count, progress_level, scale)| {
                        strategy_assembly_room_apply_positive_bribe_progress(
                            value,
                            progress_count,
                            progress_level,
                            scale,
                        )
                    })
                    .unwrap_or(value)
            };
            if target_drunk {
                detail.push_str(&format_strategy_assembly_drunk_bribe_deltas(
                    resolve_delta(delta),
                    resolve_delta(delta.saturating_neg()),
                ));
            } else {
                detail.push_str(&format_strategy_assembly_bribe_delta(resolve_delta(delta)));
            }
        }
    }
    if let Some(effect) = strategy_assembly_bribe_item_effect(item_id, sobering_item_applies) {
        detail.push(' ');
        detail.push_str(effect);
    }
    Some(detail)
}

pub(crate) unsafe fn strategy_assembly_room_actor_viewpoint(
    base: usize,
    actor: usize,
) -> Option<(i16, String)> {
    let viewpoint = read_i16(actor.checked_add(STRATEGY_ASSEMBLY_ROOM_VIEWPOINT_OFFSET)?)?;
    if !(-120..=120).contains(&viewpoint) {
        return None;
    }
    let label =
        localized_ui_string_by_id(base, strategy_assembly_room_viewpoint_string_id(viewpoint))
            .unwrap_or_else(|| {
                strategy_assembly_room_viewpoint_fallback_label(viewpoint).to_string()
            });
    Some((viewpoint, label))
}

pub(crate) fn format_strategy_assembly_room_actor_viewpoint(
    actor: &StrategyAssemblyRoomActor,
) -> String {
    let Some(viewpoint) = actor.viewpoint else {
        return " Likely vote unavailable.".to_string();
    };
    let label = if actor.viewpoint_label.trim().is_empty() {
        strategy_assembly_room_viewpoint_fallback_label(viewpoint)
    } else {
        actor.viewpoint_label.trim().trim_end_matches('.')
    };
    format!(
        " {}, about {} percent yes.",
        label,
        strategy_assembly_room_base_yes_chance(viewpoint),
    )
}

pub(crate) fn format_strategy_assembly_room_actor_selection(
    actor: &StrategyAssemblyRoomActor,
    selected: usize,
    count: usize,
) -> String {
    let mut message = format!("{}, {}.", actor.name, actor.class_name);
    message.push_str(&format_strategy_assembly_room_actor_viewpoint(actor));
    if actor.sleeping {
        message.push_str(" Status: sleeping; this senator will not vote and accepts only a Bomb.");
    }
    if actor.drunk {
        message.push_str(
            " Status: drunk; ordinary bribe reactions and the viewpoint-based vote can reverse at random.",
        );
    }
    if actor.speakers_active {
        message.push_str(" Status: Speakers active; voting power is doubled.");
    }
    push_sentence(&mut message, &actor.preference_text);
    message.push_str(&format!(" {} of {}.", selected + 1, count));
    message
}

pub(crate) fn strategy_assembly_room_roster_target_index(
    slots: &[i32],
    player_index: i32,
    target_slot: usize,
) -> Result<usize, &'static str> {
    if player_index < -1 || player_index >= slots.len() as i32 {
        return Err("player_index_out_of_range");
    }
    let target_slot = i32::try_from(target_slot).map_err(|_| "target_slot_out_of_range")?;
    let mut matches = slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| **slot == target_slot);
    let Some((index, _)) = matches.next() else {
        return Err("target_missing_from_roster");
    };
    if matches.next().is_some() {
        return Err("target_duplicated_in_roster");
    }
    if player_index == index as i32 {
        return Err("target_is_player");
    }
    Ok(index)
}

pub(crate) fn strategy_assembly_room_movement_command_score(
    command: StrategyAssemblyRoomMovementCommand,
    delta_x: f32,
    delta_y: f32,
) -> f32 {
    let vector = command.vector();
    let length = (vector.0 * vector.0 + vector.1 * vector.1).sqrt();
    (vector.0 * delta_x + vector.1 * delta_y) / length
}

pub(crate) fn strategy_assembly_room_movement_command_for_delta(
    delta_x: f32,
    delta_y: f32,
) -> Option<StrategyAssemblyRoomMovementCommand> {
    if !delta_x.is_finite()
        || !delta_y.is_finite()
        || (delta_x.abs() < 0.05 && delta_y.abs() < 0.05)
    {
        return None;
    }
    let mut best = StrategyAssemblyRoomMovementCommand::W;
    let mut best_score = strategy_assembly_room_movement_command_score(best, delta_x, delta_y);
    for candidate in [
        StrategyAssemblyRoomMovementCommand::A,
        StrategyAssemblyRoomMovementCommand::S,
        StrategyAssemblyRoomMovementCommand::D,
        StrategyAssemblyRoomMovementCommand::WAndA,
        StrategyAssemblyRoomMovementCommand::WAndD,
        StrategyAssemblyRoomMovementCommand::AAndS,
        StrategyAssemblyRoomMovementCommand::SAndD,
    ] {
        let score = strategy_assembly_room_movement_command_score(candidate, delta_x, delta_y);
        if score > best_score {
            best = candidate;
            best_score = score;
        }
    }
    Some(best)
}

pub(crate) fn strategy_assembly_room_grid_distance(
    player_tile: (i32, i32),
    senator_tile: (i32, i32),
) -> i32 {
    player_tile
        .0
        .abs_diff(senator_tile.0)
        .max(player_tile.1.abs_diff(senator_tile.1))
        .min(i32::MAX as u32) as i32
}

pub(crate) fn format_strategy_assembly_room_grid_count(distance: i32) -> String {
    if distance == 1 {
        "1 grid".to_string()
    } else {
        format!("{} grids", distance)
    }
}

pub(crate) fn format_strategy_assembly_room_movement_keys(
    player_tile: (i32, i32),
    senator_tile: (i32, i32),
) -> String {
    let delta_x = (senator_tile.0 - player_tile.0) as f32;
    let delta_y = (senator_tile.1 - player_tile.1) as f32;
    let distance = strategy_assembly_room_grid_distance(player_tile, senator_tile);
    match strategy_assembly_room_movement_command_for_delta(delta_x, delta_y) {
        Some(command) => format!(
            "Hold {}. {} away. Guidance updates automatically.",
            command.spoken_label(),
            format_strategy_assembly_room_grid_count(distance)
        ),
        None => "Stop. You share this senator's grid coordinate.".to_string(),
    }
}

pub(crate) fn strategy_assembly_room_key_is_down(
    key: StrategyAssemblyRoomMovementKey,
    input_mask: u64,
) -> bool {
    INPUT_WATCH_KEYS
        .iter()
        .enumerate()
        .any(|(index, (_vk, name))| {
            let matches_key = match key {
                StrategyAssemblyRoomMovementKey::W => {
                    matches!(*name, "W" | "Up" | "GamepadDpadUp")
                }
                StrategyAssemblyRoomMovementKey::A => {
                    matches!(*name, "A" | "Left" | "GamepadDpadLeft")
                }
                StrategyAssemblyRoomMovementKey::S => {
                    matches!(*name, "S" | "Down" | "GamepadDpadDown")
                }
                StrategyAssemblyRoomMovementKey::D => {
                    matches!(*name, "D" | "Right" | "GamepadDpadRight")
                }
            };
            matches_key && (input_mask & (1u64 << index)) != 0
        })
}

pub(crate) fn strategy_assembly_room_command_is_down(
    command: StrategyAssemblyRoomMovementCommand,
    input_mask: u64,
) -> bool {
    let (first, second) = command.keys();
    strategy_assembly_room_key_is_down(first, input_mask)
        && second.is_none_or(|key| strategy_assembly_room_key_is_down(key, input_mask))
}

pub(crate) fn strategy_assembly_room_any_movement_key_is_down(input_mask: u64) -> bool {
    [
        StrategyAssemblyRoomMovementKey::W,
        StrategyAssemblyRoomMovementKey::A,
        StrategyAssemblyRoomMovementKey::S,
        StrategyAssemblyRoomMovementKey::D,
    ]
    .into_iter()
    .any(|key| strategy_assembly_room_key_is_down(key, input_mask))
}

pub(crate) fn strategy_assembly_room_command_is_exactly_down(
    command: StrategyAssemblyRoomMovementCommand,
    input_mask: u64,
) -> bool {
    let (first, second) = command.keys();
    [
        StrategyAssemblyRoomMovementKey::W,
        StrategyAssemblyRoomMovementKey::A,
        StrategyAssemblyRoomMovementKey::S,
        StrategyAssemblyRoomMovementKey::D,
    ]
    .into_iter()
    .all(|key| {
        let expected = key == first || second == Some(key);
        strategy_assembly_room_key_is_down(key, input_mask) == expected
    })
}

pub(crate) unsafe fn strategy_assembly_room_collision_map(
    module: usize,
) -> Option<StrategyAssemblyRoomCollisionMap> {
    if read_u8(module.checked_add(ROOM_COLLISION_ACTIVE_OFFSET)?)? == 0 {
        return None;
    }
    let width =
        usize::try_from(read_i32(module.checked_add(ROOM_COLLISION_WIDTH_OFFSET)?)?).ok()?;
    let height =
        usize::try_from(read_i32(module.checked_add(ROOM_COLLISION_HEIGHT_OFFSET)?)?).ok()?;
    if width == 0 || height == 0 || width > BATTLE_GRID_SIDE || height > BATTLE_GRID_SIDE {
        return None;
    }
    let cells = read_memory_snapshot(
        module.checked_add(ROOM_COLLISION_GRID_OFFSET)?,
        BATTLE_GRID_SIDE * BATTLE_GRID_SIDE,
    )?;
    Some(StrategyAssemblyRoomCollisionMap {
        width,
        height,
        cells,
    })
}

pub(crate) fn strategy_assembly_room_route_tile_is_walkable(
    map: &StrategyAssemblyRoomCollisionMap,
    tile: (i32, i32),
    start: (i32, i32),
    target: (i32, i32),
    occupied: &HashSet<(i32, i32)>,
    blocked: &HashSet<(i32, i32)>,
) -> bool {
    (tile == start || map.is_walkable(tile))
        && (tile == start || tile == target || !occupied.contains(&tile))
        && (tile == start || tile == target || !blocked.contains(&tile))
}

pub(crate) fn strategy_assembly_room_route(
    map: &StrategyAssemblyRoomCollisionMap,
    start: (i32, i32),
    target: (i32, i32),
    occupied: &HashSet<(i32, i32)>,
    blocked: &HashSet<(i32, i32)>,
) -> Option<Vec<(i32, i32)>> {
    if !map.contains(start) || !map.is_walkable(target) {
        return None;
    }
    if start == target {
        return Some(vec![start]);
    }

    let cell_count = BATTLE_GRID_SIDE * BATTLE_GRID_SIDE;
    let index = |tile: (i32, i32)| tile.0 as usize * BATTLE_GRID_SIDE + tile.1 as usize;
    let mut parents = vec![usize::MAX; cell_count];
    let mut visited = vec![false; cell_count];
    let mut queue = VecDeque::new();
    visited[index(start)] = true;
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let mut directions = vec![
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];
        directions.sort_by_key(|(delta_x, delta_y)| {
            let next = (current.0 + delta_x, current.1 + delta_y);
            strategy_assembly_room_grid_distance(next, target)
        });
        for (delta_x, delta_y) in directions {
            let next = (current.0 + delta_x, current.1 + delta_y);
            if !strategy_assembly_room_route_tile_is_walkable(
                map, next, start, target, occupied, blocked,
            ) {
                continue;
            }
            if delta_x != 0 && delta_y != 0 {
                let side_x = (current.0 + delta_x, current.1);
                let side_y = (current.0, current.1 + delta_y);
                if !strategy_assembly_room_route_tile_is_walkable(
                    map, side_x, start, target, occupied, blocked,
                ) || !strategy_assembly_room_route_tile_is_walkable(
                    map, side_y, start, target, occupied, blocked,
                ) {
                    continue;
                }
            }
            let next_index = index(next);
            if visited[next_index] {
                continue;
            }
            visited[next_index] = true;
            parents[next_index] = index(current);
            if next == target {
                let mut route = vec![target];
                let mut cursor = next_index;
                while cursor != index(start) {
                    cursor = parents[cursor];
                    if cursor == usize::MAX {
                        return None;
                    }
                    route.push((
                        (cursor / BATTLE_GRID_SIDE) as i32,
                        (cursor % BATTLE_GRID_SIDE) as i32,
                    ));
                }
                route.reverse();
                return Some(route);
            }
            queue.push_back(next);
        }
    }
    None
}

pub(crate) fn strategy_assembly_room_route_instruction(
    route: &[(i32, i32)],
) -> Option<(StrategyAssemblyRoomMovementCommand, (i32, i32), i32)> {
    let [start, next, ..] = route else {
        return None;
    };
    let command =
        StrategyAssemblyRoomMovementCommand::from_grid_delta(next.0 - start.0, next.1 - start.1)?;
    Some((
        command,
        *next,
        (route.len() - 1).min(i32::MAX as usize) as i32,
    ))
}

pub(crate) fn strategy_assembly_room_planned_instruction(
    map: &StrategyAssemblyRoomCollisionMap,
    start: (i32, i32),
    target: (i32, i32),
    actors: &[StrategyAssemblyRoomActor],
    target_slot: usize,
    blocked: &HashSet<(i32, i32)>,
) -> Option<(StrategyAssemblyRoomMovementCommand, (i32, i32), i32)> {
    let occupied = actors
        .iter()
        .filter(|actor| actor.slot != target_slot)
        .map(|actor| (actor.tile_x, actor.tile_y))
        .collect::<HashSet<_>>();
    strategy_assembly_room_route(map, start, target, &occupied, blocked)
        .and_then(|route| strategy_assembly_room_route_instruction(&route))
}

pub(crate) fn strategy_assembly_room_world_distance_squared(
    first: (f32, f32),
    second: (f32, f32),
) -> f32 {
    let delta_x = first.0 - second.0;
    let delta_y = first.1 - second.1;
    delta_x * delta_x + delta_y * delta_y
}

pub(crate) fn strategy_assembly_room_waypoint_distance_squared(
    player_world: (f32, f32),
    waypoint: (i32, i32),
    tile_size: f32,
) -> f32 {
    let center = (
        (waypoint.0 as f32 + 0.5) * tile_size,
        (waypoint.1 as f32 + 0.5) * tile_size,
    );
    strategy_assembly_room_world_distance_squared(player_world, center)
}

pub(crate) fn format_strategy_assembly_room_navigation_command(
    name: &str,
    command: StrategyAssemblyRoomMovementCommand,
    distance: i32,
    first_command: bool,
    route_available: bool,
) -> String {
    if first_command {
        if route_available {
            format!(
                "Route to {}. Hold {}. {} remaining.",
                name,
                command.spoken_label(),
                format_strategy_assembly_room_grid_count(distance)
            )
        } else {
            format!(
                "Guidance to {}. Hold {}. Map route unavailable; corrections are automatic.",
                name,
                command.spoken_label()
            )
        }
    } else {
        format!(
            "Hold {}. {} remaining.",
            command.spoken_label(),
            format_strategy_assembly_room_grid_count(distance)
        )
    }
}

pub(crate) fn format_strategy_assembly_room_grid_histogram(counts: HashMap<i32, usize>) -> String {
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    counts
        .into_iter()
        .take(24)
        .map(|(value, count)| format!("{}:{}", value, count))
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) unsafe fn capture_strategy_assembly_room_i16_grid(
    frame: u64,
    reason: &str,
    module: usize,
    map_id: i32,
    label: &str,
    offset: usize,
) {
    let pointer = module.saturating_add(offset);
    let cell_count = BATTLE_GRID_SIDE * BATTLE_GRID_SIDE;
    let byte_count = cell_count * std::mem::size_of::<i16>();
    if !is_readable_range(pointer, byte_count) {
        log_line(&format!(
            "strategy_assembly_room_map_grid frame={} reason={} map_id={} label={} kind=i16 offset=0x{:X} pointer=0x{:X} readable=false",
            frame, reason, map_id, label, offset, pointer
        ));
        return;
    }
    let cells = std::slice::from_raw_parts(pointer as *const i16, cell_count);
    let bytes = std::slice::from_raw_parts(pointer as *const u8, byte_count);
    let mut counts = HashMap::new();
    for value in cells {
        *counts.entry(*value as i32).or_insert(0usize) += 1;
    }
    let mut rows = Vec::new();
    for x in 0..=STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE {
        let values = (0..=STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE)
            .map(|y| cells[x * BATTLE_GRID_SIDE + y].to_string())
            .collect::<Vec<_>>()
            .join(",");
        rows.push(format!("{}:{}", x, values));
    }
    log_line(&format!(
        "strategy_assembly_room_map_grid frame={} reason={} map_id={} label={} kind=i16 offset=0x{:X} pointer=0x{:X} hash=0x{:016X} histogram=[{}] region=x0..{},y0..{} rows=[{}]",
        frame,
        reason,
        map_id,
        label,
        offset,
        pointer,
        snapshot_bytes_hash(bytes),
        format_strategy_assembly_room_grid_histogram(counts),
        STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE,
        STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE,
        rows.join("|")
    ));
}

pub(crate) unsafe fn capture_strategy_assembly_room_u8_grid(
    frame: u64,
    reason: &str,
    module: usize,
    map_id: i32,
    label: &str,
    offset: usize,
) {
    let pointer = module.saturating_add(offset);
    let cell_count = BATTLE_GRID_SIDE * BATTLE_GRID_SIDE;
    if !is_readable_range(pointer, cell_count) {
        log_line(&format!(
            "strategy_assembly_room_map_grid frame={} reason={} map_id={} label={} kind=u8 offset=0x{:X} pointer=0x{:X} readable=false",
            frame, reason, map_id, label, offset, pointer
        ));
        return;
    }
    let cells = std::slice::from_raw_parts(pointer as *const u8, cell_count);
    let mut counts = HashMap::new();
    for value in cells {
        *counts.entry(*value as i32).or_insert(0usize) += 1;
    }
    let mut rows = Vec::new();
    for x in 0..=STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE {
        let values = (0..=STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE)
            .map(|y| cells[x * BATTLE_GRID_SIDE + y].to_string())
            .collect::<Vec<_>>()
            .join(",");
        rows.push(format!("{}:{}", x, values));
    }
    log_line(&format!(
        "strategy_assembly_room_map_grid frame={} reason={} map_id={} label={} kind=u8 offset=0x{:X} pointer=0x{:X} hash=0x{:016X} histogram=[{}] region=x0..{},y0..{} rows=[{}]",
        frame,
        reason,
        map_id,
        label,
        offset,
        pointer,
        snapshot_bytes_hash(cells),
        format_strategy_assembly_room_grid_histogram(counts),
        STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE,
        STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE,
        rows.join("|")
    ));
}

pub(crate) unsafe fn capture_strategy_assembly_room_collision_grid(
    frame: u64,
    reason: &str,
    module: usize,
    map_id: i32,
) {
    let active = read_u8(module.saturating_add(ROOM_COLLISION_ACTIVE_OFFSET));
    let width = read_i32(module.saturating_add(ROOM_COLLISION_WIDTH_OFFSET));
    let height = read_i32(module.saturating_add(ROOM_COLLISION_HEIGHT_OFFSET));
    let Some(map) = strategy_assembly_room_collision_map(module) else {
        log_line(&format!(
            "strategy_assembly_room_collision_grid frame={} reason={} map_id={} active={:?} width={:?} height={:?} readable=false",
            frame, reason, map_id, active, width, height
        ));
        return;
    };
    let mut counts = HashMap::new();
    for x in 0..map.width {
        for y in 0..map.height {
            if let Some(value) = map.cells.get(x * BATTLE_GRID_SIDE + y) {
                *counts.entry(*value as i32).or_insert(0usize) += 1;
            }
        }
    }
    let max_x = map
        .width
        .saturating_sub(1)
        .min(STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE);
    let max_y = map
        .height
        .saturating_sub(1)
        .min(STRATEGY_ASSEMBLY_ROOM_MAP_PROBE_SIDE);
    let rows = (0..=max_x)
        .map(|x| {
            let values = (0..=max_y)
                .map(|y| map.cells[x * BATTLE_GRID_SIDE + y].to_string())
                .collect::<Vec<_>>()
                .join(",");
            format!("{}:{}", x, values)
        })
        .collect::<Vec<_>>();
    log_line(&format!(
        "strategy_assembly_room_collision_grid frame={} reason={} map_id={} active={:?} width={} height={} offset=0x{:X} hash=0x{:016X} histogram=[{}] region=x0..{},y0..{} rows=[{}]",
        frame,
        reason,
        map_id,
        active,
        map.width,
        map.height,
        ROOM_COLLISION_GRID_OFFSET,
        snapshot_bytes_hash(&map.cells),
        format_strategy_assembly_room_grid_histogram(counts),
        max_x,
        max_y,
        rows.join("|")
    ));
}

pub(crate) unsafe fn capture_strategy_assembly_room_map_probe(frame: u64, reason: &str) {
    let Ok(module) = module_base() else {
        log_line(&format!(
            "strategy_assembly_room_map_probe frame={} reason={} module_unavailable=true",
            frame, reason
        ));
        return;
    };
    let scene = read_u8(module.saturating_add(GAME_SCENE_KIND_GLOBAL_OFFSET)).unwrap_or(u8::MAX);
    let map_manager = read_usize(module.saturating_add(MAP_MANAGER_PTR_GLOBAL_OFFSET)).unwrap_or(0);
    let map_id = (map_manager >= 0x10000)
        .then(|| read_i16(map_manager.saturating_add(MAP_MANAGER_RESOURCE_ID_OFFSET)))
        .flatten()
        .map(|value| i32::from(value as u16))
        .unwrap_or(i32::MIN);
    let map_resource_state = (map_manager >= 0x10000)
        .then(|| read_i16(map_manager.saturating_add(MAP_MANAGER_RESOURCE_STATE_OFFSET)))
        .flatten();
    let runtime = strategy_assembly_room_runtime(module);
    let actors =
        collect_strategy_assembly_room_actors(module.saturating_add(HUB_ACTOR_POOL_OFFSET));
    let player_world = (
        read_f32_scalar_at(module.saturating_add(BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET)),
        read_f32_scalar_at(module.saturating_add(BATTLE_CURSOR_WORLD_HEIGHT_GLOBAL_OFFSET)),
        read_f32_scalar_at(module.saturating_add(BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET)),
    );
    let actor_summary = actors
        .iter()
        .map(|actor| {
            format!(
                "slot{}:{}@{},{}",
                actor.slot, actor.name, actor.tile_x, actor.tile_y
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    log_line(&format!(
        "strategy_assembly_room_map_probe frame={} reason={} active={} scene={} map_manager=0x{:X} map_manager_ptr_offset=0x{:X} map_id={} map_id_field=+0x{:X} map_resource_state={:?} runtime={:?} player_world=({:?},{:?},{:?}) senators={} actor_summary=[{}]",
        frame,
        reason,
        scene == 4 && runtime.is_some() && !actors.is_empty(),
        scene,
        map_manager,
        MAP_MANAGER_PTR_GLOBAL_OFFSET,
        map_id,
        MAP_MANAGER_RESOURCE_ID_OFFSET,
        map_resource_state,
        runtime,
        player_world.0,
        player_world.1,
        player_world.2,
        actors.len(),
        actor_summary
    ));
    if scene != 4 || runtime.is_none() || actors.is_empty() {
        return;
    }
    capture_strategy_assembly_room_collision_grid(frame, reason, module, map_id);
    capture_strategy_assembly_room_i16_grid(
        frame,
        reason,
        module,
        map_id,
        "primary_height",
        BATTLE_TILE_HEIGHT_OFFSET,
    );
    capture_strategy_assembly_room_i16_grid(
        frame,
        reason,
        module,
        map_id,
        "secondary_i16",
        BATTLE_TILE_SECONDARY_I16_OFFSET,
    );
    capture_strategy_assembly_room_u8_grid(
        frame,
        reason,
        module,
        map_id,
        "flags_or_cost",
        BATTLE_TILE_FLAGS_OFFSET,
    );
    capture_strategy_assembly_room_u8_grid(
        frame,
        reason,
        module,
        map_id,
        "surface",
        BATTLE_TILE_SURFACE_OFFSET,
    );
}

pub(crate) unsafe fn strategy_assembly_room_runtime(
    module: usize,
) -> Option<(usize, i32, Option<usize>)> {
    let root = read_usize(module.checked_add(STRATEGY_ASSEMBLY_ROOM_MANAGER_PTR_OFFSET)?)?;
    if root < 0x10000 || !is_readable_range(root, STRATEGY_ASSEMBLY_ROOM_MIN_SIZE) {
        return None;
    }
    let state = read_i32(root)?;
    if !(0..=15).contains(&state) {
        return None;
    }
    let target = read_i32(root.checked_add(STRATEGY_ASSEMBLY_ROOM_TARGET_SLOT_OFFSET)?)?;
    let target = if target == -1 {
        None
    } else {
        usize::try_from(target)
            .ok()
            .filter(|slot| *slot < HUB_ACTOR_POOL_COUNT)
    };
    Some((root, state, target))
}

pub(crate) fn strategy_assembly_room_menu_count(state: i32, pay_up_used: bool) -> Option<i32> {
    match state {
        STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE => Some(2),
        STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE => Some(if pay_up_used { 2 } else { 3 }),
        _ => None,
    }
}

pub(crate) fn strategy_assembly_room_menu_string_id(
    state: i32,
    pay_up_used: bool,
    selected: i32,
) -> Option<u32> {
    match (state, pay_up_used, selected) {
        (STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE, _, 0) => Some(0x2CB9),
        (STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE, _, 1) => Some(0x2CBA),
        (STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, false, 0)
        | (STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, true, 0) => Some(0x2CBE),
        (STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, false, 1) => Some(0x2CBF),
        (STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, false, 2)
        | (STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, true, 1) => Some(0x2CC0),
        _ => None,
    }
}

pub(crate) fn strategy_assembly_room_action_fallback_label(string_id: u32) -> Option<&'static str> {
    match string_id {
        0x2CB9 => Some("Begin the Vote"),
        0x2CBA => Some("Exit the Assembly"),
        0x2CBE => Some("Give Up"),
        0x2CBF => Some("Pay Up"),
        0x2CC0 => Some("Persuade By Force"),
        _ => None,
    }
}

pub(crate) fn strategy_assembly_room_action_description(string_id: u32) -> Option<&'static str> {
    match string_id {
        0x2CB9 => Some("End bribing and start the vote."),
        0x2CBA => Some("Leave the Assembly without holding the vote."),
        0x2CBE => Some("Accept the rejection and leave the Assembly."),
        0x2CBF => Some(
            "Open an HL offer screen. The displayed approval rate changes with the amount offered.",
        ),
        0x2CC0 => Some(
            "Start a battle against the opposing senators. Defeat every No voter to pass the bill.",
        ),
        _ => None,
    }
}

pub(crate) fn strategy_assembly_room_payment_digit_label(
    selected_digit: i32,
) -> Option<&'static str> {
    const LABELS: [&str; 13] = [
        "ones place",
        "tens place",
        "hundreds place",
        "thousands place",
        "ten-thousands place",
        "hundred-thousands place",
        "millions place",
        "ten-millions place",
        "hundred-millions place",
        "billions place",
        "ten-billions place",
        "hundred-billions place",
        "trillions place",
    ];
    usize::try_from(selected_digit)
        .ok()
        .and_then(|index| LABELS.get(index))
        .copied()
}

pub(crate) fn strategy_assembly_room_payment_divisor(
    progress_count: i32,
    progress_level: i32,
) -> i32 {
    if progress_count < 1 || progress_level < 7 {
        100
    } else {
        50
    }
}

pub(crate) unsafe fn strategy_assembly_room_payment_approval_rate(
    module: usize,
    root: usize,
    amount: i64,
) -> Option<u32> {
    let approval_address = module.checked_add(STRATEGY_ASSEMBLY_ROOM_APPROVAL_RATE_OFFSET)?;
    if read_byte_block::<16>(approval_address)? != STRATEGY_ASSEMBLY_ROOM_APPROVAL_RATE_PROLOGUE {
        return None;
    }

    let (progress_count, progress_level) = strategy_assembly_room_progress_state(module)?;
    let divisor = strategy_assembly_room_payment_divisor(progress_count, progress_level);
    let scale =
        read_f32_scalar_at(module.checked_add(STRATEGY_ASSEMBLY_ROOM_PAYMENT_SCALE_OFFSET)?)?;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let scaled_amount = ((scale / divisor as f32) * amount as f32) as i64;
    let approval: StrategyAssemblyRoomApprovalRateFn = std::mem::transmute(approval_address);
    u32::try_from(approval(root, scaled_amount))
        .ok()
        .filter(|rate| *rate <= 99)
}

pub(crate) unsafe fn build_strategy_assembly_room_action_speech_snapshot(
    module: usize,
) -> Option<StrategyAssemblyRoomActionSpeechSnapshot> {
    let (root, state, _) = strategy_assembly_room_runtime(module)?;
    if matches!(
        state,
        STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE | STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE
    ) {
        let pay_up_used =
            read_u8(module.checked_add(STRATEGY_ASSEMBLY_ROOM_PAY_UP_USED_OFFSET)?)? != 0;
        let count = strategy_assembly_room_menu_count(state, pay_up_used)?;
        let selected = read_i32(root.checked_add(STRATEGY_ASSEMBLY_ROOM_MENU_SELECTED_OFFSET)?)?;
        if selected < 0 || selected >= count {
            return None;
        }
        let string_id = strategy_assembly_room_menu_string_id(state, pay_up_used, selected)?;
        let label = localized_ui_string_by_id(module, string_id)
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| {
                strategy_assembly_room_action_fallback_label(string_id)
                    .unwrap_or("Assembly action")
                    .to_string()
            });
        return Some(StrategyAssemblyRoomActionSpeechSnapshot::Menu {
            root,
            state,
            selected,
            count,
            string_id,
            label,
        });
    }
    if state != STRATEGY_ASSEMBLY_ROOM_PAYMENT_STATE {
        return None;
    }

    let amount = read_i64(root.checked_add(STRATEGY_ASSEMBLY_ROOM_PAYMENT_AMOUNT_OFFSET)?)?;
    let current_hl = read_current_hl(module)?;
    let selected_digit = read_i32(root.checked_add(STRATEGY_ASSEMBLY_ROOM_PAYMENT_DIGIT_OFFSET)?)?;
    if !(0..=current_hl).contains(&amount) || !(0..=12).contains(&selected_digit) {
        return None;
    }
    let label = localized_ui_string_by_id(module, 0x2CC2)
        .filter(|label| !label.trim().is_empty())
        .unwrap_or_else(|| "Pay Asked Amount".to_string());
    let approval_label = localized_ui_string_by_id(module, 0x2CC3)
        .filter(|label| !label.trim().is_empty())
        .unwrap_or_else(|| "Approval Rate".to_string());
    Some(StrategyAssemblyRoomActionSpeechSnapshot::Payment {
        root,
        state,
        amount,
        current_hl,
        selected_digit,
        approval_rate: strategy_assembly_room_payment_approval_rate(module, root, amount),
        label,
        approval_label,
    })
}

/// Fills the game's "Approval Rate: %3d％" text with the number.
pub(crate) fn strategy_assembly_approval_text(template: &str, rate: u32) -> String {
    let template = template.trim().trim_end_matches('.');
    if template.contains("%3d") {
        template
            .replace("%3d", &rate.to_string())
            .replace(" ％", " percent")
            .replace('％', " percent")
    } else {
        format!("{}: {} percent", template, rate)
    }
}

pub(crate) fn format_strategy_assembly_room_payment_values(
    amount: i64,
    approval_rate: Option<u32>,
    approval_label: &str,
) -> String {
    match approval_rate {
        Some(rate) => format!(
            "{} HL. {}.",
            amount,
            strategy_assembly_approval_text(approval_label, rate)
        ),
        None => format!("{} HL. Approval rate unavailable.", amount),
    }
}

pub(crate) fn format_strategy_assembly_room_action_speech(
    previous: Option<&StrategyAssemblyRoomActionSpeechSnapshot>,
    current: &StrategyAssemblyRoomActionSpeechSnapshot,
) -> String {
    match current {
        StrategyAssemblyRoomActionSpeechSnapshot::Menu {
            selected,
            count,
            string_id,
            label,
            ..
        } => {
            let mut message = format!("{}, {} of {}.", label, selected + 1, count);
            if let Some(description) = strategy_assembly_room_action_description(*string_id) {
                message.push(' ');
                message.push_str(description);
            }
            message
        }
        StrategyAssemblyRoomActionSpeechSnapshot::Payment {
            root,
            state,
            amount,
            current_hl,
            selected_digit,
            approval_rate,
            label,
            approval_label,
        } => {
            let values = format_strategy_assembly_room_payment_values(
                *amount,
                *approval_rate,
                approval_label,
            );
            if let Some(StrategyAssemblyRoomActionSpeechSnapshot::Payment {
                root: previous_root,
                state: previous_state,
                amount: previous_amount,
                selected_digit: previous_digit,
                ..
            }) = previous
            {
                if previous_root == root && previous_state == state {
                    if previous_digit == selected_digit && previous_amount != amount {
                        return values;
                    }
                    if previous_digit != selected_digit {
                        return format!(
                            "Selected {}. {}",
                            strategy_assembly_room_payment_digit_label(*selected_digit)
                                .unwrap_or("unknown place"),
                            values
                        );
                    }
                }
            }
            format!(
                "{}. Offer {} Current HL: {}. Selected {}, digit {} of 13.",
                label,
                values,
                current_hl,
                strategy_assembly_room_payment_digit_label(*selected_digit)
                    .unwrap_or("unknown place"),
                selected_digit + 1
            )
        }
    }
}

pub(crate) fn strategy_assembly_room_action_speech_last(
) -> &'static Mutex<Option<StrategyAssemblyRoomActionSpeechSnapshot>> {
    STRATEGY_ASSEMBLY_ROOM_ACTION_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) unsafe fn poll_strategy_assembly_room_action_speech(frame: u64) {
    let snapshot = module_base()
        .ok()
        .and_then(|module| build_strategy_assembly_room_action_speech_snapshot(module));
    let message = {
        let Ok(mut last) = strategy_assembly_room_action_speech_last().lock() else {
            return;
        };
        let Some(snapshot) = snapshot.as_ref() else {
            *last = None;
            return;
        };
        if last.as_ref() == Some(snapshot) {
            return;
        }
        let message = format_strategy_assembly_room_action_speech(last.as_ref(), snapshot);
        *last = Some(snapshot.clone());
        message
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "strategy_assembly_room_action_speak frame={} speech={} snapshot={:?} message={:?}",
        frame, spoken, snapshot, message
    ));
}

pub(crate) unsafe fn strategy_assembly_room_roster(
    root: usize,
) -> Result<(Vec<i32>, i32), &'static str> {
    let count = read_i32(
        root.checked_add(STRATEGY_ASSEMBLY_ROOM_SENATOR_COUNT_OFFSET)
            .ok_or("roster_count_address_overflow")?,
    )
    .ok_or("roster_count_unreadable")?;
    if !(1..=HUB_ACTOR_POOL_COUNT as i32).contains(&count) {
        return Err("roster_count_out_of_range");
    }
    let player_index = read_i32(
        root.checked_add(STRATEGY_ASSEMBLY_ROOM_PLAYER_SENATOR_INDEX_OFFSET)
            .ok_or("player_index_address_overflow")?,
    )
    .ok_or("player_index_unreadable")?;
    if player_index < -1 || player_index >= count {
        return Err("player_index_out_of_range");
    }

    let mut slots = Vec::with_capacity(count as usize);
    for index in 0..count as usize {
        let row = root
            .checked_add(STRATEGY_ASSEMBLY_ROOM_SENATOR_ROWS_OFFSET)
            .and_then(|address| {
                index
                    .checked_mul(STRATEGY_ASSEMBLY_ROOM_SENATOR_ROW_STRIDE)
                    .and_then(|offset| address.checked_add(offset))
            })
            .ok_or("roster_row_address_overflow")?;
        let slot = read_i32(row).ok_or("roster_row_unreadable")?;
        if !(0..HUB_ACTOR_POOL_COUNT as i32).contains(&slot) {
            return Err("roster_slot_out_of_range");
        }
        slots.push(slot);
    }
    Ok((slots, player_index))
}

unsafe fn strategy_assembly_room_actor_preference(module: usize, actor: usize) -> Option<String> {
    let record = read_usize(actor.checked_add(STRATEGY_ASSEMBLY_ROOM_SENATOR_RECORD_PTR_OFFSET)?)?;
    if record < 0x10000 {
        return None;
    }
    let master = strategy_assembly_senator_master(module, read_i16(record)? as u16)?;
    let preference =
        read_u8(master.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_PREFERENCE_OFFSET)?)?;
    Some(strategy_assembly_senator_preference_text(
        module, preference,
    ))
}

pub(crate) unsafe fn collect_strategy_assembly_room_actors(
    pool: usize,
) -> Vec<StrategyAssemblyRoomActor> {
    let Ok(module) = module_base() else {
        return Vec::new();
    };
    let mut candidates = Vec::new();
    for slot in 0..HUB_ACTOR_POOL_COUNT {
        let actor = pool.saturating_add(slot.saturating_mul(HUB_ACTOR_STRIDE));
        let active = read_i32(actor.saturating_add(HUB_ACTOR_ACTIVE_OFFSET))
            .is_some_and(|value| value & 0xff != 0);
        if !active
            || read_i32(actor.saturating_add(HUB_ACTOR_EVENT_ID_OFFSET)) != Some(0)
            || !read_usize(actor).is_some_and(|vtable| is_probable_game_vtable(vtable, module))
        {
            continue;
        }
        let character =
            read_usize(actor.saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)).unwrap_or(0);
        let Some(character_id) = (character >= 0x10000)
            .then(|| read_i32(character.saturating_add(HUB_CHARACTER_ID_OFFSET)))
            .flatten()
        else {
            continue;
        };
        let Some(name) = status_page_character_name(character) else {
            continue;
        };
        if !is_strategy_assembly_room_senator_name(&name) {
            continue;
        }
        let class_name = read_c_string(
            character.saturating_add(BATTLE_CHARACTER_CLASS_NAME_OFFSET),
            96,
        )
        .filter(|class_name| is_speakable_text(class_name))
        .unwrap_or_else(|| "Senator".to_string());
        let (viewpoint, viewpoint_label) =
            match strategy_assembly_room_actor_viewpoint(module, actor) {
                Some((value, label)) => (Some(value), label),
                None => (None, String::new()),
            };
        let preference_text =
            strategy_assembly_room_actor_preference(module, actor).unwrap_or_default();
        let sleeping = strategy_assembly_room_character_status_active(
            module,
            character,
            STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_SLEEP_OFFSET,
        )
        .unwrap_or(false);
        let drunk = strategy_assembly_room_character_status_active(
            module,
            character,
            STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_DRUNK_OFFSET,
        )
        .unwrap_or(false);
        let speakers_active = strategy_assembly_room_character_status_active(
            module,
            character,
            STRATEGY_ASSEMBLY_ROOM_TARGET_TRAIT_SPEAKERS_OFFSET,
        )
        .unwrap_or(false);
        let Some(world) = read_f32_triple_at(actor.saturating_add(BATTLE_ACTOR_WORLD_X_OFFSET))
        else {
            continue;
        };
        let tile_x = battle_world_to_tile(world[0], 12.0);
        let tile_y = battle_world_to_tile(world[2], 12.0);
        if !(0..=255).contains(&tile_x) || !(0..=255).contains(&tile_y) {
            continue;
        }
        candidates.push(StrategyAssemblyRoomActor {
            slot,
            address: actor,
            character,
            character_id,
            name,
            class_name,
            viewpoint,
            viewpoint_label,
            preference_text,
            sleeping,
            drunk,
            speakers_active,
            tile_x,
            tile_y,
        });
    }
    candidates.sort_unstable_by_key(|candidate| candidate.slot);
    candidates
}

pub(crate) unsafe fn refresh_strategy_assembly_room_actors(
    frame: u64,
    pool: usize,
    step: i8,
    announce: bool,
) -> bool {
    let previous_selected = STRATEGY_ASSEMBLY_ROOM_SELECTED.load(Ordering::SeqCst);
    let previous_candidates = strategy_assembly_room_actors()
        .lock()
        .map(|actors| actors.clone())
        .unwrap_or_default();
    let previous = previous_candidates.get(previous_selected);
    let candidates = collect_strategy_assembly_room_actors(pool);
    let Some(selected) = cycled_strategy_assembly_room_actor_index(&candidates, previous, step)
    else {
        clear_strategy_assembly_room_actor_selection();
        return false;
    };
    let list_changed = previous_candidates != candidates;
    if announce {
        // F11 changes (or explicitly refreshes) the destination. Do not let a
        // still-armed navigator continue issuing commands for the old actor.
        clear_strategy_assembly_room_navigation();
    }
    STRATEGY_ASSEMBLY_ROOM_SELECTED.store(selected, Ordering::SeqCst);
    if let Ok(mut actors) = strategy_assembly_room_actors().lock() {
        *actors = candidates.clone();
    }
    if announce {
        HUB_INTERACTABLE_LAST_EXPLICIT_FRAME.store(frame, Ordering::SeqCst);
    }
    if list_changed {
        for (index, actor) in candidates.iter().enumerate() {
            log_line(&format!(
                "strategy_assembly_room_actor rank={} selected={} slot={} actor=0x{:X} character=0x{:X} character_id={} name={:?} class={:?} viewpoint={:?} viewpoint_label={:?} base_yes_chance={:?} sleeping={} drunk={} speakers={} tile=({},{})",
                index + 1,
                index == selected,
                actor.slot,
                actor.address,
                actor.character,
                actor.character_id,
                actor.name,
                actor.class_name,
                actor.viewpoint,
                actor.viewpoint_label,
                actor.viewpoint.map(strategy_assembly_room_base_yes_chance),
                actor.sleeping,
                actor.drunk,
                actor.speakers_active,
                actor.tile_x,
                actor.tile_y
            ));
        }
    }
    let direction = if step < 0 {
        "previous"
    } else if step > 0 {
        "next"
    } else {
        "preferred"
    };
    let message = format_strategy_assembly_room_actor_selection(
        &candidates[selected],
        selected,
        candidates.len(),
    );
    log_line(&format!(
        "strategy_assembly_room_selection frame={} direction={} selected={} count={} speech_pending={} message={:?}",
        frame,
        direction,
        selected + 1,
        candidates.len(),
        announce,
        message
    ));
    if announce {
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_selection_speak frame={} speech={} message={:?}",
            frame, spoken, message
        ));
    }
    true
}

pub(crate) unsafe fn strategy_assembly_room_actor_is_current(
    candidate: &StrategyAssemblyRoomActor,
    verify_name: bool,
) -> bool {
    let current_character = read_usize(
        candidate
            .address
            .saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET),
    );
    let identity_matches = read_i32(candidate.address.saturating_add(HUB_ACTOR_ACTIVE_OFFSET))
        .is_some_and(|value| value & 0xff != 0)
        && read_i32(candidate.address.saturating_add(HUB_ACTOR_EVENT_ID_OFFSET)) == Some(0)
        && current_character == Some(candidate.character)
        && hub_actor_character_id(candidate.address) == Some(candidate.character_id);
    if !identity_matches || !verify_name {
        return identity_matches;
    }
    current_character
        .filter(|character| *character >= 0x10000)
        .and_then(|character| status_page_character_name(character))
        .as_deref()
        == Some(candidate.name.as_str())
}

pub(crate) unsafe fn strategy_assembly_room_navigation_positions(
    module: usize,
    actor: usize,
) -> Option<((f32, f32), (f32, f32), (i32, i32), (i32, i32))> {
    let player_world = (
        read_f32_scalar_at(module.checked_add(BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET)?)?,
        read_f32_scalar_at(module.checked_add(BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET)?)?,
    );
    let senator_world = (
        read_f32_scalar_at(actor.checked_add(BATTLE_ACTOR_WORLD_X_OFFSET)?)?,
        read_f32_scalar_at(actor.checked_add(BATTLE_ACTOR_WORLD_Y_OFFSET)?)?,
    );
    let tile_size = strategy_assembly_room_tile_size(module);
    let player_tile = (
        battle_world_to_tile(player_world.0, tile_size),
        battle_world_to_tile(player_world.1, tile_size),
    );
    let senator_tile = (
        battle_world_to_tile(senator_world.0, tile_size),
        battle_world_to_tile(senator_world.1, tile_size),
    );
    Some((player_world, senator_world, player_tile, senator_tile))
}

pub(crate) unsafe fn strategy_assembly_room_tile_size(module: usize) -> f32 {
    read_f32_scalar_at(module.saturating_add(BATTLE_TILE_WORLD_SIZE_OFFSET))
        .filter(|value| value.is_finite() && value.abs() >= 0.001)
        .unwrap_or(12.0)
}

pub(crate) unsafe fn activate_selected_strategy_assembly_room_actor(frame: u64) -> bool {
    clear_strategy_assembly_room_navigation();
    if !strategy_assembly_activation_is_current() {
        clear_strategy_assembly_room_actor_selection();
        return false;
    }

    let selected = STRATEGY_ASSEMBLY_ROOM_SELECTED.load(Ordering::SeqCst);
    let candidate = strategy_assembly_room_actors()
        .lock()
        .ok()
        .and_then(|actors| actors.get(selected).cloned());
    let Some(candidate) = candidate else {
        return false;
    };
    if !strategy_assembly_room_actor_is_current(&candidate, true) {
        clear_strategy_assembly_room_actor_selection();
        let message = "The selected room senator changed. Press F11 to refresh.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=stale speech={} message={:?}",
            frame, spoken, message
        ));
        return true;
    }

    let Ok(module) = module_base() else {
        let message = "Direct senator activation is unavailable.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=no_module speech={} message={:?}",
            frame, spoken, message
        ));
        return true;
    };
    let expected_actor = module.checked_add(HUB_ACTOR_POOL_OFFSET).and_then(|pool| {
        candidate
            .slot
            .checked_mul(HUB_ACTOR_STRIDE)
            .and_then(|offset| pool.checked_add(offset))
    });
    if expected_actor != Some(candidate.address) {
        clear_strategy_assembly_room_actor_selection();
        let message = "The selected room senator changed. Press F11 to refresh.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=actor_address_mismatch slot={} actor=0x{:X} expected={:?} speech={} message={:?}",
            frame, candidate.slot, candidate.address, expected_actor, spoken, message
        ));
        return true;
    }

    let Some((room_root, room_state, current_target_slot)) = strategy_assembly_room_runtime(module)
    else {
        let message = "Direct senator activation is unavailable in this room.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=no_runtime speech={} message={:?}",
            frame, spoken, message
        ));
        return true;
    };
    if room_state == STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE
        && current_target_slot == Some(candidate.slot)
    {
        let message = format!("{}: bribe items are already open.", candidate.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=already_open root=0x{:X} slot={} speech={} message={:?}",
            frame, room_root, candidate.slot, spoken, message
        ));
        return true;
    }
    if room_state != STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE {
        let message = "Close the current Assembly menu before opening another senator.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=wrong_state root=0x{:X} state={} target={:?} speech={} message={:?}",
            frame, room_root, room_state, current_target_slot, spoken, message
        ));
        return true;
    }

    let input_mask = INPUT_KEY_DOWN_MASK.load(Ordering::SeqCst);
    if strategy_assembly_room_any_movement_key_is_down(input_mask) {
        let message = "Release all movement keys, then press F12 again.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=movement_held input_mask=0x{:X} speech={} message={:?}",
            frame, input_mask, spoken, message
        ));
        return true;
    }

    let (roster_slots, player_index) = match strategy_assembly_room_roster(room_root) {
        Ok(roster) => roster,
        Err(reason) => {
            let message = "The Assembly senator roster is unavailable. Press F11 to refresh.";
            let spoken = speak(message, true);
            log_line(&format!(
                "strategy_assembly_room_activation frame={} event=invalid_roster root=0x{:X} reason={} speech={} message={:?}",
                frame, room_root, reason, spoken, message
            ));
            return true;
        }
    };
    let roster_index = match strategy_assembly_room_roster_target_index(
        &roster_slots,
        player_index,
        candidate.slot,
    ) {
        Ok(index) => index,
        Err(reason) => {
            clear_strategy_assembly_room_actor_selection();
            let message = "The selected senator is no longer available. Press F11 to refresh.";
            let spoken = speak(message, true);
            log_line(&format!(
                "strategy_assembly_room_activation frame={} event=invalid_target root=0x{:X} slot={} player_index={} roster_count={} reason={} speech={} message={:?}",
                frame,
                room_root,
                candidate.slot,
                player_index,
                roster_slots.len(),
                reason,
                spoken,
                message
            ));
            return true;
        }
    };

    let Some(transition_address) =
        module.checked_add(STRATEGY_ASSEMBLY_ROOM_STATE_TRANSITION_OFFSET)
    else {
        return true;
    };
    let Some(actual_prologue) = read_byte_block::<15>(transition_address) else {
        let message = "Direct senator activation is unavailable in this game build.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=transition_unreadable address=0x{:X} speech={} message={:?}",
            frame, transition_address, spoken, message
        ));
        return true;
    };
    if actual_prologue != STRATEGY_ASSEMBLY_ROOM_STATE_TRANSITION_PROLOGUE {
        let message = "Direct senator activation is unavailable in this game build.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=transition_mismatch address=0x{:X} speech={} message={:?}",
            frame, transition_address, spoken, message
        ));
        return true;
    }

    let Some(target_address) = room_root.checked_add(STRATEGY_ASSEMBLY_ROOM_TARGET_SLOT_OFFSET)
    else {
        return true;
    };
    if !is_writable_range(target_address, size_of::<i32>()) {
        let message = "Direct senator activation is unavailable in this room.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=target_not_writable root=0x{:X} target=0x{:X} speech={} message={:?}",
            frame, room_root, target_address, spoken, message
        ));
        return true;
    }
    let Some(previous_target) = read_i32(target_address) else {
        return true;
    };

    let latest_runtime = strategy_assembly_room_runtime(module);
    if !latest_runtime.is_some_and(|(root, state, _)| {
        root == room_root && state == STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE
    }) || !strategy_assembly_room_actor_is_current(&candidate, true)
    {
        let message = "The Assembly room changed. Press F11 to refresh.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=revalidation_failed root=0x{:X} runtime={:?} speech={} message={:?}",
            frame, room_root, latest_runtime, spoken, message
        ));
        return true;
    }

    let target_slot = candidate.slot as i32;
    log_line(&format!(
        "strategy_assembly_room_activation frame={} event=request selected={} roster_index={} roster_count={} player_index={} root=0x{:X} slot={} actor=0x{:X} character=0x{:X} character_id={} previous_target={} transition=0x{:X} name={:?}",
        frame,
        selected + 1,
        roster_index,
        roster_slots.len(),
        player_index,
        room_root,
        candidate.slot,
        candidate.address,
        candidate.character,
        candidate.character_id,
        previous_target,
        transition_address,
        candidate.name
    ));
    let opening = format!("Opening bribe items for {}.", candidate.name);
    let spoken = speak(&opening, true);
    log_line(&format!(
        "strategy_assembly_room_activation frame={} event=opening_speech speech={} message={:?}",
        frame, spoken, opening
    ));

    ptr::write_unaligned(target_address as *mut i32, target_slot);
    if read_i32(target_address) != Some(target_slot) {
        let message = format!("{} did not open.", candidate.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=target_write_failed root=0x{:X} slot={} speech={} message={:?}",
            frame, room_root, candidate.slot, spoken, message
        ));
        return true;
    }

    let transition: StrategyAssemblyRoomStateTransitionFn = std::mem::transmute(transition_address);
    transition(room_root, STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE);

    let after = strategy_assembly_room_runtime(module);
    let opened = after.is_some_and(|(root, state, target)| {
        root == room_root
            && state == STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE
            && target == Some(candidate.slot)
    });
    log_line(&format!(
        "strategy_assembly_room_activation frame={} event=returned root=0x{:X} slot={} opened={} runtime={:?}",
        frame, room_root, candidate.slot, opened, after
    ));
    if !opened {
        let can_restore = after.is_some_and(|(root, state, _)| {
            root == room_root && state == STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE
        }) && read_i32(target_address) == Some(target_slot)
            && is_writable_range(target_address, size_of::<i32>());
        let restored = if can_restore {
            ptr::write_unaligned(target_address as *mut i32, previous_target);
            read_i32(target_address) == Some(previous_target)
        } else {
            false
        };
        let message = format!("{} did not open.", candidate.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_activation frame={} event=failed root=0x{:X} slot={} restored={} speech={} message={:?}",
            frame, room_root, candidate.slot, restored, spoken, message
        ));
    }
    true
}

#[allow(dead_code)]
pub(crate) unsafe fn announce_selected_strategy_assembly_room_actor(frame: u64) -> bool {
    if !strategy_assembly_activation_is_current() {
        clear_strategy_assembly_room_actor_selection();
        return false;
    }
    let selected = STRATEGY_ASSEMBLY_ROOM_SELECTED.load(Ordering::SeqCst);
    let candidate = strategy_assembly_room_actors()
        .lock()
        .ok()
        .and_then(|actors| actors.get(selected).cloned());
    let Some(candidate) = candidate else {
        return false;
    };
    if !strategy_assembly_room_actor_is_current(&candidate, true) {
        clear_strategy_assembly_room_actor_selection();
        let message = "The selected room senator changed. Press F11 to refresh.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=stale speech={} message={:?}",
            frame, spoken, message
        ));
        return true;
    }
    let Some(module) = module_base().ok() else {
        return false;
    };
    let Some((room_root, room_state, proximity_target_slot)) =
        strategy_assembly_room_runtime(module)
    else {
        clear_strategy_assembly_room_navigation();
        let message = "Room navigation is unavailable.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=no_runtime speech={} message={:?}",
            frame, spoken, message
        ));
        return true;
    };
    if room_state == STRATEGY_ASSEMBLY_ROOM_BRIBE_ITEM_STATE
        && proximity_target_slot == Some(candidate.slot)
    {
        clear_strategy_assembly_room_navigation();
        let message = format!("{}: bribe items are open.", candidate.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=item_menu root=0x{:X} slot={} speech={} message={:?}",
            frame, room_root, candidate.slot, spoken, message
        ));
        return true;
    }
    if room_state == STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE
        && proximity_target_slot == Some(candidate.slot)
    {
        clear_strategy_assembly_room_navigation();
        let message = format!("Stop. {} in range. Press K.", candidate.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=arrival_on_query root=0x{:X} slot={} speech={} message={:?}",
            frame, room_root, candidate.slot, spoken, message
        ));
        return true;
    }
    if room_state != STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE {
        clear_strategy_assembly_room_navigation();
        let message = "Room navigation is paused while this menu is open.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=wrong_state root=0x{:X} state={} speech={} message={:?}",
            frame, room_root, room_state, spoken, message
        ));
        return true;
    }
    let Some((player_world, senator_world, player_tile, senator_tile)) =
        strategy_assembly_room_navigation_positions(module, candidate.address)
    else {
        clear_strategy_assembly_room_navigation();
        let message = "Navigation position is unavailable.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=no_position speech={} message={:?}",
            frame, spoken, message
        ));
        return true;
    };
    let actors = strategy_assembly_room_actors()
        .lock()
        .map(|actors| actors.clone())
        .unwrap_or_default();
    let occupied = actors
        .iter()
        .filter(|actor| actor.slot != candidate.slot)
        .map(|actor| (actor.tile_x, actor.tile_y))
        .collect::<HashSet<_>>();
    let empty_blocked = HashSet::new();
    let collision_map = strategy_assembly_room_collision_map(module);
    let route_instruction = collision_map
        .as_ref()
        .and_then(|map| {
            strategy_assembly_room_route(map, player_tile, senator_tile, &occupied, &empty_blocked)
        })
        .and_then(|route| strategy_assembly_room_route_instruction(&route));
    let fallback_command = strategy_assembly_room_movement_command_for_delta(
        senator_world.0 - player_world.0,
        senator_world.1 - player_world.1,
    );
    let Some((command, next_tile, distance, route_available)) = route_instruction
        .map(|(command, next_tile, distance)| (command, Some(next_tile), distance, true))
        .or_else(|| {
            fallback_command.map(|command| {
                (
                    command,
                    None,
                    strategy_assembly_room_grid_distance(player_tile, senator_tile),
                    false,
                )
            })
        })
    else {
        clear_strategy_assembly_room_navigation();
        let message = format!("Stop. {} is at your position. Press K.", candidate.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=same_position slot={} speech={} message={:?}",
            frame, candidate.slot, spoken, message
        ));
        return true;
    };
    let input_mask = INPUT_KEY_DOWN_MASK.load(Ordering::SeqCst);
    let tile_size = strategy_assembly_room_tile_size(module);
    let waypoint_distance_squared = next_tile.map(|tile| {
        strategy_assembly_room_waypoint_distance_squared(player_world, tile, tile_size)
    });
    let Ok(mut navigation) = strategy_assembly_room_navigation().lock() else {
        return true;
    };
    let repeated = navigation.as_ref().is_some_and(|navigation| {
        navigation.slot == candidate.slot
            && navigation.actor == candidate.address
            && navigation.character_id == candidate.character_id
    });
    if !repeated {
        *navigation = Some(StrategyAssemblyRoomNavigationState {
            slot: candidate.slot,
            actor: candidate.address,
            character_id: candidate.character_id,
            name: candidate.name.clone(),
            command,
            next_tile,
            blocked_tiles: HashSet::new(),
            route_available,
            collision_map: collision_map.clone(),
            last_world: player_world,
            last_motion_frame: frame,
            key_was_down: strategy_assembly_room_command_is_exactly_down(command, input_mask),
            awaiting_release: false,
            release_observed_frame: None,
            wrong_input_started_frame: None,
            waypoint_best_distance_squared: waypoint_distance_squared,
            last_waypoint_progress_frame: frame,
            last_command_frame: frame,
            last_progress_frame: frame,
            last_announced_distance: distance,
        });
    }
    let navigation = navigation.as_mut().expect("navigation was initialized");
    navigation.command = command;
    navigation.next_tile = next_tile;
    navigation.route_available = route_available;
    navigation.collision_map = collision_map;
    navigation.last_world = player_world;
    navigation.last_motion_frame = frame;
    navigation.key_was_down = strategy_assembly_room_command_is_exactly_down(command, input_mask);
    navigation.awaiting_release = false;
    navigation.release_observed_frame = None;
    navigation.wrong_input_started_frame = None;
    navigation.waypoint_best_distance_squared = waypoint_distance_squared;
    navigation.last_waypoint_progress_frame = frame;
    navigation.last_command_frame = frame;
    navigation.last_progress_frame = frame;
    navigation.last_announced_distance = distance;
    let message = format_strategy_assembly_room_navigation_command(
        &candidate.name,
        command,
        distance,
        !repeated,
        route_available,
    );
    let spoken = speak(&message, true);
    log_line(&format!(
        "strategy_assembly_room_navigation frame={} event={} selected={} slot={} actor=0x{:X} player_world=({:.3},{:.3}) senator_world=({:.3},{:.3}) player_tile={:?} senator_tile={:?} command={} next_tile={:?} route_available={} distance={} root=0x{:X} state={} proximity_target_slot={:?} speech={} message={:?}",
        frame,
        if repeated { "repeat" } else { "start" },
        selected + 1,
        candidate.slot,
        candidate.address,
        player_world.0,
        player_world.1,
        senator_world.0,
        senator_world.1,
        player_tile,
        senator_tile,
        command.log_label(),
        next_tile,
        route_available,
        distance,
        room_root,
        room_state,
        proximity_target_slot,
        spoken,
        message
    ));
    true
}

pub(crate) unsafe fn poll_strategy_assembly_room_navigation(frame: u64) {
    let Ok(mut navigation_guard) = strategy_assembly_room_navigation().lock() else {
        return;
    };
    let Some(navigation) = navigation_guard.as_mut() else {
        return;
    };
    if !strategy_assembly_activation_is_current() {
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=cancel reason=inactive",
            frame
        ));
        *navigation_guard = None;
        return;
    }
    let selected = STRATEGY_ASSEMBLY_ROOM_SELECTED.load(Ordering::SeqCst);
    let actors = strategy_assembly_room_actors()
        .lock()
        .map(|actors| actors.clone())
        .unwrap_or_default();
    let candidate = actors.get(selected).cloned();
    let Some(candidate) = candidate else {
        *navigation_guard = None;
        return;
    };
    if candidate.slot != navigation.slot
        || candidate.address != navigation.actor
        || candidate.character_id != navigation.character_id
        || !strategy_assembly_room_actor_is_current(&candidate, false)
    {
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=cancel reason=target_changed",
            frame
        ));
        *navigation_guard = None;
        return;
    }
    let Some(module) = module_base().ok() else {
        *navigation_guard = None;
        return;
    };
    let Some((room_root, room_state, proximity_target_slot)) =
        strategy_assembly_room_runtime(module)
    else {
        *navigation_guard = None;
        return;
    };
    if room_state != STRATEGY_ASSEMBLY_ROOM_FREE_WALK_STATE {
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=cancel reason=room_state root=0x{:X} state={}",
            frame, room_root, room_state
        ));
        *navigation_guard = None;
        return;
    }
    if proximity_target_slot == Some(navigation.slot) {
        let message = format!("Stop. {} in range. Press K.", navigation.name);
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=arrival root=0x{:X} slot={} speech={} message={:?}",
            frame, room_root, navigation.slot, spoken, message
        ));
        *navigation_guard = None;
        return;
    }
    let Some((player_world, senator_world, player_tile, senator_tile)) =
        strategy_assembly_room_navigation_positions(module, navigation.actor)
    else {
        *navigation_guard = None;
        return;
    };
    let delta_x = senator_world.0 - player_world.0;
    let delta_y = senator_world.1 - player_world.1;
    let input_mask = INPUT_KEY_DOWN_MASK.load(Ordering::SeqCst);
    let displacement_squared =
        strategy_assembly_room_world_distance_squared(player_world, navigation.last_world);
    if displacement_squared >= 0.01 {
        navigation.last_world = player_world;
        navigation.last_motion_frame = frame;
    }
    let planned = navigation.collision_map.as_ref().and_then(|map| {
        strategy_assembly_room_planned_instruction(
            map,
            player_tile,
            senator_tile,
            &actors,
            navigation.slot,
            &navigation.blocked_tiles,
        )
    });
    let fallback =
        strategy_assembly_room_movement_command_for_delta(delta_x, delta_y).map(|command| {
            (
                command,
                None,
                strategy_assembly_room_grid_distance(player_tile, senator_tile),
                false,
            )
        });
    let Some((command, next_tile, distance, route_available)) = planned
        .map(|(command, next_tile, distance)| (command, Some(next_tile), distance, true))
        .or(fallback)
    else {
        return;
    };

    let movement_is_down = strategy_assembly_room_any_movement_key_is_down(input_mask);
    let tile_size = strategy_assembly_room_tile_size(module);
    let waypoint_distance_squared = next_tile.map(|tile| {
        strategy_assembly_room_waypoint_distance_squared(player_world, tile, tile_size)
    });

    if navigation.awaiting_release {
        if movement_is_down {
            navigation.release_observed_frame = None;
            return;
        }
        let Some(release_frame) = navigation.release_observed_frame else {
            navigation.release_observed_frame = Some(frame);
            navigation.last_world = player_world;
            navigation.last_motion_frame = frame;
            return;
        };
        let settled_frame = release_frame.max(navigation.last_motion_frame);
        if frame.saturating_sub(settled_frame)
            < STRATEGY_ASSEMBLY_ROOM_NAVIGATION_RELEASE_SETTLE_FRAMES
        {
            return;
        }
        navigation.awaiting_release = false;
        navigation.release_observed_frame = None;
        navigation.wrong_input_started_frame = None;
        navigation.command = command;
        navigation.next_tile = next_tile;
        navigation.route_available = route_available;
        navigation.key_was_down = false;
        navigation.waypoint_best_distance_squared = waypoint_distance_squared;
        navigation.last_waypoint_progress_frame = frame;
        navigation.last_motion_frame = frame;
        navigation.last_command_frame = frame;
        navigation.last_announced_distance = distance;
        let prefix = if navigation.blocked_tiles.is_empty() {
            ""
        } else {
            "Detour. "
        };
        let message = format!(
            "{}Hold {}. {} remaining.",
            prefix,
            command.spoken_label(),
            format_strategy_assembly_room_grid_count(distance)
        );
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=resume player_world=({:.3},{:.3}) player_tile={:?} senator_tile={:?} command={} next_tile={:?} route_available={} distance={} blocked_tiles={} speech={} message={:?}",
            frame,
            player_world.0,
            player_world.1,
            player_tile,
            senator_tile,
            command.log_label(),
            next_tile,
            route_available,
            distance,
            navigation.blocked_tiles.len(),
            spoken,
            message
        ));
        return;
    }

    if command != navigation.command
        && frame.saturating_sub(navigation.last_command_frame)
            < STRATEGY_ASSEMBLY_ROOM_NAVIGATION_COMMAND_GAP_FRAMES
    {
        return;
    }
    if command != navigation.command {
        let previous = navigation.command;
        if movement_is_down {
            navigation.awaiting_release = true;
            navigation.release_observed_frame = None;
            navigation.wrong_input_started_frame = None;
            navigation.key_was_down = false;
            navigation.last_command_frame = frame;
            let message = "Stop. Release all movement keys.";
            let spoken = speak(message, true);
            log_line(&format!(
                "strategy_assembly_room_navigation frame={} event=turn_stop player_world=({:.3},{:.3}) player_tile={:?} senator_tile={:?} command={}->{} next_tile={:?} route_available={} distance={} speech={} message={:?}",
                frame,
                player_world.0,
                player_world.1,
                player_tile,
                senator_tile,
                previous.log_label(),
                command.log_label(),
                next_tile,
                route_available,
                distance,
                spoken,
                message
            ));
            return;
        }
        navigation.command = command;
        navigation.next_tile = next_tile;
        navigation.route_available = route_available;
        navigation.key_was_down = false;
        navigation.wrong_input_started_frame = None;
        navigation.waypoint_best_distance_squared = waypoint_distance_squared;
        navigation.last_waypoint_progress_frame = frame;
        navigation.last_motion_frame = frame;
        navigation.last_command_frame = frame;
        navigation.last_announced_distance = distance;
        let message = format!(
            "Hold {}. {} remaining.",
            command.spoken_label(),
            format_strategy_assembly_room_grid_count(distance)
        );
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=turn player_world=({:.3},{:.3}) player_tile={:?} senator_tile={:?} command={}->{} next_tile={:?} route_available={} distance={} speech={} message={:?}",
            frame,
            player_world.0,
            player_world.1,
            player_tile,
            senator_tile,
            previous.log_label(),
            command.log_label(),
            next_tile,
            route_available,
            distance,
            spoken,
            message
        ));
        return;
    }

    let waypoint_changed = navigation.next_tile != next_tile;
    navigation.next_tile = next_tile;
    navigation.route_available = route_available;
    if waypoint_changed {
        navigation.waypoint_best_distance_squared = waypoint_distance_squared;
        navigation.last_waypoint_progress_frame = frame;
    }

    let command_is_down =
        strategy_assembly_room_command_is_exactly_down(navigation.command, input_mask);
    if movement_is_down && !command_is_down {
        let wrong_input_started = navigation.wrong_input_started_frame.get_or_insert(frame);
        if frame.saturating_sub(*wrong_input_started)
            >= STRATEGY_ASSEMBLY_ROOM_NAVIGATION_WRONG_INPUT_GRACE_FRAMES
        {
            navigation.awaiting_release = true;
            navigation.release_observed_frame = None;
            navigation.wrong_input_started_frame = None;
            navigation.key_was_down = false;
            navigation.last_command_frame = frame;
            let message = "Stop. Release all movement keys.";
            let spoken = speak(message, true);
            log_line(&format!(
                "strategy_assembly_room_navigation frame={} event=wrong_input_stop player_world=({:.3},{:.3}) player_tile={:?} expected={} speech={} message={:?}",
                frame,
                player_world.0,
                player_world.1,
                player_tile,
                navigation.command.log_label(),
                spoken,
                message
            ));
        }
        return;
    }
    navigation.wrong_input_started_frame = None;

    if command_is_down && !navigation.key_was_down {
        navigation.last_motion_frame = frame;
        navigation.last_world = player_world;
        navigation.waypoint_best_distance_squared = waypoint_distance_squared;
        navigation.last_waypoint_progress_frame = frame;
    }
    if command_is_down {
        if let Some(current_distance) = waypoint_distance_squared {
            let improved = navigation
                .waypoint_best_distance_squared
                .is_none_or(|best| {
                    current_distance + STRATEGY_ASSEMBLY_ROOM_NAVIGATION_WAYPOINT_PROGRESS_EPSILON
                        < best
                });
            if improved {
                navigation.waypoint_best_distance_squared = Some(current_distance);
                navigation.last_waypoint_progress_frame = frame;
            }
        }
    }
    navigation.key_was_down = command_is_down;
    let motion_stalled = frame.saturating_sub(navigation.last_motion_frame)
        >= STRATEGY_ASSEMBLY_ROOM_NAVIGATION_STALL_FRAMES;
    let waypoint_stalled = route_available
        && next_tile.is_some()
        && frame.saturating_sub(navigation.last_waypoint_progress_frame)
            >= STRATEGY_ASSEMBLY_ROOM_NAVIGATION_STALL_FRAMES;
    if command_is_down && (motion_stalled || waypoint_stalled) {
        let blocked_tile = navigation
            .next_tile
            .filter(|tile| *tile != senator_tile && *tile != player_tile);
        if let Some(tile) = blocked_tile {
            navigation.blocked_tiles.insert(tile);
        }
        navigation.awaiting_release = true;
        navigation.release_observed_frame = None;
        navigation.wrong_input_started_frame = None;
        navigation.key_was_down = false;
        navigation.last_motion_frame = frame;
        navigation.last_command_frame = frame;
        let reason = if waypoint_stalled {
            "no_waypoint_progress"
        } else {
            "no_motion"
        };
        let message = "Blocked. Stop and release all movement keys.";
        let spoken = speak(message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=blocked_stop reason={} player_world=({:.3},{:.3}) player_tile={:?} blocked_tile={:?} command={} distance={} speech={} message={:?}",
            frame,
            reason,
            player_world.0,
            player_world.1,
            player_tile,
            blocked_tile,
            navigation.command.log_label(),
            distance,
            spoken,
            message
        ));
        return;
    }

    if distance
        <= navigation
            .last_announced_distance
            .saturating_sub(STRATEGY_ASSEMBLY_ROOM_NAVIGATION_PROGRESS_GRIDS)
        && frame.saturating_sub(navigation.last_progress_frame)
            >= STRATEGY_ASSEMBLY_ROOM_NAVIGATION_PROGRESS_GAP_FRAMES
    {
        navigation.last_announced_distance = distance;
        navigation.last_progress_frame = frame;
        let message = if command_is_down {
            format!(
                "{} remaining.",
                format_strategy_assembly_room_grid_count(distance)
            )
        } else {
            format!(
                "{} remaining. Hold {}.",
                format_strategy_assembly_room_grid_count(distance),
                navigation.command.spoken_label()
            )
        };
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_room_navigation frame={} event=progress player_tile={:?} senator_tile={:?} command={} next_tile={:?} route_available={} distance={} speech={} message={:?}",
            frame,
            player_tile,
            senator_tile,
            navigation.command.log_label(),
            navigation.next_tile,
            navigation.route_available,
            distance,
            spoken,
            message
        ));
    }
}

pub(crate) fn strategy_assembly_speech_last(
) -> &'static Mutex<Option<StrategyAssemblySpeechSnapshot>> {
    STRATEGY_ASSEMBLY_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn strategy_assembly_senator_speech_last(
) -> &'static Mutex<Option<StrategyAssemblySenatorSpeechSnapshot>> {
    STRATEGY_ASSEMBLY_SENATOR_SPEECH_LAST.get_or_init(|| Mutex::new(None))
}

pub(crate) fn reset_strategy_assembly_bill_speech() {
    if let Some(state) = STRATEGY_ASSEMBLY_SPEECH_LAST.get() {
        if let Ok(mut last) = state.lock() {
            *last = None;
        }
    }
}

pub(crate) fn reset_strategy_assembly_senator_speech() {
    if let Some(state) = STRATEGY_ASSEMBLY_SENATOR_SPEECH_LAST.get() {
        if let Ok(mut last) = state.lock() {
            *last = None;
        }
    }
}

pub(crate) fn reset_strategy_assembly_speech() {
    reset_strategy_assembly_bill_speech();
    reset_strategy_assembly_senator_speech();
}

pub(crate) unsafe fn strategy_assembly_wish_name(base: usize, record: usize) -> Option<String> {
    let text_base = read_usize(base.checked_add(STRATEGY_ASSEMBLY_WISH_TEXT_BASE_OFFSET)?)?;
    if text_base < 0x10000 {
        return None;
    }
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= 5 {
            continue;
        }
        let offset = read_u32(
            record
                .checked_add(STRATEGY_ASSEMBLY_WISH_NAME_BASE_OFFSET)?
                .checked_add(language.checked_mul(STRATEGY_ASSEMBLY_WISH_TEXT_LANGUAGE_STRIDE)?)?,
        )?;
        let Some(address) = text_base.checked_add(offset as usize) else {
            continue;
        };
        if let Some(label) =
            read_utf8_c_string(address, 0x100).and_then(|label| normalize_record_panel_text(&label))
        {
            return Some(label);
        }
    }
    None
}

/// Distance between the shared layout and the lists of this screen.
pub(crate) unsafe fn strategy_assembly_layout_shift(root: usize) -> usize {
    if assembly_ui_is_root(root) {
        STRATEGY_ASSEMBLY_LAYOUT_SHIFT
    } else {
        0
    }
}

pub(crate) unsafe fn strategy_assembly_selected_character(root: usize) -> Option<usize> {
    let offset = if assembly_ui_is_root(root) {
        STRATEGY_ASSEMBLY_LIVE_CHARACTER_OFFSET
    } else {
        STRATEGY_ASSEMBLY_SELECTED_CHARACTER_OFFSET
    };
    read_usize(root.checked_add(offset)?).filter(|character| *character >= 0x10000)
}

pub(crate) unsafe fn strategy_assembly_bill_cost(
    base: usize,
    root: usize,
    record: usize,
    character: Option<usize>,
) -> Option<u32> {
    let listed = read_u32(record.checked_add(STRATEGY_ASSEMBLY_WISH_COST_OFFSET)?)
        .filter(|cost| *cost <= STRATEGY_ASSEMBLY_MAX_COST);
    let Some(character) = character.filter(|_| assembly_ui_is_root(root)) else {
        return listed;
    };
    let address = base.checked_add(STRATEGY_ASSEMBLY_COST_OFFSET)?;
    if read_byte_block::<16>(address) != Some(STRATEGY_ASSEMBLY_COST_PROLOGUE) {
        return listed;
    }
    let factor = read_usize(root.checked_add(STRATEGY_ASSEMBLY_LIVE_COST_FACTOR_OFFSET)?)?;
    // Some bills cost more for a character who has passed them before.
    let cost: StrategyAssemblyCostFn = std::mem::transmute(address);
    Some(cost(record, character, factor))
        .filter(|cost| *cost <= STRATEGY_ASSEMBLY_MAX_COST)
        .or(listed)
}

pub(crate) unsafe fn build_strategy_assembly_speech_snapshot(
    base: usize,
) -> Option<StrategyAssemblySpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_STRATEGY_ASSEMBLY {
        return None;
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if !ui_owner_heartbeat_is_current(frame, STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst)) {
        return None;
    }
    let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    let state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
    if state != STRATEGY_ASSEMBLY_BILL_LIST_STATE {
        return None;
    }
    let (control, _vtable, count, selected, _allocation) =
        strategy_assembly_active_control(base, root, state)?;
    let row = root
        .checked_add(STRATEGY_ASSEMBLY_BILL_ROWS_OFFSET - strategy_assembly_layout_shift(root))?
        .checked_add((selected as usize).checked_mul(STRATEGY_ASSEMBLY_BILL_ROW_STRIDE)?)?;
    let record = read_usize(row)?;
    if record < 0x10000 || !is_readable_range(record, 0x80) {
        return None;
    }
    let record_id = read_i32(record)?;
    let status_code = read_i32(row.checked_add(0x0C)?)?;
    let label = strategy_assembly_wish_name(base, record)?;
    let description = facility_common_help_text().unwrap_or_default();
    let character = strategy_assembly_selected_character(root);
    let cost = strategy_assembly_bill_cost(base, root, record, character)?;
    let current_mana = character.and_then(|character| read_character_mana(character));

    Some(StrategyAssemblySpeechSnapshot {
        root,
        state,
        control,
        selected,
        count,
        record,
        record_id,
        status_code,
        label,
        description,
        cost,
        current_mana,
    })
}

pub(crate) fn format_strategy_assembly_speech(
    previous: Option<&StrategyAssemblySpeechSnapshot>,
    current: &StrategyAssemblySpeechSnapshot,
) -> String {
    let same_row = previous.is_some_and(|previous| {
        previous.root == current.root
            && previous.selected == current.selected
            && previous.record == current.record
            && previous.label == current.label
    });
    if same_row
        && previous.is_some_and(|previous| {
            previous.cost != current.cost || previous.current_mana != current.current_mana
        })
    {
        let mut message = if current.cost == 0 {
            "No Mana cost.".to_string()
        } else {
            format!("Costs {} Mana.", current.cost)
        };
        if let Some(mana) = current.current_mana {
            message.push_str(&format!(" {} Mana available.", mana));
            if current.cost > mana {
                message.push_str(" Insufficient Mana.");
            }
        }
        return message;
    }
    if same_row && previous.is_some_and(|previous| previous.status_code == current.status_code) {
        // Only the help text arrived later than the row.
        let mut message = String::new();
        push_sentence(&mut message, &current.description);
        return message;
    }

    let mut message = format!(
        "{}, {} of {}.",
        current.label,
        current.selected + 1,
        current.count
    );
    if current.cost == 0 {
        message.push_str(" No Mana cost.");
    } else {
        message.push_str(&format!(" Costs {} Mana.", current.cost));
    }
    if let Some(mana) = current.current_mana {
        message.push_str(&format!(" {} Mana available.", mana));
        if current.cost > mana {
            message.push_str(" Insufficient Mana.");
        }
    } else if current.status_code == 1 {
        message.push_str(" Insufficient Mana.");
    }
    if current.status_code >= 2 && current.cost <= current.current_mana.unwrap_or(u32::MAX) {
        message.push_str(match current.status_code {
            8 => " Not available on Prinny Day.",
            0x0B => " Not available during the Asagi Festival.",
            0x0C | 0x0D => " You don't have the required items.",
            _ => " Currently unavailable.",
        });
    }
    append_record_panel_description(&mut message, &current.description);
    message
}

pub(crate) fn strategy_assembly_senator_name_string_id(name_kind: u8) -> u32 {
    if (1..=0x2B).contains(&name_kind) {
        0x2CD2 + u32::from(name_kind)
    } else {
        0x2C76
    }
}

pub(crate) fn strategy_assembly_senator_class_string_id(class_rank: u8) -> u32 {
    match class_rank {
        0..=4 => 0x2C7A,
        5..=9 => 0x2C79,
        10..=14 => 0x2C78,
        _ => 0x2C77,
    }
}

pub(crate) fn strategy_assembly_senator_preference_string_id(preference: u8) -> u32 {
    match preference {
        1 => 0x2BE4,
        2 => 0x2BE6,
        3 => 0x2BE8,
        4 => 0x2BEA,
        5 => 0x2BEC,
        6 => 0x2BEE,
        7 => 0x2BF0,
        8 | 9 => 0x2BF2,
        10 => 0x2BE3,
        11 => 0x2BF5,
        12 => 0x2BF6,
        13 => 0x2BF7,
        14 => 0x2BF8,
        15 => 0x2BF9,
        19 => 0x2BFA,
        20 | 33 => 0x2BFB,
        21 => 0x2783,
        36 => 0x2925,
        _ => 0x27AB,
    }
}

pub(crate) fn strategy_assembly_senator_preference_fallback(preference: u8) -> &'static str {
    match preference {
        1 => "Fists",
        2 => "Swords",
        3 => "Spears",
        4 => "Bows",
        5 => "Guns",
        6 => "Axes",
        7 => "Staves",
        8 | 9 => "Monster Weapons",
        10 => "Armor",
        11 => "Belts",
        12 => "Shoes",
        13 => "Orbs",
        14 => "Glasses",
        15 => "Muscles",
        19 => "Symbols",
        20 | 33 => "Consumable Items",
        21 => "Hand",
        36 => "Attack Items",
        _ => "None",
    }
}

pub(crate) fn format_strategy_assembly_senator_preference(
    template: &str,
    category: &str,
) -> String {
    let template = template.trim();
    if template.contains("%s") {
        template.replacen("%s", category, 1)
    } else if template.is_empty() {
        format!("Prefers: {}", category)
    } else {
        format!("{} {}", template, category)
    }
}

pub(crate) unsafe fn strategy_assembly_senator_preference_text(
    base: usize,
    preference: u8,
) -> String {
    let preference_label = localized_ui_string_by_id(
        base,
        strategy_assembly_senator_preference_string_id(preference),
    )
    .unwrap_or_else(|| strategy_assembly_senator_preference_fallback(preference).to_string());
    let preference_template =
        localized_ui_string_by_id(base, STRATEGY_ASSEMBLY_SENATOR_PREFERENCE_FORMAT_STRING_ID)
            .unwrap_or_else(|| "Prefers: %s".to_string());
    format_strategy_assembly_senator_preference(&preference_template, &preference_label)
}

pub(crate) unsafe fn strategy_assembly_senator_master(
    base: usize,
    senator_id: u16,
) -> Option<usize> {
    if senator_id == 0 {
        return None;
    }
    let table = read_usize(base.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_COUNT_OFFSET)?)?;
    if table < 0x10000 || count <= 0 || count > 100_000 {
        return None;
    }
    let index = binary_search_index_by_u32(u32::from(senator_id), count as usize, |index| {
        let record = table
            .checked_add(index.checked_mul(STRATEGY_ASSEMBLY_SENATOR_MASTER_RECORD_STRIDE)?)?;
        read_u32(record.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_ID_OFFSET)?)
    })?;
    let record =
        table.checked_add(index.checked_mul(STRATEGY_ASSEMBLY_SENATOR_MASTER_RECORD_STRIDE)?)?;
    is_readable_range(record, STRATEGY_ASSEMBLY_SENATOR_MASTER_RECORD_STRIDE).then_some(record)
}

pub(crate) unsafe fn build_strategy_assembly_senator_speech_snapshot(
    base: usize,
) -> Option<StrategyAssemblySenatorSpeechSnapshot> {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_STRATEGY_ASSEMBLY {
        return None;
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if !ui_owner_heartbeat_is_current(frame, STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst)) {
        return None;
    }
    let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    let state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
    if state != STRATEGY_ASSEMBLY_SENATOR_LIST_STATE {
        return None;
    }
    let (control, _vtable, count, selected, _allocation) =
        strategy_assembly_active_control(base, root, state)?;
    let row = root
        .checked_add(STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET)?
        .checked_add((selected as usize).checked_mul(STRATEGY_ASSEMBLY_SENATOR_ROW_STRIDE)?)?;
    let roster_record = read_usize(row)?;
    if roster_record < 0x10000 || !is_readable_range(roster_record, 0x0C) {
        return None;
    }
    let senator_id = read_i16(roster_record)? as u16;
    let master_record = strategy_assembly_senator_master(base, senator_id)?;
    let name_kind =
        read_u8(master_record.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_NAME_KIND_OFFSET)?)?;
    let class_rank =
        read_u8(master_record.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_CLASS_OFFSET)?)?;
    let preference =
        read_u8(master_record.checked_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_PREFERENCE_OFFSET)?)?;
    let label =
        localized_ui_string_by_id(base, strategy_assembly_senator_name_string_id(name_kind))?;
    let class_label =
        localized_ui_string_by_id(base, strategy_assembly_senator_class_string_id(class_rank))
            .unwrap_or_default();
    let preference_text = strategy_assembly_senator_preference_text(base, preference);
    let description = facility_common_help_text().unwrap_or_default();

    Some(StrategyAssemblySenatorSpeechSnapshot {
        root,
        state,
        control,
        selected,
        count,
        roster_record,
        senator_id,
        master_record,
        name_kind,
        class_rank,
        preference,
        label,
        class_label,
        preference_text,
        description,
    })
}

pub(crate) fn format_strategy_assembly_senator_speech(
    current: &StrategyAssemblySenatorSpeechSnapshot,
) -> String {
    let mut message = format!(
        "{}, senator {} of {}.",
        current.label,
        current.selected + 1,
        current.count
    );
    append_record_panel_description(&mut message, &current.preference_text);
    if !current.class_label.is_empty()
        && !current
            .description
            .to_ascii_lowercase()
            .contains(&current.class_label.to_ascii_lowercase())
    {
        append_record_panel_description(&mut message, &format!("Class: {}", current.class_label));
    }
    append_record_panel_description(&mut message, &current.description);
    message
}

pub(crate) fn format_strategy_assembly_senator_context_detail(
    current: &StrategyAssemblySenatorSpeechSnapshot,
) -> String {
    let mut message = format_strategy_assembly_senator_speech(current);
    message.push_str(
        " The words after Sen. are this senator's individual name; phrases such as Works Hard or Plays All Day are names, not current actions or behavior traits.",
    );
    message.push_str(
        " Low-Class, Middle-Class, High-Class, and Super High-Class are broad level and strength tiers. They do not describe the senator's opinion. The preference line identifies useful ordinary bribe categories.",
    );
    message.push_str(" Viewpoint changes also partially affect other senators in the same party.");
    message
}

pub(crate) unsafe fn poll_strategy_assembly_speech(frame: u64, suppress_speech: bool) {
    if FACILITY_UI_KIND.load(Ordering::SeqCst) != FACILITY_STRATEGY_ASSEMBLY {
        reset_strategy_assembly_speech();
        return;
    }
    if suppress_speech {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
    if state == STRATEGY_ASSEMBLY_SENATOR_LIST_STATE {
        let input_recent = facility_inner_input_is_recent(frame);
        reset_strategy_assembly_bill_speech();
        let Some(snapshot) = build_strategy_assembly_senator_speech_snapshot(base) else {
            reset_strategy_assembly_senator_speech();
            return;
        };
        let message = {
            let Ok(mut last) = strategy_assembly_senator_speech_last().lock() else {
                return;
            };
            if last.as_ref().is_some_and(|previous| {
                strategy_assembly_senator_automatic_row_unchanged(previous, &snapshot)
            }) {
                return;
            }
            let message = format_strategy_assembly_senator_speech(&snapshot);
            *last = Some(snapshot.clone());
            message
        };
        let spoken = speak(&message, true);
        log_line(&format!(
            "strategy_assembly_senator_speak frame={} root=0x{:X} state={} control=0x{:X} selected={} count={} roster=0x{:X} senator_id={} master=0x{:X} name_kind={} class_rank={} preference={} input_recent={} speech={} message={:?}",
            frame,
            snapshot.root,
            snapshot.state,
            snapshot.control,
            snapshot.selected,
            snapshot.count,
            snapshot.roster_record,
            snapshot.senator_id,
            snapshot.master_record,
            snapshot.name_kind,
            snapshot.class_rank,
            snapshot.preference,
            input_recent,
            spoken,
            message
        ));
        return;
    }
    if !assembly_ui_is_live() && !facility_inner_input_is_recent(frame) {
        return;
    }
    if state != STRATEGY_ASSEMBLY_BILL_LIST_STATE {
        reset_strategy_assembly_speech();
        return;
    }
    reset_strategy_assembly_senator_speech();
    let Some(snapshot) = build_strategy_assembly_speech_snapshot(base) else {
        reset_strategy_assembly_bill_speech();
        return;
    };
    let (message, interrupt) = {
        let Ok(mut last) = strategy_assembly_speech_last().lock() else {
            return;
        };
        if last.as_ref() == Some(&snapshot) {
            return;
        }
        let message = format_strategy_assembly_speech(last.as_ref(), &snapshot);
        // Opening the list must not cut off what led there, and a late help
        // text must not cut off its own row.
        let interrupt = last
            .as_ref()
            .is_some_and(|previous| previous.selected != snapshot.selected);
        *last = Some(snapshot.clone());
        (message, interrupt)
    };
    if message.is_empty() {
        return;
    }
    let spoken = speak(&message, interrupt);
    log_line(&format!(
        "strategy_assembly_speak frame={} root=0x{:X} state={} control=0x{:X} selected={} count={} record=0x{:X} id={} status={} cost={} mana={:?} speech={} message={:?}",
        frame,
        snapshot.root,
        snapshot.state,
        snapshot.control,
        snapshot.selected,
        snapshot.count,
        snapshot.record,
        snapshot.record_id,
        snapshot.status_code,
        snapshot.cost,
        snapshot.current_mana,
        spoken,
        message
    ));
}

pub(crate) unsafe fn strategy_assembly_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    if let Some(snapshot) = build_strategy_assembly_speech_snapshot(module) {
        return Some(ContextDetailAnnouncement {
            provider: ContextDetailProvider::StrategyAssembly,
            message: format_strategy_assembly_speech(None, &snapshot),
        });
    }
    let snapshot = build_strategy_assembly_senator_speech_snapshot(module)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::StrategyAssembly,
        message: format_strategy_assembly_senator_context_detail(&snapshot),
    })
}

pub(crate) unsafe fn strategy_assembly_room_action_context_detail(
    module: usize,
) -> Option<ContextDetailAnnouncement> {
    let snapshot = build_strategy_assembly_room_action_speech_snapshot(module)?;
    Some(ContextDetailAnnouncement {
        provider: ContextDetailProvider::StrategyAssembly,
        message: format_strategy_assembly_room_action_speech(None, &snapshot),
    })
}

pub(crate) fn install_strategy_assembly_bill_render_hook() -> Result<(), String> {
    if STRATEGY_ASSEMBLY_BILL_RENDER_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + STRATEGY_ASSEMBLY_BILL_RENDER_OFFSET) as *mut u8;
        let trampoline = install_strategy_assembly_bill_render_relocated_hook(
            target,
            hooked_strategy_assembly_bill_render as *mut c_void,
        )?;
        STRATEGY_ASSEMBLY_BILL_RENDER_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        STRATEGY_ASSEMBLY_BILL_RENDER_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Strategy Assembly Topic List renderer hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe fn install_strategy_assembly_bill_render_relocated_hook(
    target: *mut u8,
    detour: *mut c_void,
) -> Result<*mut c_void, String> {
    verify_inline_hook_prefix(
        "Strategy Assembly Topic List renderer",
        target,
        &[
            0x4C, 0x8B, 0xDC, 0x48, 0x81, 0xEC, 0x98, 0x02, 0x00, 0x00, 0x48, 0x8B, 0x05,
        ],
    )?;
    let displacement = ptr::read_unaligned(target.add(13) as *const i32) as isize;
    let absolute_source = (target.add(STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN) as isize)
        .wrapping_add(displacement) as usize;
    let trampoline_size = 10 + 10 + 14;
    let trampoline = VirtualAlloc(
        ptr::null_mut(),
        trampoline_size,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_EXECUTE_READWRITE,
    ) as *mut u8;
    if trampoline.is_null() {
        return Err(
            "VirtualAlloc failed for Strategy Assembly Topic List renderer trampoline".to_string(),
        );
    }

    ptr::copy_nonoverlapping(target, trampoline, 10);
    ptr::write(trampoline.add(10), 0x48u8);
    ptr::write(trampoline.add(11), 0xA1u8);
    ptr::write_unaligned(trampoline.add(12) as *mut usize, absolute_source);
    write_abs_jmp(
        trampoline.add(20),
        target.add(STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN) as *mut c_void,
    );
    FlushInstructionCache(
        GetCurrentProcess(),
        trampoline as *const c_void,
        trampoline_size,
    );

    let mut old_protect: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN,
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return Err(
            "VirtualProtect enable-write failed for Strategy Assembly Topic List renderer hook"
                .to_string(),
        );
    }
    write_abs_jmp(target, detour);
    for index in 14..STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN {
        ptr::write(target.add(index), 0x90u8);
    }
    FlushInstructionCache(
        GetCurrentProcess(),
        target as *const c_void,
        STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN,
    );

    let mut ignored: Dword = 0;
    if VirtualProtect(
        target as *mut c_void,
        STRATEGY_ASSEMBLY_BILL_RENDER_PATCH_LEN,
        old_protect,
        &mut ignored,
    ) == 0
    {
        return Err(
            "VirtualProtect restore failed for Strategy Assembly Topic List renderer hook"
                .to_string(),
        );
    }
    log_line(&format!(
        "strategy_assembly_bill_render relocated trampoline absolute_source=0x{:X}",
        absolute_source
    ));
    Ok(trampoline as *mut c_void)
}

pub(crate) fn install_strategy_assembly_senator_render_hook() -> Result<(), String> {
    if STRATEGY_ASSEMBLY_SENATOR_RENDER_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }
    unsafe {
        let base = module_base()?;
        let target = (base + STRATEGY_ASSEMBLY_SENATOR_RENDER_OFFSET) as *mut u8;
        let actual = read_byte_block::<STRATEGY_ASSEMBLY_SENATOR_RENDER_PATCH_LEN>(target as usize)
            .ok_or_else(|| {
                "Strategy Assembly standalone Senator List renderer prologue is unreadable"
                    .to_string()
            })?;
        if actual != STRATEGY_ASSEMBLY_SENATOR_RENDER_PROLOGUE {
            return Err(
                "Strategy Assembly standalone Senator List renderer prologue did not match"
                    .to_string(),
            );
        }
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_strategy_assembly_senator_render as *mut c_void,
            STRATEGY_ASSEMBLY_SENATOR_RENDER_PATCH_LEN,
        )?;
        STRATEGY_ASSEMBLY_SENATOR_RENDER_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
        STRATEGY_ASSEMBLY_SENATOR_RENDER_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "Strategy Assembly standalone Senator List renderer hook patched: base=0x{:X}, target={:p}, trampoline={:p}",
            base, target, trampoline
        ));
    }
    Ok(())
}

pub(crate) unsafe extern "system" fn hooked_strategy_assembly_bill_render(root: usize) {
    let call = STRATEGY_ASSEMBLY_BILL_RENDER_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = STRATEGY_ASSEMBLY_BILL_RENDER_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    if !capture_strategy_assembly_render_owner(
        frame,
        root,
        STRATEGY_ASSEMBLY_BILL_LIST_STATE,
        "bill_renderer",
        call,
    ) && (call <= 3 || string_trace_active())
    {
        log_line(&format!(
            "strategy_assembly_render_owner_rejected call={} frame={} source=bill_renderer root=0x{:X}",
            call, frame, root
        ));
    }
}

pub(crate) unsafe extern "system" fn hooked_strategy_assembly_senator_render(root: usize) {
    let call = STRATEGY_ASSEMBLY_SENATOR_RENDER_CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    let original = STRATEGY_ASSEMBLY_SENATOR_RENDER_TRAMPOLINE.load(Ordering::SeqCst);
    if original != 0 {
        let original_fn: FacilityUiFn = std::mem::transmute(original);
        original_fn(root);
    }
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    STRATEGY_ASSEMBLY_SENATOR_RENDER_LAST_ROOT.store(root, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_SENATOR_RENDER_LAST_FRAME.store(frame, Ordering::SeqCst);
    if !capture_strategy_assembly_render_owner(
        frame,
        root,
        STRATEGY_ASSEMBLY_SENATOR_LIST_STATE,
        "standalone_senator_renderer",
        call,
    ) && (call <= 3 || string_trace_active())
    {
        log_line(&format!(
            "strategy_assembly_render_owner_rejected call={} frame={} source=standalone_senator_renderer root=0x{:X}",
            call, frame, root
        ));
    }
}

pub(crate) fn strategy_assembly_list_position_is_valid(
    count: i32,
    selected: i32,
    maximum: i32,
) -> bool {
    count > 0 && count <= maximum && selected >= 0 && selected < count
}

pub(crate) unsafe fn strategy_assembly_active_control(
    base: usize,
    root: usize,
    state: i32,
) -> Option<(usize, usize, i32, i32, usize)> {
    let (control_offset, count_offset, selected_offset, maximum) = match state {
        STRATEGY_ASSEMBLY_BILL_LIST_STATE => (
            STRATEGY_ASSEMBLY_BILL_CONTROL_OFFSET,
            STRATEGY_ASSEMBLY_BILL_COUNT_OFFSET,
            STRATEGY_ASSEMBLY_BILL_SELECTED_OFFSET,
            STRATEGY_ASSEMBLY_MAX_BILLS,
        ),
        STRATEGY_ASSEMBLY_SENATOR_LIST_STATE => (
            STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET,
            STRATEGY_ASSEMBLY_SENATOR_COUNT_OFFSET,
            STRATEGY_ASSEMBLY_SENATOR_SELECTED_OFFSET,
            STRATEGY_ASSEMBLY_MAX_SENATORS,
        ),
        _ => return None,
    };
    let live_bills = state == STRATEGY_ASSEMBLY_BILL_LIST_STATE && assembly_ui_is_root(root);
    let shift = if live_bills {
        STRATEGY_ASSEMBLY_LAYOUT_SHIFT
    } else {
        0
    };
    let control = root.checked_add(control_offset - shift)?;
    let allocation = allocation_base_for_address(root);
    if root < 0x10000 || allocation == 0 || !is_readable_range(root, 1) {
        return None;
    }
    let vtable = read_usize(control)?;
    let count = read_i32(root.checked_add(count_offset - shift)?)?;
    let selected = read_i32(root.checked_add(selected_offset - shift)?)?;
    if !is_probable_game_vtable(vtable, base)
        || !strategy_assembly_list_position_is_valid(count, selected, maximum)
    {
        return None;
    }
    let required_end = if live_bills {
        root.checked_add(STRATEGY_ASSEMBLY_LIVE_SIZE - 1)?
    } else if state == STRATEGY_ASSEMBLY_BILL_LIST_STATE {
        root.checked_add(STRATEGY_ASSEMBLY_UI_SNAPSHOT_SIZE.checked_sub(1)?)?
    } else {
        root.checked_add(STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET)?
            .checked_add((selected as usize).checked_mul(STRATEGY_ASSEMBLY_SENATOR_ROW_STRIDE)?)?
            .checked_add(STRATEGY_ASSEMBLY_SENATOR_ROW_STRIDE.checked_sub(1)?)?
    };
    if allocation_base_for_address(control) != allocation
        || allocation_base_for_address(required_end) != allocation
        || !is_readable_range(required_end, 1)
    {
        return None;
    }
    Some((control, vtable, count, selected, allocation))
}

pub(crate) unsafe fn capture_strategy_assembly_render_owner(
    frame: u64,
    root: usize,
    state: i32,
    source: &str,
    call: u64,
) -> bool {
    if !strategy_assembly_activation_is_current() && !assembly_ui_is_live() {
        return false;
    }
    let Ok(base) = module_base() else {
        return false;
    };
    let Some((control, vtable, count, selected, allocation)) =
        strategy_assembly_active_control(base, root, state)
    else {
        return false;
    };

    let previous_root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    let previous_state = STRATEGY_ASSEMBLY_STATE.swap(state, Ordering::SeqCst);
    let previous_kind = FACILITY_UI_KIND.load(Ordering::SeqCst);
    STRATEGY_ASSEMBLY_RUNTIME_VTABLE.store(vtable, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_LAST_FRAME.store(frame, Ordering::SeqCst);
    set_facility_ui_context(FACILITY_STRATEGY_ASSEMBLY, root);
    if previous_state != state {
        reset_strategy_assembly_speech();
    }
    if previous_root != root
        || previous_state != state
        || previous_kind != FACILITY_STRATEGY_ASSEMBLY
        || (call != 0 && call <= 3)
    {
        log_line(&format!(
            "strategy_assembly_render_owner_transition call={} frame={} source={} root=0x{:X} state={} allocation=0x{:X} control=0x{:X} vtable=0x{:X} selected={} count={}",
            call,
            frame,
            source,
            root,
            state,
            allocation,
            control,
            vtable,
            selected,
            count
        ));
    }
    true
}

#[derive(Clone, Copy)]
pub(crate) struct StrategyAssemblyOwnerCandidate {
    pub(crate) root: usize,
    pub(crate) vtable: usize,
    pub(crate) bill_count: i32,
    pub(crate) bill_selected: i32,
}

pub(crate) fn strategy_assembly_root_from_character_control(control: usize) -> Option<usize> {
    let root = control.checked_sub(STRATEGY_ASSEMBLY_CHARACTER_CONTROL_OFFSET)?;
    (root >= 0x10000).then_some(root)
}

pub(crate) fn strategy_assembly_activation_is_current() -> bool {
    HUB_ACTIVATE_LAST_EVENT_ID.load(Ordering::SeqCst) == STRATEGY_ASSEMBLY_EVENT_ID
}

pub(crate) unsafe fn validate_strategy_assembly_character_control(
    control: usize,
) -> Option<StrategyAssemblyOwnerCandidate> {
    let base = module_base().ok()?;
    let root = strategy_assembly_root_from_character_control(control)?;
    let root_end = root.checked_add(STRATEGY_ASSEMBLY_UI_SNAPSHOT_SIZE.checked_sub(1)?)?;
    let allocation = allocation_base_for_address(root);
    if allocation == 0
        || allocation_base_for_address(control) != allocation
        || allocation_base_for_address(root_end) != allocation
        || !is_readable_range(root, 0x20)
        || !is_readable_range(root_end, 1)
    {
        return None;
    }

    let character_count = read_i32(control.checked_add(0x0C)?)?;
    let character_selected = read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?)?;
    if !strategy_assembly_list_position_is_valid(
        character_count,
        character_selected,
        STRATEGY_ASSEMBLY_MAX_BILLS,
    ) {
        return None;
    }

    let character_vtable = read_usize(control)?;
    let (_, bill_vtable, bill_count, bill_selected, _) =
        strategy_assembly_active_control(base, root, STRATEGY_ASSEMBLY_BILL_LIST_STATE)?;
    if !is_probable_game_vtable(character_vtable, base) {
        return None;
    }

    Some(StrategyAssemblyOwnerCandidate {
        root,
        vtable: bill_vtable,
        bill_count,
        bill_selected,
    })
}

pub(crate) unsafe fn strategy_assembly_candidate_from_observed_controls(
    frame: u64,
) -> Option<(u64, usize, StrategyAssemblyOwnerCandidate)> {
    if !strategy_assembly_activation_is_current() {
        return None;
    }
    let activation_frame = HUB_ACTIVATE_LAST_FRAME.load(Ordering::SeqCst);
    let control_frame = LAST_WIDE_MENU_CONTROL_FRAME.load(Ordering::Relaxed);
    let mut controls = Vec::new();
    if control_frame >= activation_frame && control_frame <= frame {
        controls.push((
            control_frame,
            u64::MAX,
            LAST_WIDE_MENU_CONTROL.load(Ordering::Relaxed),
        ));
    }
    if let Ok(accesses) = menu_control_access_cache().try_lock() {
        controls.extend(
            accesses
                .iter()
                .filter(|access| {
                    access.source == MenuControlAccessSource::SelectedWideRow
                        && access.frame >= activation_frame
                        && access.frame <= frame
                })
                .map(|access| (access.frame, access.call, access.control)),
        );
    }
    controls.sort_unstable_by(|left, right| right.cmp(left));
    controls.dedup_by_key(|entry| entry.2);
    controls
        .into_iter()
        .find_map(|(control_frame, _, control)| {
            validate_strategy_assembly_character_control(control)
                .map(|candidate| (control_frame, control, candidate))
        })
}

pub(crate) fn strategy_assembly_picker_confirmation_is_live(
    activation_frame: u64,
    control_frame: u64,
    invalidation_frame: u64,
    frame: u64,
    fallback_visible: bool,
) -> bool {
    !fallback_visible
        && activation_frame != 0
        && control_frame >= activation_frame
        && control_frame > invalidation_frame
        && control_frame <= frame
}

pub(crate) fn strategy_assembly_fallback_evidence(
    bill_changed: bool,
    fresh_character_confirmation: bool,
    recent_navigation: bool,
) -> bool {
    fresh_character_confirmation || (recent_navigation && bill_changed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StrategyAssemblyFallbackObservation {
    pub(crate) fresh_character_confirmation: bool,
    pub(crate) recent_navigation: bool,
    pub(crate) acquire: bool,
}

pub(crate) fn strategy_assembly_fallback_observation(
    activation_frame: u64,
    confirmation_frame: u64,
    consumed_confirmation_frame: u64,
    navigation_frame: u64,
    frame: u64,
    bill_changed: bool,
) -> StrategyAssemblyFallbackObservation {
    let confirmed_since_activation = confirmation_frame >= activation_frame
        && confirmation_frame != 0
        && confirmation_frame <= frame;
    let fresh_character_confirmation = confirmed_since_activation
        && confirmation_frame != consumed_confirmation_frame
        && menu_control_frame_is_recent(frame, confirmation_frame, MENU_CONTROL_INPUT_GRACE_FRAMES);
    let recent_navigation = navigation_frame >= activation_frame
        && menu_control_frame_is_recent(frame, navigation_frame, MENU_CONTROL_INPUT_GRACE_FRAMES);
    StrategyAssemblyFallbackObservation {
        fresh_character_confirmation,
        recent_navigation,
        acquire: strategy_assembly_fallback_evidence(
            bill_changed,
            fresh_character_confirmation,
            recent_navigation,
        ),
    }
}

pub(crate) fn strategy_assembly_fallback_query_matches(
    visible: bool,
    observed_root: usize,
    observed_count: i32,
    observed_selected: i32,
    candidate: &StrategyAssemblyOwnerCandidate,
) -> bool {
    visible
        && observed_root == candidate.root
        && observed_count == candidate.bill_count
        && observed_selected == candidate.bill_selected
}

pub(crate) fn reset_strategy_assembly_fallback_observation(activation_frame: u64) {
    STRATEGY_ASSEMBLY_FALLBACK_ACTIVATION_FRAME.store(activation_frame, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_FALLBACK_ROOT.store(0, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_FALLBACK_CONTROL_FRAME.store(0, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_FALLBACK_BILL_COUNT.store(i32::MIN, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_FALLBACK_BILL_SELECTED.store(i32::MIN, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_FALLBACK_CONSUMED_CONFIRM_FRAME.store(0, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_CHARACTER_CONFIRM_FRAME.store(0, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_PICKER_INVALIDATION_FRAME.store(activation_frame, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(false, Ordering::SeqCst);
}

pub(crate) unsafe fn recover_strategy_assembly_fallback_owner_for_query(frame: u64) -> bool {
    if !strategy_assembly_activation_is_current()
        || explicit_hub_selection_is_recent(frame)
        || !STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.load(Ordering::SeqCst)
    {
        return false;
    }
    let Some((control_frame, character_control, candidate)) =
        strategy_assembly_candidate_from_observed_controls(frame)
    else {
        return false;
    };
    if !strategy_assembly_fallback_query_matches(
        true,
        STRATEGY_ASSEMBLY_FALLBACK_ROOT.load(Ordering::SeqCst),
        STRATEGY_ASSEMBLY_FALLBACK_BILL_COUNT.load(Ordering::SeqCst),
        STRATEGY_ASSEMBLY_FALLBACK_BILL_SELECTED.load(Ordering::SeqCst),
        &candidate,
    ) {
        return false;
    }

    STRATEGY_ASSEMBLY_RUNTIME_VTABLE.store(candidate.vtable, Ordering::SeqCst);
    let captured = capture_strategy_assembly_render_owner(
        frame,
        candidate.root,
        STRATEGY_ASSEMBLY_BILL_LIST_STATE,
        "explicit_query",
        0,
    );
    if captured {
        log_line(&format!(
            "strategy_assembly_fallback_query_recovery frame={} character_control=0x{:X} character_control_frame={} root=0x{:X} bill_selected={} bill_count={}",
            frame,
            character_control,
            control_frame,
            candidate.root,
            candidate.bill_selected,
            candidate.bill_count
        ));
    }
    captured
}

pub(crate) unsafe fn capture_strategy_assembly_control_ancestry(frame: u64, reason: &str) {
    let event_id = HUB_ACTIVATE_LAST_EVENT_ID.load(Ordering::SeqCst);
    let activation_frame = HUB_ACTIVATE_LAST_FRAME.load(Ordering::SeqCst);
    let control = LAST_WIDE_MENU_CONTROL.load(Ordering::Relaxed);
    let control_frame = LAST_WIDE_MENU_CONTROL_FRAME.load(Ordering::Relaxed);
    let candidate_root = strategy_assembly_root_from_character_control(control).unwrap_or(0);
    let base = module_base().ok();
    let expected_base_vtable =
        base.map(|base| base.saturating_add(STRATEGY_ASSEMBLY_VTABLE_OFFSET));
    let control_vtable = read_usize(control);
    let control_count = read_i32(control.saturating_add(0x0C));
    let control_selected = read_i32(control.saturating_add(MENU_SELECTED_FIELD_OFFSET));
    let control_allocation = allocation_base_for_address(control);
    let root_vtable = read_usize(candidate_root);
    let root_state = read_i32(candidate_root.saturating_add(STRATEGY_ASSEMBLY_STATE_OFFSET));
    let root_allocation = allocation_base_for_address(candidate_root);
    let root_end_allocation = candidate_root
        .checked_add(STRATEGY_ASSEMBLY_UI_SNAPSHOT_SIZE.saturating_sub(1))
        .map(|address| allocation_base_for_address(address))
        .unwrap_or(0);
    let bill_control = candidate_root.saturating_add(STRATEGY_ASSEMBLY_BILL_CONTROL_OFFSET);
    let senator_control =
        candidate_root.saturating_add(STRATEGY_ASSEMBLY_RELATED_SENATOR_CONTROL_OFFSET);
    let bill_vtable = read_usize(bill_control);
    let bill_count = read_i32(candidate_root.saturating_add(STRATEGY_ASSEMBLY_BILL_COUNT_OFFSET));
    let bill_selected =
        read_i32(candidate_root.saturating_add(STRATEGY_ASSEMBLY_BILL_SELECTED_OFFSET));
    let senator_vtable = read_usize(senator_control);
    let senator_count =
        read_i32(candidate_root.saturating_add(STRATEGY_ASSEMBLY_RELATED_SENATOR_COUNT_OFFSET));
    let senator_selected =
        read_i32(candidate_root.saturating_add(STRATEGY_ASSEMBLY_RELATED_SENATOR_SELECTED_OFFSET));
    let structurally_valid = validate_strategy_assembly_character_control(control).is_some();
    let acquired = false;
    let owner_root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    let owner_state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
    let owner_vtable = STRATEGY_ASSEMBLY_RUNTIME_VTABLE.load(Ordering::SeqCst);
    log_line(&format!(
        "strategy_assembly_control_ancestry frame={} key={} activation_event={} activation_frame={} activation_age={} control=0x{:X} control_frame={} control_age={} control_vtable={:?} control_count={:?} control_selected={:?} control_allocation=0x{:X} candidate_root=0x{:X} expected_base_vtable={:?} root_vtable={:?} root_state={:?} root_allocation=0x{:X} root_end_allocation=0x{:X} bill_control=0x{:X} bill_vtable={:?} bill_count={:?} bill_selected={:?} senator_control=0x{:X} senator_vtable={:?} senator_count={:?} senator_selected={:?} structural_valid={} acquired={} owner_root=0x{:X} owner_state={} owner_vtable=0x{:X}",
        frame,
        reason,
        event_id,
        activation_frame,
        frame.saturating_sub(activation_frame),
        control,
        control_frame,
        frame.saturating_sub(control_frame),
        control_vtable,
        control_count,
        control_selected,
        control_allocation,
        candidate_root,
        expected_base_vtable,
        root_vtable,
        root_state,
        root_allocation,
        root_end_allocation,
        bill_control,
        bill_vtable,
        bill_count,
        bill_selected,
        senator_control,
        senator_vtable,
        senator_count,
        senator_selected,
        structurally_valid,
        acquired,
        owner_root,
        owner_state,
        owner_vtable
    ));
}

pub(crate) unsafe fn capture_strategy_assembly_standalone_senator_probe(frame: u64, reason: &str) {
    let installed = STRATEGY_ASSEMBLY_SENATOR_RENDER_INSTALLED.load(Ordering::SeqCst);
    let calls = STRATEGY_ASSEMBLY_SENATOR_RENDER_CALLS.load(Ordering::SeqCst);
    let root = STRATEGY_ASSEMBLY_SENATOR_RENDER_LAST_ROOT.load(Ordering::SeqCst);
    let render_frame = STRATEGY_ASSEMBLY_SENATOR_RENDER_LAST_FRAME.load(Ordering::SeqCst);
    let base = module_base().ok();
    let control = root.saturating_add(STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET);
    let control_vtable = read_usize(control);
    let count = read_i32(root.saturating_add(STRATEGY_ASSEMBLY_SENATOR_COUNT_OFFSET));
    let selected = read_i32(root.saturating_add(STRATEGY_ASSEMBLY_SENATOR_SELECTED_OFFSET));
    let row = match (count, selected) {
        (Some(count), Some(selected))
            if strategy_assembly_list_position_is_valid(
                count,
                selected,
                STRATEGY_ASSEMBLY_MAX_SENATORS,
            ) =>
        {
            root.checked_add(STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET)
                .and_then(|row| {
                    row.checked_add(
                        (selected as usize).checked_mul(STRATEGY_ASSEMBLY_SENATOR_ROW_STRIDE)?,
                    )
                })
                .unwrap_or(0)
        }
        _ => 0,
    };
    let roster_record = read_usize(row).filter(|record| *record >= 0x10000);
    let row_index = read_usize(row.saturating_add(0x08));
    let row_aux = read_usize(row.saturating_add(0x10));
    let senator_id = roster_record
        .and_then(|record| read_i16(record))
        .map(|id| id as u16);
    let master_record = match (base, senator_id) {
        (Some(base), Some(senator_id)) => strategy_assembly_senator_master(base, senator_id),
        _ => None,
    };
    let master_id = master_record.and_then(|master| {
        read_u32(master.saturating_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_ID_OFFSET))
    });
    let name_kind = master_record.and_then(|master| {
        read_u8(master.saturating_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_NAME_KIND_OFFSET))
    });
    let class_rank = master_record.and_then(|master| {
        read_u8(master.saturating_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_CLASS_OFFSET))
    });
    let preference = master_record.and_then(|master| {
        read_u8(master.saturating_add(STRATEGY_ASSEMBLY_SENATOR_MASTER_PREFERENCE_OFFSET))
    });
    let label = match (base, name_kind) {
        (Some(base), Some(name_kind)) => {
            localized_ui_string_by_id(base, strategy_assembly_senator_name_string_id(name_kind))
        }
        _ => None,
    };
    let class_label = match (base, class_rank) {
        (Some(base), Some(class_rank)) => {
            localized_ui_string_by_id(base, strategy_assembly_senator_class_string_id(class_rank))
        }
        _ => None,
    };
    let preference_text = match (base, preference) {
        (Some(base), Some(preference)) => {
            let category = localized_ui_string_by_id(
                base,
                strategy_assembly_senator_preference_string_id(preference),
            )
            .unwrap_or_else(|| {
                strategy_assembly_senator_preference_fallback(preference).to_string()
            });
            let template = localized_ui_string_by_id(
                base,
                STRATEGY_ASSEMBLY_SENATOR_PREFERENCE_FORMAT_STRING_ID,
            )
            .unwrap_or_else(|| "Prefers: %s".to_string());
            Some(format_strategy_assembly_senator_preference(
                &template, &category,
            ))
        }
        _ => None,
    };
    let structural_valid = base.is_some_and(|base| {
        strategy_assembly_active_control(base, root, STRATEGY_ASSEMBLY_SENATOR_LIST_STATE).is_some()
    });
    let owner_root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    let owner_state = STRATEGY_ASSEMBLY_STATE.load(Ordering::SeqCst);
    let owner_last_frame = STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst);
    log_line(&format!(
        "strategy_assembly_standalone_senator_probe frame={} key={} installed={} calls={} activation_current={} last_root=0x{:X} render_frame={} render_age={} root_allocation=0x{:X} control=0x{:X} control_allocation=0x{:X} control_vtable={:?} count={:?} selected={:?} structural_valid={} row=0x{:X} roster=0x{:X} row_index={:?} row_aux={:?} senator_id={:?} master=0x{:X} master_id={:?} name_kind={:?} class_rank={:?} preference={:?} label={:?} class_label={:?} preference_text={:?} owner_root=0x{:X} owner_state={} owner_last_frame={} owner_age={}",
        frame,
        reason,
        installed,
        calls,
        strategy_assembly_activation_is_current(),
        root,
        render_frame,
        frame.saturating_sub(render_frame),
        allocation_base_for_address(root),
        control,
        allocation_base_for_address(control),
        control_vtable,
        count,
        selected,
        structural_valid,
        row,
        roster_record.unwrap_or(0),
        row_index,
        row_aux,
        senator_id,
        master_record.unwrap_or(0),
        master_id,
        name_kind,
        class_rank,
        preference,
        label,
        class_label,
        preference_text,
        owner_root,
        owner_state,
        owner_last_frame,
        frame.saturating_sub(owner_last_frame)
    ));
}

pub(crate) fn clear_strategy_assembly_owner(frame: u64, root: usize, source: &str) {
    let current_root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    if root != 0 && current_root != root {
        return;
    }
    let previous_root = STRATEGY_ASSEMBLY_UI_ROOT.swap(0, Ordering::SeqCst);
    let previous_state = STRATEGY_ASSEMBLY_STATE.swap(i32::MIN, Ordering::SeqCst);
    let previous_vtable = STRATEGY_ASSEMBLY_RUNTIME_VTABLE.swap(0, Ordering::SeqCst);
    STRATEGY_ASSEMBLY_LAST_FRAME.store(0, Ordering::SeqCst);
    if previous_root != 0 {
        log_line(&format!(
            "strategy_assembly_lifecycle_owner_exit frame={} source={} root=0x{:X} state={} vtable=0x{:X}",
            frame, source, previous_root, previous_state, previous_vtable
        ));
        reset_strategy_assembly_speech();
    }
    if FACILITY_UI_KIND.load(Ordering::SeqCst) == FACILITY_STRATEGY_ASSEMBLY {
        clear_facility_ui_context();
    }
}

pub(crate) unsafe fn poll_strategy_assembly_owner(frame: u64) {
    if poll_assembly_ui(frame) {
        return;
    }
    if !strategy_assembly_activation_is_current() {
        if STRATEGY_ASSEMBLY_FALLBACK_ACTIVATION_FRAME.load(Ordering::SeqCst) != 0 {
            reset_strategy_assembly_fallback_observation(0);
        }
        let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
        if root != 0 {
            clear_strategy_assembly_owner(frame, root, "activation_changed");
        }
        return;
    }

    let activation_frame = HUB_ACTIVATE_LAST_FRAME.load(Ordering::SeqCst);
    if STRATEGY_ASSEMBLY_FALLBACK_ACTIVATION_FRAME.load(Ordering::SeqCst) != activation_frame {
        reset_strategy_assembly_fallback_observation(activation_frame);
    }

    let Some((control_frame, character_control, candidate)) =
        strategy_assembly_candidate_from_observed_controls(frame)
    else {
        let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
        if root != 0
            && !ui_owner_heartbeat_is_current(
                frame,
                STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst),
            )
        {
            clear_strategy_assembly_owner(frame, root, "renderer_heartbeat_expired");
        }
        return;
    };

    let previous_root = STRATEGY_ASSEMBLY_FALLBACK_ROOT.swap(candidate.root, Ordering::SeqCst);
    let previous_control_frame =
        STRATEGY_ASSEMBLY_FALLBACK_CONTROL_FRAME.swap(control_frame, Ordering::SeqCst);
    let previous_count =
        STRATEGY_ASSEMBLY_FALLBACK_BILL_COUNT.swap(candidate.bill_count, Ordering::SeqCst);
    let previous_selected =
        STRATEGY_ASSEMBLY_FALLBACK_BILL_SELECTED.swap(candidate.bill_selected, Ordering::SeqCst);
    let picker_boundary =
        previous_root != candidate.root || previous_control_frame != control_frame;
    let bill_changed = previous_root == candidate.root
        && previous_count != i32::MIN
        && (previous_count != candidate.bill_count || previous_selected != candidate.bill_selected);
    let confirmation_frame = STRATEGY_ASSEMBLY_CHARACTER_CONFIRM_FRAME.load(Ordering::SeqCst);
    let navigation_frame = MENU_CONTROL_NAVIGATION_FRAME.load(Ordering::SeqCst);
    let observation = strategy_assembly_fallback_observation(
        activation_frame,
        confirmation_frame,
        STRATEGY_ASSEMBLY_FALLBACK_CONSUMED_CONFIRM_FRAME.load(Ordering::SeqCst),
        navigation_frame,
        frame,
        bill_changed,
    );
    let fresh_character_confirmation = observation.fresh_character_confirmation;
    let fallback_evidence = observation.acquire;
    if bill_changed || fresh_character_confirmation {
        log_line(&format!(
            "strategy_assembly_fallback_observation frame={} activation_frame={} control_frame={} root=0x{:X} bill_selected={} bill_count={} bill_changed={} confirmation_frame={} navigation_frame={} recent_navigation={} acquire={}",
            frame,
            activation_frame,
            control_frame,
            candidate.root,
            candidate.bill_selected,
            candidate.bill_count,
            bill_changed,
            confirmation_frame,
            navigation_frame,
            observation.recent_navigation,
            fallback_evidence
        ));
    }

    let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
    if root != 0
        && ui_owner_heartbeat_is_current(frame, STRATEGY_ASSEMBLY_LAST_FRAME.load(Ordering::SeqCst))
    {
        if fresh_character_confirmation {
            STRATEGY_ASSEMBLY_FALLBACK_CONSUMED_CONFIRM_FRAME
                .store(confirmation_frame, Ordering::SeqCst);
            STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(true, Ordering::SeqCst);
        }
        return;
    }
    if root != 0 {
        clear_strategy_assembly_owner(frame, root, "renderer_heartbeat_expired");
    }
    if !fallback_evidence {
        return;
    }

    STRATEGY_ASSEMBLY_RUNTIME_VTABLE.store(candidate.vtable, Ordering::SeqCst);
    let source = if fresh_character_confirmation {
        "character_confirmation"
    } else {
        "embedded_bill_navigation"
    };
    if capture_strategy_assembly_render_owner(
        frame,
        candidate.root,
        STRATEGY_ASSEMBLY_BILL_LIST_STATE,
        source,
        0,
    ) {
        if fresh_character_confirmation {
            STRATEGY_ASSEMBLY_FALLBACK_CONSUMED_CONFIRM_FRAME
                .store(confirmation_frame, Ordering::SeqCst);
        }
        STRATEGY_ASSEMBLY_FALLBACK_VISIBLE.store(true, Ordering::SeqCst);
        log_line(&format!(
            "strategy_assembly_fallback_owner_capture frame={} source={} activation_frame={} character_control=0x{:X} character_control_frame={} root=0x{:X} bill_selected={} bill_count={} bill_changed={} picker_boundary={} navigation_frame={}",
            frame,
            source,
            activation_frame,
            character_control,
            control_frame,
            candidate.root,
            candidate.bill_selected,
            candidate.bill_count,
            bill_changed,
            picker_boundary,
            navigation_frame
        ));
    }
}
