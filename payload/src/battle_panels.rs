//! Special tiles on the battle map: Base Panels, and the Skip Gate that leads
//! to the next floor of the Item World. Also reads the floor number.

use super::*;

const TILE_WORLD_SIZE: f32 = 12.0;
const ITEM_WORLD_FLAGS_OFFSET: usize = 0x4FC_D261;
const ITEM_WORLD_RUN_PTR_OFFSET: usize = 0x7B5_6348;
const ITEM_WORLD_REST_SCENE: u8 = 2;
/// The current stage: a pointer to a record that starts with the stage number.
const CURRENT_STAGE_PTR_OFFSET: usize = 0xA7_26E8;
const REST_STAGES: std::ops::RangeInclusive<i32> = 40_000..=41_000;
const INNOCENT_TOWN_STAGE: i32 = 41_000;
const RUN_FLOOR_OFFSET: usize = 0x04;
const RUN_ITEM_PTR_OFFSET: usize = 0x10;
/// Levels gained in three ways, which the game adds up and limits.
const RUN_LEVELS_OFFSETS: [usize; 3] = [0x24, 0x48, 0x54];
const RUN_MAX_LEVEL_OFFSET: usize = 0x5C;
const RUN_ROUTE_OFFSET: usize = 0x104;
const FIRST_ROUTE_TEXT_ID: u32 = 0x2936;
const ROUTE_COUNT: i32 = 7;
const VK_F1: i32 = 0x70;
/// How long the map has to stay the same before its floor is read.
const FLOOR_SETTLE_FRAMES: u64 = 30;

const LEVEL_UP_SYMBOL: i32 = 0x1482;
const GREAT_LEVEL_UP_SYMBOL: i32 = 0x1483;
const MASSIVE_LEVEL_UP_SYMBOL: i32 = 0x1484;
const BONUS_GAUGE_SYMBOL: i32 = 0x148C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattlePanel {
    Base,
    SkipGate,
    EnemyBase,
}

impl BattlePanel {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Base => "Base Panel",
            Self::SkipGate => "Skip Gate",
            Self::EnemyBase => "Enemy Base Panel",
        }
    }
}

/// Whether there is one, then its position.
const PANELS: [(BattlePanel, usize, usize, usize); 6] = [
    (BattlePanel::Base, 0x4FA_C6C0, 0x4FA_C6D4, 0x4FA_C6D8),
    (BattlePanel::SkipGate, 0x4FA_C6C1, 0x4FA_C6DC, 0x4FA_C6E0),
    (BattlePanel::EnemyBase, 0x4FA_C6C2, 0x4FA_C6E4, 0x4FA_C6F4),
    (BattlePanel::EnemyBase, 0x4FA_C6C3, 0x4FA_C6E8, 0x4FA_C6F8),
    (BattlePanel::EnemyBase, 0x4FA_C6C4, 0x4FA_C6EC, 0x4FA_C6FC),
    (BattlePanel::EnemyBase, 0x4FA_C6C5, 0x4FA_C6F0, 0x4FA_C700),
];

pub(crate) fn battle_world_tile(x: f32, y: f32) -> (i32, i32) {
    (
        (x / TILE_WORLD_SIZE).floor() as i32,
        (y / TILE_WORLD_SIZE).floor() as i32,
    )
}

/// The special tiles on this map, with their position in the world.
pub(crate) unsafe fn battle_panels(base: usize) -> Vec<(BattlePanel, (f32, f32))> {
    let coordinate = |offset: usize| {
        read_i32(base + offset)
            .map(|bits| f32::from_bits(bits as u32))
            .filter(|value| value.is_finite() && *value >= 0.0)
    };
    PANELS
        .iter()
        .filter(|(_, present, _, _)| read_u8(base + present) == Some(1))
        .filter_map(|(panel, _, x, y)| Some((*panel, (coordinate(*x)?, coordinate(*y)?))))
        .collect()
}

pub(crate) unsafe fn battle_panel_at(base: usize, tile: (i32, i32)) -> Option<BattlePanel> {
    battle_panels(base)
        .into_iter()
        .find(|(_, (x, y))| battle_world_tile(*x, *y) == tile)
        .map(|(panel, _)| panel)
}

