//! Dialogue, class and shop text, read from the player's own copy of the game.
//!
//! The mod ships none of this text. It is read once at startup from the game's
//! `Data` folder.

use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const LANGUAGE_COUNT: usize = 5;
const LANGUAGE_MARKERS: [u8; LANGUAGE_COUNT] = [b'x', b'y', b'z', b'{', b'|'];
const ENGLISH: usize = 1;

/// Every line of dialogue, indexed for lookup by what is on screen.
#[derive(Default)]
pub(crate) struct DialogueIndex {
    /// Sorted text with its voice clips. Text that also occurs unvoiced is
    /// left out, because it must never be muted.
    pub(crate) voiced: Vec<(String, Vec<u32>)>,
    /// Sorted complete messages.
    pub(crate) messages: Vec<String>,
    /// Sorted hashes of partial messages, with the message each belongs to.
    pub(crate) fragments: Vec<(u64, u32)>,
    /// Sorted messages and fragments of the first conversations.
    pub(crate) initial: Vec<String>,
    /// One message in each language.
    #[cfg(test)]
    pub(crate) probes: [Option<String>; LANGUAGE_COUNT],
}

/// Tables from the game's database archive.
#[derive(Default)]
pub(crate) struct GameDatabase {
    pub(crate) class_titles: Vec<String>,
    pub(crate) class_details: Vec<RecruiterClassDetail>,
    pub(crate) town_destinations: Vec<TownDestination>,
}

static DIALOGUE: OnceLock<DialogueIndex> = OnceLock::new();
static DATABASE: OnceLock<GameDatabase> = OnceLock::new();

/// Reads everything on its own thread, so the game's start is not held up.
pub(crate) fn start_loading() {
    let spawned = std::thread::Builder::new()
        .name("game text".to_string())
        .spawn(|| {
            let started = Instant::now();
            let database = game_database();
            let dialogue = DIALOGUE.get_or_init(load_dialogue);
            log_line(&format!(
                "game text ready in {} ms: messages={} fragments={} voiced={} classes={}",
                started.elapsed().as_millis(),
                dialogue.messages.len(),
                dialogue.fragments.len(),
                dialogue.voiced.len(),
                database.class_titles.len()
            ));
            if dialogue.messages.is_empty() || database.class_titles.is_empty() {
                speak(
                    "Some of the game's text files could not be read. Dialogue may be incomplete.",
                    false,
                );
            }
        });
    if let Err(error) = spawned {
        log_line(&format!("ERROR: game text thread did not start: {error}"));
    }
}

/// The dialogue index, or an empty one while it is still being read.
pub(crate) fn dialogue_index() -> &'static DialogueIndex {
    static EMPTY: OnceLock<DialogueIndex> = OnceLock::new();
    #[cfg(test)]
    DIALOGUE.get_or_init(load_dialogue);
    DIALOGUE
        .get()
        .unwrap_or_else(|| EMPTY.get_or_init(DialogueIndex::default))
}

pub(crate) fn game_database() -> &'static GameDatabase {
    DATABASE.get_or_init(|| {
        read_database().unwrap_or_else(|error| {
            log_line(&format!("ERROR: game database: {error}"));
            GameDatabase::default()
        })
    })
}

fn load_dialogue() -> DialogueIndex {
    match read_game_file("Script/talk.dat") {
        Ok(bytes) => index_dialogue(&bytes),
        Err(error) => {
            log_line(&format!("ERROR: game dialogue: {error}"));
            DialogueIndex::default()
        }
    }
}

/// The game's folder. Tests use an installed game; set DISGAEA5_DIR if it is
/// not in Steam's usual place.
pub(crate) fn game_dir() -> PathBuf {
    #[cfg(test)]
    {
        std::env::var_os("DISGAEA5_DIR").map_or_else(
            || r"C:\Program Files (x86)\Steam\steamapps\common\Disgaea 5 Complete".into(),
            PathBuf::from,
        )
    }
    #[cfg(not(test))]
    module_dir()
}

pub(crate) fn read_game_file(name: &str) -> Result<Vec<u8>, String> {
    let mut bytes = std::fs::read(game_dir().join("Data").join(name))
        .map_err(|error| format!("{name}: {error}"))?;
    for byte in &mut bytes {
        *byte = (*byte ^ 0xF0).rotate_left(4);
    }
    Ok(bytes)
}

