//! Battle grid, terrain and Geo Panels.

use super::*;

pub(crate) const BATTLE_MANAGER_ACTION_PTR_OFFSET: usize = 0xA8;

pub(crate) const BATTLE_MANAGER_HEADER_OFFSET: usize = 0x80;

pub(crate) const BATTLE_STATE_GLOBAL_OFFSET: usize = 0x07B2_474C;

pub(crate) const BATTLE_INPUT_FLAG_GLOBAL_OFFSET: usize = 0x07A6_9F29;

pub(crate) const BATTLE_GEO_PANEL_GRID_OFFSET: usize = 0x04E0_24EC;

pub(crate) const BATTLE_GEO_EFFECT_TABLE_PTR_OFFSET: usize = 0x00A0_3838;

pub(crate) const BATTLE_GEO_EFFECT_TABLE_COUNT_OFFSET: usize = 0x00A0_3840;

pub(crate) const BATTLE_GEO_EFFECT_RECORD_STRIDE: usize = 0x328;

pub(crate) const BATTLE_GEO_EFFECT_ENGLISH_NAME_OFFSET: usize = 0x30;

pub(crate) const BATTLE_GEO_EFFECT_NAME_SIZE: usize = 0x2C;

const GEO_ENTRY_ALLOWED_FUNCTION_OFFSET: usize = 0x1D_10F0;
const FIRST_GEO_ENTRY_REFUSAL_TEXT_ID: u32 = 0x2F1C;

const BATTLE_GEO_EFFECT_HELP_BASE_OFFSET: usize = 0xE0;
const BATTLE_GEO_EFFECT_HELP_STRIDE: usize = 0x74;
/// The game completes its English explanations with the word "Panel".
const PANEL_STRING_ID: u32 = 0x2780;

pub(crate) const BATTLE_GEO_EFFECT_MAX_ID: i16 = 61;

pub(crate) const BATTLE_MOVEMENT_RANGE_FUNCTION_OFFSET: usize = 0x15_7D90;

pub(crate) const BATTLE_ACTOR_WORLD_HEIGHT_OFFSET: usize = 0x0C;

pub(crate) const BATTLE_ACTOR_FLAG_BLOCK_OFFSET: usize = 0x2E0;

pub(crate) const BATTLE_ACTOR_GEO_SYMBOL_FLAG_OFFSET: usize = 0xB6C;

pub(crate) const BATTLE_ACTOR_GEO_COLOR_OFFSET: usize = 0xBB2;

pub(crate) const BATTLE_ACTOR_GEO_EFFECT_ID_OFFSET: usize = 0xBB4;

pub(crate) const BATTLE_CHARACTER_CLASS_ID_OFFSET: usize = 0x2E0A;

pub(crate) const BATTLE_CHARACTER_REVENGE_GAUGE_OFFSET: usize = 0x35BC;

pub(crate) type BattleMovementRangeFn = unsafe extern "system" fn(usize) -> i32;

const BATTLE_CAN_STAND_ON_FUNCTION_OFFSET: usize = 0x4C_ED90;
type BattleCanStandOnFn = unsafe extern "system" fn(usize, usize) -> u8;

/// Link to the unit below in a tower, negative for the one at the bottom.
const BATTLE_ACTOR_CARRIER_OFFSET: usize = 0x2EE;

/// Surface value of a tile that a unit already stands on.
const BATTLE_SURFACE_UNIT: u8 = 0xFD;

/// What somebody on a tile means for a unit that wants to move there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleMoveOccupant {
    /// Nobody, or something that can share the tile.
    None,
    /// Moving there makes or extends a tower.
    Tower,
    Blocking,
}

/// Asks the game whether the active unit may end its move on the units at a
/// tile, the same way the game does when a move is confirmed.
pub(crate) unsafe fn battle_move_occupant(
    base: usize,
    units: &[BattleUnitProbe],
    active_unit: i32,
    occupant_slot: Option<usize>,
    surface: u8,
    movement: i32,
    base_panel: bool,
) -> BattleMoveOccupant {
    let Some(occupant_slot) = occupant_slot else {
        return BattleMoveOccupant::None;
    };
    if i32::from(surface) <= movement {
        return BattleMoveOccupant::None;
    }
    if surface != BATTLE_SURFACE_UNIT || base_panel {
        return BattleMoveOccupant::Blocking;
    }
    let actor = |slot: usize| {
        units
            .iter()
            .find(|unit| unit.slot == slot)
            .map(|unit| unit.actor)
            .filter(|actor| *actor >= 0x10000 && is_readable_range(*actor, HUB_ACTOR_STRIDE))
    };
    let can_stand = || {
        let mover = actor(usize::try_from(active_unit).ok()?)?;
        let mut bottom = actor(occupant_slot)?;
        for _ in 0..units.len() {
            let Ok(below) =
                usize::try_from(read_i16(bottom.checked_add(BATTLE_ACTOR_CARRIER_OFFSET)?)?)
            else {
                let function: BattleCanStandOnFn =
                    std::mem::transmute(base.checked_add(BATTLE_CAN_STAND_ON_FUNCTION_OFFSET)?);
                return Some(function(mover, bottom) != 0);
            };
            bottom = actor(below)?;
        }
        None
    };
    if can_stand() == Some(true) {
        BattleMoveOccupant::Tower
    } else {
        BattleMoveOccupant::Blocking
    }
}

