//! Towers: units stacked on one tile, each carrying the next.

use super::*;

const NO_UNIT: usize = 0xFFFF;
const MONSTER_BODY: u64 = 1;
const TOWER_SKILLS: std::ops::RangeInclusive<i32> = 955..=959;
/// Moving or lifting as a tower takes a unit on top that can lift.
const TOWER_MOVE_SKILL: i32 = 955;
const TOWER_LIFT_SKILL: i32 = 956;

fn carrier_slot(unit: &BattleUnitProbe) -> Option<usize> {
    let own_slot = ((unit.flag_block[2] >> 32) & 0xFFFF) as usize;
    let below = ((unit.flag_block[1] >> 48) & 0xFFFF) as usize;
    (own_slot == unit.slot && below != NO_UNIT && below != unit.slot).then_some(below)
}

pub(crate) fn battle_unit_is_carried(units: &[BattleUnitProbe], unit: &BattleUnitProbe) -> bool {
    carrier_slot(unit).is_some_and(|below| units.iter().any(|other| other.slot == below))
}

pub(crate) fn battle_unit_is_monster(unit: &BattleUnitProbe) -> bool {
    (unit.flag_block[0] >> 16) & 0xFFFF == MONSTER_BODY
}

/// The whole tower this unit is part of, bottom first. Empty if it has none.
pub(crate) fn battle_tower_with(units: &[BattleUnitProbe], slot: usize) -> Vec<usize> {
    let mut bottom = slot;
    for _ in 0..units.len() {
        let Some(below) = units
            .iter()
            .find(|unit| unit.slot == bottom)
            .and_then(carrier_slot)
            .filter(|below| units.iter().any(|unit| unit.slot == *below))
        else {
            break;
        };
        bottom = below;
    }
    let tower = battle_tower_slots(units, bottom as i32);
    if tower.len() > 1 && tower.contains(&slot) {
        tower
    } else {
        Vec::new()
    }
}

/// Puts the members of a tower in order, bottom first.
pub(crate) fn sort_battle_slots_by_tower(units: &[BattleUnitProbe], slots: &mut [usize]) {
    slots.sort_by_key(|slot| {
        let tower = battle_tower_with(units, *slot);
        let position = tower.iter().position(|member| member == slot).unwrap_or(0);
        (tower.first().copied().unwrap_or(*slot), position)
    });
}

/// "Bottom of a tower of 7."
pub(crate) fn format_battle_tower_position(
    units: &[BattleUnitProbe],
    slot: usize,
) -> Option<String> {
    let tower = battle_tower_with(units, slot);
    let index = tower.iter().position(|member| *member == slot)?;
    let size = tower.len();
    Some(if index == 0 {
        format!("Bottom of a tower of {size}.")
    } else if index + 1 == size {
        format!("Top of a tower of {size}.")
    } else {
        format!("Number {} from the bottom in a tower of {size}.", index + 1)
    })
}

/// What to add to a tower skill: how tall the tower is, and what blocks it.
pub(crate) fn format_battle_tower_skill_note(
    skill_id: i32,
    unavailable: bool,
    tower_size: usize,
    top_name: &str,
    top_is_monster: bool,
) -> Option<String> {
    if !TOWER_SKILLS.contains(&skill_id) || tower_size < 2 {
        return None;
    }
    let mut note = format!("This tower has {tower_size} units.");
    if unavailable
        && tower_size >= 3
        && top_is_monster
        && matches!(skill_id, TOWER_MOVE_SKILL | TOWER_LIFT_SKILL)
    {
        note.push_str(&format!(
            " {top_name}, at the top, is a monster. This skill needs a humanoid there."
        ));
    }
    Some(note)
}

pub(crate) unsafe fn battle_tower_skill_note(
    base: usize,
    manager: usize,
    active_unit: i32,
    skill_id: i32,
    unavailable: bool,
) -> Option<String> {
    if !TOWER_SKILLS.contains(&skill_id) {
        return None;
    }
    let (units, _) =
        build_battle_unit_probes(base, manager, None, BATTLE_UNIT_PROBE_CACHE_MAX_AGE_FRAMES);
    let tower = battle_tower_with(&units, usize::try_from(active_unit).ok()?);
    let top = units.iter().find(|unit| Some(&unit.slot) == tower.last())?;
    let (top_name, _) = battle_unit_identity(manager, top);
    format_battle_tower_skill_note(
        skill_id,
        unavailable,
        tower.len(),
        &top_name,
        battle_unit_is_monster(top),
    )
}
