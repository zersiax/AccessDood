//! Describes in words what the player would see: the place they are in, the
//! stage chosen in the Dimension Guide, and what a skill looks like.

use super::*;

const VK_V: i32 = 0x56;
const SHOW_START_OFFSET: usize = 0x19_0140;
const SHOW_START_PROLOGUE: [u8; 15] = [
    0x48, 0x89, 0x6C, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24, 0x18, 0x57, 0x41, 0x54, 0x41, 0x55,
];
const ACTION_SKILL_ID_OFFSET: usize = 0x2_7670;
const FIRST_SKILL_SHOW: i32 = 12_000_000;
const SKILL_SHOW_COUNT: i32 = 100_000;

type ShowStartFn =
    unsafe extern "system" fn(usize, i32, usize, usize, usize, i32, usize, *mut usize) -> i32;
static SHOW_START_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
/// The first described skill whose show began since the last picture, or 0.
static STARTED_SKILL: AtomicI32 = AtomicI32::new(0);

const LOADED_MAPS_PTR_OFFSET: usize = 0xB6_6A18;
const LOADED_MAP_NUMBER_OFFSET: usize = 0xC;
const LOADED_MAP_USED_OFFSET: usize = 0x504;
const LOADED_MAP_STRIDE: usize = 0x1_4E50;
const LOADED_MAP_SLOTS: usize = 64;
/// The hub grows during the story, but keeps its looks.
const HUB_MAPS: std::ops::RangeInclusive<u16> = 30_001..=30_009;

fn find<K: Ord + Copy>(texts: &[(K, &'static str)], key: K) -> Option<&'static str> {
    texts
        .binary_search_by_key(&key, |(id, _)| *id)
        .ok()
        .map(|place| texts[place].1)
}

pub(crate) fn place_look(map: u16) -> Option<&'static str> {
    let map = SAME_PLACES
        .binary_search_by_key(&map, |(id, _)| *id)
        .map_or(map, |place| SAME_PLACES[place].1);
    find(PLACES, map)
}

pub(crate) fn skill_look(skill: i32) -> Option<&'static str> {
    find(SKILL_LOOKS, skill)
}

/// Picks the map to describe. Several can be loaded at once, and not always the
/// one the player is in comes first.
fn map_to_describe(loaded: &[u16], stage: Option<i32>, in_hub: bool) -> Option<u16> {
    let known = |map: &u16| place_look(*map).is_some();
    let stage = stage.map(|stage| stage as u16).filter(known);
    if in_hub {
        return loaded
            .iter()
            .copied()
            .chain(stage)
            .find(|map| HUB_MAPS.contains(map))
            .or(Some(*HUB_MAPS.start()));
    }
    loaded.iter().copied().find(known).or(stage)
}

unsafe fn loaded_maps(base: usize) -> Vec<u16> {
    let Some(first) = read_usize(base + LOADED_MAPS_PTR_OFFSET).filter(|map| *map >= 0x10000)
    else {
        return Vec::new();
    };
    (0..LOADED_MAP_SLOTS)
        .map(|slot| first + slot * LOADED_MAP_STRIDE)
        .filter(|map| read_u8(map + LOADED_MAP_USED_OFFSET) == Some(1))
        .filter_map(|map| read_i16(map + LOADED_MAP_NUMBER_OFFSET))
        .map(|number| number as u16)
        .filter(|number| *number != 0)
        .collect()
}

unsafe fn current_map(base: usize, frame: u64) -> Option<u16> {
    let loaded = loaded_maps(base);
    let stage = current_stage(base);
    let scene = read_u8(base + GAME_SCENE_KIND_GLOBAL_OFFSET);
    let in_hub = scene == Some(0) && free_walk_is_current(frame);
    let map = map_to_describe(&loaded, stage, in_hub);
    log_line(&format!(
        "current_map frame={frame} scene={scene:?} in_hub={in_hub} stage={stage:?} loaded={loaded:?} map={map:?}"
    ));
    map
}

/// V describes the place, Shift+V switches the descriptions of skills.
pub(crate) unsafe fn poll_look_keys(frame: u64) {
    if !function_key_pressed(VK_V) {
        return;
    }
    if (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0 {
        toggle_skill_looks(frame);
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let stage = selected_dimension_guide_stage(base, frame);
    let (map, message) = match stage {
        Some((map, name)) => (
            Some(map),
            match place_look(map) {
                Some(look) => format!("{name}. {look}"),
                None => format!("There is no description of {name}."),
            },
        ),
        None if dimension_guide_lists_netherworlds(frame) => (
            None,
            "Choose a Netherworld first. V then describes each of its stages.".to_string(),
        ),
        None => {
            let map = current_map(base, frame);
            let look = map.and_then(place_look);
            (
                map,
                look.unwrap_or("There is no description of this place.")
                    .to_string(),
            )
        }
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "place_look frame={frame} map={map:?} speech={spoken} message={message:?}"
    ));
}

fn skill_looks_on() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    ON.get_or_init(|| AtomicBool::new(settings::load_skill_descriptions(&module_dir())))
}

/// Shift+V: turns the descriptions of skills on or off.
unsafe fn toggle_skill_looks(frame: u64) {
    let on = !skill_looks_on().fetch_xor(true, Ordering::SeqCst);
    let message = if on {
        "Skill descriptions on."
    } else {
        "Skill descriptions off."
    };
    let spoken = speak(message, true);
    log_line(&format!(
        "skill_looks_toggle frame={frame} on={on} speech={spoken}"
    ));
    if let Err(error) = settings::save_skill_descriptions(&module_dir(), on) {
        log_line(&format!("ERROR: settings were not saved: {error}"));
    }
}

/// The skill a show belongs to. Shows cut short because animations are
/// switched off have numbers of their own and are left out.
pub(crate) fn shown_skill(show: i32) -> Option<i32> {
    let skill = show.checked_sub(FIRST_SKILL_SHOW)?;
    (1..SKILL_SHOW_COUNT).contains(&skill).then_some(skill)
}

unsafe extern "system" fn hooked_show_start(
    manager: usize,
    show: i32,
    action: usize,
    a: usize,
    b: usize,
    c: i32,
    d: usize,
    out: *mut usize,
) -> i32 {
    let original = SHOW_START_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        if !out.is_null() {
            *out = 0;
        }
        return -1;
    }
    // A show starts smaller ones of its own, which carry the skill's action too.
    if let Some(skill) = shown_skill(show) {
        if action >= 0x10000 && read_i32(action.wrapping_add(ACTION_SKILL_ID_OFFSET)) == Some(skill)
        {
            let _ = STARTED_SKILL.compare_exchange(0, skill, Ordering::SeqCst, Ordering::SeqCst);
        }
    }
    let original: ShowStartFn = std::mem::transmute(original);
    original(manager, show, action, a, b, c, d, out)
}