pub(crate) static BATTLE_QUERY_MANAGER: AtomicUsize = AtomicUsize::new(0);

pub(crate) static BATTLE_ADVANCED_EXPLORATION: AtomicBool = AtomicBool::new(false);

pub(crate) static BATTLE_UNIT_PROBE_CACHE: OnceLock<Mutex<Option<BattleUnitProbeCache>>> =
    OnceLock::new();

pub(crate) static BATTLE_MOVEMENT_RANGE_CACHE: OnceLock<Mutex<Option<BattleMovementRangeCache>>> =
    OnceLock::new();

pub(crate) fn battle_tile_cell_index(tile_x: i32, tile_y: i32) -> Option<usize> {
    if tile_x < 0
        || tile_y < 0
        || tile_x as usize >= BATTLE_GRID_SIDE
        || tile_y as usize >= BATTLE_GRID_SIDE
    {
        return None;
    }
    (tile_x as usize)
        .checked_mul(BATTLE_GRID_SIDE)?
        .checked_add(tile_y as usize)
}

pub(crate) unsafe fn read_battle_tile_height(base: usize, tile_x: i32, tile_y: i32) -> Option<i16> {
    let cell = battle_tile_cell_index(tile_x, tile_y)?;
    read_i16(
        base.checked_add(BATTLE_TILE_HEIGHT_OFFSET)?
            .checked_add(cell.checked_mul(2)?)?,
    )
}

pub(crate) unsafe fn read_battle_tile_byte(
    base: usize,
    grid_offset: usize,
    tile_x: i32,
    tile_y: i32,
) -> Option<u8> {
    let cell = battle_tile_cell_index(tile_x, tile_y)?;
    read_u8(base.checked_add(grid_offset)?.checked_add(cell)?)
}

pub(crate) unsafe fn read_battle_geo_panel_color(
    base: usize,
    tile_x: i32,
    tile_y: i32,
) -> Option<BattleGeoColor> {
    BattleGeoColor::from_runtime(read_battle_tile_byte(
        base,
        BATTLE_GEO_PANEL_GRID_OFFSET,
        tile_x,
        tile_y,
    )?)
}

pub(crate) fn battle_geo_panel_effect_ids(
    units: &[BattleUnitProbe],
    color: BattleGeoColor,
    symbol_panel_colors: &[(usize, BattleGeoColor)],
) -> Vec<i16> {
    let mut effect_ids = units
        .iter()
        .filter(|unit| {
            unit.geo_symbol
                && unit.current_hp > 0
                && (1..=BATTLE_GEO_EFFECT_MAX_ID).contains(&unit.geo_effect_id)
                && symbol_panel_colors
                    .iter()
                    .any(|(slot, panel_color)| *slot == unit.slot && *panel_color == color)
        })
        .map(|unit| unit.geo_effect_id)
        .collect::<Vec<_>>();
    effect_ids.sort_unstable();
    effect_ids.dedup();
    effect_ids
}

unsafe fn battle_geo_effect_record(base: usize, effect_id: i16) -> Option<usize> {
    if !(1..=BATTLE_GEO_EFFECT_MAX_ID).contains(&effect_id) {
        return None;
    }
    let table = read_usize(base.checked_add(BATTLE_GEO_EFFECT_TABLE_PTR_OFFSET)?)?;
    let count = read_i32(base.checked_add(BATTLE_GEO_EFFECT_TABLE_COUNT_OFFSET)?)?;
    if table < 0x10000 || count <= 0 || count > 512 || i32::from(effect_id) > count {
        return None;
    }
    let record = table.checked_add(
        usize::try_from(effect_id - 1)
            .ok()?
            .checked_mul(BATTLE_GEO_EFFECT_RECORD_STRIDE)?,
    )?;
    if !is_readable_range(record, BATTLE_GEO_EFFECT_RECORD_STRIDE)
        || read_i32(record) != Some(i32::from(effect_id))
    {
        return None;
    }
    Some(record)
}

