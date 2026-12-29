//! G in battle: every Geo Panel colour on the map, the symbols, and the tiles
//! the Netherworld marks for its own effects.

use super::*;

const VK_G: i32 = 0x47;
const MARKED_AREAS_OFFSET: usize = 0xCAC;
const MARKED_AREA_COUNT_OFFSET: usize = 0xD24;
const MARKED_AREA_STRIDE: usize = 12;
const MARKED_AREA_MAX: usize = 10;
const MARKED_AREA_TEXT_ID: u32 = 0x2F1A;
const MAP_EFFECT_TEXTS_PTR_OFFSET: usize = 0xA0_4FA0;
const MAP_EFFECT_NAMES_OFFSET: usize = 0x04;
const MAP_EFFECT_HELPS_OFFSET: usize = 0x18;
const MAP_EFFECT_TEXT_MAX_LEN: usize = 0x100;

/// From here on a symbol's effect does nothing.
const FIRST_INEFFECTIVE_EFFECT: i16 = 62;

/// The last thing the player went to is a tile with nobody on it.
pub(crate) static CURSOR_IS_ON_EMPTY_TILE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MarkedArea {
    center: (i32, i32),
    radius: i32,
}

fn distance(from: (i32, i32), to: (i32, i32)) -> i32 {
    (from.0 - to.0).abs() + (from.1 - to.1).abs()
}

unsafe fn marked_areas(base: usize) -> Vec<MarkedArea> {
    let Some((manager, _)) = active_battle_manager(base) else {
        return Vec::new();
    };
    let count = read_i32(manager + MARKED_AREA_COUNT_OFFSET)
        .and_then(|count| usize::try_from(count).ok())
        .filter(|count| *count <= MARKED_AREA_MAX)
        .unwrap_or(0);
    (0..count)
        .filter_map(|index| {
            let entry = manager + MARKED_AREAS_OFFSET + index * MARKED_AREA_STRIDE;
            Some(MarkedArea {
                center: (read_i32(entry)?, read_i32(entry + 4)?),
                radius: read_i32(entry + 8)?,
            })
        })
        .filter(|area| {
            battle_tile_cell_index(area.center.0, area.center.1).is_some()
                && (0..=128).contains(&area.radius)
        })
        .collect()
}

/// The game's own words for a tile that a Netherworld effect is aimed at.
pub(crate) unsafe fn marked_tile_text(base: usize, tile: (i32, i32)) -> Option<String> {
    marked_areas(base)
        .iter()
        .any(|area| distance(area.center, tile) <= area.radius)
        .then(|| {
            localized_ui_string_by_id(base, MARKED_AREA_TEXT_ID)
                .map(|text| normalize_dialogue_message(&text))
                .unwrap_or_else(|| "Within Netherworld Effect Area".to_string())
        })
}

unsafe fn geo_tiles(base: usize) -> Vec<((i32, i32), BattleGeoColor)> {
    let side = |offset| {
        read_i32(base + offset)
            .filter(|side| (1..=BATTLE_GRID_SIDE as i32).contains(side))
            .unwrap_or(BATTLE_GRID_SIDE as i32)
    };
    let (width, height) = (
        side(ROOM_COLLISION_WIDTH_OFFSET),
        side(ROOM_COLLISION_HEIGHT_OFFSET),
    );
    let Some(grid) = read_memory_snapshot(
        base + BATTLE_GEO_PANEL_GRID_OFFSET,
        BATTLE_GRID_SIDE * BATTLE_GRID_SIDE,
    ) else {
        return Vec::new();
    };
    (0..width)
        .flat_map(|x| (0..height).map(move |y| (x, y)))
        .filter_map(|(x, y)| {
            let color = BattleGeoColor::from_runtime(grid[battle_tile_cell_index(x, y)?])?;
            Some(((x, y), color))
        })
        .collect()
}

struct Symbol {
    name: String,
    tile: (i32, i32),
    color: Option<BattleGeoColor>,
    panel: Option<BattleGeoColor>,
    /// `None` for a symbol that only changes the colour.
    effect: Option<String>,
}

