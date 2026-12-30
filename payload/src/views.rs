//! Describes in words what the player would see: the place they are in, the
//! stage chosen in the Dimension Guide, and what a skill looks like.

use super::*;

const VK_V: i32 = 0x56;
const LOADED_MAPS_PTR_OFFSET: usize = 0xB6_6A18;
const LOADED_MAP_NUMBER_OFFSET: usize = 0xC;
const LOADED_MAP_READY_OFFSET: usize = 0x505;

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

/// The looks of a skill as a sentence to put after its explanation.
pub(crate) unsafe fn skill_record_look(record: usize) -> Option<String> {
    skill_look(read_i32(record)?).map(|look| format!("What you see: {look}"))
}

unsafe fn current_map(base: usize) -> Option<u16> {
    let map =
        read_usize(base.checked_add(LOADED_MAPS_PTR_OFFSET)?).filter(|map| *map >= 0x10000)?;
    if read_u8(map.checked_add(LOADED_MAP_READY_OFFSET)?)? != 1 {
        return None;
    }
    read_i16(map.checked_add(LOADED_MAP_NUMBER_OFFSET)?)
        .map(|number| number as u16)
        .filter(|number| *number != 0)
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
        None => {
            let map = current_map(base);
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

/// Adds the looks of a skill to its announcement, if the player wants them.
pub(crate) unsafe fn push_skill_look(message: &mut String, record: usize) {
    if skill_looks_on().load(Ordering::SeqCst) {
        if let Some(look) = skill_record_look(record) {
            push_sentence(message, &look);
        }
    }
}

/// The skill the player is on, in any list of skills.
unsafe fn focused_skill(base: usize, frame: u64) -> Option<usize> {
    let in_battle = BATTLE_SKILL_SPEECH_LAST
        .get()
        .and_then(|last| last.lock().ok())
        .and_then(|last| last.as_ref().map(|skill| skill.skill_record));
    if in_battle.is_some() {
        return in_battle;
    }
    if let Some(root) = active_status_page_root(frame) {
        if read_i32(root.checked_add(STATUS_PAGE_TAB_OFFSET)?)? != STATUS_PAGE_SPECIALS_TAB {
            return None;
        }
        return status_page_selected_special(base, root).map(|(_, _, record)| record);
    }
    skill_shop_speech_last()
        .lock()
        .ok()?
        .as_ref()
        .filter(|shop| shop.kind == SkillShopListKind::StrengthenSkill)
        .map(|shop| shop.catalog_record)
}

/// Shift+V: turns the descriptions of skills on or off.
unsafe fn toggle_skill_looks(frame: u64) {
    let on = !skill_looks_on().fetch_xor(true, Ordering::SeqCst);
    let mut message = if on {
        "Skill descriptions on."
    } else {
        "Skill descriptions off."
    }
    .to_string();
    if let Some(record) = module_base()
        .ok()
        .and_then(|base| focused_skill(base, frame))
    {
        push_skill_look(&mut message, record);
    }
    let spoken = speak(&message, true);
    log_line(&format!(
        "skill_looks_toggle frame={frame} on={on} speech={spoken} message={message:?}"
    ));
    if let Err(error) = settings::save_skill_descriptions(&module_dir(), on) {
        log_line(&format!("ERROR: settings were not saved: {error}"));
    }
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
}