pub(crate) unsafe fn battle_geo_effect_name(base: usize, effect_id: i16) -> Option<String> {
    let record = battle_geo_effect_record(base, effect_id)?;
    let mut name = read_c_string(
        record.checked_add(BATTLE_GEO_EFFECT_ENGLISH_NAME_OFFSET)?,
        BATTLE_GEO_EFFECT_NAME_SIZE,
    )
    .map(|name| normalize_dialogue_message(&name))?;
    if name.is_empty() {
        return None;
    }
    if let Some(direction) = geo_effect_direction(effect_id) {
        name.push(' ');
        name.push_str(direction);
    }
    Some(name)
}

/// The game's explanation of a Geo effect.
pub(crate) unsafe fn battle_geo_effect_help(base: usize, effect_id: i16) -> Option<String> {
    let record = battle_geo_effect_record(base, effect_id)?;
    let language = battle_selected_language(base);
    let help = read_utf8_c_string(
        record + BATTLE_GEO_EFFECT_HELP_BASE_OFFSET + language * BATTLE_GEO_EFFECT_HELP_STRIDE,
        BATTLE_GEO_EFFECT_HELP_STRIDE,
    )
    .map(|help| normalize_dialogue_message(&help))
    .filter(|help| !help.is_empty())?;
    let panel = (language == 1)
        .then(|| localized_ui_string_by_id(base, PANEL_STRING_ID))
        .flatten();
    Some(complete_geo_effect_help(&help, panel.as_deref()))
}

pub(crate) fn complete_geo_effect_help(help: &str, panel: Option<&str>) -> String {
    match panel {
        Some(panel) if !help.ends_with('.') => format!("{help} {}.", panel.trim()),
        _ => help.to_string(),
    }
}

/// The effects that work on every panel of a colour.
pub(crate) unsafe fn battle_geo_panel_effects(
    base: usize,
    units: &[BattleUnitProbe],
    color: BattleGeoColor,
) -> Vec<i16> {
    let symbol_panel_colors = units
        .iter()
        .filter(|unit| {
            unit.geo_symbol
                && unit.current_hp > 0
                && (1..=BATTLE_GEO_EFFECT_MAX_ID).contains(&unit.geo_effect_id)
        })
        .filter_map(|unit| {
            read_battle_geo_panel_color(base, unit.tile_x, unit.tile_y)
                .map(|panel_color| (unit.slot, panel_color))
        })
        .collect::<Vec<_>>();
    battle_geo_panel_effect_ids(units, color, &symbol_panel_colors)
        .into_iter()
        .collect()
}

pub(crate) unsafe fn battle_geo_panel_effect_names(
    base: usize,
    units: &[BattleUnitProbe],
    color: BattleGeoColor,
) -> Vec<String> {
    let mut names = battle_geo_panel_effects(base, units, color)
        .into_iter()
        .filter_map(|effect_id| battle_geo_effect_name(base, effect_id))
        .collect::<Vec<_>>();
    names.sort();
    names.dedup();
    names
}

/// The game's own reason why a Geo effect keeps a unit off a tile. The game
/// shows it while a unit chooses where to move.
pub(crate) unsafe fn geo_entry_refusal(
    base: usize,
    unit: &BattleUnitProbe,
    (x, y): (i32, i32),
) -> Option<String> {
    // Without a panel there is nothing to ask.
    read_battle_geo_panel_color(base, x, y)?;
    type EntryAllowedFn = unsafe extern "system" fn(usize, i32, i32, *mut i32) -> i32;
    let allowed: EntryAllowedFn =
        std::mem::transmute(base.checked_add(GEO_ENTRY_ALLOWED_FUNCTION_OFFSET)?);
    let mut reason = 0i32;
    if allowed(unit.actor, x, y, &mut reason) != 0 {
        return None;
    }
    let id = geo_entry_refusal_text_id(reason)?;
    localized_ui_string_by_id(base, id).map(|text| normalize_dialogue_message(&text))
}

pub(crate) fn geo_entry_refusal_text_id(reason: i32) -> Option<u32> {
    (1..=6)
        .contains(&reason)
        .then(|| FIRST_GEO_ENTRY_REFUSAL_TEXT_ID + reason as u32 - 1)
}

