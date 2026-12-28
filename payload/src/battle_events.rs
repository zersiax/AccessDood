//! Who did what in battle: attackers and skills, misses, ailments, whose turn
//! it is, the poison sea, and the combat results that can be heard again.

use super::*;

const APPLY_RESULT_OFFSET: usize = 0x1B_1FD0;
const APPLY_RESULT_PATCH_LEN: usize = 17;
const APPLY_RESULT_PROLOGUE: [u8; APPLY_RESULT_PATCH_LEN] = [
    0x44, 0x89, 0x4C, 0x24, 0x20, 0x55, 0x56, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x48, 0x83, 0xEC,
    0x60,
];

const CHARACTER_BATTLE_RECORD_OFFSET: usize = 0x4348;
const BATTLE_RECORDS_OFFSET: usize = 0x106_7DC8;
const BATTLE_RECORD_STRIDE: usize = 0xE98;
const BATTLE_RECORD_COUNT: i32 = 0x28A;
const BATTLE_RECORD_CONDITION_TURNS_OFFSET: usize = 0x4E9;

const MAP_EFFECT_PTR_OFFSET: usize = 0xA7_26E8;
const MAP_EFFECT_ACTIVE_OFFSET: usize = 0x18;
const MAP_EFFECT_ID_OFFSET: usize = 0x1C;
const MAP_EFFECT_VALUE_OFFSET: usize = 0x24;
const MAP_EFFECT_RECORD_PTR_OFFSET: usize = 0x38;
const MAP_EFFECT_RECORD_VALUE_OFFSET: usize = 0x40;
const POISON_SEA_EFFECT_ID: i32 = 2000;

pub(crate) const BATTLE_EXECUTE_MANAGER_KIND: i32 = 40;
const BATTLE_ENEMY_TURN_MANAGER_KIND: i32 = 200;

const MAX_WAITING_HITS: usize = 256;
const MAX_REMEMBERED_RESULTS: usize = 200;

/// Conditions by their number in the game, with how they are spoken. A unit's
/// conditions are kept as one bit for each entry, in this order.
const CONDITIONS: [(usize, &str); 8] = [
    (0, "poisoned"),
    (1, "asleep"),
    (2, "paralyzed"),
    (3, "affected by amnesia"),
    (4, "weakened"),
    (5, "shrunk"),
    (6, "charmed"),
    (27, "giant"),
];
const POISONED: u8 = 1;

pub(crate) fn battle_condition_labels(conditions: u8) -> Vec<&'static str> {
    CONDITIONS
        .iter()
        .enumerate()
        .filter(|(bit, _)| conditions & (1 << bit) != 0)
        .map(|(_, (_, label))| *label)
        .collect()
}

pub(crate) unsafe fn read_battle_conditions(base: usize, character: usize) -> u8 {
    let Some(index) = read_i32(character.saturating_add(CHARACTER_BATTLE_RECORD_OFFSET))
        .filter(|index| (0..BATTLE_RECORD_COUNT).contains(index))
    else {
        return 0;
    };
    let turns = base
        .saturating_add(BATTLE_RECORDS_OFFSET + index as usize * BATTLE_RECORD_STRIDE)
        .saturating_add(BATTLE_RECORD_CONDITION_TURNS_OFFSET);
    CONDITIONS
        .iter()
        .enumerate()
        .filter(|(_, (number, _))| {
            read_u8(turns.saturating_add(*number)).is_some_and(|turns| turns as i8 > 0)
        })
        .fold(0, |conditions, (bit, _)| conditions | (1 << bit))
}

unsafe fn active_map_effect(base: usize) -> Option<usize> {
    let effect = read_usize(base.checked_add(MAP_EFFECT_PTR_OFFSET)?)?;
    (effect >= 0x10000 && read_u8(effect.checked_add(MAP_EFFECT_ACTIVE_OFFSET)?)? != 0)
        .then_some(effect)
}