/// What the game says about an Item Symbol or another special object.
pub(crate) fn item_symbol_effect(character_id: i32) -> Option<&'static str> {
    match character_id {
        LEVEL_UP_SYMBOL => Some("Destroy to level up the item."),
        GREAT_LEVEL_UP_SYMBOL => Some("Destroy to greatly level up the item."),
        MASSIVE_LEVEL_UP_SYMBOL => Some("Destroy to massively level up the item."),
        BONUS_GAUGE_SYMBOL => Some("Destroy to charge up the Bonus Gauge more than usual."),
        2500..=2509 => Some("There is a special item inside the bottle."),
        2510..=2519 => Some("Clear or skip the stage while lifting to level up the item."),
        2530..=2589 => Some("Looks like there's something good..."),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ItemWorldFloor {
    number: i32,
    skip_gate: Option<(i32, i32)>,
}

#[derive(Default)]
struct FloorSpeech {
    seen: Option<(ItemWorldFloor, u64)>,
    read: Option<ItemWorldFloor>,
    /// Levels gained when the item's level was last read.
    gained: Option<i32>,
}

impl FloorSpeech {
    /// Whether the item went up since its level was last read. A new floor
    /// reads the level itself.
    fn item_leveled(&mut self, floor: ItemWorldFloor, gained: i32) -> bool {
        self.read == Some(floor) && self.gained.replace(gained).is_some_and(|old| gained > old)
    }

    /// What to say about the floor, once it has stopped changing.
    fn observe(&mut self, frame: u64, floor: ItemWorldFloor) -> Option<String> {
        let since = match self.seen {
            Some((seen, since)) if seen == floor => since,
            _ => {
                self.seen = Some((floor, frame));
                frame
            }
        };
        if self.read == Some(floor) || frame.saturating_sub(since) < FLOOR_SETTLE_FRAMES {
            return None;
        }
        let new_floor = self.read.is_none_or(|read| read.number != floor.number);
        self.read = Some(floor);
        let mut parts = Vec::new();
        if new_floor {
            parts.push(format!("Floor {}.", floor.number));
        }
        if let Some((x, y)) = floor.skip_gate {
            parts.push(format!("Skip Gate at tile {x}, {y}."));
        }
        (!parts.is_empty()).then(|| parts.join(" "))
    }
}

static FLOOR_SPEECH: Mutex<FloorSpeech> = Mutex::new(FloorSpeech {
    seen: None,
    read: None,
    gained: None,
});

/// Reads the floor number and where its Skip Gate is, on every new floor.
pub(crate) unsafe fn poll_item_world_floor(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let Ok(mut speech) = FLOOR_SPEECH.lock() else {
        return;
    };
    let run = read_usize(base + ITEM_WORLD_RUN_PTR_OFFSET).filter(|run| *run >= 0x10000);
    let inside = read_u8(base + ITEM_WORLD_FLAGS_OFFSET).is_some_and(|flags| flags & 1 != 0);
    let (true, Some(run)) = (inside, run) else {
        *speech = FloorSpeech::default();
        return;
    };
    let on_free_map = read_usize(base + BATTLE_ACTIVE_STATE_PTR_OFFSET)
        .filter(|manager| *manager >= 0x10000)
        .and_then(|manager| read_i32(manager + BATTLE_MANAGER_KIND_OFFSET))
        == Some(BATTLE_FREE_MAP_MANAGER_KIND);
    let panels = battle_panels(base);
    let position = |wanted| {
        panels
            .iter()
            .find(|(panel, _)| *panel == wanted)
            .map(|(_, (x, y))| battle_world_tile(*x, *y))
    };
    // While a rest area is being left, its own tiles are still there.
    let resting = read_u8(base + GAME_SCENE_KIND_GLOBAL_OFFSET) == Some(ITEM_WORLD_REST_SCENE);
    if resting || !on_free_map || position(BattlePanel::Base).is_none() {
        speech.seen = None;
        return;
    }
    let Some(index) = read_i16(run).filter(|index| *index >= 0) else {
        return;
    };
    let floor = ItemWorldFloor {
        number: i32::from(index) + 1,
        skip_gate: position(BattlePanel::SkipGate),
    };
    let item = item_world_info(base);
    if let Some(mut message) = speech.observe(frame, floor) {
        if let Some(item) = item.as_ref().filter(|_| message.starts_with("Floor")) {
            message = format!("{message} {}", item.text());
            speech.gained = Some(item.gained);
        }
        let spoken = speak(&message, false);
        log_line(&format!(
            "item_world_floor frame={frame} floor={floor:?} speech={spoken} message={message:?}"
        ));
    } else if let Some(item) = item.filter(|item| speech.item_leveled(floor, item.gained)) {
        let message = item.leveled_text();
        let spoken = speak(&message, false);
        remember_battle_results(std::slice::from_ref(&message));
        log_line(&format!(
            "item_world_level frame={frame} speech={spoken} message={message:?}"
        ));
    }
}

/// What the game's Item World Info box shows.
#[derive(Debug, PartialEq, Eq)]
struct ItemWorldInfo {
    item: String,
    /// The item's level now, with what it gained on this visit.
    level: i32,
    gained: i32,
    floor: i32,
    route: Option<String>,
}

impl ItemWorldInfo {
    fn text(&self) -> String {
        let mut text = format!("{}, level {}", self.item, self.level);
        if self.gained > 0 {
            text.push_str(&format!(", {} gained on this visit", self.gained));
        }
        if let Some(route) = &self.route {
            text.push_str(&format!(", {route}"));
        }
        text.push('.');
        text
    }

    fn leveled_text(&self) -> String {
        format!("{} is now level {}.", self.item, self.level)
    }
}

/// The floor and the item, for G in an Item World battle.
pub(crate) unsafe fn item_world_battle_text(base: usize) -> Option<String> {
    let info = item_world_info(base)?;
    let index = read_i16(item_world_run(base)?).filter(|index| *index >= 0)?;
    Some(format!("Floor {}. {}", i32::from(index) + 1, info.text()))
}

fn item_world_gain(gained: [i32; 3], limit: i32) -> i32 {
    gained.iter().sum::<i32>().min(limit).max(0)
}

unsafe fn item_world_run(base: usize) -> Option<usize> {
    if read_u8(base + ITEM_WORLD_FLAGS_OFFSET)? & 1 == 0 {
        return None;
    }
    read_usize(base + ITEM_WORLD_RUN_PTR_OFFSET).filter(|run| *run >= 0x10000)
}

unsafe fn item_world_info(base: usize) -> Option<ItemWorldInfo> {
    let run = item_world_run(base)?;
    let item = read_usize(run + RUN_ITEM_PTR_OFFSET).filter(|item| *item >= 0x10000)?;
    let mut gained = [0; 3];
    for (levels, offset) in gained.iter_mut().zip(RUN_LEVELS_OFFSETS) {
        *levels = read_i32(run + offset)?;
    }
    let gained = item_world_gain(gained, read_i32(run + RUN_MAX_LEVEL_OFFSET)?);
    Some(ItemWorldInfo {
        item: normalize_dialogue_message(&item_instance_display_name(base, item)?),
        level: i32::from(read_i16(item + ITEM_INSTANCE_LEVEL_OFFSET)?) + gained,
        gained,
        floor: read_i32(run + RUN_FLOOR_OFFSET)? + 1,
        route: read_i32(run + RUN_ROUTE_OFFSET)
            .filter(|route| (0..ROUTE_COUNT).contains(route))
            .and_then(|route| localized_ui_string_by_id(base, FIRST_ROUTE_TEXT_ID + route as u32)),
    })
}

/// Whether the player walks around here as in the hub. The Innocent Town does
/// not count as part of a visit, so the stage decides as well.
pub(crate) fn is_rest_scene(scene: u8, visiting_item: bool, stage: Option<i32>) -> bool {
    scene == ITEM_WORLD_REST_SCENE
        && (visiting_item || stage.is_some_and(|stage| REST_STAGES.contains(&stage)))
}

pub(crate) unsafe fn current_stage(base: usize) -> Option<i32> {
    let holder = read_usize(base + CURRENT_STAGE_PTR_OFFSET).filter(|at| *at >= 0x10000)?;
    let record = read_usize(holder).filter(|at| *at >= 0x10000)?;
    read_i32(record)
}

/// The Innocent Town and the rooms between floors of the Item World.
pub(crate) unsafe fn in_item_world_rest_area(base: usize) -> bool {
    read_u8(base + GAME_SCENE_KIND_GLOBAL_OFFSET).is_some_and(|scene| {
        is_rest_scene(scene, item_world_run(base).is_some(), current_stage(base))
    }) && active_battle_manager(base).is_none()
}

/// What decides whether a place counts as a rest area, for the log.
pub(crate) unsafe fn rest_area_diagnostics(base: usize) -> String {
    format!(
        "scene={:?} stage={:?} item_world={} battle={:?}",
        read_u8(base + GAME_SCENE_KIND_GLOBAL_OFFSET),
        current_stage(base),
        item_world_run(base).is_some(),
        active_battle_manager(base).map(|(_, kind)| kind)
    )
}

/// Someone to talk to there, with what they are.
pub(crate) unsafe fn rest_area_person_name(actor: usize) -> Option<String> {
    let character =
        read_usize(actor + HUB_ACTOR_CHARACTER_PTR_OFFSET).filter(|value| *value >= 0x10000)?;
    let text = |offset: usize| {
        read_c_string(character + offset, 0x34)
            .map(|text| normalize_dialogue_message(&text))
            .filter(|text| is_speakable_text(text))
    };
    let name = text(BATTLE_CHARACTER_NAME_OFFSET);
    let class = text(BATTLE_CHARACTER_CLASS_NAME_OFFSET);
    match (name, class) {
        (Some(name), Some(class)) if name != class => Some(format!("{name}, {class}")),
        (name, class) => name.or(class),
    }
}

fn rest_area_text(in_town: bool, info: Option<&ItemWorldInfo>, people: &[String]) -> String {
    let mut parts = vec![if in_town {
        "Innocent Town."
    } else {
        "Rest area between floors."
    }
    .to_string()];
    match info {
        Some(info) if in_town => parts.push(info.text()),
        Some(info) => parts.push(format!("Floor {}. {}", info.floor, info.text())),
        None => {}
    }
    if !people.is_empty() {
        parts.push(format!("Here: {}.", people.join("; ")));
        parts.push("F11 chooses someone, G guides you there.".to_string());
    }
    parts.join(" ")
}

/// Whether the room has been read since the player came in.
static REST_AREA_READ: AtomicBool = AtomicBool::new(false);

/// Reads the info box and who is there once the player can walk. F1 repeats it.
pub(crate) unsafe fn poll_item_world_rest_area(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    if !in_item_world_rest_area(base) {
        REST_AREA_READ.store(false, Ordering::SeqCst);
        return;
    }
    if !free_walk_is_current(frame) || active_status_page_root(frame).is_some() {
        return;
    }
    let first = !REST_AREA_READ.swap(true, Ordering::SeqCst);
    if !first && !function_key_pressed(VK_F1) {
        return;
    }
    let people = collect_hub_interactable_actors()
        .map(|(_, _, actors)| {
            actors
                .into_iter()
                .map(|actor| actor.name.unwrap_or_else(|| "Treasure chest".to_string()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let in_town = current_stage(base) == Some(INNOCENT_TOWN_STAGE);
    let message = rest_area_text(in_town, item_world_info(base).as_ref(), &people);
    let spoken = speak(&message, !first);
    log_line(&format!(
        "item_world_rest_area frame={frame} first={first} speech={spoken} message={message:?}"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_floor_is_read_once_after_it_settles() {
        let mut speech = FloorSpeech::default();
        let floor = |number, skip_gate| ItemWorldFloor { number, skip_gate };
        assert_eq!(speech.observe(0, floor(1, Some((38, 34)))), None);
        assert_eq!(speech.observe(29, floor(1, Some((38, 34)))), None);
        assert_eq!(
            speech.observe(30, floor(1, Some((38, 34)))).as_deref(),
            Some("Floor 1. Skip Gate at tile 38, 34.")
        );
        assert_eq!(speech.observe(90, floor(1, Some((38, 34)))), None);
        // The number changes before the new map is in place.
        assert_eq!(speech.observe(100, floor(2, Some((38, 34)))), None);
        assert_eq!(speech.observe(110, floor(2, Some((5, 6)))), None);
        assert_eq!(
            speech.observe(140, floor(2, Some((5, 6)))).as_deref(),
            Some("Floor 2. Skip Gate at tile 5, 6.")
        );
        // A gate that disappears isn't worth a word.
        assert_eq!(speech.observe(200, floor(2, None)), None);
        assert_eq!(speech.observe(240, floor(2, None)), None);
        assert_eq!(speech.observe(300, floor(10, None)), None);
        assert_eq!(
            speech.observe(330, floor(10, None)).as_deref(),
            Some("Floor 10.")
        );
    }

    #[test]
    fn panel_positions_become_tiles() {
        assert_eq!(battle_world_tile(84.0, 12.0), (7, 1));
        assert_eq!(battle_world_tile(426.0, 390.0), (35, 32));
    }

    #[test]
    fn the_rest_area_reads_the_info_box_and_who_is_there() {
        let info = ItemWorldInfo {
            item: "Gate Key".to_string(),
            level: 7,
            gained: item_world_gain([2, 2, 0], 11),
            floor: 3,
            route: Some("Normal Route".to_string()),
        };
        let people = ["Mil, Guide".to_string(), "Tamago, Fortune Egg".to_string()];
        assert_eq!(
            rest_area_text(false, Some(&info), &people),
            "Rest area between floors. Floor 3. Gate Key, level 7, 4 gained on this visit, Normal Route. \
             Here: Mil, Guide; Tamago, Fortune Egg. F11 chooses someone, G guides you there."
        );
        assert_eq!(
            rest_area_text(false, None, &[]),
            "Rest area between floors."
        );
        assert_eq!(
            rest_area_text(true, Some(&info), &people[..1]),
            "Innocent Town. Gate Key, level 7, 4 gained on this visit, Normal Route. \
             Here: Mil, Guide. F11 chooses someone, G guides you there."
        );
        assert!(is_rest_scene(2, true, None));
        assert!(is_rest_scene(2, false, Some(INNOCENT_TOWN_STAGE)));
        assert!(is_rest_scene(2, false, Some(40_152)));
        assert!(!is_rest_scene(2, false, None));
        // The hub, a battle, an Item World floor and the Strategy Assembly.
        for (scene, stage) in [(0, 30_001), (1, 101), (3, 90_001), (4, 21_001)] {
            assert!(!is_rest_scene(scene, true, Some(stage)));
        }
        assert_eq!(item_world_gain([9, 5, 0], 11), 11);
        assert_eq!(item_world_gain([-3, 0, 0], 11), 0);
        assert_eq!(info.leveled_text(), "Gate Key is now level 7.");
        let untouched = ItemWorldInfo { gained: 0, ..info };
        assert_eq!(untouched.text(), "Gate Key, level 7, Normal Route.");
    }

    #[test]
    fn a_new_item_level_is_read_once_and_not_twice_on_a_new_floor() {
        let floor = |number| ItemWorldFloor {
            number,
            skip_gate: None,
        };
        let mut speech = FloorSpeech {
            read: Some(floor(1)),
            gained: Some(0),
            ..FloorSpeech::default()
        };
        assert!(!speech.item_leveled(floor(1), 0));
        assert!(speech.item_leveled(floor(1), 3));
        assert!(!speech.item_leveled(floor(1), 3));
        // The next floor's own message has the level.
        assert!(!speech.item_leveled(floor(2), 4));
        assert_eq!(speech.gained, Some(3));
        // The first look at a visit already under way is no news.
        speech.gained = None;
        assert!(!speech.item_leveled(floor(1), 5));
    }
}