/// Finds a named file in an archive.
fn archive_entry<'a>(archive: &'a [u8], wanted: &str) -> Result<&'a [u8], String> {
    const ENTRY_SIZE: usize = 0x2C;
    const NAME_SIZE: usize = 0x20;

    if !archive.starts_with(b"NISPACK") {
        return Err("not a game archive".to_string());
    }
    let count = read_u32(archive, 12).ok_or("archive is too short")? as usize;
    archive
        .get(16..)
        .unwrap_or_default()
        .chunks_exact(ENTRY_SIZE)
        .take(count)
        .find(|entry| fixed_text(entry, 0, NAME_SIZE).as_deref() == Some(wanted))
        .and_then(|entry| {
            let start = read_u32(entry, NAME_SIZE)? as usize;
            let size = read_u32(entry, NAME_SIZE + 4)? as usize;
            archive.get(start..start.checked_add(size)?)
        })
        .ok_or_else(|| format!("{wanted} is missing"))
}

#[cfg(test)]
pub(crate) fn database_file(name: &str) -> Vec<u8> {
    static ARCHIVE: OnceLock<Vec<u8>> = OnceLock::new();
    let archive = ARCHIVE
        .get_or_init(|| read_game_file("Database/Database_0.dat").expect("the installed game"));
    archive_entry(archive, name).unwrap().to_vec()
}

fn read_database() -> Result<GameDatabase, String> {
    let archive = read_game_file("Database/Database_0.dat")?;
    let characters = archive_entry(&archive, "char.dat")?;
    let help = read_class_help(archive_entry(&archive, "charhelp.dat")?)?;
    let town = archive_entry(&archive, "TownFuncCharCenter.dat")?;
    let (class_titles, class_details) = read_classes(characters, &help)?;
    Ok(GameDatabase {
        class_titles,
        class_details,
        town_destinations: read_town_destinations(town)?,
    })
}

fn read_u32(bytes: &[u8], start: usize) -> Option<u32> {
    let field = bytes.get(start..start.checked_add(4)?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?))
}

fn fixed_text(bytes: &[u8], start: usize, length: usize) -> Option<String> {
    let field = bytes.get(start..start.checked_add(length)?)?;
    let end = field.iter().position(|byte| *byte == 0).unwrap_or(length);
    std::str::from_utf8(&field[..end]).ok().map(str::to_string)
}

/// Splits a table that starts with its record count.
fn records(table: &[u8], stride: usize) -> Result<impl Iterator<Item = &[u8]>, String> {
    let count = read_u32(table, 0).ok_or("table is too short")? as usize;
    let rows = &table[4..];
    if rows.len() / stride < count {
        return Err(format!("table declares {count} records but is shorter"));
    }
    Ok(rows.chunks_exact(stride).take(count))
}

fn read_class_help(table: &[u8]) -> Result<HashMap<u32, String>, String> {
    const ENGLISH_LINES: [usize; 3] = [0x64, 0x230, 0x3FC];
    const LINE_LENGTH: usize = 0x5C;

    Ok(records(table, 0x594)?
        .map(|record| {
            let lines = ENGLISH_LINES
                .iter()
                .filter_map(|offset| fixed_text(record, *offset, LINE_LENGTH))
                .collect::<Vec<_>>()
                .join(" ");
            let id = read_u32(record, 0).unwrap_or_default();
            (id, lines.split_whitespace().collect::<Vec<_>>().join(" "))
        })
        .collect())
}

fn read_town_destinations(table: &[u8]) -> Result<Vec<TownDestination>, String> {
    let number =
        |record: &[u8], field: usize| read_u32(record, field * 4).unwrap_or_default() as i32;

    Ok(records(table, 0x180)?
        .enumerate()
        .filter_map(|(index, record)| {
            let name = fixed_text(record, 0x60, 0x40)?;
            (!name.trim().is_empty()).then(|| TownDestination {
                row_index: index + 1,
                character_id: number(record, 1),
                level: number(record, 2),
                x: number(record, 3),
                y: number(record, 4),
                shop_type: number(record, 6),
                shop_icon: number(record, 7),
                name_en: name.trim().to_string(),
            })
        })
        .collect())
}

