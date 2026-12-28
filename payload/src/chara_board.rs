//! The Chara World board: what each space does, where the player is, how many
//! steps are left and where they lead.

use super::*;

const VK_G: i32 = 0x47;

const STATE_OFFSET: usize = 0x14;
const PLAYER_SLOT_OFFSET: usize = 0xC8;
const TILE_SIZE_OFFSET: usize = 0xD0;
const TURNS_LEFT_OFFSET: usize = 0x2_E82A;
const STEPS_TOTAL_OFFSET: usize = 0x2_E832;
const STEPS_USED_OFFSET: usize = 0x2_E836;
const ARRIVED_FROM_OFFSET: usize = 0x2_ED04;
const SPACES_X_OFFSET: usize = 0x2E_C33C;
const SPACE_COLUMN_LEN: usize = 600;
const SPACES_LEN: usize = 4 * SPACE_COLUMN_LEN + 4;
const GOAL_DISTANCES_OFFSET: usize = 0x3F_5DB8;

const ACTOR_PATH_INDEX_OFFSET: usize = 0x418;
const ACTOR_PATH_X_OFFSET: usize = 0x41A;
const ACTOR_PATH_Y_OFFSET: usize = 0x51A;
const ACTOR_PATH_MAX: i16 = 127;

const STATE_MAP_VIEW: i32 = 6;
const STATE_TURN_START: i32 = 8;
const STATE_COMMANDS: i32 = 9;
const STATE_SLOTS: i32 = 0x11;
const STATE_NEXT_STEP: i32 = 0x12;

const TURNS_LEFT_TEXT_ID: u32 = 0x2FB1;
const GOAL_DISTANCE_TEXT_ID: u32 = 0x2F6F;

const GOAL_KIND: u8 = 2;
/// The names of the 26 kinds of space, in the game's own order.
const SPACE_NAME_IDS: [u32; 26] = [
    0x2773, 0x2F24, 0x2F25, 0x2F26, 0x2F28, 0x2F29, 0x2FA1, 0x2FA2, 0x2F2A, 0x2F2B, 0x2FA3, 0x2FA4,
    0x2F27, 0x2F2D, 0x2F45, 0x2FA5, 0x2FA6, 0x2F46, 0x2FA7, 0x2FA8, 0x2F47, 0x2F62, 0x2F2C, 0x2F48,
    0x2F8F, 0x2F2E,
];

const BOARD_POLL_INTERVAL_FRAMES: u64 = 2;
/// Events can carry the player past spaces; only where that ends is read.
const SETTLED_FRAMES: u64 = 20;
/// How far ahead G looks for each kind of space.
const LOOK_AHEAD_STEPS: usize = 40;
const LOOK_AHEAD_KINDS: usize = 8;

type Tile = (i32, i32);

/// The four ways to step. Two apart is the opposite way.
const STEPS: [Tile; 4] = [(0, -1), (-1, 0), (0, 1), (1, 0)];
/// The player's key bindings for steps 3, 2, 1 and 0 while the camera is straight.
const STEP_BINDINGS_OFFSET: usize = 0x50;

fn neighbour(tile: Tile, way: usize) -> Tile {
    (tile.0 + STEPS[way].0, tile.1 + STEPS[way].1)
}

/// Where someone stands and which way they came from. Turning straight back
/// isn't allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Place {
    tile: Tile,
    came: Option<usize>,
}

struct Spaces(HashMap<Tile, u8>);