/// The game's record of the active Netherworld effect.
pub(crate) unsafe fn active_map_effect_record(base: usize) -> Option<usize> {
    let effect = active_map_effect(base)?;
    let record = read_usize(effect.checked_add(MAP_EFFECT_RECORD_PTR_OFFSET)?)?;
    (record >= 0x10000 && read_i32(record) == read_i32(effect + MAP_EFFECT_ID_OFFSET))
        .then_some(record)
}

/// Highest elevation that is under the poison sea, while there is one.
unsafe fn poison_sea_level(base: usize) -> Option<i32> {
    let effect = active_map_effect(base)?;
    if read_i32(effect.checked_add(MAP_EFFECT_ID_OFFSET)?)? != POISON_SEA_EFFECT_ID {
        return None;
    }
    let record = read_usize(effect.checked_add(MAP_EFFECT_RECORD_PTR_OFFSET)?)?;
    if record >= 0x10000 {
        read_i32(record.checked_add(MAP_EFFECT_RECORD_VALUE_OFFSET)?)
    } else {
        read_i32(effect.checked_add(MAP_EFFECT_VALUE_OFFSET)?)
    }
}

pub(crate) fn battle_tile_is_under(level: Option<i32>, tile_height: Option<i16>) -> bool {
    level
        .zip(tile_height.and_then(battle_accessible_elevation))
        .is_some_and(|(level, elevation)| elevation <= level)
}

pub(crate) unsafe fn battle_tile_hazard(base: usize, x: i32, y: i32) -> Option<String> {
    let level = poison_sea_level(base);
    let mut hazards = Vec::new();
    if level.is_some() && battle_tile_is_under(level, read_battle_tile_height(base, x, y)) {
        hazards.push("Poison sea.".to_string());
    }
    if let Some(text) = marked_tile_text(base, (x, y)) {
        hazards.push(format!("{}.", text.trim_end_matches('.')));
    }
    (!hazards.is_empty()).then(|| hazards.join(" "))
}

/// One target of one action, noted as the game applies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BattleHit {
    pub(crate) frame: u64,
    pub(crate) attacker: Option<usize>,
    pub(crate) target: usize,
    pub(crate) action_id: i32,
    /// 0 is a miss, 1 a hit and 2 a critical hit.
    pub(crate) outcome: i32,
    /// Positive for damage, negative for healing.
    pub(crate) amount: i64,
    pub(crate) target_max_hp: i64,
    pub(crate) target_poisoned: bool,
}

impl BattleHit {
    fn missed(&self) -> bool {
        self.attacker.is_some() && self.outcome == 0
    }

    /// Poison takes a fifth of the maximum HP, with nobody attacking.
    pub(crate) fn is_poison(&self) -> bool {
        self.attacker.is_none()
            && self.target_poisoned
            && self.amount > 0
            && (self.amount - (self.target_max_hp + 4) / 5).abs() <= 1
    }
}

static HITS: Mutex<Vec<BattleHit>> = Mutex::new(Vec::new());

fn take_hits(wanted: impl Fn(&BattleHit) -> bool) -> Vec<BattleHit> {
    let Ok(mut hits) = HITS.lock() else {
        return Vec::new();
    };
    let (taken, kept) = hits.iter().partition(|hit| wanted(hit));
    *hits = kept;
    taken
}

type ApplyResultFn = unsafe extern "system" fn(usize, usize, usize, i32, u32) -> i32;

static APPLY_RESULT_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

fn actor_slot(base: usize, actor: usize) -> Option<usize> {
    let offset = actor.checked_sub(base.checked_add(HUB_ACTOR_POOL_OFFSET)?)?;
    let slot = offset / HUB_ACTOR_STRIDE;
    (offset % HUB_ACTOR_STRIDE == 0 && slot < HUB_ACTOR_POOL_COUNT).then_some(slot)
}

