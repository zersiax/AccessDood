//! Walking in the hub: spoken routes, and narration of what the player passes.

use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub(crate) const HUB_FREE_WALK_OFFSET: usize = 0x6A_9D10;
const HUB_FREE_WALK_PATCH_LEN: usize = 17;
pub(crate) const HUB_TOUCH_OFFSET: usize = 0x6A_8AB0;
const HUB_TOUCH_PATCH_LEN: usize = 17;
const TOUCH_REACH: f32 = 5.0;
const TOUCH_HEIGHT: f32 = 15.0;
const CONTROLLER_PLAYER_OFFSET: usize = 0xA0;
const CONTROLLER_TOUCHED_SLOT_OFFSET: usize = 0xB0;
const ACTOR_HEIGHT_OFFSET: usize = 0x70;
const ACTOR_RADIUS_OFFSET: usize = 0x74;
/// Objects, without the treasure chests before them.
const SCENERY_CHARACTER_IDS: std::ops::Range<i32> = 5010..6000;
const MAP_CORNER_HEIGHTS_OFFSET: usize = 0x04BE_1790;
pub(crate) const CAMERA_TURN_OFFSET: usize = 0x06A0_CF6C;

const VK_G: i32 = 0x47;
const VK_H: i32 = 0x48;
const SIDE: i32 = BATTLE_GRID_SIDE as i32;
const TILE: f32 = 12.0;
const STEP_LIMIT: f32 = 7.0;
const JUMP_LIMIT: f32 = 22.0;
/// A rise across one tile that the same rule would refuse on a slope.
const SLOPE_LIMIT: f32 = 26.0;

const HEARTBEAT_FRAMES: u64 = 3;
const CANCEL_AFTER_FRAMES: u64 = 30;
const PLAN_INTERVAL_FRAMES: u64 = 8;
const COMMAND_GAP_FRAMES: u64 = 20;
const REMIND_FRAMES: u64 = 300;
/// How far ahead turns are called, to allow for speech and reaction time.
const LEAD_FRAMES: f32 = 10.0;
/// Two-key directions are pressed and released a few frames apart.
const KEY_SETTLE_FRAMES: u64 = 4;
/// Standing still this long says once what to do from here. Taps are shorter.
const STOPPED_FRAMES: u64 = 20;
/// After a turn is called early, the old keys may stay down this long.
const TURN_GRACE_FRAMES: u64 = 25;
/// Legs up to this length are too short to call their turn while walking, so
/// the next one is announced together with them.
const SHORT_LEG: usize = 3;
/// A jump keeps the player in the air for about this long.
const JUMP_AIR_FRAMES: u64 = 30;
/// A jump call is not cut off by a new direction for this long.
const JUMP_CALL_FRAMES: u64 = 45;
const STALL_FRAMES: u64 = 30;
const NO_PROGRESS_FRAMES: u64 = 240;
const WALL_FRAMES: u64 = 10;
const NEAR_DISTANCE: f32 = 18.0;
const FOLLOW_DISTANCE: f32 = 20.0;
const FOLLOW_TRAVEL: f32 = 60.0;
const NEARBY_COUNT: usize = 5;
const JUMP_REPEAT_FRAMES: u64 = 90;
const JUMP_ATTEMPTS: u32 = 3;

pub(crate) const KEY_BINDINGS_PTR_OFFSET: usize = 0xBD_7B30;
const JUMP_BINDING_OFFSET: usize = 0x50 + 34 * 8;

const NEWS_TICKER_PTR_OFFSET: usize = 0xBE_4168;
const NEWS_TICKER_RECORD: usize = 0x4E0;
const NEWS_TICKER_SCROLL: usize = 0x4D8;
const NEWS_TABLE_PTR_OFFSET: usize = 0xA0_3BE0;
const NEWS_TABLE_COUNT_OFFSET: usize = 0xA0_3BE8;
const NEWS_STRIDE: usize = 0x7F4;
const NEWS_TEXT: usize = 0x0E;
const NEWS_TEXT_STRIDE: usize = 0x194;
const NEWS_IDLE_FRAMES: u64 = 90;
const NEWS_QUIET_FRAMES: u64 = 180;

type Tile = (i32, i32);
type Direction = (i32, i32);
type FreeWalkFn = unsafe extern "system" fn(usize, usize, usize, usize) -> usize;

const DIRECTIONS: [Direction; 8] = [
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, 1),
];
/// Keys for `DIRECTIONS` with the hub's usual camera.
const KEY_NAMES: [&str; 8] = [
    "W", "W and D", "D", "S and D", "S", "A and S", "A", "W and A",
];

type TouchFn = unsafe extern "system" fn(usize, usize, usize, usize) -> usize;

static TOUCH_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static CHOSEN_CHEST: AtomicUsize = AtomicUsize::new(usize::MAX);
static CHEST_PREFERRED: AtomicBool = AtomicBool::new(false);
static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static CONTROLLER: AtomicUsize = AtomicUsize::new(0);
static LAST_FREE_WALK_FRAME: AtomicU64 = AtomicU64::new(0);
static STATE: OnceLock<Mutex<HubWalk>> = OnceLock::new();

// ---- Map and route planning -------------------------------------------------

struct HubMap {
    /// Bit `i` is set when the player can step towards `DIRECTIONS[i]`.
    exits: Vec<u8>,
    /// The subset of `exits` that needs a jump.
    jumps: Vec<u8>,
    beside_wall: Vec<bool>,
}

fn tile_index(tile: Tile) -> usize {
    (tile.0 * SIDE + tile.1) as usize
}

impl HubMap {
    fn new(width: i32, height: i32, mask: &[u8], corners: Option<&[[f32; 4]]>) -> Self {
        let open = |tile: Tile| {
            tile.0 >= 0
                && tile.1 >= 0
                && tile.0 < width.min(SIDE)
                && tile.1 < height.min(SIDE)
                && mask[tile_index(tile)] != 1
                && corners.is_none_or(|all| all[tile_index(tile)] != [0.0; 4])
        };
        let edge = |tile: Tile, (dx, dy): Direction| {
            corners.map_or(0.0, |all| {
                let c = all[tile_index(tile)];
                match (dx, dy) {
                    (1, 0) => (c[2] + c[3]) / 2.0,
                    (-1, 0) => (c[0] + c[1]) / 2.0,
                    (0, 1) => (c[1] + c[3]) / 2.0,
                    _ => (c[0] + c[2]) / 2.0,
                }
            })
        };
        let straight = |from: Tile, (dx, dy): Direction| {
            let to = (from.0 + dx, from.1 + dy);
            if !open(to) {
                return None;
            }
            let ledge = edge(from, (dx, dy)) - edge(to, (-dx, -dy));
            let slope = edge(to, (-dx, -dy)) - edge(to, (dx, dy));
            (ledge <= JUMP_LIMIT && slope <= SLOPE_LIMIT).then_some(ledge > STEP_LIMIT)
        };
        let mut exits = vec![0u8; (SIDE * SIDE) as usize];
        let mut jumps = exits.clone();
        let mut beside_wall = vec![false; exits.len()];
        for x in 0..width.min(SIDE) {
            for y in 0..height.min(SIDE) {
                let tile = (x, y);
                for (bit, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
                    let free = if dx == 0 || dy == 0 {
                        straight(tile, (dx, dy))
                    } else {
                        // Both ways round the corner must be open.
                        [
                            straight(tile, (dx, 0)),
                            straight((x + dx, y), (0, dy)),
                            straight(tile, (0, dy)),
                            straight((x, y + dy), (dx, 0)),
                        ]
                        .into_iter()
                        .try_fold(false, |jump, side| Some(jump | side?))
                    };
                    if let Some(jump) = free {
                        exits[tile_index(tile)] |= 1 << bit;
                        jumps[tile_index(tile)] |= u8::from(jump) << bit;
                    }
                }
                beside_wall[tile_index(tile)] = exits[tile_index(tile)] != u8::MAX;
            }
        }
        Self {
            exits,
            jumps,
            beside_wall,
        }
    }

    fn needs_jump(&self, tile: Tile, direction: usize) -> bool {
        (0..SIDE).contains(&tile.0)
            && (0..SIDE).contains(&tile.1)
            && self.jumps[tile_index(tile)] & (1 << direction) != 0
    }

    /// Tile the player will have reached after `LEAD_FRAMES`, stopping early at
    /// anything they cannot walk through.
    fn look_ahead(&self, player: (f32, f32), velocity: (f32, f32)) -> Tile {
        let mut tile = world_tile(player);
        let Some(direction) = direction_towards(velocity.0, velocity.1) else {
            return tile;
        };
        let distance = velocity.0.abs().max(velocity.1.abs()) * LEAD_FRAMES;
        let (dx, dy) = DIRECTIONS[direction];
        for _ in 0..(distance / TILE).round() as usize {
            if !(0..SIDE).contains(&tile.0)
                || !(0..SIDE).contains(&tile.1)
                || self.exits[tile_index(tile)] & (1 << direction) == 0
                || self.needs_jump(tile, direction)
            {
                break;
            }
            tile = (tile.0 + dx, tile.1 + dy);
        }
        tile
    }