pub(crate) fn format_battle_geo_panel_description(
    color: BattleGeoColor,
    effects: &[String],
) -> String {
    let mut message = format!("{} Geo Panel.", color.label());
    if !effects.is_empty() {
        message.push_str(if effects.len() == 1 {
            " Effect: "
        } else {
            " Effects: "
        });
        message.push_str(&effects.join(", "));
        message.push('.');
    }
    message
}

pub(crate) fn battle_geo_symbol_name(unit: &BattleUnitProbe) -> Option<String> {
    if !unit.geo_symbol {
        return None;
    }
    match (unit.geo_effect_id, unit.geo_color) {
        (0, Some(color)) => Some(format!("Change {} Geo Symbol", color.label())),
        (_, Some(color)) => Some(format!("{} Geo Symbol", color.label())),
        _ => Some("Geo Symbol".to_string()),
    }
}

pub(crate) unsafe fn read_battle_movement_range(
    base: usize,
    units: &[BattleUnitProbe],
    active_unit: i32,
) -> Option<i32> {
    let unit = (active_unit >= 0)
        .then_some(active_unit as usize)
        .and_then(|slot| units.iter().find(|unit| unit.slot == slot))?;
    if unit.actor < 0x10000 || !is_readable_range(unit.actor, HUB_ACTOR_CHARACTER_PTR_OFFSET + 8) {
        return None;
    }
    let function: BattleMovementRangeFn =
        std::mem::transmute(base.checked_add(BATTLE_MOVEMENT_RANGE_FUNCTION_OFFSET)?);
    let movement = function(unit.actor);
    (0..=0x7F).contains(&movement).then_some(movement)
}

pub(crate) unsafe fn battle_movement_range(
    base: usize,
    manager: usize,
    units: &[BattleUnitProbe],
    active_unit: i32,
    refresh: bool,
) -> Option<i32> {
    if !refresh {
        if let Ok(cache) = BATTLE_MOVEMENT_RANGE_CACHE
            .get_or_init(|| Mutex::new(None))
            .lock()
        {
            if let Some(cached) = *cache {
                if cached.manager == manager && cached.active_unit == active_unit {
                    return Some(cached.movement);
                }
            }
        }
    }

    let movement = read_battle_movement_range(base, units, active_unit)?;
    if let Ok(mut cache) = BATTLE_MOVEMENT_RANGE_CACHE
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *cache = Some(BattleMovementRangeCache {
            manager,
            active_unit,
            movement,
        });
    }
    Some(movement)
}

pub(crate) fn format_battle_movement_accessibility(
    path_cost: u8,
    movement: i32,
    surface: u8,
    occupant: BattleMoveOccupant,
    current_position: bool,
    narration: BattleTileNarration,
    announce_range: bool,
) -> Option<String> {
    if !(0..=0x7F).contains(&movement) {
        return None;
    }
    let advanced = narration == BattleTileNarration::Advanced;
    if current_position {
        return Some(if advanced || announce_range {
            format!("Current position. Move {}.", movement)
        } else {
            "Current position.".to_string()
        });
    }
    if path_cost == u8::MAX || surface == 0xFE {
        return Some(if advanced {
            format!("No movement path. Move {}.", movement)
        } else {
            "No movement path.".to_string()
        });
    }

    let cost = path_cost as i32;
    if occupant != BattleMoveOccupant::None {
        if cost > movement {
            return Some(if advanced {
                format!(
                    "Occupied and out of movement range. Cost {} of {}.",
                    cost, movement
                )
            } else {
                format!("Occupied and out of movement range by {}.", cost - movement)
            });
        }
        if occupant == BattleMoveOccupant::Tower {
            return Some(if advanced {
                format!("Forms a tower. Cost {} of {}.", cost, movement)
            } else if cost == movement {
                "Forms a tower; at movement limit.".to_string()
            } else {
                format!("Forms a tower. {} Move remaining.", movement - cost)
            });
        }
        return Some(if advanced {
            format!("Occupied; cannot stop here. Cost {} of {}.", cost, movement)
        } else {
            "Occupied; cannot stop here.".to_string()
        });
    }
    if cost > movement {
        return Some(if advanced {
            format!("Out of movement range. Cost {} of {}.", cost, movement)
        } else {
            format!("Out of movement range by {}.", cost - movement)
        });
    }
    if advanced {
        Some(format!("Reachable. Cost {} of {}.", cost, movement))
    } else if cost == movement {
        Some("Reachable; at movement limit.".to_string())
    } else {
        Some(format!("Reachable. {} Move remaining.", movement - cost))
    }
}

pub(crate) fn battle_accessible_elevation(tile_height: i16) -> Option<i32> {
    (tile_height != i16::MIN).then_some(-(tile_height as i32))
}