unsafe fn describe_hit(
    attacker: usize,
    target: usize,
    resolution: usize,
    row: i32,
) -> Option<BattleHit> {
    let base = module_base().ok()?;
    let target_slot = actor_slot(base, target)?;
    let row = usize::try_from(row)
        .ok()
        .filter(|row| *row < HUB_ACTOR_POOL_COUNT)?;
    let row = resolution
        .checked_add(BATTLE_RESOLUTION_TARGET_ROWS_OFFSET)?
        .checked_add(row * BATTLE_RESOLUTION_TARGET_ROW_STRIDE)?;
    let character = read_usize(target.checked_add(HUB_ACTOR_CHARACTER_PTR_OFFSET)?)?;
    if read_i64(character.checked_add(BATTLE_CHARACTER_CURRENT_HP_OFFSET)?)? <= 0 {
        return None;
    }
    Some(BattleHit {
        frame: PRESENT_FRAMES.load(Ordering::SeqCst),
        attacker: actor_slot(base, attacker),
        target: target_slot,
        action_id: read_i32(resolution.checked_add(BATTLE_RESOLUTION_ACTION_ID_OFFSET)?)?,
        outcome: read_i32(row.checked_add(BATTLE_RESOLUTION_TARGET_ROLL_STATE_OFFSET)?)?,
        amount: read_i64(row.checked_add(BATTLE_RESOLUTION_TARGET_DELTA_OFFSET)?)?,
        target_max_hp: read_i64(character.checked_add(BATTLE_CHARACTER_MAX_HP_OFFSET)?)?,
        target_poisoned: read_battle_conditions(base, character) & POISONED != 0,
    })
}

unsafe extern "system" fn hooked_apply_result(
    attacker: usize,
    target: usize,
    resolution: usize,
    row: i32,
    flags: u32,
) -> i32 {
    // Read before the game acts: poison can end with the damage it deals.
    let hit = describe_hit(attacker, target, resolution, row);
    let original = APPLY_RESULT_TRAMPOLINE.load(Ordering::SeqCst);
    if original == 0 {
        return 0;
    }
    let original: ApplyResultFn = std::mem::transmute(original);
    let result = original(attacker, target, resolution, row, flags);
    if let Some(hit) = hit {
        log_line(&format!("battle_hit {hit:?}"));
        if let Ok(mut hits) = HITS.lock() {
            if hits.len() < MAX_WAITING_HITS {
                hits.push(hit);
            }
        }
    }
    result
}

pub(crate) fn install_battle_apply_result_hook() -> Result<(), String> {
    if APPLY_RESULT_TRAMPOLINE.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    unsafe {
        let target = (module_base()? + APPLY_RESULT_OFFSET) as *mut u8;
        verify_inline_hook_prefix("battle result", target, &APPLY_RESULT_PROLOGUE)?;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_apply_result as *mut c_void,
            APPLY_RESULT_PATCH_LEN,
        )?;
        APPLY_RESULT_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
    }
    Ok(())
}

/// What is known about where a change in someone's HP came from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct BattleHitSource {
    /// Attackers other than the unit itself.
    pub(crate) attackers: Vec<String>,
    pub(crate) skill: Option<String>,
    pub(crate) critical: bool,
    pub(crate) poison: bool,
    pub(crate) amount: i64,
}

impl BattleHitSource {
    fn is_known(&self) -> bool {
        self.poison || self.skill.is_some() || !self.attackers.is_empty()
    }

    /// " from Ally Killia, Skill name", or as much of it as is known.
    fn origin(&self, preposition: &str) -> String {
        match (self.attackers.is_empty(), &self.skill) {
            (true, None) => String::new(),
            (true, Some(skill)) => format!(" with {skill}"),
            (false, None) => format!(" {preposition} {}", self.attackers.join(" and ")),
            (false, Some(skill)) => {
                format!(" {preposition} {}, {skill}", self.attackers.join(" and "))
            }
        }
    }
}

fn sample_label(samples: &[BattleResultUnitSample], slot: usize) -> Option<String> {
    samples
        .iter()
        .find(|sample| sample.slot == slot)
        .map(|sample| format!("{} {}", battle_faction_label(sample.faction), sample.name))
}

unsafe fn action_name(base: usize, action_id: i32) -> Option<String> {
    battle_skill_name(base, battle_skill_record_by_id(base, action_id)?)
}