fn symbol_text(symbol: &Symbol) -> String {
    let mut text = format!(
        "{} at tile {}, {}",
        symbol.name, symbol.tile.0, symbol.tile.1
    );
    if let Some(effect) = &symbol.effect {
        text.push_str(&format!(", {effect}"));
    }
    match (symbol.panel, symbol.color) {
        (None, _) => text.push_str(", not on a Geo Panel."),
        (Some(panel), Some(color)) if panel != color => text.push_str(&format!(
            ". Destroying it turns {} panels {}.",
            panel.label(),
            color.label()
        )),
        (Some(panel), _) => text.push_str(&format!(", on {}.", panel.label())),
    }
    text
}

/// How many areas of one colour are described before the rest is only counted.
const MAX_AREAS: usize = 4;

/// Splits tiles of one colour into areas whose tiles touch, nearest area first.
fn connected_areas(from: (i32, i32), tiles: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>> {
    let mut left = tiles.iter().copied().collect::<HashSet<_>>();
    let mut areas = Vec::new();
    for start in tiles {
        if !left.remove(start) {
            continue;
        }
        let mut area = vec![*start];
        let mut next = 0;
        while let Some(&(x, y)) = area.get(next) {
            next += 1;
            for tile in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if left.remove(&tile) {
                    area.push(tile);
                }
            }
        }
        area.sort_by_key(|tile| (distance(from, *tile), *tile));
        areas.push(area);
    }
    areas.sort_by_key(|area| (distance(from, area[0]), area[0]));
    areas
}

/// The shape and place of one area. Its nearest tile comes first in the list.
fn area_shape(area: &[(i32, i32)]) -> String {
    let nearest = area[0];
    let (mut low, mut high) = (nearest, nearest);
    for (x, y) in area {
        low = (low.0.min(*x), low.1.min(*y));
        high = (high.0.max(*x), high.1.max(*y));
    }
    let span = format!("{}, {} to {}, {}", low.0, low.1, high.0, high.1);
    let (width, height) = (high.0 - low.0 + 1, high.1 - low.1 + 1);
    if area.len() == 1 {
        format!("at tile {}, {}", nearest.0, nearest.1)
    } else if width == 1 || height == 1 {
        format!("in a line from {span}")
    } else if area.len() as i32 == width * height {
        format!("in a full block from {span}")
    } else {
        format!(
            "spread over {span}, nearest at {}, {}",
            nearest.0, nearest.1
        )
    }
}

fn color_areas_text(from: (i32, i32), tiles: &[(i32, i32)]) -> String {
    let count = tiles.len();
    let noun = if count == 1 { "panel" } else { "panels" };
    let areas = connected_areas(from, tiles);
    if let [area] = areas.as_slice() {
        return format!("{count} {noun} {}", area_shape(area));
    }
    let total = areas.len();
    if total > MAX_AREAS && areas.iter().all(|area| area.len() == 1) {
        let (x, y) = areas[0][0];
        return format!("{count} {noun}, none touching, nearest at tile {x}, {y}");
    }
    let mut text = areas
        .iter()
        .take(MAX_AREAS)
        .map(|area| format!("{} {}", area.len(), area_shape(area)))
        .collect::<Vec<_>>()
        .join("; ");
    if total > MAX_AREAS {
        text.push_str(&format!("; and {} more areas", total - MAX_AREAS));
    }
    format!("{count} {noun} in {total} areas. {text}")
}