pub(crate) fn format_battle_elevation(
    tile_height: Option<i16>,
    origin_height: Option<i16>,
) -> Option<String> {
    let elevation = battle_accessible_elevation(tile_height?)?;
    let Some(origin) = origin_height.and_then(battle_accessible_elevation) else {
        return Some(format!("Elevation {}.", elevation));
    };
    let difference = elevation - origin;
    if difference > 0 {
        Some(format!(
            "Elevation {}, {} above active unit.",
            elevation, difference
        ))
    } else if difference < 0 {
        Some(format!(
            "Elevation {}, {} below active unit.",
            elevation,
            difference.abs()
        ))
    } else {
        Some(format!("Elevation {}.", elevation))
    }
}

pub(crate) unsafe fn read_battle_unit_probes_uncached(base: usize) -> Vec<BattleUnitProbe> {
    let tile_size = read_f32_scalar_at(base.saturating_add(BATTLE_TILE_WORLD_SIZE_OFFSET))
        .filter(|value| value.is_finite() && value.abs() >= 0.001)
        .unwrap_or(12.0);
    let pool = base.saturating_add(HUB_ACTOR_POOL_OFFSET);
    let pool_len = HUB_ACTOR_POOL_COUNT.saturating_mul(HUB_ACTOR_STRIDE);
    if !is_readable_range(pool, pool_len) {
        return Vec::new();
    }
    let tile_height_grid = base.saturating_add(BATTLE_TILE_HEIGHT_OFFSET);
    let tile_height_grid_len = BATTLE_GRID_SIDE
        .saturating_mul(BATTLE_GRID_SIDE)
        .saturating_mul(std::mem::size_of::<i16>());
    let tile_height_grid_readable = is_readable_range(tile_height_grid, tile_height_grid_len);
    let mut units = Vec::new();
    for slot in 0..HUB_ACTOR_POOL_COUNT {
        let actor = pool.saturating_add(slot.saturating_mul(HUB_ACTOR_STRIDE));
        if ptr::read_unaligned(actor.saturating_add(HUB_ACTOR_ACTIVE_OFFSET) as *const u8) == 0 {
            continue;
        }
        let character = ptr::read_unaligned(
            actor.saturating_add(HUB_ACTOR_CHARACTER_PTR_OFFSET) as *const usize
        );
        let character_readable = character >= 0x10000
            && is_readable_range(character, BATTLE_CHARACTER_FACTION_OFFSET.saturating_add(1));
        let world_x =
            ptr::read_unaligned(actor.saturating_add(BATTLE_ACTOR_WORLD_X_OFFSET) as *const f32);
        let world_height = ptr::read_unaligned(
            actor.saturating_add(BATTLE_ACTOR_WORLD_HEIGHT_OFFSET) as *const f32,
        );
        let world_y =
            ptr::read_unaligned(actor.saturating_add(BATTLE_ACTOR_WORLD_Y_OFFSET) as *const f32);
        let tile_x = battle_world_to_tile(world_x, tile_size);
        let tile_y = battle_world_to_tile(world_y, tile_size);
        let facing_angle = ptr::read_unaligned(
            actor.saturating_add(BATTLE_ACTOR_FACING_ANGLE_OFFSET) as *const i16,
        );
        let mut flag_block = [u64::MAX; 4];
        for (index, value) in flag_block.iter_mut().enumerate() {
            *value = ptr::read_unaligned(
                actor
                    .saturating_add(BATTLE_ACTOR_FLAG_BLOCK_OFFSET)
                    .saturating_add(index * 8) as *const u64,
            );
        }
        let tile_height = battle_tile_cell_index(tile_x, tile_y)
            .filter(|_| tile_height_grid_readable)
            .map(|cell| {
                ptr::read_unaligned(
                    tile_height_grid.saturating_add(cell.saturating_mul(2)) as *const i16
                )
            })
            .unwrap_or(i16::MIN);
        let geo_symbol = ptr::read_unaligned(
            actor.saturating_add(BATTLE_ACTOR_GEO_SYMBOL_FLAG_OFFSET) as *const i32,
        ) != 0;
        let geo_color_index =
            ptr::read_unaligned(actor.saturating_add(BATTLE_ACTOR_GEO_COLOR_OFFSET) as *const i16);
        let geo_color = if geo_symbol && (0..=5).contains(&geo_color_index) {
            BattleGeoColor::from_runtime((geo_color_index + 1) as u8)
        } else {
            None
        };
        let geo_effect_id = if geo_symbol {
            ptr::read_unaligned(
                actor.saturating_add(BATTLE_ACTOR_GEO_EFFECT_ID_OFFSET) as *const i16
            )
        } else {
            i16::MIN
        };
        units.push(BattleUnitProbe {
            slot,
            actor,
            character,
            character_id: if character_readable {
                ptr::read_unaligned(character.saturating_add(HUB_CHARACTER_ID_OFFSET) as *const i32)
            } else {
                ptr::read_unaligned(
                    actor.saturating_add(HUB_ACTOR_FALLBACK_CHARACTER_ID_OFFSET) as *const i32
                )
            },
            class_id: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_CLASS_ID_OFFSET) as *const i16
                )
            } else {
                i16::MIN
            },
            faction: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_FACTION_OFFSET) as *const u8
                )
            } else {
                u8::MAX
            },
            level: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_LEVEL_OFFSET) as *const i16
                )
            } else {
                i16::MIN
            },
            throw_range: if character_readable {
                ptr::read_unaligned(character.saturating_add(CHARACTER_THROW_OFFSET) as *const u8)
            } else {
                u8::MAX
            },
            world_bits: [world_x.to_bits(), world_height.to_bits(), world_y.to_bits()],
            tile_x,
            tile_y,
            tile_height,
            facing_angle,
            geo_symbol,
            geo_color,
            geo_effect_id,
            flag_block,
            current_hp: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_CURRENT_HP_OFFSET) as *const i64
                )
            } else {
                i64::MIN
            },
            max_hp: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_MAX_HP_OFFSET) as *const i64
                )
            } else {
                i64::MIN
            },
            current_sp: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_CURRENT_SP_OFFSET) as *const i64
                )
            } else {
                i64::MIN
            },
            max_sp: if character_readable {
                ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_MAX_SP_OFFSET) as *const i64
                )
            } else {
                i64::MIN
            },
            revenge_gauge: if character_readable
                && is_readable_range(
                    character.saturating_add(BATTLE_CHARACTER_REVENGE_GAUGE_OFFSET),
                    std::mem::size_of::<i16>(),
                ) {
                let value = ptr::read_unaligned(
                    character.saturating_add(BATTLE_CHARACTER_REVENGE_GAUGE_OFFSET) as *const i16,
                );
                if (0..=10_000).contains(&value) {
                    value
                } else {
                    i16::MIN
                }
            } else {
                i16::MIN
            },
            conditions: if character_readable {
                read_battle_conditions(base, character)
            } else {
                0
            },
        });
    }
    units
}