/// Removes the hits behind a settled change and sums them up.
pub(crate) unsafe fn take_battle_hit_source(
    base: usize,
    slot: usize,
    samples: &[BattleResultUnitSample],
) -> BattleHitSource {
    let mut source = BattleHitSource::default();
    for hit in take_hits(|hit| hit.target == slot && !hit.missed()) {
        source.amount = source.amount.saturating_add(hit.amount);
        source.critical |= hit.outcome == 2;
        source.poison |= hit.is_poison();
        source.skill = action_name(base, hit.action_id).or(source.skill);
        if let Some(attacker) = hit
            .attacker
            .filter(|attacker| *attacker != slot)
            .and_then(|attacker| sample_label(samples, attacker))
            .filter(|attacker| !source.attackers.contains(attacker))
        {
            source.attackers.push(attacker);
        }
    }
    source
}

/// Actions that changed nobody's HP: misses, and skills without damage.
pub(crate) unsafe fn take_battle_actions_without_change(
    base: usize,
    frame: u64,
    changing: &HashSet<usize>,
    samples: &[BattleResultUnitSample],
) -> Vec<String> {
    let mut actions: Vec<(String, Vec<String>)> = Vec::new();
    for hit in take_hits(|hit| {
        frame.saturating_sub(hit.frame) >= BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES
            && (hit.missed() || !changing.contains(&hit.target))
    }) {
        let Some(attacker) = hit
            .attacker
            .and_then(|attacker| sample_label(samples, attacker))
        else {
            continue;
        };
        let Some(target) = sample_label(samples, hit.target) else {
            continue;
        };
        let action = if hit.missed() {
            format!("{attacker} missed")
        } else if let Some(skill) = action_name(base, hit.action_id) {
            format!("{attacker} used {skill} on")
        } else {
            continue;
        };
        match actions.iter_mut().find(|(known, _)| *known == action) {
            Some((_, targets)) if targets.contains(&target) => {}
            Some((_, targets)) => targets.push(target),
            None => actions.push((action, vec![target])),
        }
    }
    actions
        .into_iter()
        .map(|(action, targets)| format!("{action} {}.", targets.join(", ")))
        .collect()
}

pub(crate) fn battle_result_is_defeat(event: &PendingBattleHpSpeech) -> bool {
    event.current_hp <= 0 && event.start_hp > 0
}

pub(crate) fn format_battle_result(
    event: &PendingBattleHpSpeech,
    source: &BattleHitSource,
) -> Option<String> {
    let subject = format!("{} {}", battle_faction_label(event.faction), event.name);
    let critical = if source.critical { "critical " } else { "" };
    if battle_result_is_defeat(event) {
        let fate = if event.faction == 2 {
            "destroyed"
        } else {
            "defeated"
        };
        let cause = if source.poison {
            " by poison".to_string()
        } else {
            source.origin("by")
        };
        return Some(format!(
            "{subject} {fate}{cause}. {} {critical}damage.",
            event.start_hp - event.current_hp.max(0)
        ));
    }

    let level_up = event.start_level > 0 && event.level > event.start_level;
    let max_changed = event.start_max_hp > 0
        && event.max_hp > 0
        && (event.start_max_hp != event.max_hp || event.start_max_sp != event.max_sp);
    // A new maximum moves the current HP too, so only the hits tell them apart.
    let change = if max_changed && source.is_known() {
        -source.amount
    } else if event.start_max_hp != event.max_hp {
        0
    } else {
        event.current_hp - event.start_hp
    };
    let hp = format!("HP {} of {}", event.current_hp.max(0), event.max_hp);
    let mut sentences = Vec::new();
    if change < 0 {
        let kind = if source.poison { "poison " } else { critical };
        let origin = if source.poison {
            String::new()
        } else {
            source.origin("from")
        };
        sentences.push(format!("{subject} took {} {kind}damage{origin}.", -change));
    } else if change > 0 && event.start_hp <= 0 {
        sentences.push(format!("{subject} revived."));
    } else if change > 0 {
        sentences.push(format!(
            "{subject} recovered {change} HP{}.",
            source.origin("from")
        ));
    }
    if level_up {
        sentences.push(format!("{subject} reached level {}.", event.level));
    }
    if max_changed {
        if sentences.is_empty() {
            sentences.push(format!("{subject}:"));
        }
        let mut now = format!("{hp}, SP {} of {}.", event.current_sp, event.max_sp);
        if !level_up {
            now.push_str(&format!(" Maximum HP was {}.", event.start_max_hp));
        }
        sentences.push(now);
    } else {
        if !sentences.is_empty() {
            sentences.push(format!("{hp}."));
        }
        let sp_change = event.current_sp - event.start_sp;
        // What enemies spend is only noise; what they lose to a hit is not.
        if event.start_sp >= 0
            && event.max_sp > 0
            && sp_change != 0
            && (event.faction != 1 || sp_change > 0 || source.is_known())
        {
            let verb = if sp_change > 0 {
                "recovered"
            } else if change == 0 && source.is_known() {
                "lost"
            } else {
                "used"
            };
            sentences.push(format!(
                "{subject} {verb} {} SP. SP {} of {}.",
                sp_change.abs(),
                event.current_sp,
                event.max_sp
            ));
        }
    }
    for (word, conditions) in [
        ("now", event.conditions & !event.start_conditions),
        ("no longer", event.start_conditions & !event.conditions),
    ] {
        let labels = battle_condition_labels(conditions);
        if !labels.is_empty() {
            sentences.push(format!("{subject} is {word} {}.", labels.join(" and ")));
        }
    }
    (!sentences.is_empty()).then(|| sentences.join(" "))
}