impl Spaces {
    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let column = |index: usize| &bytes[index * SPACE_COLUMN_LEN..][..SPACE_COLUMN_LEN];
        if bytes.len() != SPACES_LEN {
            return None;
        }
        let count = i32::from_le_bytes(bytes[4 * SPACE_COLUMN_LEN..].try_into().ok()?);
        let count = usize::try_from(count)
            .ok()
            .filter(|count| (1..=SPACE_COLUMN_LEN).contains(count))?;
        let (xs, ys, kinds) = (column(0), column(1), column(2));
        Some(Self(
            (0..count)
                .map(|index| ((xs[index] as i32, ys[index] as i32), kinds[index]))
                .collect(),
        ))
    }

    fn ways(&self, place: Place) -> Vec<usize> {
        (0..STEPS.len())
            .filter(|way| place.came.is_none_or(|came| (came + 2) % 4 != *way))
            .filter(|way| self.0.contains_key(&neighbour(place.tile, *way)))
            .collect()
    }

    fn next(&self, places: &HashSet<Place>) -> HashSet<Place> {
        places
            .iter()
            .flat_map(|place| {
                self.ways(*place).into_iter().map(|way| Place {
                    tile: neighbour(place.tile, way),
                    came: Some(way),
                })
            })
            .collect()
    }

    /// Where the walk ends when it starts one way with `steps` left. The goal
    /// ends it early.
    fn landings(&self, from: Place, way: usize, steps: i32) -> Vec<Tile> {
        let mut places = HashSet::from([Place {
            tile: neighbour(from.tile, way),
            came: Some(way),
        }]);
        let mut landings = HashSet::new();
        for left in (0..steps).rev() {
            places.retain(|place| {
                let ends = left == 0 || self.0.get(&place.tile) == Some(&GOAL_KIND);
                if ends {
                    landings.insert(place.tile);
                }
                !ends
            });
            places = self.next(&places);
        }
        let mut landings = landings.into_iter().collect::<Vec<_>>();
        landings.sort_unstable();
        landings
    }

    /// The fewest steps to each space ahead.
    fn steps_ahead(&self, from: Place) -> HashMap<Tile, usize> {
        let mut ahead = HashMap::new();
        let mut seen = HashSet::from([from]);
        let mut places = seen.clone();
        for steps in 1..=LOOK_AHEAD_STEPS {
            places = self.next(&places);
            places.retain(|place| seen.insert(*place));
            for place in &places {
                ahead.entry(place.tile).or_insert(steps);
            }
        }
        ahead
    }
}

/// What the mod last described on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Progress {
    board: usize,
    place: Place,
    total: i32,
    left: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardNews {
    /// The slots have stopped, or the number of steps was changed.
    Steps,
    Moved,
}

fn board_news(previous: Option<&Progress>, current: &Progress) -> Option<BoardNews> {
    let Some(previous) = previous.filter(|previous| previous.board == current.board) else {
        return (current.left > 0).then_some(BoardNews::Steps);
    };
    if previous == current {
        return None;
    }
    if previous.place.tile != current.place.tile {
        return Some(BoardNews::Moved);
    }
    (previous.left != current.left && current.left > 0).then_some(BoardNews::Steps)
}

static LAST_PROGRESS: Mutex<Option<Progress>> = Mutex::new(None);
/// The player's place while the game moves them, and since when.
static SETTLING: Mutex<Option<(Progress, u64)>> = Mutex::new(None);
static LAST_STATE: AtomicI32 = AtomicI32::new(-1);
static LAST_MAP_TILE: Mutex<Option<Tile>> = Mutex::new(None);

unsafe fn open_board(base: usize) -> Option<(usize, i32)> {
    let board =
        read_usize(base + CHARA_WORLD_BOARD_PTR_OFFSET).filter(|board| *board >= 0x10000)?;
    Some((board, read_i32(board + STATE_OFFSET)?))
}

/// Whether the player is on the board itself rather than in one of its menus.
pub(crate) unsafe fn chara_world_board_is_open(base: usize) -> bool {
    open_board(base).is_some_and(|(_, state)| {
        matches!(
            state,
            STATE_MAP_VIEW..=STATE_COMMANDS | STATE_SLOTS | STATE_NEXT_STEP
        )
    })
}

/// The way a direction key steps, with the camera turned by `angle`.
fn turned_way(way: usize, angle: f32) -> Option<usize> {
    if !angle.is_finite() || angle.abs() > 1000.0 {
        return None;
    }
    let degrees = (angle.to_degrees() as i32).rem_euclid(360);
    Some((way + (degrees as usize + 30) / 90) % 4)
}

/// The key for each of the four ways, as the camera stands now.
unsafe fn step_keys(base: usize) -> [Option<&'static str>; 4] {
    let mut keys = [None; 4];
    let bindings = read_usize(base + KEY_BINDINGS_PTR_OFFSET).filter(|value| *value >= 0x10000);
    let angle = read_f32_scalar_at(base + CAMERA_TURN_OFFSET);
    if let (Some(bindings), Some(angle)) = (bindings, angle) {
        for way in 0..4 {
            let key = read_usize(bindings + STEP_BINDINGS_OFFSET + (3 - way) * 8);
            if let Some(turned) = turned_way(way, angle) {
                keys[turned] = key.and_then(key_code_name);
            }
        }
    }
    keys
}