pub(crate) unsafe fn build_battle_unit_probes(
    base: usize,
    manager: usize,
    cursor: Option<(i32, i32)>,
    max_age_frames: u64,
) -> (Arc<Vec<BattleUnitProbe>>, Vec<usize>) {
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let cached = BATTLE_UNIT_PROBE_CACHE
        .get_or_init(|| Mutex::new(None))
        .lock()
        .ok()
        .and_then(|cache| {
            cache
                .as_ref()
                .filter(|cache| {
                    cache.base == base
                        && cache.manager == manager
                        && frame.saturating_sub(cache.frame) <= max_age_frames
                })
                .map(|cache| Arc::clone(&cache.units))
        });
    let units = if let Some(cached) = cached {
        cached
    } else {
        let units = Arc::new(read_battle_unit_probes_uncached(base));
        if let Ok(mut cache) = BATTLE_UNIT_PROBE_CACHE
            .get_or_init(|| Mutex::new(None))
            .lock()
        {
            *cache = Some(BattleUnitProbeCache {
                frame,
                base,
                manager,
                units: Arc::clone(&units),
            });
        }
        units
    };
    let hovered_slots = cursor
        .map(|(cursor_x, cursor_y)| battle_unit_slots_at_tile(&units, cursor_x, cursor_y))
        .unwrap_or_default();
    (units, hovered_slots)
}

pub(crate) fn empty_battle_grid_probe() -> BattleGridProbe {
    BattleGridProbe {
        pointer: 0,
        hash: 0,
        histogram: Vec::new(),
        samples: Vec::new(),
    }
}