#[derive(Default)]
pub(crate) struct BattlePhase {
    manager: usize,
    enemy_turn: bool,
    player_had_control: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct BattlePhaseChange {
    pub(crate) message: Option<&'static str>,
    /// The player has given an order, so what follows is a new set of results.
    pub(crate) new_round: bool,
}

impl BattlePhase {
    pub(crate) fn update(&mut self, manager: usize, kind: i32) -> BattlePhaseChange {
        let mut new_round = false;
        if self.manager != manager {
            *self = Self {
                manager,
                ..Self::default()
            };
            new_round = true;
        }
        let mut message = None;
        match kind {
            BATTLE_FREE_MAP_MANAGER_KIND => {
                message = std::mem::take(&mut self.enemy_turn).then_some("Your turn.");
                self.player_had_control = true;
            }
            BATTLE_EXECUTE_MANAGER_KIND | BATTLE_ENEMY_TURN_MANAGER_KIND => {
                new_round |= std::mem::take(&mut self.player_had_control);
                if kind == BATTLE_ENEMY_TURN_MANAGER_KIND && !self.enemy_turn {
                    self.enemy_turn = true;
                    message = Some("Enemy turn.");
                }
            }
            _ => {}
        }
        BattlePhaseChange { message, new_round }
    }
}

static PHASE: Mutex<Option<BattlePhase>> = Mutex::new(None);

/// The results since the player's last order, oldest first.
#[derive(Default)]
pub(crate) struct BattleResultHistory {
    results: VecDeque<String>,
    /// How many results back Shift+F1 has gone.
    steps_back: usize,
}

impl BattleResultHistory {
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn push(&mut self, result: &str) {
        if self.results.len() == MAX_REMEMBERED_RESULTS {
            self.results.pop_front();
        }
        self.results.push_back(result.to_string());
        self.steps_back = 0;
    }

