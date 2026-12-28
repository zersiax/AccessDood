//! Speaks what a character gains without the game saying so in words: weapon
//! mastery and skill levels, and character levels won outside an attack.

use super::*;

const ROSTER_OFFSET: usize = 0x520_7DB8;
const ROSTER_COUNT_OFFSET: usize = 0x557_4A9C;
const ROSTER_MAX: usize = 196;
const CHARACTERS_PER_FRAME: usize = 4;

const SKILLS_OFFSET: usize = 0xCC0;
const SKILL_STRIDE: usize = 16;
const SKILL_COUNT_OFFSET: usize = 0x2CC0;
const SKILL_MAX: usize = 0x200;
const MASTERY_COUNT: usize = 10;
const MASTERY_STRIDE: usize = 8;
const CHARACTER_READ_SIZE: usize = 0x2E10;
const CHARACTER_ID: usize = 0x2E04;
const NAME_SIZE: usize = 96;

/// How long nothing new may happen before the gains are read together.
const SETTLE_FRAMES: u64 = 30;
/// Attack results read a new level themselves, so they get the first word.
const LEVEL_WAIT_FRAMES: u64 = 120;
/// Loading a save changes everybody at once, which is no news.
const LOAD_QUIET_FRAMES: u64 = 900;
const LOAD_QUESTION_ID: u32 = 0x32BA;