struct Board {
    base: usize,
    address: usize,
    spaces: Spaces,
    place: Place,
    left: i32,
}

unsafe fn player_place(base: usize, board: usize) -> Option<Place> {
    let slot = usize::try_from(read_i32(board + PLAYER_SLOT_OFFSET)?)
        .ok()
        .filter(|slot| *slot < HUB_ACTOR_POOL_COUNT)?;
    let actor = base + HUB_ACTOR_POOL_OFFSET + slot * HUB_ACTOR_STRIDE;
    let walked = read_i16(actor + ACTOR_PATH_INDEX_OFFSET)?;
    if (1..=ACTOR_PATH_MAX).contains(&walked) {
        let step = |index: i16| {
            let index = index as usize * 2;
            Some((
                read_i16(actor + ACTOR_PATH_X_OFFSET + index)? as i32,
                read_i16(actor + ACTOR_PATH_Y_OFFSET + index)? as i32,
            ))
        };
        let (from, tile) = (step(walked - 1)?, step(walked)?);
        return Some(Place {
            tile,
            came: (0..4).find(|way| neighbour(from, *way) == tile),
        });
    }
    let size = read_i32(board + TILE_SIZE_OFFSET).filter(|size| *size > 0)? as f32;
    Some(Place {
        tile: (
            battle_world_to_tile(
                read_f32_scalar_at(actor + BATTLE_ACTOR_WORLD_X_OFFSET)?,
                size,
            ),
            battle_world_to_tile(
                read_f32_scalar_at(actor + BATTLE_ACTOR_WORLD_Y_OFFSET)?,
                size,
            ),
        ),
        came: read_i16(board + ARRIVED_FROM_OFFSET)
            .and_then(|way| usize::try_from(way).ok())
            .filter(|way| *way < 4),
    })
}

unsafe fn progress(base: usize, board: usize) -> Option<Progress> {
    let total = read_i16(board + STEPS_TOTAL_OFFSET)? as i32;
    Some(Progress {
        board,
        place: player_place(base, board)?,
        total,
        left: (total - read_i16(board + STEPS_USED_OFFSET)? as i32).max(0),
    })
}

unsafe fn read_board(base: usize, address: usize) -> Option<Board> {
    let progress = progress(base, address)?;
    Some(Board {
        base,
        address,
        spaces: Spaces::from_bytes(&read_memory_snapshot(
            address + SPACES_X_OFFSET,
            SPACES_LEN,
        )?)?,
        place: progress.place,
        left: progress.left,
    })
}

/// "Next: W." or, where the way splits, what each key leads to.
fn ways_text(
    ways: &[(String, Vec<String>)],
    // The landing spaces are news only once the slots stop or the way splits.
    with_landings: bool,
) -> String {
    let landings = |ends: &[String]| match ends {
        [] => "a dead end".to_string(),
        ends => ends.join(" or "),
    };
    match ways {
        [] => "No way on.".to_string(),
        [(key, _)] if !with_landings => format!("Next: {key}."),
        ways => ways
            .iter()
            .map(|(key, ends)| format!("{key} leads to {}.", landings(ends)))
            .collect::<Vec<_>>()
            .join(" "),
    }
}

impl Board {
    unsafe fn space_name(&self, tile: Tile) -> Option<String> {
        let kind = *self.spaces.0.get(&tile)? as usize;
        let id = *SPACE_NAME_IDS.get(kind)?;
        if kind == 0 {
            return Some("Empty space".to_string());
        }
        localized_ui_string_by_id(self.base, id)
            .map(|name| normalize_dialogue_message(&name))
            .filter(|name| !name.is_empty())
    }

    unsafe fn number_text(&self, id: u32, value: i32) -> Option<String> {
        let text = localized_ui_string_by_id(self.base, id)?;
        let text = normalize_dialogue_message(&text.replace("%d", &value.to_string()));
        Some(format!("{}.", text.trim_end_matches('.')))
    }

    unsafe fn goal_text(&self, tile: Tile) -> Option<String> {
        let index = battle_tile_cell_index(tile.0, tile.1)?;
        let away = read_i16(self.address + GOAL_DISTANCES_OFFSET + index * 2)?;
        (away > 0).then(|| self.number_text(GOAL_DISTANCE_TEXT_ID, away as i32))?
    }