pub(crate) unsafe fn build_battle_probe_snapshot(
    base: usize,
    root: usize,
    include_diagnostics: bool,
) -> Option<BattleProbeSnapshot> {
    let cursor_world_x =
        read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET))?;
    let cursor_world_height =
        read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_HEIGHT_GLOBAL_OFFSET))
            .unwrap_or(f32::NAN);
    let cursor_world_y =
        read_f32_scalar_at(base.saturating_add(BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET))?;
    let tile_size = read_f32_scalar_at(base.saturating_add(BATTLE_TILE_WORLD_SIZE_OFFSET))
        .filter(|value| value.is_finite() && value.abs() >= 0.001)
        .unwrap_or(12.0);
    let cursor_x = battle_world_to_tile(cursor_world_x, tile_size);
    let cursor_y = battle_world_to_tile(cursor_world_y, tile_size);

    let cursor_cell = if cursor_x >= 0
        && cursor_y >= 0
        && (cursor_x as usize) < BATTLE_GRID_SIDE
        && (cursor_y as usize) < BATTLE_GRID_SIDE
    {
        Some((cursor_x as usize) * BATTLE_GRID_SIDE + cursor_y as usize)
    } else {
        None
    };
    let cursor_height = cursor_cell
        .and_then(|cell| {
            read_i16(
                base.saturating_add(BATTLE_TILE_HEIGHT_OFFSET)
                    .saturating_add(cell * 2),
            )
        })
        .unwrap_or(i16::MIN);
    let tile_flags = cursor_cell
        .and_then(|cell| read_u8(base.saturating_add(BATTLE_TILE_FLAGS_OFFSET + cell)))
        .unwrap_or(u8::MAX);

    let (units, hovered_slots) =
        build_battle_unit_probes(base, root, Some((cursor_x, cursor_y)), 0);

    let active_state = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    let active_unit = if active_state >= 0x10000 {
        read_i32(active_state.saturating_add(BATTLE_ACTIVE_UNIT_INDEX_OFFSET)).unwrap_or(-1)
    } else {
        -1
    };
    let action = read_usize(root.saturating_add(BATTLE_MANAGER_ACTION_PTR_OFFSET)).unwrap_or(0);
    let resolution_first_source = if action >= 0x10000 {
        read_i16(action).unwrap_or(-1)
    } else {
        -1
    };
    let resolution_source_count = if action >= 0x10000 {
        read_i16(action.saturating_add(BATTLE_RESOLUTION_SOURCE_COUNT_OFFSET)).unwrap_or(-1)
    } else {
        -1
    };
    let resolution_first_target = if action >= 0x10000 {
        read_i16(action.saturating_add(BATTLE_RESOLUTION_TARGET_ROWS_OFFSET)).unwrap_or(-1)
    } else {
        -1
    };
    let resolution_target_count = if action >= 0x10000 {
        read_i16(action.saturating_add(BATTLE_RESOLUTION_TARGET_COUNT_OFFSET)).unwrap_or(-1)
    } else {
        -1
    };
    let resolution_action_id = if action >= 0x10000 {
        read_i32(action.saturating_add(BATTLE_RESOLUTION_ACTION_ID_OFFSET)).unwrap_or(i32::MIN)
    } else {
        i32::MIN
    };
    let resolution_action_record = if action >= 0x10000 {
        read_usize(action.saturating_add(BATTLE_RESOLUTION_ACTION_RECORD_PTR_OFFSET)).unwrap_or(0)
    } else {
        0
    };
    let mut resolution_tail = [u32::MAX; 8];
    if action >= 0x10000 {
        for (index, field) in resolution_tail.iter_mut().enumerate() {
            *field = read_u32(
                action
                    .saturating_add(BATTLE_RESOLUTION_TAIL_OFFSET)
                    .saturating_add(index * 4),
            )
            .unwrap_or(u32::MAX);
        }
    }
    let manager_header = read_byte_block::<64>(root.saturating_add(BATTLE_MANAGER_HEADER_OFFSET))?;
    let (grid, tile_flags_grid) = if include_diagnostics {
        (
            build_battle_manager_grid_probe(root),
            build_battle_tile_flags_grid_probe(base),
        )
    } else {
        (empty_battle_grid_probe(), empty_battle_grid_probe())
    };
    let manager_kind =
        read_i32(root.saturating_add(BATTLE_MANAGER_KIND_OFFSET)).unwrap_or(i32::MIN);

    Some(BattleProbeSnapshot {
        root,
        cursor_x,
        cursor_y,
        cursor_world_bits: [
            cursor_world_x.to_bits(),
            cursor_world_height.to_bits(),
            cursor_world_y.to_bits(),
        ],
        cursor_height,
        tile_flags,
        tile_flags_grid,
        active_state,
        manager_kind,
        active_unit,
        previous_unit: read_i32(root.saturating_add(BATTLE_PREVIOUS_UNIT_INDEX_OFFSET))
            .unwrap_or(-1),
        action,
        resolution_first_source,
        resolution_source_count,
        resolution_first_target,
        resolution_target_count,
        resolution_action_id,
        resolution_action_record,
        resolution_tail,
        manager_header,
        scene_kind: read_u8(base.saturating_add(GAME_SCENE_KIND_GLOBAL_OFFSET)).unwrap_or(u8::MAX),
        base_panel: battle_cursor_is_base_panel(root, cursor_x, cursor_y),
        hovered_slots,
        camera_preset: read_i32(base.saturating_add(BATTLE_CAMERA_PRESET_GLOBAL_OFFSET))
            .unwrap_or(i32::MIN),
        state_global: read_i32(base.saturating_add(BATTLE_STATE_GLOBAL_OFFSET)).unwrap_or(i32::MIN),
        input_flag: read_u8(base.saturating_add(BATTLE_INPUT_FLAG_GLOBAL_OFFSET))
            .unwrap_or(u8::MAX),
        grid,
        units,
    })
}