fn read_classes(
    table: &[u8],
    help: &HashMap<u32, String>,
) -> Result<(Vec<String>, Vec<RecruiterClassDetail>), String> {
    // `records` guarantees that every record is this long.
    const STRIDE: usize = 0x38C;
    let number = |record: &[u8], at: usize| i16::from_le_bytes([record[at], record[at + 1]]);

    Ok(records(table, STRIDE)?
        .map(|record| {
            let title = fixed_text(record, 0x240, 0x44).unwrap_or_default();
            let detail = RecruiterClassDetail {
                description: read_u32(record, 0xB8)
                    .and_then(|id| help.get(&id).cloned())
                    .unwrap_or_default(),
                base_stats: std::array::from_fn(|stat| number(record, 4 + stat * 2)),
                stat_aptitudes: std::array::from_fn(|stat| record[0x350 + stat]),
                weapon_masteries: std::array::from_fn(|weapon| number(record, 0x358 + weapon * 2)),
                elemental_resistances: std::array::from_fn(|element| record[0x36C + element] as i8),
                weapon_resistances: std::array::from_fn(|weapon| record[0x370 + weapon] as i8),
                move_range: number(record, 0xE2),
                jump: record[0x37C] as i8,
                attack_range: number(record, 0xE6),
                throw_range: record[0x37D],
                counters: record[0x37E],
                critical: record[0x380],
                monster: record[0x386] == 1,
            };
            (title, detail)
        })
        .unzip())
}

/// One dialogue row in all five languages.
struct Row<'a> {
    start: usize,
    end: usize,
    languages: [&'a str; LANGUAGE_COUNT],
}

fn read_field(bytes: &[u8], start: usize) -> Option<(&[u8], usize)> {
    let text = bytes.get(start + 1..)?;
    let length = text.windows(2).position(|pair| pair == [0, 0])?;
    Some((&text[..length], start + 1 + length + 2))
}

fn read_row(bytes: &[u8], start: usize) -> Option<Row<'_>> {
    let mut end = start;
    let mut languages = [""; LANGUAGE_COUNT];
    for (language, marker) in LANGUAGE_MARKERS.into_iter().enumerate() {
        if bytes.get(end) != Some(&marker) {
            return None;
        }
        let (field, next) = read_field(bytes, end)?;
        languages[language] = std::str::from_utf8(field).ok()?;
        end = next;
    }
    Some(Row {
        start,
        end,
        languages,
    })
}

/// Reads the lines after a row that only some languages needed.
fn read_overflow(bytes: &[u8], mut cursor: usize) -> [Vec<&str>; LANGUAGE_COUNT] {
    let mut languages = std::array::from_fn(|_| Vec::new());
    while let Some(language) = bytes.get(cursor).and_then(|marker| {
        LANGUAGE_MARKERS
            .iter()
            .position(|candidate| candidate == marker)
    }) {
        let Some((field, next)) = read_field(bytes, cursor) else {
            break;
        };
        if let Ok(line) = std::str::from_utf8(field) {
            languages[language].push(line);
        }
        cursor = next;
    }
    languages
}