    unsafe fn turns_text(&self) -> Option<String> {
        let turns = read_i16(self.address + TURNS_LEFT_OFFSET)?;
        (turns >= 0).then(|| self.number_text(TURNS_LEFT_TEXT_ID, turns as i32))?
    }

    unsafe fn ways(&self) -> Vec<(String, Vec<String>)> {
        let keys = step_keys(self.base);
        self.spaces
            .ways(self.place)
            .into_iter()
            .map(|way| {
                let (x, y) = neighbour(self.place.tile, way);
                let key = keys[way].map_or_else(|| format!("Tile {x}, {y}"), str::to_string);
                let mut ends = self
                    .spaces
                    .landings(self.place, way, self.left)
                    .into_iter()
                    .filter_map(|tile| self.space_name(tile))
                    .collect::<Vec<_>>();
                ends.sort();
                ends.dedup();
                (key, ends)
            })
            .collect()
    }

    fn steps_left_text(&self) -> String {
        let noun = if self.left == 1 { "step" } else { "steps" };
        format!("{} {noun} left.", self.left)
    }

    unsafe fn steps_text(&self) -> String {
        let mut parts = vec![self.steps_left_text(), ways_text(&self.ways(), true)];
        parts.extend(self.goal_text(self.place.tile));
        parts.extend(self.turns_text());
        parts.join(" ")
    }

    unsafe fn moved_text(&self) -> String {
        if self.left == 0 {
            return match self.space_name(self.place.tile) {
                Some(name) => format!("You are on {name}."),
                None => "You have stopped.".to_string(),
            };
        }
        let ways = self.ways();
        let mut parts = vec![self.steps_left_text(), ways_text(&ways, ways.len() > 1)];
        parts.extend(
            self.space_name(self.place.tile)
                .map(|name| format!("{name}.")),
        );
        parts.join(" ")
    }

    /// Everyone else on the board, nearest first.
    unsafe fn others(&self, from: Tile) -> Vec<(Tile, String)> {
        let player = read_i32(self.address + PLAYER_SLOT_OFFSET).unwrap_or(-1);
        let mut others = read_battle_unit_probes_uncached(self.base)
            .into_iter()
            .filter(|unit| unit.slot as i32 != player && unit.current_hp > 0 && unit.faction <= 1)
            .map(|unit| {
                let (name, _) = battle_unit_identity(self.address, &unit);
                (
                    (unit.tile_x, unit.tile_y),
                    format!(
                        "{} {name}, level {}",
                        battle_faction_label(unit.faction),
                        unit.level
                    ),
                )
            })
            .filter(|(tile, _)| self.spaces.0.contains_key(tile))
            .collect::<Vec<_>>();
        others.sort_by_key(|(tile, _)| (from.0 - tile.0).abs() + (from.1 - tile.1).abs());
        others
    }

    unsafe fn overview_text(&self) -> String {
        let mut parts = Vec::new();
        if self.left > 0 {
            parts.push(self.steps_left_text());
            parts.push(ways_text(&self.ways(), true));
        }
        let (x, y) = self.place.tile;
        let name = self.space_name((x, y));
        parts.push(match name {
            Some(name) => format!("You are on {name}, tile {x}, {y}."),
            None => format!("You are at tile {x}, {y}."),
        });
        parts.extend(self.goal_text((x, y)));
        parts.extend(self.turns_text());
        let ahead = self.spaces.steps_ahead(self.place);
        let mut kinds: HashMap<u8, (usize, Tile)> = HashMap::new();
        for (tile, steps) in &ahead {
            let Some(kind) = self.spaces.0.get(tile).filter(|kind| **kind != 0) else {
                continue;
            };
            let nearest = kinds.entry(*kind).or_insert((*steps, *tile));
            *nearest = (*nearest).min((*steps, *tile));
        }
        let mut kinds = kinds.into_values().collect::<Vec<_>>();
        kinds.sort_unstable();
        let kinds = kinds
            .into_iter()
            .take(LOOK_AHEAD_KINDS)
            .filter_map(|(steps, tile)| Some(format!("{} in {steps}", self.space_name(tile)?)))
            .collect::<Vec<_>>();
        if !kinds.is_empty() {
            parts.push(format!("Ahead, in steps: {}.", kinds.join(", ")));
        }
        for (tile, other) in self.others(self.place.tile) {
            parts.push(match ahead.get(&tile) {
                Some(steps) => format!("{other}, in {steps}."),
                None => format!("{other}, tile {}, {}.", tile.0, tile.1),
            });
        }
        parts.join(" ")
    }