    /// Cheapest route from `start` to a tile touching `target`, preferring few
    /// turns and some distance from walls. `heading` is the direction already
    /// being walked.
    fn route(
        &self,
        start: Tile,
        target: Tile,
        heading: Option<usize>,
        blocked: &HashSet<Tile>,
    ) -> Option<Route> {
        const NO_HEADING: usize = 8;
        const TURN_COST: u32 = 45;
        // Landing in the wrong place costs far more than walking round, so a
        // jump has to save about twenty steps.
        const JUMP_COST: u32 = 240;
        let inside = |t: Tile| t.0 >= 0 && t.1 >= 0 && t.0 < SIDE && t.1 < SIDE;
        if !inside(start) || !inside(target) {
            return None;
        }
        let arrived = |t: Tile| (t.0 - target.0).abs() <= 1 && (t.1 - target.1).abs() <= 1;
        let state = |t: Tile, d: usize| tile_index(t) * 9 + d;
        let mut best = vec![u32::MAX; (SIDE * SIDE * 9) as usize];
        let mut parent = vec![u32::MAX; best.len()];
        let mut queue = BinaryHeap::new();
        let first = state(start, heading.unwrap_or(NO_HEADING));
        best[first] = 0;
        queue.push(Reverse((0u32, first)));
        while let Some(Reverse((cost, current))) = queue.pop() {
            if cost > best[current] {
                continue;
            }
            let direction = current % 9;
            let tile = ((current / 9) as i32 / SIDE, (current / 9) as i32 % SIDE);
            if arrived(tile) {
                let mut steps = Vec::new();
                let mut cursor = current;
                while cursor != first {
                    steps.push(cursor % 9);
                    cursor = parent[cursor] as usize;
                }
                steps.reverse();
                return Some(Route { steps });
            }
            for (next_direction, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
                if self.exits[tile_index(tile)] & (1 << next_direction) == 0 {
                    continue;
                }
                let next = (tile.0 + dx, tile.1 + dy);
                if !inside(next) || (blocked.contains(&next) && !arrived(next)) {
                    continue;
                }
                let turning = direction != NO_HEADING && direction != next_direction;
                let next_cost = cost
                    + if dx != 0 && dy != 0 { 14 } else { 12 }
                    + if turning { TURN_COST } else { 0 }
                    + if self.needs_jump(tile, next_direction) {
                        JUMP_COST
                    } else {
                        0
                    }
                    + if self.beside_wall[tile_index(next)] {
                        5
                    } else {
                        0
                    };
                let next_state = state(next, next_direction);
                if next_cost < best[next_state] {
                    best[next_state] = next_cost;
                    parent[next_state] = current as u32;
                    queue.push(Reverse((next_cost, next_state)));
                }
            }
        }
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Route {
    /// Index into `DIRECTIONS` for each step.
    steps: Vec<usize>,
}

impl Route {
    /// Direction and length of each straight part.
    fn legs(&self) -> Vec<(usize, usize)> {
        let mut legs: Vec<(usize, usize)> = Vec::new();
        for &step in &self.steps {
            match legs.last_mut() {
                Some((direction, count)) if *direction == step => *count += 1,
                _ => legs.push((step, 1)),
            }
        }
        legs
    }
}

fn advance(tile: Tile, direction: usize, steps: usize) -> Tile {
    let (dx, dy) = DIRECTIONS[direction];
    (tile.0 + dx * steps as i32, tile.1 + dy * steps as i32)
}

/// "A, 8 steps, jump after 2".
fn leg_text(map: &HubMap, start: Tile, leg: (usize, usize), rotation: usize) -> String {
    let (direction, count) = leg;
    let jump = (0..count)
        .filter(|step| map.needs_jump(advance(start, direction, *step), direction))
        .enumerate()
        .map(|(index, step)| match (index, step) {
            (0, 0) => ", jump first".to_string(),
            (0, _) => format!(", jump after {step}"),
            _ => format!(" and after {step}"),
        })
        .collect::<String>();
    format!(
        "{}, {}{jump}",
        key_name(direction, rotation),
        steps_text(count)
    )
}

/// The leg to walk now and, when it is short, the one after it.
fn legs_text(map: &HubMap, start: Tile, legs: &[(usize, usize)], rotation: usize) -> String {
    let Some(&first) = legs.first() else {
        return String::new();
    };
    let mut text = leg_text(map, start, first, rotation);
    if let (true, Some(&next)) = (first.1 <= SHORT_LEG, legs.get(1)) {
        let corner = advance(start, first.0, first.1);
        text += &format!(", then {}", leg_text(map, corner, next, rotation));
    }
    text
}

fn direction_towards(dx: f32, dy: f32) -> Option<usize> {
    if dx.hypot(dy) < 0.01 {
        return None;
    }
    let sector = (dy.atan2(dx) / std::f32::consts::FRAC_PI_4).round() as i32;
    let direction = match sector.rem_euclid(8) {
        0 => (1, 0),
        1 => (1, 1),
        2 => (0, 1),
        3 => (-1, 1),
        4 => (-1, 0),
        5 => (-1, -1),
        6 => (0, -1),
        _ => (1, -1),
    };
    DIRECTIONS.iter().position(|value| *value == direction)
}

/// Keys that move towards a direction when the camera is turned `rotation`
/// eighths of a turn from usual.
fn key_name(direction: usize, rotation: usize) -> &'static str {
    KEY_NAMES[(direction + 8 - rotation) % 8]
}

/// Eighths of a turn from the usual camera, from the camera's angle in radians.
fn camera_rotation(angle: f32) -> Option<usize> {
    if !angle.is_finite() || angle.abs() > 1000.0 {
        return None;
    }
    let eighths = (-angle / std::f32::consts::FRAC_PI_4).round() as i32 - 1;
    Some(eighths.rem_euclid(8) as usize)
}

/// Direction the held movement keys push towards.
fn held_direction(keys: [bool; 4], rotation: usize) -> Option<usize> {
    let [w, a, s, d] = keys.map(i32::from);
    let push = ((w + d - a - s).signum(), (w + a - s - d).signum());
    DIRECTIONS
        .iter()
        .position(|value| *value == push)
        .map(|index| (index + rotation) % 8)
}

fn steps_text(count: usize) -> String {
    format!("{} step{}", count, if count == 1 { "" } else { "s" })
}

// ---- Live state -------------------------------------------------------------

#[derive(Clone)]
struct Neighbour {
    slot: usize,
    name: Option<String>,
    /// A spot to look at, which does not stand in the way.
    passable: bool,
    world: (f32, f32),
    radius: f32,
}

impl Neighbour {
    fn gap(&self, player: (f32, f32)) -> f32 {
        (self.world.0 - player.0).hypot(self.world.1 - player.1) - self.radius
    }

    fn tile(&self) -> Tile {
        world_tile(self.world)
    }
}

fn world_tile(world: (f32, f32)) -> Tile {
    (
        (world.0 / TILE).floor() as i32,
        (world.1 / TILE).floor() as i32,
    )
}

struct Guidance {
    target: HubInteractableActor,
    name: String,
    map: HubMap,
    blocked: HashSet<Tile>,
    command: Option<usize>,
    /// Where the current leg ends.
    corner: Option<Tile>,
    command_frame: u64,
    /// The command was called before its corner was reached.
    early: bool,
    /// The current leg was announced together with the one after it.
    short: bool,
    /// Direction announced as coming after the current command.
    then: Option<usize>,
    /// Where the player stood when told what to do from a standstill. Nothing
    /// new is said until they move.
    rest: Option<(f32, f32)>,
    /// "Stop" was said; checking that the player ended up in reach.
    arrived: bool,
    reminded: bool,
    last_plan_frame: u64,
    best_steps: usize,
    progress_frame: u64,
    stalls: u32,
    /// Ledge being jumped, when it was last called and how often.
    jump: Option<(Tile, u64, u32)>,
    /// The camera turned, so the keys last called are wrong now.
    camera_turned: bool,
}

/// What one guidance update wants to say.
#[derive(Default)]
struct Advice {
    finished: bool,
    speech: Option<(&'static str, String)>,
    note: Option<String>,
}

impl Advice {
    fn say(event: &'static str, message: String) -> Self {
        Self {
            speech: Some((event, message)),
            ..Self::default()
        }
    }

    fn finish(event: &'static str, message: String) -> Self {
        Self {
            finished: true,
            ..Self::say(event, message)
        }
    }
}

#[derive(Default)]
struct HubWalk {
    guidance: Option<Guidance>,
    narration_off: bool,
    key_down: [bool; 2],
    was_walking: bool,
    history: VecDeque<(f32, f32)>,
    travel: f32,
    last_move_frame: u64,
    held: Option<usize>,
    held_since: u64,
    wall_spoken: bool,
    close_since: HashMap<usize, f32>,
    followers: HashSet<usize>,
    near_slot: Option<usize>,
    touched_slot: Option<usize>,
    /// How far the camera is turned from usual, in eighths of a turn.
    rotation: usize,
    rotation_votes: (usize, u32),
    camera_angle: Option<f32>,
    last_news: usize,
    /// A headline is the latest speech, so anything nearby may cut it off.
    reading_news: bool,
}

impl HubWalk {
    fn velocity(&self) -> (f32, f32) {
        match (self.history.front(), self.history.back()) {
            (Some(first), Some(last)) if self.history.len() > 1 => {
                let frames = (self.history.len() - 1) as f32;
                ((last.0 - first.0) / frames, (last.1 - first.1) / frames)
            }
            _ => (0.0, 0.0),
        }
    }

    fn record(&mut self, frame: u64, player: (f32, f32), held: Option<usize>) {
        if let Some(last) = self.history.back() {
            let moved = (player.0 - last.0).hypot(player.1 - last.1);
            if moved > TILE * 2.0 {
                // Moved by the game, not by walking.
                self.history.clear();
            } else if moved > 0.02 {
                self.travel += moved;
                self.last_move_frame = frame;
            }
        }
        self.history.push_back(player);
        if self.history.len() > 8 {
            self.history.pop_front();
        }
        if held != self.held {
            self.held = held;
            self.held_since = frame;
            self.wall_spoken = false;
        }
    }

    /// Takes over the camera's direction once it has stopped turning. Returns
    /// whether the keys now lead somewhere else.
    fn follow_camera(&mut self, angle: f32) -> bool {
        let steady = self
            .camera_angle
            .replace(angle)
            .is_some_and(|last| (last - angle).abs() < 0.005);
        match camera_rotation(angle) {
            Some(rotation) if steady && rotation != self.rotation => {
                self.rotation = rotation;
                true
            }
            _ => false,
        }
    }

    /// Notices a turned camera from which way the player actually moves. Only
    /// needed when the camera itself cannot be read.
    fn learn_rotation(&mut self, single_key: bool) -> bool {
        let (Some(held), true) = (self.held, single_key) else {
            self.rotation_votes = (0, 0);
            return false;
        };
        let (vx, vy) = self.velocity();
        // Sliding along a wall moves on one axis only and proves nothing.
        if vx.abs() < 0.3 || vy.abs() < 0.3 || (vx.abs() - vy.abs()).abs() > 0.2 {
            return false;
        }
        let Some(actual) = direction_towards(vx, vy) else {
            return false;
        };
        let turn = (actual + 8 - held) % 8;
        if turn == 0 {
            self.rotation_votes = (0, 0);
            return false;
        }
        self.rotation_votes = if self.rotation_votes.0 == turn {
            (turn, self.rotation_votes.1 + 1)
        } else {
            (turn, 1)
        };
        if self.rotation_votes.1 < 20 {
            return false;
        }
        self.rotation = (self.rotation + turn) % 8;
        self.rotation_votes = (0, 0);
        true
    }