/// The colours, nearest first, then the symbols, the Netherworld effect and the
/// marked areas.
fn overview(
    from: (i32, i32),
    tiles: &[((i32, i32), BattleGeoColor)],
    effects: impl Fn(BattleGeoColor) -> Vec<String>,
    symbols: &[Symbol],
    netherworld: Option<&str>,
    areas: &[MarkedArea],
) -> String {
    let mut colors: Vec<(BattleGeoColor, Vec<(i32, i32)>)> = Vec::new();
    for (tile, color) in tiles {
        match colors.iter_mut().find(|entry| entry.0 == *color) {
            Some(entry) => entry.1.push(*tile),
            None => colors.push((*color, vec![*tile])),
        }
    }
    colors.sort_by_key(|(_, tiles)| tiles.iter().map(|tile| distance(from, *tile)).min());

    let mut parts = Vec::new();
    if colors.is_empty() {
        parts.push("No Geo Panels.".to_string());
    }
    for (color, tiles) in colors {
        let effects = effects(color);
        let effects = match effects.len() {
            0 => "no effect".to_string(),
            1 => format!("effect {}", effects[0]),
            _ => format!("effects {}", effects.join(", ")),
        };
        parts.push(format!(
            "{}, {effects}: {}.",
            color.label(),
            color_areas_text(from, &tiles)
        ));
    }
    parts.extend(symbols.iter().map(symbol_text));
    parts.extend(netherworld.map(str::to_string));
    for area in areas {
        let (x, y) = area.center;
        parts.push(match area.radius {
            0 => format!("Netherworld effect area: tile {x}, {y}."),
            1 => format!("Netherworld effect area: within 1 tile of {x}, {y}."),
            radius => format!("Netherworld effect area: within {radius} tiles of {x}, {y}."),
        });
    }
    parts.join(" ")
}

pub(crate) unsafe fn poll_geo_overview(frame: u64) {
    let Ok(base) = module_base() else {
        return;
    };
    if !battle_is_running(base)
        || active_status_page_root(frame).is_some()
        || chara_world_board_is_open(base)
        || !function_key_pressed(VK_G)
    {
        return;
    }
    let Some(snapshot) = current_battle_query_snapshot() else {
        return;
    };
    let units = &snapshot.units;
    let from = read_battle_cursor_tile(base).unwrap_or((snapshot.cursor_x, snapshot.cursor_y));
    let mut symbols = units
        .iter()
        .filter(|unit| unit.geo_symbol && unit.current_hp > 0)
        .map(|unit| Symbol {
            name: battle_geo_symbol_name(unit).unwrap_or_else(|| "Geo Symbol".to_string()),
            tile: (unit.tile_x, unit.tile_y),
            color: unit.geo_color,
            panel: read_battle_geo_panel_color(base, unit.tile_x, unit.tile_y),
            effect: battle_geo_symbol_effect(base, unit.geo_effect_id),
        })
        .collect::<Vec<_>>();
    symbols.sort_by_key(|symbol| distance(from, symbol.tile));
    let message = overview(
        from,
        &geo_tiles(base),
        |color| battle_geo_panel_effect_names(base, units, color),
        &symbols,
        netherworld_effect_text(base).as_deref(),
        &marked_areas(base),
    );
    let message = match item_world_battle_text(base) {
        Some(item) => format!("{item} {message}"),
        None => message,
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "geo_overview frame={frame} from={from:?} speech={spoken} message={message:?}"
    ));
}

/// The Netherworld effect that is active in this battle, with its explanation.
unsafe fn netherworld_effect_text(base: usize) -> Option<String> {
    let record = active_map_effect_record(base)?;
    let texts = read_usize(base + MAP_EFFECT_TEXTS_PTR_OFFSET).filter(|texts| *texts >= 0x10000)?;
    let language = battle_selected_language(base);
    let text = |first: usize| {
        let offset = usize::try_from(read_i32(record + first + language * 4)?).ok()?;
        read_utf8_c_string(texts.checked_add(offset)?, MAP_EFFECT_TEXT_MAX_LEN)
            .map(|text| normalize_dialogue_message(&text))
            .filter(|text| !text.is_empty())
    };
    let name = text(MAP_EFFECT_NAMES_OFFSET)?;
    let name = name.trim_end_matches('.');
    Some(match text(MAP_EFFECT_HELPS_OFFSET) {
        Some(help) => format!("Netherworld effect {name}: {help}"),
        None => format!("Netherworld effect {name}."),
    })
}