    unsafe fn map_tile_text(&self, tile: Tile) -> String {
        let mut parts = vec![format!("Tile {}, {}.", tile.0, tile.1)];
        for (_, other) in self.others(tile).iter().filter(|(at, _)| *at == tile) {
            parts.push(format!("{other}."));
        }
        if self.place.tile == tile {
            parts.push("You are here.".to_string());
        }
        match self.space_name(tile) {
            Some(name) => {
                parts.push(format!("{name}."));
                if let Some(steps) = self.spaces.steps_ahead(self.place).get(&tile) {
                    let noun = if *steps == 1 { "step" } else { "steps" };
                    parts.push(format!("{steps} {noun} ahead."));
                }
                parts.extend(self.goal_text(tile));
            }
            None => parts.push("Off the path.".to_string()),
        }
        parts.join(" ")
    }
}

unsafe fn map_cursor_tile(base: usize, board: usize) -> Option<Tile> {
    let size = read_i32(board + TILE_SIZE_OFFSET).filter(|size| *size > 0)? as f32;
    Some((
        battle_world_to_tile(
            read_f32_scalar_at(base + BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET)?,
            size,
        ),
        battle_world_to_tile(
            read_f32_scalar_at(base + BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET)?,
            size,
        ),
    ))
}

fn say(frame: u64, reason: &str, message: &str, interrupt: bool) {
    let spoken = speak(message, interrupt);
    log_line(&format!(
        "chara_board frame={frame} reason={reason} speech={spoken} message={message:?}"
    ));
}