    /// Party members trail the player and must not be announced or avoided.
    fn track_followers(&mut self, player: (f32, f32), actors: &[Neighbour]) {
        for actor in actors {
            let distance = (actor.world.0 - player.0).hypot(actor.world.1 - player.1);
            if distance <= FOLLOW_DISTANCE {
                let since = *self.close_since.entry(actor.slot).or_insert(self.travel);
                if self.travel - since >= FOLLOW_TRAVEL {
                    self.followers.insert(actor.slot);
                }
            } else {
                self.close_since.remove(&actor.slot);
                if distance > FOLLOW_DISTANCE * 3.0 {
                    self.followers.remove(&actor.slot);
                }
            }
        }
    }
}

fn state() -> &'static Mutex<HubWalk> {
    STATE.get_or_init(|| Mutex::new(HubWalk::default()))
}

unsafe fn player_position(controller: usize) -> Option<(f32, f32)> {
    let player = read_usize(controller.checked_add(CONTROLLER_PLAYER_OFFSET)?)?;
    if player < 0x10000 {
        return None;
    }
    let world = read_f32_triple_at(player.checked_add(BATTLE_ACTOR_WORLD_X_OFFSET)?)?;
    (world[0].is_finite() && world[2].is_finite()).then_some((world[0], world[2]))
}

unsafe fn read_neighbours(module: usize) -> Vec<Neighbour> {
    let pool = module + HUB_ACTOR_POOL_OFFSET;
    let Some(bytes) = read_memory_snapshot(pool, HUB_ACTOR_POOL_COUNT * HUB_ACTOR_STRIDE) else {
        return Vec::new();
    };
    let float = |record: &[u8], offset: usize| {
        f32::from_le_bytes([
            record[offset],
            record[offset + 1],
            record[offset + 2],
            record[offset + 3],
        ])
    };
    bytes
        .chunks_exact(HUB_ACTOR_STRIDE)
        .enumerate()
        .filter(|(_, record)| record[HUB_ACTOR_ACTIVE_OFFSET] != 0)
        .map(|(slot, record)| {
            let address = pool + slot * HUB_ACTOR_STRIDE;
            Neighbour {
                slot,
                name: actor_name(address),
                passable: read_i32(address + HUB_ACTOR_EVENT_ID_OFFSET)
                    .is_some_and(|event| hub_object_name(event).is_some()),
                world: (
                    float(record, BATTLE_ACTOR_WORLD_X_OFFSET),
                    float(record, BATTLE_ACTOR_WORLD_Y_OFFSET),
                ),
                radius: float(record, ACTOR_RADIUS_OFFSET).trunc() + 3.0,
            }
        })
        .collect()
}

/// Names what the mod knows from the hub's destination list, and everyone the
/// player can talk to between the floors of the Item World.
unsafe fn actor_name(actor: usize) -> Option<String> {
    let event = read_i32(actor + HUB_ACTOR_EVENT_ID_OFFSET)?;
    let character = hub_actor_character_id(actor)?;
    if is_treasure_chest(event, character) {
        return Some("Treasure chest".to_string());
    }
    if event > 0 && in_item_world_rest_area(module_base().ok()?) {
        return rest_area_person_name(actor);
    }
    if let Some(name) = hub_object_name(event) {
        return Some(name.to_string());
    }
    let destination = matching_town_destination(event, character)?.1;
    Some(hub_destination_accessible_name(destination).to_string())
}

unsafe fn read_map(module: usize) -> Option<(HubMap, HubMap)> {
    let mask = strategy_assembly_room_collision_map(module)?;
    let cells = BATTLE_GRID_SIDE * BATTLE_GRID_SIDE;
    let bytes = read_memory_snapshot(module + MAP_CORNER_HEIGHTS_OFFSET, cells * 16)?;
    let mut corners = bytes
        .chunks_exact(16)
        .map(|tile| {
            std::array::from_fn(|i| {
                f32::from_le_bytes([
                    tile[i * 4],
                    tile[i * 4 + 1],
                    tile[i * 4 + 2],
                    tile[i * 4 + 3],
                ])
            })
        })
        .collect::<Vec<[f32; 4]>>();
    let (width, height) = (mask.width as i32, mask.height as i32);
    if in_item_world_rest_area(module) {
        raise_ground(&mut corners, &rest_area_scenery(module));
    }
    Some((
        HubMap::new(width, height, &mask.cells, Some(&corners)),
        HubMap::new(width, height, &mask.cells, None),
    ))
}

/// Objects that are stood on are part of the ground. Up is negative.
fn raise_ground(corners: &mut [[f32; 4]], tops: &[(Tile, f32)]) {
    for (tile, top) in tops {
        if (0..SIDE).contains(&tile.0) && (0..SIDE).contains(&tile.1) {
            for corner in &mut corners[tile_index(*tile)] {
                *corner = corner.min(*top);
            }
        }
    }
}

/// The crates, mushrooms and trees that rooms between floors are built from,
/// with the height of their top.
unsafe fn rest_area_scenery(module: usize) -> Vec<(Tile, f32)> {
    (0..HUB_ACTOR_POOL_COUNT)
        .filter_map(|slot| {
            let actor = module + HUB_ACTOR_POOL_OFFSET + slot * HUB_ACTOR_STRIDE;
            let scenery = read_u8(actor + HUB_ACTOR_ACTIVE_OFFSET)? != 0
                && read_i32(actor + HUB_ACTOR_EVENT_ID_OFFSET)? == 0
                && SCENERY_CHARACTER_IDS.contains(&hub_actor_character_id(actor)?);
            if !scenery {
                return None;
            }
            let [x, bottom, y] = read_f32_triple_at(actor + BATTLE_ACTOR_WORLD_X_OFFSET)?;
            let top = bottom - read_f32_scalar_at(actor + ACTOR_HEIGHT_OFFSET)?;
            top.is_finite().then(|| (world_tile((x, y)), top))
        })
        .collect()
}

fn obstacles(actors: &[Neighbour], walk: &HubWalk, target_slot: usize) -> HashSet<Tile> {
    actors
        .iter()
        .filter(|actor| {
            actor.slot != target_slot
                && actor.name.is_some()
                && !actor.passable
                && !walk.followers.contains(&actor.slot)
        })
        .map(Neighbour::tile)
        .collect()
}

pub(crate) fn key_code_name(code: usize) -> Option<&'static str> {
    const LETTERS: [(usize, [&str; 10]); 3] = [
        (16, ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"]),
        (30, ["A", "S", "D", "F", "G", "H", "J", "K", "L", ""]),
        (44, ["Z", "X", "C", "V", "B", "N", "M", "", "", ""]),
    ];
    match code {
        28 => return Some("Enter"),
        29 => return Some("Left Control"),
        42 => return Some("Left Shift"),
        54 => return Some("Right Shift"),
        56 => return Some("Left Alt"),
        57 => return Some("Space"),
        _ => {}
    }
    LETTERS
        .iter()
        .find_map(|(first, names)| names.get(code.checked_sub(*first)?))
        .copied()
        .filter(|name| !name.is_empty())
}

/// "Jump, Space." using the player's own binding when it has a known name.
unsafe fn jump_instruction() -> String {
    let key = module_base()
        .ok()
        .and_then(|base| read_usize(base + KEY_BINDINGS_PTR_OFFSET))
        .and_then(|bindings| read_usize(bindings.checked_add(JUMP_BINDING_OFFSET)?))
        .and_then(key_code_name);
    match key {
        Some(key) => format!("Jump, {key}."),
        None => "Jump.".to_string(),
    }
}

unsafe fn current_headline(module: usize) -> Option<(usize, String)> {
    let ticker = read_usize(module + NEWS_TICKER_PTR_OFFSET)?;
    if ticker < 0x10000 || read_i32(ticker.checked_add(NEWS_TICKER_SCROLL)?)? <= 0 {
        return None;
    }
    let record = read_usize(ticker.checked_add(NEWS_TICKER_RECORD)?)?;
    let table = read_usize(module + NEWS_TABLE_PTR_OFFSET)?;
    let count = read_i16(module + NEWS_TABLE_COUNT_OFFSET)? as u16 as usize;
    let offset = record.checked_sub(table)?;
    if table < 0x10000 || offset % NEWS_STRIDE != 0 || offset / NEWS_STRIDE >= count {
        return None;
    }
    battle_language_candidates(battle_selected_language(module))
        .into_iter()
        .filter(|language| *language < 5)
        .find_map(|language| {
            let text = record + NEWS_TEXT + language * NEWS_TEXT_STRIDE;
            normalize_record_panel_text(&read_utf8_c_string(text, NEWS_TEXT_STRIDE)?)
        })
        .map(|text| (record, text))
}

/// Reads each new headline once, while the player stands still and nothing
/// else has spoken for a while.
unsafe fn read_news(walk: &mut HubWalk, frame: u64, module: usize) {
    let quiet = |since: u64, frames: u64| frame.saturating_sub(since) >= frames;
    if walk.narration_off
        || walk.guidance.is_some()
        || walk.held.is_some()
        || !quiet(walk.last_move_frame, NEWS_IDLE_FRAMES)
        || !quiet(
            ACCESSIBILITY_LAST_SPEECH_FRAME.load(Ordering::SeqCst),
            NEWS_QUIET_FRAMES,
        )
    {
        return;
    }
    if let Some((record, text)) = current_headline(module) {
        if walk.last_news != record {
            walk.last_news = record;
            walk.reading_news = true;
            say(frame, "news", &format!("News: {text}"), false);
        }
    }
}

fn say(frame: u64, event: &str, message: &str, interrupt: bool) {
    let spoken = speak(message, interrupt);
    log_line(&format!(
        "hub_walk frame={frame} event={event} speech={spoken} message={message:?}"
    ));
}

unsafe fn start_guidance(walk: &mut HubWalk, frame: u64, module: usize, player: (f32, f32)) {
    let selected = HUB_INTERACTABLE_SELECTED.load(Ordering::SeqCst);
    let target = hub_interactable_actors()
        .lock()
        .ok()
        .and_then(|actors| actors.get(selected).cloned());
    let Some(target) = target else {
        say(
            frame,
            "no_target",
            "Press F11 to choose a destination first.",
            true,
        );
        return;
    };
    let actors = read_neighbours(module);
    let destination = actors
        .iter()
        .find(|actor| actor.slot == target.slot && target_is_current(&target));
    let Some(destination) = destination else {
        say(
            frame,
            "stale_target",
            "That destination has changed. Press F11 to choose again.",
            true,
        );
        return;
    };
    let name = destination
        .name
        .clone()
        .unwrap_or_else(|| target.accessible_name().to_string());
    let Some((with_heights, walls_only)) = read_map(module) else {
        say(frame, "no_map", "The map is not available here.", true);
        return;
    };
    let blocked = obstacles(&actors, walk, target.slot);
    let start = world_tile(player);
    let route = with_heights.route(start, destination.tile(), None, &blocked);
    let used_heights = route.is_some();
    let map = if used_heights {
        with_heights
    } else {
        walls_only
    };
    let Some(route) = route.or_else(|| map.route(start, destination.tile(), None, &blocked)) else {
        say(frame, "no_route", &format!("No route to {name}."), true);
        return;
    };
    log_line(&format!(
        "hub_walk frame={frame} event=route rotation={} start={start:?} target={:?} heights={used_heights} steps={:?} obstacles={}",
        walk.rotation,
        destination.tile(),
        route.steps,
        blocked.len()
    ));
    let legs = legs_to(&route, destination, player);
    let mut message = format!("{name}, {} away.", steps_text(route.steps.len()));
    if !legs.is_empty() {
        message += &format!(" Hold {}.", legs_text(&map, start, &legs, walk.rotation));
    }
    say(frame, "start", &message, true);
    let mut guidance = Guidance {
        target,
        name,
        map,
        blocked: HashSet::new(),
        command: None,
        corner: None,
        command_frame: frame,
        early: false,
        short: false,
        then: None,
        rest: walk.held.is_none().then_some(player),
        arrived: false,
        reminded: false,
        last_plan_frame: frame,
        best_steps: route.steps.len(),
        progress_frame: frame,
        stalls: 0,
        jump: None,
        camera_turned: false,
    };
    guidance.adopt(start, &legs, frame);
    walk.guidance = Some(guidance);
}

/// The route's legs, or one towards the destination when it is in the next tile.
fn legs_to(route: &Route, destination: &Neighbour, player: (f32, f32)) -> Vec<(usize, usize)> {
    let legs = route.legs();
    if !legs.is_empty() {
        return legs;
    }
    direction_towards(
        destination.world.0 - player.0,
        destination.world.1 - player.1,
    )
    .map(|direction| (direction, 1))
    .into_iter()
    .collect()
}

impl Guidance {
    /// Makes the first of these legs the current command.
    fn adopt(&mut self, start: Tile, legs: &[(usize, usize)], frame: u64) {
        self.command = legs.first().map(|leg| leg.0);
        self.corner = legs.first().map(|leg| advance(start, leg.0, leg.1));
        self.short = legs.first().is_some_and(|leg| leg.1 <= SHORT_LEG);
        self.then = legs.get(1).filter(|_| self.short).map(|leg| leg.0);
        self.command_frame = frame;
        self.early = false;
        self.reminded = false;
        self.camera_turned = false;
    }