/// The colour under the cursor with every effect explained, for F12.
pub(crate) unsafe fn geo_panel_detail(snapshot: &BattleProbeSnapshot) -> Option<String> {
    let base = module_base().ok()?;
    // After F11 or a jump to a unit, F12 belongs to that unit.
    if !CURSOR_IS_ON_EMPTY_TILE.load(Ordering::SeqCst) || !snapshot.hovered_slots.is_empty() {
        return None;
    }
    let color = read_battle_geo_panel_color(base, snapshot.cursor_x, snapshot.cursor_y)?;
    let effects = battle_geo_panel_effects(base, &snapshot.units, color);
    if effects.is_empty() {
        return None;
    }
    let effects = effects
        .into_iter()
        .filter_map(|id| {
            let name = battle_geo_effect_name(base, id)?;
            Some(match battle_geo_effect_help(base, id) {
                Some(help) => format!("{name}: {help}"),
                None => format!("{name}."),
            })
        })
        .collect::<Vec<_>>();
    Some(format!(
        "{} Geo Panel. {}",
        color.label(),
        effects.join(" ")
    ))
}

/// The effect of a symbol, or that it has none any more.
pub(crate) unsafe fn battle_geo_symbol_effect(base: usize, effect_id: i16) -> Option<String> {
    if effect_id >= FIRST_INEFFECTIVE_EFFECT {
        return Some("ineffective".to_string());
    }
    battle_geo_effect_name(base, effect_id)
}

/// Pairs of effects that share a name, one raising and one lowering.
pub(crate) fn geo_effect_direction(effect_id: i16) -> Option<&'static str> {
    match effect_id {
        5 | 7 | 21 | 25 | 27 | 29 | 45 => Some("up"),
        6 | 8 | 22 | 26 | 28 | 30 | 46 => Some("down"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overview_starts_with_the_nearest_colour() {
        let tiles = [
            ((9, 9), BattleGeoColor::Red),
            ((2, 1), BattleGeoColor::Blue),
            ((1, 1), BattleGeoColor::Blue),
        ];
        let symbols = [
            Symbol {
                name: "Red Geo Symbol".to_string(),
                tile: (1, 1),
                color: Some(BattleGeoColor::Red),
                panel: Some(BattleGeoColor::Blue),
                effect: Some("ATK up".to_string()),
            },
            Symbol {
                name: "Red Geo Symbol".to_string(),
                tile: (5, 5),
                color: Some(BattleGeoColor::Red),
                panel: None,
                effect: Some("EXP".to_string()),
            },
        ];
        let areas = [MarkedArea {
            center: (4, 4),
            radius: 2,
        }];
        let effects = |color| match color {
            BattleGeoColor::Blue => vec!["ATK up".to_string()],
            _ => Vec::new(),
        };
        assert_eq!(
            overview(
                (0, 0),
                &tiles,
                effects,
                &symbols,
                Some("Netherworld effect Bombing Run: Deals random damage."),
                &areas
            ),
            "Blue, effect ATK up: 2 panels in a line from 1, 1 to 2, 1. \
             Red, no effect: 1 panel at tile 9, 9. \
             Red Geo Symbol at tile 1, 1, ATK up. Destroying it turns Blue panels Red. \
             Red Geo Symbol at tile 5, 5, EXP, not on a Geo Panel. \
             Netherworld effect Bombing Run: Deals random damage. \
             Netherworld effect area: within 2 tiles of 4, 4."
        );
        assert_eq!(
            overview((0, 0), &[], |_| Vec::new(), &[], None, &[]),
            "No Geo Panels."
        );
    }

    #[test]
    fn areas_of_one_colour_are_told_apart() {
        let block = [(3, 3), (3, 4), (4, 3), (4, 4)];
        assert_eq!(
            color_areas_text((0, 0), &block),
            "4 panels in a full block from 3, 3 to 4, 4"
        );
        // Tiles that only touch at a corner are separate areas.
        assert_eq!(
            color_areas_text((9, 9), &[(1, 1), (8, 8), (8, 7), (7, 8)]),
            "4 panels in 2 areas. 3 spread over 7, 7 to 8, 8, nearest at 8, 8; 1 at tile 1, 1"
        );
        let scattered = [(1, 1), (3, 1), (5, 1), (7, 1), (9, 1)];
        assert_eq!(
            color_areas_text((6, 2), &scattered),
            "5 panels, none touching, nearest at tile 5, 1"
        );
    }
}