    pub(crate) fn all(&mut self) -> String {
        self.steps_back = 0;
        if self.results.is_empty() {
            return "No battle results yet.".to_string();
        }
        self.results
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// One result further back each time, stopping at the oldest.
    pub(crate) fn previous(&mut self) -> String {
        if self.steps_back >= self.results.len() {
            return if self.results.is_empty() {
                "No battle results yet."
            } else {
                "No earlier results."
            }
            .to_string();
        }
        self.steps_back += 1;
        self.results[self.results.len() - self.steps_back].clone()
    }
}

static HISTORY: Mutex<Option<BattleResultHistory>> = Mutex::new(None);

pub(crate) fn remember_battle_results(results: &[String]) {
    if let Ok(mut history) = HISTORY.lock() {
        let history = history.get_or_insert_with(BattleResultHistory::default);
        for result in results {
            history.push(result);
        }
    }
}

pub(crate) fn clear_battle_hits() {
    if let Ok(mut hits) = HITS.lock() {
        hits.clear();
    }
}

pub(crate) fn poll_battle_phase(frame: u64, manager: usize, kind: i32) {
    let Ok(mut phase) = PHASE.lock() else {
        return;
    };
    let change = phase
        .get_or_insert_with(BattlePhase::default)
        .update(manager, kind);
    drop(phase);
    if change.new_round {
        if let Ok(mut history) = HISTORY.lock() {
            history
                .get_or_insert_with(BattleResultHistory::default)
                .clear();
        }
    }
    if let Some(message) = change.message {
        remember_battle_results(&[message.to_string()]);
        let spoken = speak(message, false);
        log_line(&format!(
            "battle_phase_speak frame={frame} manager=0x{manager:X} kind={kind} speech={spoken} message={message:?}"
        ));
    }
}

/// F1 repeats the results since the last order; Shift+F1 goes back one by one.
pub(crate) unsafe fn poll_battle_result_hotkey(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    if !battle_is_running(base)
        || active_status_page_root(frame).is_some()
        || !function_key_pressed(VK_F1)
    {
        return;
    }
    let single = (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0;
    let message = {
        let Ok(mut history) = HISTORY.lock() else {
            return;
        };
        let history = history.get_or_insert_with(BattleResultHistory::default);
        if single {
            history.previous()
        } else {
            history.all()
        }
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "battle_results_query frame={frame} single={single} speech={spoken} message={message:?}"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event() -> PendingBattleHpSpeech {
        PendingBattleHpSpeech {
            slot: 1,
            character: 0x10000,
            character_id: 1,
            faction: 0,
            name: "Killia".to_string(),
            start_hp: 369,
            start_max_hp: 369,
            current_hp: 369,
            max_hp: 369,
            start_sp: 50,
            start_max_sp: 50,
            current_sp: 50,
            max_sp: 50,
            start_level: 9,
            level: 9,
            start_conditions: 0,
            conditions: 0,
            last_change_frame: 0,
        }
    }

    fn by_vivian() -> BattleHitSource {
        BattleHitSource {
            attackers: vec!["Enemy Vivian".to_string()],
            skill: Some("Flame".to_string()),
            amount: 54,
            ..BattleHitSource::default()
        }
    }

    fn text(event: &PendingBattleHpSpeech, source: &BattleHitSource) -> String {
        format_battle_result(event, source).unwrap_or_default()
    }

    #[test]
    fn damage_names_the_attacker_and_the_skill() {
        let mut hurt = event();
        hurt.current_hp = 315;
        assert_eq!(
            text(&hurt, &by_vivian()),
            "Ally Killia took 54 damage from Enemy Vivian, Flame. HP 315 of 369."
        );
        let critical = BattleHitSource {
            critical: true,
            skill: None,
            ..by_vivian()
        };
        assert_eq!(
            text(&hurt, &critical),
            "Ally Killia took 54 critical damage from Enemy Vivian. HP 315 of 369."
        );
        hurt.current_hp = 0;
        assert_eq!(
            text(&hurt, &by_vivian()),
            "Ally Killia defeated by Enemy Vivian, Flame. 369 damage."
        );
    }

    #[test]
    fn poison_is_named_even_when_the_maximum_changes_with_it() {
        let poison = BattleHitSource {
            poison: true,
            amount: 51,
            ..BattleHitSource::default()
        };
        let mut hurt = event();
        hurt.start_hp = 285;
        hurt.start_max_hp = 510;
        hurt.current_hp = 91;
        hurt.max_hp = 255;
        hurt.start_max_sp = 100;
        hurt.conditions = POISONED;
        assert_eq!(
            text(&hurt, &poison),
            "Ally Killia took 51 poison damage. HP 91 of 255, SP 50 of 50. Maximum HP was 510. Ally Killia is now poisoned."
        );
    }

    #[test]
    fn a_level_up_is_not_worded_as_healing() {
        let mut stronger = event();
        stronger.level = 10;
        stronger.max_hp = 400;
        stronger.max_sp = 55;
        assert_eq!(
            text(&stronger, &BattleHitSource::default()),
            "Ally Killia reached level 10. HP 369 of 400, SP 50 of 55."
        );
    }

    #[test]
    fn enemies_spending_sp_is_left_out_unless_it_was_taken() {
        let mut spent = event();
        spent.current_sp = 48;
        assert_eq!(
            text(&spent, &BattleHitSource::default()),
            "Ally Killia used 2 SP. SP 48 of 50."
        );
        spent.faction = 1;
        assert_eq!(
            format_battle_result(&spent, &BattleHitSource::default()),
            None
        );
        assert_eq!(
            text(&spent, &by_vivian()),
            "Enemy Killia lost 2 SP. SP 48 of 50."
        );
    }

    #[test]
    fn conditions_are_read_when_they_start_and_end() {
        let mut changed = event();
        changed.start_conditions = 1 << 1;
        changed.conditions = POISONED | 1 << 2;
        assert_eq!(
            text(&changed, &BattleHitSource::default()),
            "Ally Killia is now poisoned and paralyzed. Ally Killia is no longer asleep."
        );
    }

    #[test]
    fn only_a_fifth_of_the_maximum_without_an_attacker_is_poison() {
        let tick = BattleHit {
            frame: 0,
            attacker: None,
            target: 1,
            action_id: 0,
            outcome: 0,
            amount: 74,
            target_max_hp: 369,
            target_poisoned: true,
        };
        assert!(tick.is_poison());
        for (amount, target_max_hp) in [(51, 255), (30, 149), (91, 452)] {
            assert!(BattleHit {
                amount,
                target_max_hp,
                ..tick
            }
            .is_poison());
        }
        assert!(!BattleHit { amount: 54, ..tick }.is_poison());
        assert!(!BattleHit {
            attacker: Some(2),
            ..tick
        }
        .is_poison());
        assert!(!BattleHit {
            target_poisoned: false,
            ..tick
        }
        .is_poison());
    }

    #[test]
    fn the_sea_covers_ground_up_to_its_level() {
        assert!(battle_tile_is_under(Some(12), Some(-12)));
        assert!(battle_tile_is_under(Some(12), Some(0)));
        assert!(!battle_tile_is_under(Some(12), Some(-13)));
        assert!(!battle_tile_is_under(Some(12), Some(i16::MIN)));
        assert!(!battle_tile_is_under(None, Some(-12)));
    }

    #[test]
    fn turns_are_announced_once_and_a_new_order_starts_a_new_round() {
        let mut phase = BattlePhase::default();
        let changes = [0, 10, 0, 100, 40, 150, 200, 200, 160, 0, 0, 40]
            .into_iter()
            .map(|kind| {
                let change = phase.update(0x20000, kind);
                (change.message, change.new_round)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            changes,
            [
                (None, true),
                (None, false),
                (None, false),
                (None, false),
                (None, true),
                (None, false),
                (Some("Enemy turn."), false),
                (None, false),
                (None, false),
                (Some("Your turn."), false),
                (None, false),
                (None, true),
            ]
        );
    }

    #[test]
    fn results_can_be_heard_together_or_one_by_one_backwards() {
        let mut history = BattleResultHistory::default();
        assert_eq!(history.all(), "No battle results yet.");
        assert_eq!(history.previous(), "No battle results yet.");
        for result in ["One.", "Two.", "Three."] {
            history.push(result);
        }
        assert_eq!(history.previous(), "Three.");
        assert_eq!(history.previous(), "Two.");
        assert_eq!(history.previous(), "One.");
        assert_eq!(history.previous(), "No earlier results.");
        assert_eq!(history.all(), "One. Two. Three.");
        assert_eq!(history.previous(), "Three.");
    }
}