pub(crate) fn install_skill_show_hook() -> Result<(), String> {
    if SHOW_START_TRAMPOLINE.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    unsafe {
        let target = (module_base()? + SHOW_START_OFFSET) as *mut u8;
        verify_inline_hook_prefix("skill show", target, &SHOW_START_PROLOGUE)?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_show_start as *mut c_void,
            SHOW_START_PROLOGUE.len(),
        )?;
        SHOW_START_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
    }
    Ok(())
}

/// About how long a screen reader needs for a text.
fn reading_time(text: &str) -> Duration {
    Duration::from_millis(text.len() as u64 * 50)
}

/// Whether a skill is still being described from its last use, as when several
/// enemies use the same one in a row.
fn still_described(last: Option<(i32, Instant, Duration)>, skill: i32, now: Instant) -> bool {
    last.is_some_and(|(id, start, length)| {
        id == skill && now.saturating_duration_since(start) < length
    })
}

/// Describes a skill as its show begins.
pub(crate) unsafe fn poll_skill_show(frame: u64) {
    static LAST: Mutex<Option<(i32, Instant, Duration)>> = Mutex::new(None);
    let skill = STARTED_SKILL.swap(0, Ordering::SeqCst);
    if skill == 0 || !skill_looks_on().load(Ordering::SeqCst) {
        return;
    }
    let Some(look) = skill_look(skill) else {
        log_line(&format!("skill_show frame={frame} skill={skill} unknown"));
        return;
    };
    let now = Instant::now();
    let Ok(mut last) = LAST.lock() else {
        return;
    };
    if still_described(*last, skill, now) {
        return;
    }
    *last = Some((skill, now, reading_time(look)));
    // Never cut off an earlier result; the results of this skill follow it.
    let spoken = speak(look, false);
    log_line(&format!(
        "skill_show frame={frame} skill={skill} speech={spoken} message={look:?}"
    ));
}

#[cfg(test)]
mod views_tests {
    use super::*;

    fn check<K: Ord + Copy + std::fmt::Debug>(texts: &[(K, &str)], longest: usize) {
        assert!(texts.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (id, text) in texts {
            assert!(text.len() <= longest, "{id:?} is too long: {}", text.len());
            assert!(text.ends_with('.'), "{id:?} does not end in a full stop");
            assert!(text.is_ascii(), "{id:?} has unusual characters");
            assert!(!text.contains("  "), "{id:?} has a double space");
        }
    }

    #[test]
    fn descriptions_are_sorted_and_tidy() {
        check(PLACES, 420);
        check(SKILL_LOOKS, 620);
        assert!(SAME_PLACES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (map, same) in SAME_PLACES {
            assert!(find(PLACES, *map).is_none(), "{map} is described twice");
            assert!(find(PLACES, *same).is_some(), "{same} has no description");
        }
    }

    #[test]
    fn places_that_look_alike_share_a_description() {
        assert_eq!(place_look(207), place_look(205));
        assert!(place_look(205).is_some());
        assert_eq!(place_look(9), None);
    }

    #[test]
    fn the_map_the_player_is_in_is_described() {
        assert_eq!(map_to_describe(&[205], Some(205), false), Some(205));
        assert_eq!(map_to_describe(&[99, 7, 205], None, false), Some(205));
        assert_eq!(map_to_describe(&[], Some(41_000), false), None);
        assert_eq!(map_to_describe(&[], None, true), Some(30_001));
        // What is left of the last battle doesn't count in the hub.
        assert_eq!(map_to_describe(&[205], Some(205), true), Some(30_001));
        assert_eq!(map_to_describe(&[205, 30_008], None, true), Some(30_008));
        assert!(HUB_MAPS.clone().all(|map| place_look(map).is_some()));
    }

    #[test]
    fn only_full_shows_of_skills_are_described() {
        assert_eq!(shown_skill(12_000_201), Some(201));
        assert_eq!(shown_skill(12_030_011), Some(30_011));
        assert_eq!(shown_skill(12_100_201), None);
        assert_eq!(shown_skill(12_000_000), None);
        assert_eq!(shown_skill(13_050_001), None);
        assert_eq!(shown_skill(i32::MIN), None);
        assert!(skill_look(201).is_some());
    }

    #[test]
    fn a_skill_used_again_at_once_is_described_once() {
        let start = Instant::now();
        let last = Some((201, start, Duration::from_secs(10)));
        assert!(!still_described(None, 201, start));
        assert!(still_described(last, 201, start + Duration::from_secs(9)));
        assert!(!still_described(last, 202, start + Duration::from_secs(9)));
        assert!(!still_described(last, 201, start + Duration::from_secs(11)));
    }
}