fn index_dialogue(bytes: &[u8]) -> DialogueIndex {
    let mut rows = Vec::new();
    let mut cursor = 0;
    while cursor < bytes.len() {
        match read_row(bytes, cursor) {
            Some(row) => {
                cursor = row.end;
                rows.push(row);
            }
            None => cursor += 1,
        }
    }

    let mut index = DialogueIndex::default();
    // Each message with the hashes of its fragments.
    let mut messages: BTreeMap<String, BTreeSet<u64>> = BTreeMap::new();
    let mut initial = BTreeSet::new();
    // None marks text that is unvoiced somewhere.
    let mut voices: BTreeMap<String, Option<BTreeSet<u32>>> = BTreeMap::new();
    let mut previous_end = 0;

    let groups: Vec<(usize, usize)> = rows
        .chunk_by(|left, right| left.end == right.start)
        .scan(0, |first, group| {
            let range = (*first, *first + group.len());
            *first = range.1;
            Some(range)
        })
        .collect();
    for (first, last) in groups {
        let start = rows[first].start;
        let (voice, text_start) = dialogue_voice::voice_before_dialogue(bytes, previous_end, start);
        if text_start != start {
            if let Some(row) = read_row(bytes, text_start).filter(|row| row.end == rows[first].end)
            {
                rows[first] = row;
            }
        }
        let group = &rows[first..last];
        let group_end = group[group.len() - 1].end;
        previous_end = group_end;
        let overflow = read_overflow(bytes, group_end);
        let mut is_initial = false;
        // English first: it decides whether this is one of the first conversations.
        for language in [ENGLISH, 0, 2, 3, 4] {
            let lines: Vec<String> = group
                .iter()
                .map(|row| row.languages[language])
                .chain(overflow[language].iter().copied())
                .map(normalize_dialogue_message)
                .filter(|line| !line.is_empty())
                .collect();
            let message = normalize_dialogue_message(&lines.join(" "));
            if language == ENGLISH {
                is_initial = is_initial_english_dialogue(&message);
            }
            let known = voices
                .entry(message.clone())
                .or_insert_with(|| Some(BTreeSet::new()));
            match voice {
                Some(id) => {
                    if let Some(ids) = known {
                        ids.insert(id);
                    }
                }
                None => *known = None,
            }
            if group.len() < 2 || lines.len() < 2 || !(4..=1000).contains(&message.len()) {
                continue;
            }
            #[cfg(test)]
            index.probes[language].get_or_insert_with(|| message.clone());

            // A text box can wrap differently from the file, so every run of
            // neighbouring lines counts as a fragment.
            let hashes = messages.entry(message.clone()).or_default();
            for start in 0..lines.len() {
                for end in start + 1..=lines.len() {
                    let fragment = normalize_dialogue_message(&lines[start..end].join(" "));
                    if fragment.len() < 4 || fragment == message {
                        continue;
                    }
                    hashes.insert(dialogue_fragment_hash(&fragment));
                    if is_initial {
                        initial.insert(fragment);
                    }
                }
            }
            if is_initial {
                initial.insert(message);
            }
        }
    }

    for (position, (message, hashes)) in messages.into_iter().enumerate() {
        index.messages.push(message);
        index
            .fragments
            .extend(hashes.into_iter().map(|hash| (hash, position as u32)));
    }
    // A fragment shared by several messages identifies none of them.
    index.fragments.sort_unstable();
    index.fragments = index
        .fragments
        .chunk_by(|left, right| left.0 == right.0)
        .filter(|same| same.len() == 1)
        .map(|same| same[0])
        .collect();
    index.initial = initial.into_iter().collect();
    index.voiced = voices
        .into_iter()
        .filter_map(|(message, ids)| Some((message, ids?.into_iter().collect::<Vec<_>>())))
        .filter(|(_, ids)| !ids.is_empty())
        .collect();
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_files_are_refused_without_a_panic() {
        assert!(archive_entry(b"", "a").is_err());
        assert!(archive_entry(b"NISPACK\0\0\0\0\0\xFF\xFF\xFF\xFF", "a").is_err());
        let mut archive = b"NISPACK\0\0\0\0\0\x01\0\0\0a".to_vec();
        archive.resize(16 + 0x20, 0);
        archive.extend([0xFF; 12]);
        assert!(archive_entry(&archive, "a").is_err());
        assert!(read_class_help(&[]).is_err());
        assert!(read_classes(&[9, 0, 0, 0, 1], &HashMap::new()).is_err());
        assert!(index_dialogue(b"xabc").messages.is_empty());
        assert!(index_dialogue(b"xabc\0\0yabc\0\0z").messages.is_empty());
    }

    #[test]
    fn a_fragment_of_two_messages_is_dropped() {
        let row = |text: &str| {
            LANGUAGE_MARKERS
                .iter()
                .flat_map(|marker| {
                    let mut field = vec![*marker];
                    field.extend(text.as_bytes());
                    field.extend([0, 0]);
                    field
                })
                .collect::<Vec<u8>>()
        };
        let mut bytes = [row("shared line"), row("first ending")].concat();
        bytes.push(3);
        bytes.extend([row("shared line"), row("second ending")].concat());
        let index = index_dialogue(&bytes);
        assert_eq!(
            index.messages,
            ["shared line first ending", "shared line second ending"]
        );
        let find = |text: &str| {
            let hash = dialogue_fragment_hash(text);
            index
                .fragments
                .iter()
                .find(|fragment| fragment.0 == hash)
                .map(|fragment| fragment.1)
        };
        assert_eq!(find("shared line"), None);
        assert_eq!(find("first ending"), Some(0));
        assert_eq!(find("second ending"), Some(1));
    }
}