const MASTERY_NAMES: [&str; MASTERY_COUNT] = [
    "Fist",
    "Sword",
    "Spear",
    "Bow",
    "Gun",
    "Axe",
    "Staff",
    "ATK Monster",
    "INT Monster",
    "Armor",
];
const MASTERED_LEVEL: u8 = 101;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Sheet {
    id: i32,
    name: Vec<u8>,
    level: i16,
    /// Levels of the kinds this character has.
    masteries: [Option<u8>; MASTERY_COUNT],
    /// Skill id and level.
    skills: Vec<(i32, i8)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gain {
    Level(i16),
    Mastery(usize, u8),
    Skill(i32, i8),
}

fn i16_at(bytes: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn i32_at(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn parse_sheet(bytes: &[u8]) -> Option<Sheet> {
    let bytes = bytes.get(..CHARACTER_READ_SIZE)?;
    let id = i32_at(bytes, CHARACTER_ID);
    let name = bytes[BATTLE_CHARACTER_NAME_OFFSET..BATTLE_CHARACTER_NAME_OFFSET + NAME_SIZE]
        .split(|byte| *byte == 0)
        .next()?
        .to_vec();
    let level = i16_at(bytes, BATTLE_CHARACTER_LEVEL_OFFSET);
    let skill_count = usize::try_from(i16_at(bytes, SKILL_COUNT_OFFSET)).ok()?;
    if id <= 0 || name.is_empty() || level <= 0 || skill_count > SKILL_MAX {
        return None;
    }
    let masteries = std::array::from_fn(|kind| {
        let entry = CHARACTER_WEAPON_MASTERY_BASE_OFFSET + kind * MASTERY_STRIDE;
        (bytes[entry + 6] != 0).then_some(bytes[entry + CHARACTER_WEAPON_MASTERY_LEVEL_OFFSET])
    });
    let skills = (0..skill_count)
        .map(|index| {
            let entry = SKILLS_OFFSET + index * SKILL_STRIDE;
            (i32_at(bytes, entry + 4), bytes[entry + 9] as i8)
        })
        .collect();
    Some(Sheet {
        id,
        name,
        level,
        masteries,
        skills,
    })
}

/// What grew between two looks at one character. Somebody else in the same
/// place, or anything that went down, starts afresh instead.
fn gains(before: &Sheet, now: &Sheet) -> Vec<Gain> {
    if before.id != now.id || before.name != now.name || now.level < before.level {
        return Vec::new();
    }
    let mut gains = Vec::new();
    if now.level > before.level {
        gains.push(Gain::Level(now.level));
    }
    for (kind, levels) in before.masteries.iter().zip(&now.masteries).enumerate() {
        match levels {
            (Some(old), Some(new)) if new < old => return Vec::new(),
            (Some(old), Some(new)) if new > old => gains.push(Gain::Mastery(kind, *new)),
            _ => {}
        }
    }
    for (id, level) in &now.skills {
        match before.skills.iter().find(|(known, _)| known == id) {
            Some((_, old)) if level < old => return Vec::new(),
            Some((_, old)) if level > old => gains.push(Gain::Skill(*id, *level)),
            _ => {}
        }
    }
    gains
}

fn gain_text(name: &str, gain: Gain, skill_name: Option<&str>) -> Option<String> {
    Some(match gain {
        Gain::Level(level) => format!("{name} reached level {level}."),
        Gain::Mastery(kind, level) if level >= MASTERED_LEVEL => {
            format!("{name}: {} mastered.", MASTERY_NAMES.get(kind)?)
        }
        Gain::Mastery(kind, level) => {
            format!(
                "{name}: {} mastery level {level}.",
                MASTERY_NAMES.get(kind)?
            )
        }
        Gain::Skill(_, level) => format!("{name}: {} is now level {level}.", skill_name?),
    })
}

struct Pending {
    since: u64,
    place: usize,
    gain: Gain,
    text: String,
}

struct Growth {
    sheets: Vec<Option<Sheet>>,
    next: usize,
    pending: Vec<Pending>,
    /// Name and level of whoever an attack result already spoke about.
    spoken_levels: Vec<(String, i16)>,
    quiet_until: u64,
}

impl Growth {
    /// Replaces an earlier gain of the same kind, so three levels in a row are
    /// read as one.
    fn note(&mut self, frame: u64, place: usize, gain: Gain, text: String) {
        self.pending.retain(|pending| {
            pending.place != place
                || !match (pending.gain, gain) {
                    (Gain::Level(_), Gain::Level(_)) => true,
                    (Gain::Mastery(old, _), Gain::Mastery(new, _)) => old == new,
                    (Gain::Skill(old, _), Gain::Skill(new, _)) => old == new,
                    _ => false,
                }
        });
        self.pending.push(Pending {
            since: frame,
            place,
            gain,
            text,
        });
    }

    fn take_ready(&mut self, frame: u64) -> Vec<String> {
        let Some(latest) = self.pending.iter().map(|pending| pending.since).max() else {
            return Vec::new();
        };
        let wait = if self
            .pending
            .iter()
            .any(|pending| matches!(pending.gain, Gain::Level(_)))
        {
            LEVEL_WAIT_FRAMES
        } else {
            SETTLE_FRAMES
        };
        if frame.saturating_sub(latest) < wait {
            return Vec::new();
        }
        let spoken = std::mem::take(&mut self.spoken_levels);
        std::mem::take(&mut self.pending)
            .into_iter()
            .filter(|pending| match pending.gain {
                Gain::Level(level) => !spoken.iter().any(|(name, spoken_level)| {
                    *spoken_level >= level
                        && pending
                            .text
                            .strip_prefix(name.as_str())
                            .is_some_and(|rest| rest.starts_with(" reached"))
                }),
                _ => true,
            })
            .map(|pending| pending.text)
            .collect()
    }
}

static GROWTH: Mutex<Growth> = Mutex::new(Growth {
    sheets: Vec::new(),
    next: 0,
    pending: Vec::new(),
    spoken_levels: Vec::new(),
    quiet_until: 0,
});

/// An attack result has just read this level.
pub(crate) fn note_spoken_level(name: &str, level: i16) {
    if let Ok(mut growth) = GROWTH.lock() {
        if growth.spoken_levels.len() >= 32 {
            growth.spoken_levels.remove(0);
        }
        growth.spoken_levels.push((name.to_string(), level));
    }
}

/// The game is asking something. Loading a save isn't growth.
pub(crate) unsafe fn note_growth_prompt(frame: u64, base: usize, question: &str) {
    if localized_ui_string_by_id(base, LOAD_QUESTION_ID)
        .is_some_and(|text| normalize_dialogue_message(&text) == question)
    {
        if let Ok(mut growth) = GROWTH.lock() {
            growth.quiet_until = frame.saturating_add(LOAD_QUIET_FRAMES);
        }
    }
}

/// Looks at a few characters each frame and reads what they gained.
pub(crate) unsafe fn poll_growth(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let count = read_i16(base + ROSTER_COUNT_OFFSET)
        .and_then(|count| usize::try_from(count).ok())
        .filter(|count| *count <= ROSTER_MAX)
        .unwrap_or(0);
    let Ok(mut guard) = GROWTH.lock() else {
        return;
    };
    let growth = &mut *guard;
    growth.sheets.resize(count, None);
    if count == 0 {
        growth.pending.clear();
        return;
    }
    let quiet = frame < growth.quiet_until;
    for _ in 0..CHARACTERS_PER_FRAME.min(count) {
        let place = growth.next % count;
        growth.next = (place + 1) % count;
        let address = base + ROSTER_OFFSET + place * CHARACTER_RECORD_STRIDE;
        let sheet = is_readable_range(address, CHARACTER_READ_SIZE)
            .then(|| std::slice::from_raw_parts(address as *const u8, CHARACTER_READ_SIZE))
            .and_then(parse_sheet);
        let before = std::mem::replace(&mut growth.sheets[place], sheet);
        let (Some(before), Some(now)) = (before, growth.sheets[place].as_ref()) else {
            continue;
        };
        if quiet || before == *now {
            continue;
        }
        let name = normalize_dialogue_message(&String::from_utf8_lossy(&now.name));
        for gain in gains(&before, now) {
            let skill = match gain {
                Gain::Skill(id, _) => battle_skill_record_by_id(base, id)
                    .and_then(|record| battle_skill_name(base, record)),
                _ => None,
            };
            if let Some(text) = gain_text(&name, gain, skill.as_deref()) {
                growth.note(frame, place, gain, text);
            }
        }
    }
    if quiet {
        growth.pending.clear();
        return;
    }
    let ready = growth.take_ready(frame);
    drop(guard);
    if ready.is_empty() {
        return;
    }
    if battle_is_running(base) {
        remember_battle_results(&ready);
    }
    let message = ready.join(" ");
    let spoken = speak(&message, false);
    log_line(&format!(
        "growth_speak frame={frame} speech={spoken} message={message:?}"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn growth() -> Growth {
        Growth {
            sheets: Vec::new(),
            next: 0,
            pending: Vec::new(),
            spoken_levels: Vec::new(),
            quiet_until: 0,
        }
    }

    fn sheet() -> Sheet {
        let mut masteries = [None; MASTERY_COUNT];
        masteries[1] = Some(5);
        Sheet {
            id: 7,
            name: b"Geese".to_vec(),
            level: 10,
            masteries,
            skills: vec![(1301, 1)],
        }
    }

    #[test]
    fn a_character_record_is_understood() {
        let mut bytes = vec![0u8; CHARACTER_READ_SIZE];
        bytes[CHARACTER_ID] = 7;
        bytes[BATTLE_CHARACTER_NAME_OFFSET..BATTLE_CHARACTER_NAME_OFFSET + 5]
            .copy_from_slice(b"Geese");
        bytes[BATTLE_CHARACTER_LEVEL_OFFSET] = 10;
        let sword = CHARACTER_WEAPON_MASTERY_BASE_OFFSET + MASTERY_STRIDE;
        bytes[sword + 4] = 5;
        bytes[sword + 6] = 1;
        bytes[SKILL_COUNT_OFFSET] = 1;
        bytes[SKILLS_OFFSET + 4..SKILLS_OFFSET + 8].copy_from_slice(&1301i32.to_le_bytes());
        bytes[SKILLS_OFFSET + 9] = 1;
        assert_eq!(parse_sheet(&bytes), Some(sheet()));
        assert_eq!(parse_sheet(&vec![0u8; CHARACTER_READ_SIZE]), None);
    }

    #[test]
    fn only_growth_of_the_same_character_is_news() {
        let before = sheet();
        let mut now = before.clone();
        now.masteries[1] = Some(6);
        now.masteries[2] = Some(1);
        now.skills = vec![(1301, 2), (1001, 1)];
        assert_eq!(
            gains(&before, &now),
            vec![Gain::Mastery(1, 6), Gain::Skill(1301, 2)]
        );
        now.level = 1;
        assert!(gains(&before, &now).is_empty());
        let mut other = before.clone();
        other.name = b"Mochi".to_vec();
        other.level = 50;
        assert!(gains(&before, &other).is_empty());
    }

    #[test]
    fn gains_are_worded_for_speech() {
        assert_eq!(
            gain_text("Geese", Gain::Mastery(1, 6), None).as_deref(),
            Some("Geese: Sword mastery level 6.")
        );
        assert_eq!(
            gain_text("Geese", Gain::Mastery(1, 101), None).as_deref(),
            Some("Geese: Sword mastered.")
        );
        assert_eq!(
            gain_text("Geese", Gain::Skill(1301, 2), Some("Star")).as_deref(),
            Some("Geese: Star is now level 2.")
        );
        assert_eq!(gain_text("Geese", Gain::Skill(1301, 2), None), None);
    }

    #[test]
    fn a_level_is_read_once_whoever_gets_to_it_first() {
        let mut growth = growth();
        let level = |growth: &mut Growth, frame, level| {
            let gain = Gain::Level(level);
            growth.note(frame, 0, gain, gain_text("Geese", gain, None).unwrap());
        };
        level(&mut growth, 0, 11);
        level(&mut growth, 10, 12);
        assert!(growth.take_ready(129).is_empty());
        assert_eq!(growth.take_ready(130), ["Geese reached level 12."]);

        level(&mut growth, 200, 13);
        growth.spoken_levels.push(("Geese".to_string(), 13));
        assert!(growth.take_ready(400).is_empty());
        assert!(growth.pending.is_empty());

        level(&mut growth, 500, 14);
        assert_eq!(growth.take_ready(700), ["Geese reached level 14."]);
    }
}