pub(crate) unsafe fn current_battle_query_snapshot() -> Option<BattleProbeSnapshot> {
    let Ok(base) = module_base() else {
        BATTLE_QUERY_MANAGER.store(0, Ordering::SeqCst);
        BATTLE_QUERY_SELECTED_SLOT.store(usize::MAX, Ordering::SeqCst);
        return None;
    };
    let root = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if root < 0x10000 {
        BATTLE_QUERY_MANAGER.store(0, Ordering::SeqCst);
        BATTLE_QUERY_SELECTED_SLOT.store(usize::MAX, Ordering::SeqCst);
        return None;
    }
    let snapshot = build_battle_probe_snapshot(base, root, false)?;
    if snapshot.units.is_empty() {
        return None;
    }
    let previous_manager = BATTLE_QUERY_MANAGER.swap(root, Ordering::SeqCst);
    if previous_manager != root {
        BATTLE_QUERY_SELECTED_SLOT.store(usize::MAX, Ordering::SeqCst);
    }
    Some(snapshot)
}

pub(crate) fn battle_exploration_mode_message(advanced: bool) -> &'static str {
    if advanced {
        "Advanced exploration mode. Automatic tile narration includes elevation and full unit details."
    } else {
        "Regular exploration mode. Automatic tile narration is concise."
    }
}

pub(crate) fn battle_tile_narration(manager_kind: i32) -> BattleTileNarration {
    if BATTLE_ADVANCED_EXPLORATION.load(Ordering::SeqCst) {
        BattleTileNarration::Advanced
    } else if matches!(
        manager_kind,
        BATTLE_ACTION_TARGET_MANAGER_KIND
            | BATTLE_SKILL_TARGET_MANAGER_KIND
            | BATTLE_LIFT_TARGET_MANAGER_KIND
    ) {
        BattleTileNarration::RegularTarget
    } else {
        BattleTileNarration::RegularMap
    }
}

pub(crate) unsafe fn toggle_battle_exploration_mode(frame: u64) -> bool {
    let Ok(base) = module_base() else {
        return false;
    };
    if !battle_is_running(base) {
        return false;
    }
    let manager = read_usize(base.saturating_add(BATTLE_ACTIVE_STATE_PTR_OFFSET)).unwrap_or(0);
    if manager < 0x10000 {
        return false;
    }

    let advanced = !BATTLE_ADVANCED_EXPLORATION.fetch_xor(true, Ordering::SeqCst);
    let message = battle_exploration_mode_message(advanced);
    let spoken = speak(message, true);
    log_line(&format!(
        "F10 battle exploration toggle frame={} manager=0x{:X} mode={} speech={} message={:?}",
        frame,
        manager,
        if advanced { "advanced" } else { "regular" },
        spoken,
        message
    ));
    true
}

/// Names the entries of the battle menu, whose order never changes.
pub(crate) fn battle_main_menu_accessible_label(selected: i32, help: &str) -> Option<String> {
    let label = match selected {
        0 => "Execute",
        1 => "End Turn",
        // The game shows question marks until this entry is unlocked.
        2 if help
            .chars()
            .all(|character| "?\u{FF1F} ".contains(character)) =>
        {
            "Locked option"
        }
        // What it does changes during the battle, so the help belongs to it.
        2 => return Some(format!("Netherworld. {}", help)),
        3 => "Character List",
        4 => "Bonus List",
        5 => "Help",
        6 => "Give Up",
        7 => "Settings",
        _ => return None,
    };
    Some(label.to_string())
}

pub(crate) fn reset_battle_main_menu_speech() {
    if let Ok(mut last) = BATTLE_MAIN_MENU_SPEECH_LAST
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *last = None;
    }
}