    /// Whether the current leg goes past this tile. A ledge after the corner is
    /// not on the way.
    fn leg_passes(&self, tile: Tile) -> bool {
        let (Some(direction), Some(corner)) = (self.command, self.corner) else {
            return true;
        };
        let (dx, dy) = DIRECTIONS[direction];
        (corner.0 - tile.0) * dx + (corner.1 - tile.1) * dy > 0
    }

    /// The keys mean other directions now: forget what failed with the old
    /// ones and call the way again.
    fn camera_changed(&mut self, frame: u64) {
        self.command = None;
        self.then = None;
        self.rest = None;
        self.jump = None;
        self.early = false;
        self.blocked.clear();
        self.stalls = 0;
        self.best_steps = usize::MAX;
        self.progress_frame = frame;
        self.camera_turned = !self.arrived;
    }
}

unsafe fn target_is_current(target: &HubInteractableActor) -> bool {
    read_i32(target.address + HUB_ACTOR_ACTIVE_OFFSET).is_some_and(|value| value & 0xFF != 0)
        && read_i32(target.address + HUB_ACTOR_EVENT_ID_OFFSET) == Some(target.event_id)
        && hub_actor_character_id(target.address) == Some(target.character_id)
}

/// Decides what to say next. `destination` is `None` once it has gone.
fn advise(
    walk: &HubWalk,
    guidance: &mut Guidance,
    frame: u64,
    player: (f32, f32),
    touched: Option<usize>,
    actors: &[Neighbour],
    destination: Option<&Neighbour>,
    jump_text: &str,
) -> Advice {
    let Some(destination) = destination else {
        if guidance.arrived {
            return Advice {
                finished: true,
                ..Advice::default()
            };
        }
        return Advice::finish(
            "target_lost",
            "Guidance stopped. The destination is gone.".to_string(),
        );
    };
    let velocity = walk.velocity();
    let speed = velocity.0.hypot(velocity.1);
    let here = world_tile(player);
    // A chest opens only on real contact, which also needs the right height.
    let in_reach = touched == Some(destination.slot)
        || (!guidance.target.is_treasure_chest() && destination.gap(player) <= 0.5);
    let standing = walk.held.is_none()
        && speed < 0.05
        && frame.saturating_sub(walk.held_since) >= STOPPED_FRAMES;
    let mut missed = false;
    if guidance.arrived {
        if !standing {
            return Advice::default();
        }
        if in_reach {
            return Advice {
                finished: true,
                ..Advice::default()
            };
        }
        // Walked on past it before stopping.
        missed = true;
        guidance.arrived = false;
        guidance.command = None;
        guidance.then = None;
        guidance.jump = None;
        guidance.rest = None;
        guidance.best_steps = usize::MAX;
        guidance.progress_frame = frame;
    } else if in_reach {
        guidance.arrived = true;
        // Objects only answer from some sides.
        let keys = if guidance.target.is_object() {
            "Press K, or F12 if nothing happens."
        } else {
            "Press K."
        };
        return Advice::say("arrival", format!("Stop. {}. {keys}", guidance.name));
    }

    // Standing still never changes what was said for this spot.
    if let Some(rest) = guidance.rest {
        let moved = (player.0 - rest.0).hypot(player.1 - rest.1) > 1.0;
        if walk.held.is_none() && !moved {
            if guidance.reminded
                || frame.saturating_sub(guidance.command_frame) < REMIND_FRAMES
                || guidance.command.is_none()
            {
                return Advice::default();
            }
            guidance.reminded = true;
            guidance.rest = None;
        } else if moved {
            guidance.rest = None;
        }
    }

    let settled = frame.saturating_sub(walk.held_since) >= KEY_SETTLE_FRAMES;
    let on_command = walk.held.is_some() && walk.held == guidance.command;
    if on_command {
        guidance.early = false;
        let direction = guidance.command.unwrap_or_default();
        let ahead = guidance.map.look_ahead(player, velocity);
        if guidance.map.needs_jump(ahead, direction) && guidance.leg_passes(ahead) {
            let (called, attempts) = match guidance.jump {
                Some((tile, called, attempts)) if tile == ahead => (Some(called), attempts),
                // Another ledge: wait until the last jump is over.
                Some((_, called, _)) if frame.saturating_sub(called) < JUMP_AIR_FRAMES => {
                    return Advice::default();
                }
                _ => (None, 0),
            };
            if called.is_some_and(|called| frame.saturating_sub(called) < JUMP_REPEAT_FRAMES) {
                return Advice::default();
            }
            if attempts < JUMP_ATTEMPTS {
                guidance.jump = Some((ahead, frame, attempts + 1));
                guidance.progress_frame = frame;
                return Advice::say("jump", jump_text.to_string());
            }
            // Could not make it; plan around this ledge.
            guidance.blocked.insert(advance(ahead, direction, 1));
            guidance.command = None;
        }
    }
    if let (Some((ledge, called, _)), Some(direction)) = (guidance.jump, guidance.command) {
        let (dx, dy) = DIRECTIONS[direction];
        let passed = (here.0 - ledge.0) * dx + (here.1 - ledge.1) * dy > 0;
        if !passed && frame.saturating_sub(called) < JUMP_CALL_FRAMES {
            return Advice::default();
        }
    }
    // While keys are changing or the player is still sliding, wait.
    if !settled || (walk.held.is_none() && !standing) {
        return Advice::default();
    }
    let held_frames = frame.saturating_sub(walk.held_since.max(guidance.command_frame));
    if guidance.early && walk.held.is_some() && held_frames < TURN_GRACE_FRAMES {
        return Advice::default();
    }
    let stalled = on_command && held_frames >= STALL_FRAMES && speed < 0.05;
    let no_progress =
        walk.held.is_some() && frame.saturating_sub(guidance.progress_frame) >= NO_PROGRESS_FRAMES;
    let mut blocked_now = guidance.command.is_none() && walk.held.is_some();
    if stalled || no_progress {
        guidance.stalls += 1;
        guidance.progress_frame = frame;
        guidance.best_steps = usize::MAX;
        if guidance.stalls > 4 {
            let message = format!("Can't find a way to {}. Guidance off.", guidance.name);
            return Advice::finish("gave_up", message);
        }
        if let Some(direction) = guidance.command {
            guidance.blocked.insert(advance(here, direction, 1));
        }
        guidance.command = None;
        blocked_now = true;
    } else if frame.saturating_sub(guidance.last_plan_frame) < PLAN_INTERVAL_FRAMES {
        return Advice::default();
    }
    guidance.last_plan_frame = frame;

    let mut blocked = obstacles(actors, walk, destination.slot);
    blocked.extend(&guidance.blocked);
    // Stopped before an early called turn, the old way is as good as the new.
    let heading = guidance
        .command
        .filter(|_| !(standing && guidance.early && !on_command));
    let route = guidance
        .map
        .route(here, destination.tile(), heading, &blocked);
    let Some(route) = route else {
        let message = format!("No route to {} from here. Guidance off.", guidance.name);
        return Advice::finish("route_lost", message);
    };
    if route.steps.len() < guidance.best_steps {
        guidance.best_steps = route.steps.len();
        guidance.progress_frame = frame;
    }
    let mut legs = legs_to(&route, destination, player);
    let Some(&(direction, count)) = legs.first() else {
        return Advice::default();
    };
    let note = Some(format!(
        "here={here:?} rotation={} held={:?} remaining={} obstacles={}",
        walk.rotation,
        walk.held,
        route.steps.len(),
        blocked.len()
    ));
    if standing {
        let same = guidance.command == Some(direction);
        let turned = guidance.camera_turned;
        let reminded = guidance.reminded;
        let text = legs_text(&guidance.map, here, &legs, walk.rotation);
        guidance.adopt(here, &legs, frame);
        guidance.rest = Some(player);
        guidance.reminded = reminded;
        return Advice {
            note,
            ..if missed {
                Advice::say("missed", format!("Not quite there. Tap {text}."))
            } else if turned {
                Advice::say("camera", format!("Camera turned. {text}."))
            } else if same {
                Advice::say("left", format!("{text}."))
            } else {
                Advice::say("command", format!("From here: {text}."))
            }
        };
    }
    let mut start = here;
    if guidance.command == Some(direction) {
        guidance.corner = Some(advance(here, direction, count));
        // Call the turn while there is still time to react to it.
        let lead = (velocity.0.abs().max(velocity.1.abs()) * LEAD_FRAMES / TILE).round() as usize;
        if !on_command || guidance.short || legs.len() < 2 || count > lead.max(1) {
            return Advice::default();
        }
        start = advance(here, direction, count);
        legs.remove(0);
        let text = legs_text(&guidance.map, start, &legs, walk.rotation);
        guidance.adopt(start, &legs, frame);
        guidance.early = true;
        return Advice {
            note,
            ..Advice::say("turn", format!("{text}."))
        };
    }
    if guidance.then == Some(direction) && walk.held == Some(direction) {
        // Already doing what was announced as coming next.
        guidance.adopt(here, &legs, frame);
        guidance.short = false;
        return Advice::default();
    }
    if !blocked_now && frame.saturating_sub(guidance.command_frame) < COMMAND_GAP_FRAMES {
        return Advice::default();
    }
    // In the air the tile below says nothing about where the player will land.
    if !blocked_now
        && guidance
            .jump
            .is_some_and(|(_, called, _)| frame.saturating_sub(called) < JUMP_CALL_FRAMES)
    {
        return Advice::default();
    }
    let text = legs_text(&guidance.map, start, &legs, walk.rotation);
    let reason = if guidance.camera_turned {
        "Camera turned. "
    } else if blocked_now {
        "Blocked. "
    } else {
        ""
    };
    guidance.adopt(start, &legs, frame);
    Advice {
        note,
        ..Advice::say("command", format!("{reason}{text}."))
    }
}

/// Returns false when guidance is finished.
unsafe fn update_guidance(
    walk: &HubWalk,
    guidance: &mut Guidance,
    frame: u64,
    player: (f32, f32),
    touched: Option<usize>,
    actors: &[Neighbour],
) -> bool {
    let destination = actors
        .iter()
        .find(|actor| actor.slot == guidance.target.slot && target_is_current(&guidance.target));
    let advice = advise(
        walk,
        guidance,
        frame,
        player,
        touched,
        actors,
        destination,
        &jump_instruction(),
    );
    if let Some(note) = advice.note {
        log_line(&format!("hub_walk frame={frame} event=plan {note}"));
    }
    if let Some((event, message)) = advice.speech {
        say(frame, event, &message, true);
    }
    !advice.finished
}

unsafe fn narrate(
    walk: &mut HubWalk,
    frame: u64,
    module: usize,
    player: (f32, f32),
    touched: Option<usize>,
    actors: &[Neighbour],
) {
    let moving = frame.saturating_sub(walk.last_move_frame) < STALL_FRAMES && walk.travel > 0.0;
    let known = |walk: &HubWalk, slot: usize| {
        actors
            .iter()
            .find(|actor| actor.slot == slot && !walk.followers.contains(&slot))
            .and_then(|actor| actor.name.clone())
    };
    if touched != walk.touched_slot {
        walk.touched_slot = touched;
        if let Some(name) = touched
            .filter(|_| moving)
            .and_then(|slot| known(walk, slot))
        {
            walk.near_slot = touched;
            say(frame, "touch", &format!("{name}, press K."), true);
            return;
        }
    }
    // Keep the last actor until it is clearly behind, so its name cannot repeat
    // while the player walks along the edge of its range.
    if let Some(slot) = walk.near_slot {
        let left = actors
            .iter()
            .find(|actor| actor.slot == slot)
            .is_none_or(|actor| actor.gap(player) > NEAR_DISTANCE * 2.0);
        if left {
            walk.near_slot = None;
        }
    }
    if moving && walk.held.is_some() {
        let nearest = actors
            .iter()
            .filter(|actor| actor.name.is_some() && !walk.followers.contains(&actor.slot))
            .min_by(|a, b| a.gap(player).total_cmp(&b.gap(player)));
        if let Some(actor) = nearest {
            if actor.gap(player) <= NEAR_DISTANCE && walk.near_slot != Some(actor.slot) {
                walk.near_slot = Some(actor.slot);
                let name = actor.name.as_deref().unwrap_or_default();
                let keys = direction_towards(actor.world.0 - player.0, actor.world.1 - player.1)
                    .map(|direction| format!(", {}", key_name(direction, walk.rotation)))
                    .unwrap_or_default();
                let interrupt = std::mem::take(&mut walk.reading_news);
                say(frame, "near", &format!("{name}{keys}."), interrupt);
                return;
            }
        }
    }
    let velocity = walk.velocity();
    if walk.held.is_some()
        && !walk.wall_spoken
        && touched.is_none()
        && walk.history.len() >= 8
        && frame.saturating_sub(walk.held_since) >= WALL_FRAMES
        && velocity.0.hypot(velocity.1) < 0.05
    {
        walk.wall_spoken = true;
        let ledge = walk.held.is_some_and(|direction| {
            read_map(module).is_some_and(|(map, _)| map.needs_jump(world_tile(player), direction))
        });
        if ledge {
            say(
                frame,
                "ledge",
                &format!("Ledge. {}", jump_instruction()),
                true,
            );
        } else {
            say(frame, "wall", "Wall.", true);
        }
    } else if velocity.0.hypot(velocity.1) > 0.3 {
        walk.wall_spoken = false;
    }
}

unsafe fn announce_nearby(walk: &HubWalk, frame: u64, module: usize, player: (f32, f32)) {
    let actors = read_neighbours(module);
    let mut near = actors
        .iter()
        .filter(|actor| actor.name.is_some() && !walk.followers.contains(&actor.slot))
        .collect::<Vec<_>>();
    near.sort_by(|a, b| a.gap(player).total_cmp(&b.gap(player)));
    let entries = near
        .iter()
        .take(NEARBY_COUNT)
        .map(|actor| {
            let (dx, dy) = (actor.world.0 - player.0, actor.world.1 - player.1);
            let steps = (dx.abs().max(dy.abs()) / TILE).round().max(1.0) as usize;
            let keys = direction_towards(dx, dy)
                .map(|direction| key_name(direction, walk.rotation))
                .unwrap_or("here");
            format!(
                "{}, {keys}, {steps}",
                actor.name.as_deref().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>();
    let message = if entries.is_empty() {
        "Nothing known nearby.".to_string()
    } else {
        format!("{}.", entries.join(". "))
    };
    say(frame, "nearby", &message, true);
}

/// Letter keys must not react while the player types in another window.
pub(crate) unsafe fn game_has_focus() -> bool {
    let mut process = 0u32;
    let window = GetForegroundWindow();
    !window.is_null()
        && GetWindowThreadProcessId(window, &mut process) != 0
        && process == GetCurrentProcessId()
}

/// Whether the player was still free to walk around a moment ago.
pub(crate) fn free_walk_is_current(frame: u64) -> bool {
    let last = LAST_FREE_WALK_FRAME.load(Ordering::SeqCst);
    last != 0 && frame.saturating_sub(last) <= HEARTBEAT_FRAMES
}

pub(crate) unsafe fn poll_hub_walk(frame: u64) {
    let Ok(module) = module_base() else {
        return;
    };
    let Ok(mut guard) = state().lock() else {
        return;
    };
    let walk = &mut *guard;
    let focused = game_has_focus();
    let mut pressed = [false; 2];
    for (index, key) in [VK_G, VK_H].into_iter().enumerate() {
        let down = focused && (GetAsyncKeyState(key) as u16 & 0x8000) != 0;
        pressed[index] = down && !walk.key_down[index];
        walk.key_down[index] = down;
    }

    let last_walk = LAST_FREE_WALK_FRAME.load(Ordering::SeqCst);
    let idle = frame.saturating_sub(last_walk);
    let position = (last_walk != 0
        && idle <= HEARTBEAT_FRAMES
        && (read_u8(module + GAME_SCENE_KIND_GLOBAL_OFFSET) == Some(0)
            || in_item_world_rest_area(module))
        && live_hub_query_ui_owner(frame).is_none()
        && running_event_dialogue(module).is_none())
    .then(|| player_position(CONTROLLER.load(Ordering::SeqCst)))
    .flatten();
    if position.is_some() != walk.was_walking {
        log_line(&format!(
            "hub_walk frame={frame} event=free_walk active={} position={position:?}",
            position.is_some()
        ));
    }
    let Some(player) = position else {
        walk.was_walking = false;
        walk.history.clear();
        if walk.guidance.is_some() && idle > CANCEL_AFTER_FRAMES {
            log_line(&format!(
                "hub_walk frame={frame} event=cancel reason=not_walking"
            ));
            walk.guidance = None;
        }
        return;
    };
    walk.was_walking = true;
    let selected = HUB_INTERACTABLE_SELECTED.load(Ordering::SeqCst);
    if let Ok(actors) = hub_interactable_actors().lock() {
        let chest = actors
            .get(selected)
            .filter(|actor| actor.is_treasure_chest())
            .map_or(usize::MAX, |actor| actor.slot);
        CHOSEN_CHEST.store(chest, Ordering::SeqCst);
    }

    let mask = INPUT_KEY_DOWN_MASK.load(Ordering::SeqCst);
    let keys = ["W", "A", "S", "D"].map(|key| input_mask_contains_named_key(mask, &[key]));
    let held = held_direction(keys, walk.rotation);
    walk.record(frame, player, held);
    let camera = read_f32_scalar_at(module + CAMERA_TURN_OFFSET)
        .filter(|angle| camera_rotation(*angle).is_some());
    let turned = match camera {
        Some(angle) => walk.follow_camera(angle),
        None => walk.learn_rotation(keys.iter().filter(|down| **down).count() == 1),
    };
    if turned {
        log_line(&format!(
            "hub_walk frame={frame} event=camera_turned rotation={} angle={camera:?}",
            walk.rotation
        ));
        if let Some(guidance) = &mut walk.guidance {
            guidance.camera_changed(frame);
        }
    }

    let shift = (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0;
    if pressed[1] && shift {
        walk.narration_off = !walk.narration_off;
        let message = if walk.narration_off {
            "Walking narration off."
        } else {
            "Walking narration on."
        };
        say(frame, "narration_toggle", message, true);
    } else if pressed[1] {
        announce_nearby(walk, frame, module, player);
    }
    if pressed[0] {
        if walk.guidance.take().is_some() {
            say(frame, "stop", "Guidance off.", true);
        } else {
            start_guidance(walk, frame, module, player);
        }
        return;
    }

    read_news(walk, frame, module);

    // Reading every actor is only worth it while something can change.
    let active = walk.guidance.is_some() || held.is_some();
    if !active || frame % 3 != 0 {
        return;
    }
    let actors = read_neighbours(module);
    walk.track_followers(player, &actors);
    let touched = read_i32(CONTROLLER.load(Ordering::SeqCst) + CONTROLLER_TOUCHED_SLOT_OFFSET)
        .and_then(|slot| usize::try_from(slot).ok())
        .filter(|slot| *slot < HUB_ACTOR_POOL_COUNT);
    if let Some(mut guidance) = walk.guidance.take() {
        if update_guidance(walk, &mut guidance, frame, player, touched, &actors) {
            walk.guidance = Some(guidance);
        } else {
            walk.touched_slot = touched;
            walk.near_slot = Some(guidance.target.slot);
        }
    } else if !walk.narration_off {
        narrate(walk, frame, module, player, touched, &actors);
    }
}

pub(crate) fn install_hub_free_walk_hook() -> Result<(), String> {
    if TRAMPOLINE.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    unsafe {
        let target = (module_base()? + HUB_FREE_WALK_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_hub_free_walk as *mut c_void,
            HUB_FREE_WALK_PATCH_LEN,
        )?;
        TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
    }
    Ok(())
}

unsafe extern "system" fn hooked_hub_free_walk(
    controller: usize,
    second: usize,
    third: usize,
    fourth: usize,
) -> usize {
    CONTROLLER.store(controller, Ordering::SeqCst);
    LAST_FREE_WALK_FRAME.store(
        PRESENT_FRAMES.load(Ordering::SeqCst).max(1),
        Ordering::SeqCst,
    );
    let mut original = TRAMPOLINE.load(Ordering::SeqCst);
    while original == 0 {
        std::hint::spin_loop();
        original = TRAMPOLINE.load(Ordering::SeqCst);
    }
    let original: FreeWalkFn = std::mem::transmute(original);
    original(controller, second, third, fourth)
}

pub(crate) fn install_hub_touch_hook() -> Result<(), String> {
    if TOUCH_TRAMPOLINE.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    unsafe {
        let target = (module_base()? + HUB_TOUCH_OFFSET) as *mut u8;
        let trampoline = install_inline_abs_jmp_hook(
            target,
            hooked_hub_touch as *mut c_void,
            HUB_TOUCH_PATCH_LEN,
        )?;
        TOUCH_TRAMPOLINE.store(trampoline as usize, Ordering::SeqCst);
    }
    Ok(())
}

unsafe extern "system" fn hooked_hub_touch(
    controller: usize,
    second: usize,
    third: usize,
    fourth: usize,
) -> usize {
    let mut original = TOUCH_TRAMPOLINE.load(Ordering::SeqCst);
    while original == 0 {
        std::hint::spin_loop();
        original = TOUCH_TRAMPOLINE.load(Ordering::SeqCst);
    }
    let original: TouchFn = std::mem::transmute(original);
    let result = original(controller, second, third, fourth);
    let slot = CHOSEN_CHEST.load(Ordering::SeqCst);
    if slot >= HUB_ACTOR_POOL_COUNT || controller != CONTROLLER.load(Ordering::SeqCst) {
        return result;
    }
    let touched = read_i32(controller + CONTROLLER_TOUCHED_SLOT_OFFSET);
    if touched == Some(slot as i32) {
        return result;
    }
    let preferred = touched.is_some() && chest_is_touchable(controller, slot).unwrap_or(false);
    if CHEST_PREFERRED.swap(preferred, Ordering::SeqCst) != preferred {
        log_line(&format!(
            "hub_walk event=chest_contact preferred={preferred} slot={slot} instead_of={touched:?}"
        ));
    }
    if !preferred {
        return result;
    }
    ptr::write_unaligned(
        (controller + CONTROLLER_TOUCHED_SLOT_OFFSET) as *mut i32,
        slot as i32,
    );
    ptr::write_unaligned((controller + 0xB5) as *mut u16, 0);
    1
}

/// The conditions the game itself puts on touching this chest.
unsafe fn chest_is_touchable(controller: usize, slot: usize) -> Option<bool> {
    let actor = module_base().ok()? + HUB_ACTOR_POOL_OFFSET + slot * HUB_ACTOR_STRIDE;
    let event = read_i32(actor + HUB_ACTOR_EVENT_ID_OFFSET)?;
    if read_u8(actor + HUB_ACTOR_ACTIVE_OFFSET)? == 0
        || read_usize(actor + HUB_ACTOR_CHARACTER_PTR_OFFSET)? < 0x10000
        || !is_treasure_chest(event, hub_actor_character_id(actor)?)
        || read_u8(actor + 0x11F1)? != 0
        || read_usize(actor + 0x1B8)? != 0
    {
        return Some(false);
    }
    let model = read_usize(actor + 0x1D0)?;
    if model != 0 && read_u8(actor + 0x11F6)? == 0 && read_u8(model.checked_add(0x2C)?)? == 0 {
        return Some(false);
    }
    let player = read_usize(controller + CONTROLLER_PLAYER_OFFSET)?;
    Some(within_touch(
        read_f32_triple_at(player.checked_add(BATTLE_ACTOR_WORLD_X_OFFSET)?)?,
        read_f32_triple_at(actor + BATTLE_ACTOR_WORLD_X_OFFSET)?,
        read_f32_scalar_at(actor + ACTOR_RADIUS_OFFSET)?,
    ))
}

fn within_touch(player: [f32; 3], actor: [f32; 3], radius: f32) -> bool {
    (player[1] - actor[1]).abs() <= TOUCH_HEIGHT
        && (player[0] - actor[0]).hypot(player[2] - actor[2]) < (radius + TOUCH_REACH).trunc()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chest_contact_uses_the_games_reach_and_height() {
        let chest = [354.0, -50.0, 426.0];
        assert!(within_touch([354.0, -50.0, 414.1], chest, 7.9));
        assert!(!within_touch([354.0, -50.0, 414.0], chest, 7.9));
        assert!(within_touch([354.0, -35.0, 420.0], chest, 7.9));
        assert!(!within_touch([354.0, -34.0, 420.0], chest, 7.9));
        assert!(!within_touch([f32::NAN, -50.0, 420.0], chest, 7.9));
    }

    fn direction(value: Direction) -> usize {
        DIRECTIONS.iter().position(|d| *d == value).unwrap()
    }

    fn open_mask() -> Vec<u8> {
        vec![0; (SIDE * SIDE) as usize]
    }

    fn follow(map: &HubMap, start: Tile, target: Tile, blocked: &HashSet<Tile>) -> Vec<Tile> {
        let mut tile = start;
        let mut path = vec![tile];
        for step in map.route(start, target, None, blocked).unwrap().steps {
            assert_ne!(map.exits[tile_index(tile)] & (1 << step), 0);
            tile = (tile.0 + DIRECTIONS[step].0, tile.1 + DIRECTIONS[step].1);
            path.push(tile);
        }
        path
    }

    #[test]
    fn keys_match_the_recorded_hub_movement() {
        for (keys, moved) in [
            ([true, false, false, false], (1, 1)),
            ([false, true, false, false], (-1, 1)),
            ([false, false, true, false], (-1, -1)),
            ([false, false, false, true], (1, -1)),
            ([true, true, false, false], (0, 1)),
            ([true, false, false, true], (1, 0)),
        ] {
            assert_eq!(held_direction(keys, 0), Some(direction(moved)));
        }
        assert_eq!(held_direction([true, false, true, false], 0), None);
    }

    #[test]
    fn spoken_keys_move_in_the_planned_direction_at_every_rotation() {
        for rotation in 0..8 {
            for index in 0..8 {
                let name = key_name(index, rotation);
                let keys = ["W", "A", "S", "D"].map(|key| name.split(" and ").any(|k| k == key));
                assert_eq!(held_direction(keys, rotation), Some(index));
            }
        }
    }

    /// Walks a simulated player who reacts late to speech, either holding the
    /// keys or tapping them. Returns everything said, with a note of whether
    /// the player had been standing still since the previous message.
    fn simulate(
        map: HubMap,
        start: (f32, f32),
        goal: (f32, f32),
        tapping: bool,
        reaction: u64,
    ) -> (Vec<(u64, String, bool)>, bool) {
        let destination = Neighbour {
            slot: 7,
            name: Some("Goal".to_string()),
            passable: false,
            world: goal,
            radius: 8.0,
        };
        let actors = [destination.clone()];
        let route = map
            .route(world_tile(start), destination.tile(), None, &HashSet::new())
            .unwrap();
        let legs = legs_to(&route, &destination, start);
        let first = legs_text(&map, world_tile(start), &legs, 0);
        let mut guidance = Guidance {
            target: HubInteractableActor {
                slot: 7,
                address: 0,
                event_id: 0,
                character_id: 5000,
                destination_index: usize::MAX,
                name: None,
            },
            name: "Goal".to_string(),
            map,
            blocked: HashSet::new(),
            command: None,
            corner: None,
            command_frame: 1,
            early: false,
            short: false,
            then: None,
            rest: Some(start),
            arrived: false,
            reminded: false,
            last_plan_frame: 1,
            best_steps: usize::MAX,
            progress_frame: 1,
            stalls: 0,
            jump: None,
            camera_turned: false,
        };
        guidance.adopt(world_tile(start), &legs, 1);
        let mut walk = HubWalk::default();
        let mut player = start;
        let mut said = vec![(1, format!("Hold {first}."), false)];
        let mut moved_since = false;
        // Legs being walked as (direction, steps), from the last message heard.
        let mut heard = (1 + reaction, first);
        let mut pushes: VecDeque<(usize, f32)> = VecDeque::new();
        for frame in 2..6000 {
            if frame == heard.0 {
                pushes = heard
                    .1
                    .split("then ")
                    .filter_map(|leg| {
                        let mut parts = leg.split(", ");
                        let keys = parts.next()?;
                        let keys = keys
                            .rsplit(". ")
                            .next()?
                            .trim_start_matches("From here: ")
                            .trim_start_matches("Tap ");
                        let steps = parts.next()?.split(' ').next()?.parse::<f32>().ok()?;
                        let direction = KEY_NAMES.iter().position(|name| *name == keys)?;
                        Some((direction, steps * TILE))
                    })
                    .collect();
                // On a long leg, someone holding the keys walks on until told
                // otherwise. A few steps are counted.
                if let (false, Some(last)) = (tapping, pushes.back_mut()) {
                    if last.1 > SHORT_LEG as f32 * TILE {
                        last.1 = f32::INFINITY;
                    }
                }
            }
            // Taps are six frames down and ten up.
            let down = !tapping || frame % 16 < 6;
            let held = pushes.front().filter(|_| down).map(|push| push.0);
            if let Some(direction) = held {
                let (dx, dy) = DIRECTIONS[direction];
                let from = world_tile(player);
                let next = (player.0 + dx as f32 * 3.0, player.1 + dy as f32 * 3.0);
                let to = world_tile(next);
                let open = from == to
                    || DIRECTIONS
                        .iter()
                        .position(|d| *d == (to.0 - from.0, to.1 - from.1))
                        .is_some_and(|d| guidance.map.exits[tile_index(from)] & (1 << d) != 0);
                if open {
                    player = next;
                    moved_since = true;
                }
                let push = pushes.front_mut().unwrap();
                push.1 -= 3.0;
                if push.1 <= 0.0 {
                    pushes.pop_front();
                }
            }
            walk.record(frame, player, held);
            if frame % 3 != 0 {
                continue;
            }
            let touched = (destination.gap(player) < 2.0).then_some(7);
            let advice = advise(
                &walk,
                &mut guidance,
                frame,
                player,
                touched,
                &actors,
                Some(&destination),
                "Jump.",
            );
            if let Some((event, message)) = advice.speech {
                if event != "jump" {
                    heard = (frame + reaction, message.trim_end_matches('.').to_string());
                }
                said.push((frame, message, !moved_since));
                moved_since = false;
            }
            if advice.finished {
                return (said, touched.is_some());
            }
        }
        (said, false)
    }

    fn zigzag() -> HubMap {
        let mut mask = vec![1u8; (SIDE * SIDE) as usize];
        // Three tiles wide, with corners and one short side-step.
        for (xs, ys) in [
            (3..=5, 3..=20),
            (3..=20, 18..=20),
            (18..=20, 18..=30),
            (20..=22, 28..=40),
        ] {
            for x in xs {
                for y in ys.clone() {
                    mask[tile_index((x, y))] = 0;
                }
            }
        }
        HubMap::new(SIDE, SIDE, &mask, None)
    }

    #[test]
    fn late_reactions_and_taps_still_arrive_within_reach() {
        for tapping in [false, true] {
            for reaction in [6, 10, 20, 40] {
                for offset in 0..4 {
                    let start = (50.0 + offset as f32 * 3.0, 54.0);
                    let (said, reached) =
                        simulate(zigzag(), start, (258.0, 474.0), tapping, reaction);
                    assert!(
                        reached,
                        "tapping={tapping} reaction={reaction} offset={offset} {said:#?}"
                    );
                    assert!(
                        said.len() <= 40,
                        "tapping={tapping} reaction={reaction} {} messages {said:#?}",
                        said.len()
                    );
                    println!(
                        "tapping={tapping} reaction={reaction} offset={offset} messages={}",
                        said.len()
                    );
                }
            }
        }
    }

    #[test]
    fn walking_on_after_stop_is_corrected() {
        let map = HubMap::new(40, 40, &open_mask(), None);
        let (said, reached) = simulate(map, (54.0, 150.0), (246.0, 150.0), false, 12);
        assert!(reached, "{said:#?}");
        assert!(
            said.iter()
                .any(|(_, text, _)| text.starts_with("Not quite there. ")),
            "{said:#?}"
        );
    }

    #[test]
    fn standing_still_never_changes_the_instruction() {
        let (said, _) = simulate(zigzag(), (54.0, 54.0), (258.0, 474.0), false, u64::MAX / 2);
        // The start message and a single reminder.
        assert_eq!(said.len(), 2, "{said:#?}");
        assert_eq!(said[0].1, format!("Hold {}", said[1].1));
    }

    #[test]
    fn short_legs_are_announced_with_the_next_one() {
        let map = HubMap::new(40, 40, &open_mask(), None);
        let (up, right) = (direction((0, 1)), direction((1, 0)));
        assert_eq!(
            legs_text(&map, (5, 5), &[(up, 2), (right, 6)], 0),
            "W and A, 2 steps, then W and D, 6 steps"
        );
        assert_eq!(
            legs_text(&map, (5, 5), &[(up, 4), (right, 6)], 0),
            "W and A, 4 steps"
        );
    }

    #[test]
    fn jumps_are_announced_ahead() {
        let corners = (0..SIDE * SIDE)
            .map(|index| [if index / SIDE >= 10 { -115.0 } else { -100.0 }; 4])
            .collect::<Vec<[f32; 4]>>();
        let map = HubMap::new(20, 10, &open_mask(), Some(&corners));
        let right = direction((1, 0));
        assert_eq!(
            leg_text(&map, (7, 5), (right, 5), 0),
            "W and D, 5 steps, jump after 2"
        );
        assert_eq!(
            leg_text(&map, (9, 5), (right, 1), 0),
            "W and D, 1 step, jump first"
        );
    }

    #[test]
    fn open_floor_routes_are_a_single_leg() {
        let map = HubMap::new(40, 40, &open_mask(), None);
        let route = map.route((5, 5), (20, 20), None, &HashSet::new()).unwrap();
        assert_eq!(route.legs(), vec![(direction((1, 1)), 14)]);
        assert_eq!(route.steps.len(), 14);
    }

    #[test]
    fn routes_go_round_walls_without_cutting_corners() {
        let mut mask = open_mask();
        for y in 0..20 {
            mask[tile_index((10, y))] = 1;
        }
        let map = HubMap::new(30, 30, &mask, None);
        let path = follow(&map, (5, 5), (15, 5), &HashSet::new());
        assert!(path.iter().all(|tile| mask[tile_index(*tile)] != 1));
        assert!(path.iter().any(|tile| tile.1 >= 20));
        for y in 20..30 {
            mask[tile_index((10, y))] = 1;
        }
        let closed = HubMap::new(30, 30, &mask, None);
        assert_eq!(closed.route((5, 5), (15, 5), None, &HashSet::new()), None);
    }

    #[test]
    fn look_ahead_stops_at_walls() {
        let mut mask = open_mask();
        for y in 0..30 {
            mask[tile_index((10, y))] = 1;
        }
        let map = HubMap::new(30, 30, &mask, None);
        assert_eq!(map.look_ahead((54.0, 54.0), (0.0, 0.0)), (4, 4));
        assert_eq!(map.look_ahead((54.0, 54.0), (2.4, 2.4)), (6, 6));
        assert_eq!(map.look_ahead((102.0, 54.0), (2.0, 0.0)), (9, 4));
    }

    #[test]
    fn ledges_block_but_stairs_do_not() {
        let build = |rise_per_tile: f32, ledge: f32| {
            let corners = (0..SIDE * SIDE)
                .map(|index| {
                    let x = (index / SIDE) as f32;
                    let base = -100.0 - x * rise_per_tile - if x >= 10.0 { ledge } else { 0.0 };
                    [base, base, base - rise_per_tile, base - rise_per_tile]
                })
                .collect::<Vec<[f32; 4]>>();
            HubMap::new(20, 10, &open_mask(), Some(&corners))
        };
        let reaches = |map: HubMap| map.route((2, 5), (17, 5), None, &HashSet::new()).is_some();
        assert!(reaches(build(12.0, 0.0)));
        assert!(reaches(build(0.0, 6.0)));
        assert!(reaches(build(0.0, 20.0)));
        assert!(!reaches(build(0.0, 23.0)));
        assert!(!reaches(build(30.0, 0.0)));
    }

    #[test]
    fn ledges_need_a_jump_up_but_not_down() {
        // Everything from x = 10 on is raised by 15.
        let corners = (0..SIDE * SIDE)
            .map(|index| [if index / SIDE >= 10 { -115.0 } else { -100.0 }; 4])
            .collect::<Vec<[f32; 4]>>();
        let map = HubMap::new(20, 10, &open_mask(), Some(&corners));
        let (up, down) = (direction((1, 0)), direction((-1, 0)));
        assert!(map.needs_jump((9, 5), up));
        assert!(!map.needs_jump((8, 5), up));
        assert_ne!(map.exits[tile_index((10, 5))] & (1 << down), 0);
        assert!(!map.needs_jump((10, 5), down));
        // Turns are called before the ledge, never past it.
        assert_eq!(map.look_ahead((102.0, 66.0), (2.0, 0.0)), (9, 5));
    }

    #[test]
    fn a_short_way_round_is_preferred_to_a_jump() {
        // Raised from x = 10, except for a gentle ramp near the start.
        let corners = (0..SIDE * SIDE)
            .map(|index| match (index / SIDE, index % SIDE) {
                (10, 7) => [-100.0, -100.0, -115.0, -115.0],
                (10.., _) => [-115.0; 4],
                _ => [-100.0; 4],
            })
            .collect::<Vec<[f32; 4]>>();
        let map = HubMap::new(20, 12, &open_mask(), Some(&corners));
        let mut tile = (4, 7);
        for step in map
            .route(tile, (16, 7), None, &HashSet::new())
            .unwrap()
            .steps
        {
            assert!(!map.needs_jump(tile, step));
            tile = (tile.0 + DIRECTIONS[step].0, tile.1 + DIRECTIONS[step].1);
        }
    }

    /// Raised by 15 from x = 10 on, with a ramp up at y = 20.
    fn terrace() -> HubMap {
        let corners = (0..SIDE * SIDE)
            .map(|index| match (index / SIDE, index % SIDE) {
                (10, 20) => [-100.0, -100.0, -115.0, -115.0],
                (10.., _) => [-115.0; 4],
                _ => [-100.0; 4],
            })
            .collect::<Vec<[f32; 4]>>();
        HubMap::new(40, 40, &open_mask(), Some(&corners))
    }

    fn guided(map: HubMap, command: Direction, corner: Tile) -> Guidance {
        Guidance {
            target: HubInteractableActor {
                slot: 7,
                address: 0,
                event_id: 0,
                character_id: 5000,
                destination_index: usize::MAX,
                name: None,
            },
            name: "Goal".to_string(),
            map,
            blocked: HashSet::new(),
            command: Some(direction(command)),
            corner: Some(corner),
            command_frame: 1,
            early: false,
            short: false,
            then: None,
            rest: None,
            arrived: false,
            reminded: false,
            last_plan_frame: 1,
            best_steps: usize::MAX,
            progress_frame: 1,
            stalls: 0,
            jump: None,
            camera_turned: false,
        }
    }

    fn goal_at(tile: Tile) -> Neighbour {
        Neighbour {
            slot: 7,
            name: Some("Goal".to_string()),
            passable: false,
            world: (tile.0 as f32 * TILE + 6.0, tile.1 as f32 * TILE + 6.0),
            radius: 8.0,
        }
    }

    /// A player who has walked to `player` at `velocity`, up to `frame`.
    fn walked(
        frame: u64,
        player: (f32, f32),
        velocity: (f32, f32),
        held: Option<usize>,
    ) -> HubWalk {
        let mut walk = HubWalk::default();
        for back in (0..60).rev() {
            let back_f = back as f32;
            walk.record(
                frame - back,
                (
                    player.0 - velocity.0 * back_f,
                    player.1 - velocity.1 * back_f,
                ),
                held,
            );
        }
        walk
    }

    fn advice(guidance: &mut Guidance, walk: &HubWalk, frame: u64, goal: Tile) -> Option<String> {
        let goal = goal_at(goal);
        let player = *walk.history.back().unwrap();
        let actors = [goal.clone()];
        advise(
            walk,
            guidance,
            frame,
            player,
            None,
            &actors,
            Some(&goal),
            "Jump.",
        )
        .speech
        .map(|speech| speech.1)
    }

    #[test]
    fn a_ledge_after_the_corner_is_not_called() {
        let right = Some(direction((1, 0)));
        let walk = walked(100, (111.0, 66.0), (2.0, 0.0), right);
        // The way goes over the ledge.
        let mut over = guided(terrace(), (1, 0), (14, 5));
        assert_eq!(
            advice(&mut over, &walk, 100, (20, 5)),
            Some("Jump.".to_string())
        );
        // The way turns off in front of it.
        let mut along = guided(terrace(), (1, 0), (9, 5));
        assert_ne!(
            advice(&mut along, &walk, 100, (8, 30)),
            Some("Jump.".to_string())
        );
        assert_eq!(along.jump, None);
    }

    #[test]
    fn nothing_changes_while_the_player_is_in_the_air() {
        // The goal is to the side, so another way is called after landing.
        let walk = walked(118, (150.0, 66.0), (2.0, 0.0), Some(direction((1, 0))));
        let mut guidance = guided(terrace(), (1, 0), (12, 5));
        guidance.jump = Some(((9, 5), 100, 1));
        assert_eq!(advice(&mut guidance, &walk, 118, (12, 30)), None);
        let walk = walked(150, (150.0, 66.0), (2.0, 0.0), Some(direction((1, 0))));
        assert!(advice(&mut guidance, &walk, 150, (12, 30)).is_some());
    }

    #[test]
    fn stopping_before_an_early_turn_keeps_to_the_way_round_a_ledge() {
        // Told to go right along the ramp's row, but stopped two tiles short.
        let walk = walked(100, (102.0, 222.0), (0.0, 0.0), None);
        let mut guidance = guided(terrace(), (1, 0), (20, 20));
        guidance.early = true;
        let said = advice(&mut guidance, &walk, 100, (20, 20)).unwrap();
        assert!(!said.contains("jump"), "{said}");
        assert!(said.starts_with("From here: "), "{said}");
    }

    #[test]
    fn a_jump_must_save_about_twenty_steps() {
        let map = terrace();
        let jumps = |start: Tile, target: Tile| {
            let mut tile = start;
            let mut jumps = 0;
            for step in map
                .route(start, target, None, &HashSet::new())
                .unwrap()
                .steps
            {
                jumps += usize::from(map.needs_jump(tile, step));
                tile = advance(tile, step, 1);
            }
            jumps
        };
        assert_eq!(jumps((8, 14), (13, 14)), 0);
        assert_eq!(jumps((8, 1), (13, 1)), 1);
    }

    #[test]
    fn every_jump_on_a_leg_is_announced() {
        let corners = (0..SIDE * SIDE)
            .map(|index| [-100.0 - (index / SIDE / 5 * 15) as f32; 4])
            .collect::<Vec<[f32; 4]>>();
        let map = HubMap::new(20, 10, &open_mask(), Some(&corners));
        assert_eq!(
            leg_text(&map, (4, 5), (direction((1, 0)), 8), 0),
            "W and D, 8 steps, jump first and after 5"
        );
    }

    #[test]
    fn default_jump_binding_is_named() {
        // Codes from the player's saved bindings: Space, W, J and P.
        assert_eq!(
            [57, 17, 36, 25].map(key_code_name),
            [Some("Space"), Some("W"), Some("J"), Some("P")]
        );
        assert_eq!(key_code_name(0), None);
        assert_eq!(key_code_name(51), None);
    }

    #[test]
    fn other_actors_are_avoided_but_the_target_is_reached() {
        let map = HubMap::new(30, 30, &open_mask(), None);
        let blocked = HashSet::from([(8, 8), (15, 15)]);
        let path = follow(&map, (5, 5), (15, 15), &blocked);
        assert!(!path.contains(&(8, 8)));
        let end = path.last().unwrap();
        assert!((end.0 - 15).abs() <= 1 && (end.1 - 15).abs() <= 1);
    }

    #[test]
    fn current_heading_is_kept_when_routes_are_equal() {
        let map = HubMap::new(40, 40, &open_mask(), None);
        for heading in [direction((1, 1)), direction((1, 0))] {
            let route = map
                .route((5, 5), (25, 15), Some(heading), &HashSet::new())
                .unwrap();
            assert_eq!(route.steps[0], heading);
        }
    }

    #[test]
    fn trailing_party_member_is_recognised_and_shopkeeper_is_not() {
        let mut walk = HubWalk::default();
        let actor = |slot, x| Neighbour {
            slot,
            name: Some(slot.to_string()),
            passable: false,
            world: (x, 0.0),
            radius: 9.0,
        };
        for frame in 0..100u64 {
            let x = frame as f32;
            walk.record(frame, (x, 0.0), Some(1));
            walk.track_followers((x, 0.0), &[actor(0, x - 12.0), actor(3, 50.0)]);
        }
        assert_eq!(walk.followers, HashSet::from([0]));
    }

    #[test]
    fn turned_camera_is_learned_from_movement() {
        let mut walk = HubWalk::default();
        let mut learned = false;
        for frame in 0..60u64 {
            // W pushes (+,+) normally, but the player moves (-,+).
            let step = frame as f32;
            let held = held_direction([true, false, false, false], walk.rotation);
            walk.record(frame, (500.0 - step, 300.0 + step), held);
            learned |= walk.learn_rotation(true);
        }
        assert!(learned);
        assert_eq!(
            held_direction([true, false, false, false], walk.rotation),
            Some(direction((-1, 1)))
        );
    }

    #[test]
    fn camera_angle_gives_the_direction_of_every_key() {
        let pi = std::f32::consts::PI;
        for degrees in (-720..720).step_by(45) {
            let angle = (degrees as f32).to_radians();
            let rotation = camera_rotation(angle).unwrap();
            for (keys, (right, down)) in [
                ([true, false, false, false], (0.0, -1.0)),
                ([false, true, false, false], (-1.0, 0.0)),
                ([false, false, true, false], (0.0, 1.0)),
                ([false, false, false, true], (1.0, 0.0)),
            ] {
                let (sin, cos) = (-angle).sin_cos();
                let moved = (cos * right - sin * down, -(cos * down + sin * right));
                assert_eq!(
                    held_direction(keys, rotation),
                    direction_towards(moved.0, moved.1),
                    "{degrees} {keys:?}"
                );
            }
        }
        assert_eq!(camera_rotation(-pi / 4.0), Some(0));
        assert_eq!(camera_rotation(f32::NAN), None);
    }

    #[test]
    fn camera_is_followed_while_standing_still_once_it_stops_turning() {
        let mut walk = HubWalk::default();
        let usual = -std::f32::consts::FRAC_PI_4;
        assert!(!walk.follow_camera(usual));
        assert!(!walk.follow_camera(usual));
        for step in 1..=20 {
            assert!(!walk.follow_camera(usual + step as f32 * 0.157));
        }
        let turned = usual + std::f32::consts::PI;
        walk.follow_camera(turned);
        walk.follow_camera(turned);
        assert_eq!(walk.rotation, 4);
        assert_eq!(key_name(direction((1, -1)), walk.rotation), "A");
        assert!(!walk.follow_camera(turned));
    }

    #[test]
    fn turning_the_camera_calls_the_way_again() {
        for held in [false, true] {
            let map = HubMap::new(40, 40, &open_mask(), None);
            let goal = Neighbour {
                slot: 7,
                name: Some("Goal".to_string()),
                passable: false,
                world: (366.0, 366.0),
                radius: 8.0,
            };
            let player = (66.0, 66.0);
            let mut guidance = Guidance {
                target: HubInteractableActor {
                    slot: 7,
                    address: 0,
                    event_id: 0,
                    character_id: 5000,
                    destination_index: usize::MAX,
                    name: None,
                },
                name: "Goal".to_string(),
                map,
                blocked: HashSet::from([(6, 6)]),
                command: Some(direction((1, 1))),
                corner: None,
                command_frame: 1,
                early: false,
                short: false,
                then: None,
                rest: Some(player),
                arrived: false,
                reminded: true,
                last_plan_frame: 1,
                best_steps: 5,
                progress_frame: 1,
                stalls: 3,
                jump: None,
                camera_turned: false,
            };
            let mut walk = HubWalk {
                rotation: 4,
                ..HubWalk::default()
            };
            guidance.camera_changed(100);
            let mut said = Vec::new();
            for frame in 100..160 {
                let keys = [held, false, false, false];
                walk.record(frame, player, held_direction(keys, walk.rotation));
                let advice = advise(
                    &walk,
                    &mut guidance,
                    frame,
                    player,
                    None,
                    &[goal.clone()],
                    Some(&goal),
                    "Jump.",
                );
                said.extend(advice.speech.map(|speech| speech.1));
            }
            assert_eq!(said, ["Camera turned. S, 24 steps."], "held={held}");
        }
    }

    #[test]
    fn objects_that_are_stood_on_are_ground() {
        const SIZE: i32 = 5;
        let mask = vec![0u8; (SIDE * SIDE) as usize];
        let mut corners = vec![[0.0f32; 4]; (SIDE * SIDE) as usize];
        for x in 0..SIZE {
            for y in 0..SIZE {
                corners[tile_index((x, y))] = [-12.0; 4];
            }
        }
        // Low mushrooms, one a little higher, one crate up, and a tree.
        raise_ground(
            &mut corners,
            &[
                ((1, 1), -24.0),
                ((1, 2), -24.0),
                ((1, 3), -30.0),
                ((2, 1), -36.0),
                ((0, 1), -50.0),
                ((-1, 200), -50.0),
            ],
        );
        let map = HubMap::new(SIZE, SIZE, &mask, Some(&corners));
        let step = |tile: Tile, direction: Direction| {
            let bit = DIRECTIONS.iter().position(|d| *d == direction).unwrap();
            (map.exits[tile_index(tile)] & (1 << bit) != 0).then(|| map.needs_jump(tile, bit))
        };
        assert_eq!(step((1, 1), (0, 1)), Some(false));
        assert_eq!(step((1, 2), (0, 1)), Some(false));
        assert_eq!(step((1, 1), (1, 0)), Some(true));
        assert_eq!(step((1, 1), (-1, 0)), None);
    }
}