pub(crate) unsafe fn poll_chara_board(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    let (Ok(mut last), Ok(mut last_tile), Ok(mut settling)) =
        (LAST_PROGRESS.lock(), LAST_MAP_TILE.lock(), SETTLING.lock())
    else {
        return;
    };
    let Some((address, state)) = open_board(base) else {
        *last = None;
        *last_tile = None;
        *settling = None;
        return;
    };
    if chara_world_board_is_open(base) && function_key_pressed(VK_G) {
        match read_board(base, address) {
            Some(board) => say(frame, "overview", &board.overview_text(), true),
            None => log_line(&format!(
                "chara_board frame={frame} unreadable state={state}"
            )),
        }
        return;
    }
    if !frame.is_multiple_of(BOARD_POLL_INTERVAL_FRAMES) {
        return;
    }
    let previous_state = LAST_STATE.swap(state, Ordering::SeqCst);
    if previous_state != state {
        // Log only: which screens of the board follow each other.
        log_line(&format!(
            "chara_board frame={frame} state={previous_state}->{state}"
        ));
    }
    if state != STATE_MAP_VIEW {
        *last_tile = None;
    }
    match state {
        STATE_MAP_VIEW => {
            let tile = map_cursor_tile(base, address);
            if tile.is_none() || *last_tile == tile {
                return;
            }
            *last_tile = tile;
            if let (Some(tile), Some(board)) = (tile, read_board(base, address)) {
                say(frame, "map", &board.map_tile_text(tile), true);
            }
        }
        STATE_TURN_START => {
            *last = None;
            *settling = None;
        }
        STATE_COMMANDS => {}
        _ => {
            let Some(current) = progress(base, address) else {
                return;
            };
            if current.total == 0 && state == STATE_SLOTS {
                *last = None;
                return;
            }
            let choosing = state == STATE_SLOTS || state == STATE_NEXT_STEP;
            // Elsewhere the game is moving the player or playing an event.
            if !choosing {
                match *settling {
                    Some((place, since)) if place == current => {
                        if frame.saturating_sub(since) < SETTLED_FRAMES {
                            return;
                        }
                    }
                    _ => {
                        *settling = Some((current, frame));
                        return;
                    }
                }
            }
            let resumed = state == STATE_NEXT_STEP && previous_state == STATE_COMMANDS;
            let news = board_news(last.as_ref(), &current)
                .or((resumed && current.left > 0).then_some(BoardNews::Moved))
                .filter(|news| choosing || *news == BoardNews::Moved);
            *last = Some(current);
            let Some(news) = news else {
                return;
            };
            if let Some(board) = read_board(base, address) {
                match news {
                    BoardNews::Steps => say(frame, "steps", &board.steps_text(), true),
                    BoardNews::Moved => say(frame, "moved", &board.moved_text(), choosing),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A path east along y = 0 that splits at 2, 0; the goal is at 4, 0.
    fn spaces() -> Spaces {
        Spaces(HashMap::from([
            ((0, 0), 0),
            ((1, 0), 12),
            ((2, 0), 0),
            ((3, 0), 9),
            ((4, 0), GOAL_KIND),
            ((2, 1), 13),
            ((2, 2), 22),
        ]))
    }

    fn at(tile: Tile, came: Option<usize>) -> Place {
        Place { tile, came }
    }

    #[test]
    fn a_walk_ends_after_its_steps_or_at_the_goal() {
        let spaces = spaces();
        let start = at((1, 0), Some(3));
        assert_eq!(spaces.ways(start), [3]);
        assert_eq!(spaces.landings(start, 3, 1), [(2, 0)]);
        assert_eq!(spaces.landings(start, 3, 2), [(2, 1), (3, 0)]);
        assert_eq!(spaces.landings(start, 3, 3), [(2, 2), (4, 0)]);
        // The other branch is a dead end by then.
        assert_eq!(spaces.landings(start, 3, 6), [(4, 0)]);
    }

    #[test]
    fn turning_straight_back_is_not_a_way() {
        let spaces = spaces();
        assert_eq!(spaces.ways(at((2, 0), Some(3))), [2, 3]);
        assert_eq!(spaces.ways(at((2, 0), Some(0))), [1, 3]);
        assert_eq!(spaces.ways(at((2, 0), None)), [1, 2, 3]);
        assert!(spaces.ways(at((2, 2), Some(2))).is_empty());
        let ahead = spaces.steps_ahead(at((1, 0), Some(3)));
        assert_eq!(ahead.get(&(4, 0)), Some(&3));
        assert_eq!(ahead.get(&(0, 0)), None);
    }

    #[test]
    fn spaces_are_read_from_their_columns() {
        let mut bytes = vec![0u8; SPACES_LEN];
        bytes[0..2].copy_from_slice(&[5, 6]);
        bytes[SPACE_COLUMN_LEN..][..2].copy_from_slice(&[7, 7]);
        bytes[2 * SPACE_COLUMN_LEN..][..2].copy_from_slice(&[1, 2]);
        assert!(Spaces::from_bytes(&bytes).is_none());
        bytes[4 * SPACE_COLUMN_LEN] = 2;
        let spaces = Spaces::from_bytes(&bytes).unwrap();
        assert_eq!(spaces.0, HashMap::from([((5, 7), 1), ((6, 7), 2)]));
        assert!(Spaces::from_bytes(&bytes[1..]).is_none());
    }

    #[test]
    fn keys_turn_with_the_camera() {
        assert_eq!(turned_way(3, 0.0), Some(3));
        assert_eq!(turned_way(3, 45f32.to_radians()), Some(3));
        assert_eq!(turned_way(3, 135f32.to_radians()), Some(0));
        assert_eq!(turned_way(0, -45f32.to_radians()), Some(3));
        assert_eq!(turned_way(0, f32::NAN), None);
    }

    #[test]
    fn only_changes_are_news() {
        let progress = |tile, left| Progress {
            board: 1,
            place: at(tile, None),
            total: 5,
            left,
        };
        let start = progress((1, 0), 5);
        assert_eq!(board_news(None, &start), Some(BoardNews::Steps));
        assert_eq!(board_news(None, &progress((1, 0), 0)), None);
        assert_eq!(board_news(Some(&start), &start), None);
        assert_eq!(
            board_news(Some(&start), &progress((2, 0), 4)),
            Some(BoardNews::Moved)
        );
        assert_eq!(
            board_news(Some(&start), &progress((1, 0), 7)),
            Some(BoardNews::Steps)
        );
    }

    #[test]
    fn a_split_says_what_each_key_leads_to() {
        let one = [("W".to_string(), vec!["HP Heal".to_string()])];
        assert_eq!(ways_text(&one, false), "Next: W.");
        assert_eq!(ways_text(&one, true), "W leads to HP Heal.");
        let two = [
            one[0].clone(),
            (
                "D".to_string(),
                vec!["Goal".to_string(), "Mana".to_string()],
            ),
            ("S".to_string(), Vec::new()),
        ];
        assert_eq!(
            ways_text(&two, true),
            "W leads to HP Heal. D leads to Goal or Mana. S leads to a dead end."
        );
        assert_eq!(ways_text(&[], true), "No way on.");
    }
}
