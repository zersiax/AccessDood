//! Spoken descriptions of skill areas.

use super::*;

pub(crate) const BATTLE_ATTACK_MAP_HEADER_PTR_OFFSET: usize = 0x00BE_C400;

pub(crate) const BATTLE_ATTACK_MAP_RECORDS_PTR_OFFSET: usize = 0x00BE_C408;

pub(crate) const BATTLE_ATTACK_MAP_COORDINATES_PTR_OFFSET: usize = 0x00BE_C410;

pub(crate) const BATTLE_ATTACK_MAP_RECORD_STRIDE: usize = 8;

pub(crate) const BATTLE_ATTACK_MAP_COORDINATE_STRIDE: usize = 3;

pub(crate) const BATTLE_ATTACK_MAP_MAX_RECORDS: usize = 4_096;

pub(crate) const BATTLE_ATTACK_MAP_MAX_COORDINATES: usize = 65_535;

pub(crate) fn battle_attack_map_pattern_from_tables(
    record_count: usize,
    coordinate_count: usize,
    records: &[u8],
    coordinates: &[u8],
    pattern_id: u32,
) -> Option<BattleAttackMapPattern> {
    if record_count == 0
        || record_count > BATTLE_ATTACK_MAP_MAX_RECORDS
        || coordinate_count == 0
        || coordinate_count > BATTLE_ATTACK_MAP_MAX_COORDINATES
        || records.len() < record_count.checked_mul(BATTLE_ATTACK_MAP_RECORD_STRIDE)?
        || coordinates.len() < coordinate_count.checked_mul(BATTLE_ATTACK_MAP_COORDINATE_STRIDE)?
    {
        return None;
    }

    let wanted = pattern_id & 0xFFFF;
    let record_index = if wanted == 0 {
        0
    } else {
        (0..record_count).find(|index| {
            let offset = index * BATTLE_ATTACK_MAP_RECORD_STRIDE;
            let id = u32::from_le_bytes(records[offset..offset + 4].try_into().unwrap());
            id == wanted
        })?
    };
    let record_offset = record_index * BATTLE_ATTACK_MAP_RECORD_STRIDE;
    let id = u32::from_le_bytes(records[record_offset..record_offset + 4].try_into().ok()?);
    let first_coordinate = u16::from_le_bytes(
        records[record_offset + 4..record_offset + 6]
            .try_into()
            .ok()?,
    ) as usize;
    let cell_count = records[record_offset + 6] as usize;
    let coordinate_end = first_coordinate.checked_add(cell_count)?;
    if cell_count == 0 || coordinate_end > coordinate_count {
        return None;
    }

    let mut cells = Vec::with_capacity(cell_count);
    for coordinate_index in first_coordinate..coordinate_end {
        let offset = coordinate_index * BATTLE_ATTACK_MAP_COORDINATE_STRIDE;
        cells.push(BattleAttackMapCell {
            relative_x: coordinates[offset] as i8,
            relative_y: coordinates[offset + 1] as i8,
            cell_type: coordinates[offset + 2],
        });
    }
    Some(BattleAttackMapPattern {
        id,
        cells,
        rotatable: records[record_offset + 7] != 0,
    })
}

pub(crate) unsafe fn battle_attack_map_table_counts(header: usize) -> Option<(usize, usize)> {
    if header < 0x10000 {
        return None;
    }
    if is_readable_range(header, 8) {
        let record_count = ptr::read_unaligned(header as *const u32) as usize;
        let coordinate_count = ptr::read_unaligned((header + 4) as *const u32) as usize;
        if (1..=BATTLE_ATTACK_MAP_MAX_RECORDS).contains(&record_count)
            && (1..=BATTLE_ATTACK_MAP_MAX_COORDINATES).contains(&coordinate_count)
        {
            return Some((record_count, coordinate_count));
        }
    }
    if !is_readable_range(header, 4) {
        return None;
    }
    let record_count = ptr::read_unaligned(header as *const u16) as usize;
    let coordinate_count = ptr::read_unaligned((header + 2) as *const u16) as usize;
    ((1..=BATTLE_ATTACK_MAP_MAX_RECORDS).contains(&record_count)
        && (1..=BATTLE_ATTACK_MAP_MAX_COORDINATES).contains(&coordinate_count))
    .then_some((record_count, coordinate_count))
}

pub(crate) unsafe fn battle_attack_map_pattern(
    base: usize,
    pattern_id: u32,
) -> Option<BattleAttackMapPattern> {
    let header = read_usize(base.checked_add(BATTLE_ATTACK_MAP_HEADER_PTR_OFFSET)?)?;
    let records_pointer = read_usize(base.checked_add(BATTLE_ATTACK_MAP_RECORDS_PTR_OFFSET)?)?;
    let coordinates_pointer =
        read_usize(base.checked_add(BATTLE_ATTACK_MAP_COORDINATES_PTR_OFFSET)?)?;
    let (record_count, coordinate_count) = battle_attack_map_table_counts(header)?;
    let record_bytes = record_count.checked_mul(BATTLE_ATTACK_MAP_RECORD_STRIDE)?;
    let coordinate_bytes = coordinate_count.checked_mul(BATTLE_ATTACK_MAP_COORDINATE_STRIDE)?;
    if records_pointer < 0x10000
        || coordinates_pointer < 0x10000
        || !is_readable_range(records_pointer, record_bytes)
        || !is_readable_range(coordinates_pointer, coordinate_bytes)
    {
        return None;
    }
    let records = std::slice::from_raw_parts(records_pointer as *const u8, record_bytes);
    let coordinates =
        std::slice::from_raw_parts(coordinates_pointer as *const u8, coordinate_bytes);
    battle_attack_map_pattern_from_tables(
        record_count,
        coordinate_count,
        records,
        coordinates,
        pattern_id,
    )
}

pub(crate) fn battle_attack_map_manhattan_diamond_radius(
    points: &[(i32, i32)],
    anchor_included: bool,
) -> Option<usize> {
    let radius = points.iter().map(|(x, y)| x.abs() + y.abs()).max()?;
    if radius <= 0 {
        return None;
    }

    for x in -radius..=radius {
        for y in -radius..=radius {
            let expected = x.abs() + y.abs() <= radius && (anchor_included || (x, y) != (0, 0));
            if points.contains(&(x, y)) != expected {
                return None;
            }
        }
    }
    Some(radius as usize)
}

pub(crate) fn battle_attack_map_points_match(
    points: &[(i32, i32)],
    expected: &[(i32, i32)],
) -> bool {
    points.len() == expected.len() && expected.iter().all(|point| points.contains(point))
}

pub(crate) fn battle_attack_map_axis_cross_radius(
    points: &[(i32, i32)],
    anchor_included: bool,
) -> Option<usize> {
    let radius = points.iter().map(|(x, y)| x.abs().max(y.abs())).max()?;
    if radius <= 0 {
        return None;
    }
    for x in -radius..=radius {
        for y in -radius..=radius {
            let expected = (x == 0 || y == 0) && (anchor_included || (x, y) != (0, 0));
            if points.contains(&(x, y)) != expected {
                return None;
            }
        }
    }
    Some(radius as usize)
}

pub(crate) fn battle_attack_map_cardinal_spoke_radius(
    points: &[(i32, i32)],
    anchor_included: bool,
) -> Option<usize> {
    let radius = points.iter().map(|(x, y)| x.abs().max(y.abs())).max()?;
    if radius <= 0 {
        return None;
    }
    for x in -radius..=radius {
        for y in -radius..=radius {
            let expected = (x == 0 && y.abs() == radius)
                || (y == 0 && x.abs() == radius)
                || (anchor_included && (x, y) == (0, 0));
            if points.contains(&(x, y)) != expected {
                return None;
            }
        }
    }
    Some(radius as usize)
}

pub(crate) fn battle_attack_map_diagonal_x_radius(
    points: &[(i32, i32)],
    anchor_included: bool,
) -> Option<usize> {
    let radius = points.iter().map(|(x, y)| x.abs().max(y.abs())).max()?;
    if radius <= 0 {
        return None;
    }
    for x in -radius..=radius {
        for y in -radius..=radius {
            let expected = x.abs() == y.abs() && (anchor_included || (x, y) != (0, 0));
            if points.contains(&(x, y)) != expected {
                return None;
            }
        }
    }
    Some(radius as usize)
}

pub(crate) fn battle_attack_map_outer_diagonal_radius(
    points: &[(i32, i32)],
    anchor_included: bool,
) -> Option<usize> {
    let radius = points.iter().map(|(x, y)| x.abs().max(y.abs())).max()?;
    if radius <= 0 {
        return None;
    }
    for x in -radius..=radius {
        for y in -radius..=radius {
            let expected =
                (x.abs() == radius && y.abs() == radius) || (anchor_included && (x, y) == (0, 0));
            if points.contains(&(x, y)) != expected {
                return None;
            }
        }
    }
    Some(radius as usize)
}

pub(crate) fn battle_attack_map_manhattan_ring_radius(
    points: &[(i32, i32)],
    anchor_included: bool,
) -> Option<usize> {
    let radius = points.iter().map(|(x, y)| x.abs() + y.abs()).max()?;
    if radius <= 0 {
        return None;
    }
    for x in -radius..=radius {
        for y in -radius..=radius {
            let expected = x.abs() + y.abs() == radius || (anchor_included && (x, y) == (0, 0));
            if points.contains(&(x, y)) != expected {
                return None;
            }
        }
    }
    Some(radius as usize)
}

pub(crate) fn battle_attack_map_forward_span(minimum: i32, maximum: i32) -> String {
    if minimum > 0 {
        if minimum == maximum {
            return format!(
                "{} in the selected direction",
                battle_grid_step_phrase(minimum as usize)
            );
        }
        return format!(
            "{} through {} grid steps in the selected direction",
            battle_number_word(minimum as usize, false),
            battle_number_word(maximum as usize, false)
        );
    }
    if maximum < 0 {
        let nearest = maximum.unsigned_abs() as usize;
        let farthest = minimum.unsigned_abs() as usize;
        if nearest == farthest {
            return format!(
                "{} opposite the selected direction",
                battle_grid_step_phrase(nearest)
            );
        }
        return format!(
            "{} through {} grid steps opposite the selected direction",
            battle_number_word(nearest, false),
            battle_number_word(farthest, false)
        );
    }
    if minimum == 0 && maximum > 0 {
        return format!(
            "from the anchor through {} in the selected direction",
            battle_grid_step_phrase(maximum as usize)
        );
    }
    if minimum < 0 && maximum == 0 {
        return format!(
            "from the anchor through {} opposite the selected direction",
            battle_grid_step_phrase(minimum.unsigned_abs() as usize)
        );
    }
    if minimum < 0 && maximum > 0 {
        return format!(
            "through the anchor, extending {} opposite and {} in the selected direction",
            battle_grid_step_phrase(minimum.unsigned_abs() as usize),
            battle_grid_step_phrase(maximum as usize)
        );
    }
    "at the anchor".to_string()
}

pub(crate) fn battle_attack_map_lateral_row(xs: &[i32]) -> Option<String> {
    if xs.is_empty() {
        return None;
    }
    let mut xs = xs.to_vec();
    xs.sort_unstable();
    xs.dedup();
    let minimum = *xs.first()?;
    let maximum = *xs.last()?;
    let contiguous = maximum - minimum + 1 == xs.len() as i32;
    let symmetric = xs.iter().all(|x| xs.contains(&-*x));

    if symmetric && contiguous {
        if xs.len() == 1 {
            return Some("center panel".to_string());
        }
        return Some(format!(
            "centered {}-panel row",
            battle_number_word(xs.len(), false)
        ));
    }

    if symmetric {
        let positive = xs
            .iter()
            .copied()
            .filter(|x| *x > 0)
            .map(|x| battle_number_word(x as usize, false))
            .collect::<Vec<_>>();
        let distances = join_battle_target_labels(&positive);
        let pairs = if positive.len() == 1 {
            format!(
                "a side pair {} from center",
                battle_side_step_phrase(xs.iter().copied().find(|x| *x > 0)? as usize)
            )
        } else {
            format!("side pairs {} side steps from center", distances)
        };
        if xs.contains(&0) {
            return Some(format!("center panel plus {}", pairs));
        }
        return Some(format!("{}, with center skipped", pairs));
    }

    let offsets = xs
        .iter()
        .map(|offset| match offset.cmp(&0) {
            std::cmp::Ordering::Less => format!(
                "minus {}",
                battle_number_word(offset.unsigned_abs() as usize, false)
            ),
            std::cmp::Ordering::Equal => "zero".to_string(),
            std::cmp::Ordering::Greater => {
                format!("plus {}", battle_number_word(*offset as usize, false))
            }
        })
        .collect::<Vec<_>>();
    Some(format!(
        "{} at side offset{} {}",
        if xs.len() == 1 { "panel" } else { "panels" },
        if xs.len() == 1 { "" } else { "s" },
        join_battle_target_labels(&offsets)
    ))
}

pub(crate) fn battle_attack_map_row_location(offset: i32, rotatable: bool) -> String {
    if rotatable {
        return match offset.cmp(&0) {
            std::cmp::Ordering::Less => format!(
                "{} opposite the selected direction",
                battle_grid_step_phrase(offset.unsigned_abs() as usize)
            ),
            std::cmp::Ordering::Equal => "on the anchor row".to_string(),
            std::cmp::Ordering::Greater => format!(
                "{} in the selected direction",
                battle_grid_step_phrase(offset as usize)
            ),
        };
    }
    match offset.cmp(&0) {
        std::cmp::Ordering::Less => format!(
            "at relative Y minus {}",
            battle_number_word(offset.unsigned_abs() as usize, false)
        ),
        std::cmp::Ordering::Equal => "at relative Y zero".to_string(),
        std::cmp::Ordering::Greater => format!(
            "at relative Y plus {}",
            battle_number_word(offset as usize, false)
        ),
    }
}

pub(crate) fn format_battle_attack_map_relative_rows(
    points: &[(i32, i32)],
    rotatable: bool,
) -> Option<String> {
    let mut y_offsets = points.iter().map(|point| point.1).collect::<Vec<_>>();
    y_offsets.sort_unstable();
    y_offsets.dedup();
    let mut rows = Vec::with_capacity(y_offsets.len());
    for y in y_offsets {
        let xs = points
            .iter()
            .filter(|point| point.1 == y)
            .map(|point| point.0)
            .collect::<Vec<_>>();
        rows.push(format!(
            "{} located {}",
            battle_attack_map_lateral_row(&xs)?,
            battle_attack_map_row_location(y, rotatable)
        ));
    }
    Some(format!(
        "{}-panel {} pattern: {}",
        battle_number_word(points.len(), true),
        if rotatable { "directional" } else { "relative" },
        rows.join("; ")
    ))
}

pub(crate) fn format_battle_attack_map_shape(pattern: &BattleAttackMapPattern) -> Option<String> {
    let mut points = Vec::<(i32, i32)>::new();
    for cell in &pattern.cells {
        let point = (cell.relative_x as i32, cell.relative_y as i32);
        if !points.contains(&point) {
            points.push(point);
        }
    }
    if points.is_empty() {
        return None;
    }

    let min_x = points.iter().map(|point| point.0).min()?;
    let max_x = points.iter().map(|point| point.0).max()?;
    let min_y = points.iter().map(|point| point.1).min()?;
    let max_y = points.iter().map(|point| point.1).max()?;
    let width = (max_x - min_x + 1) as usize;
    let height = (max_y - min_y + 1) as usize;
    let count = points.len();
    let anchor_included = points.contains(&(0, 0));
    let same_x = points.iter().all(|point| point.0 == points[0].0);
    let same_y = points.iter().all(|point| point.1 == points[0].1);
    let contiguous_line = (same_x && height == count) || (same_y && width == count);
    let axis_cross_radius = battle_attack_map_axis_cross_radius(&points, anchor_included);
    let cardinal_spoke_radius = battle_attack_map_cardinal_spoke_radius(&points, anchor_included);
    let diagonal_x_radius = battle_attack_map_diagonal_x_radius(&points, anchor_included);
    let outer_diagonal_radius = battle_attack_map_outer_diagonal_radius(&points, anchor_included);
    let manhattan_ring_radius = battle_attack_map_manhattan_ring_radius(&points, anchor_included);
    let manhattan_diamond_radius =
        battle_attack_map_manhattan_diamond_radius(&points, anchor_included);

    let base = if count == 1 {
        let point = points[0];
        if point == (0, 0) {
            "Single panel".to_string()
        } else if pattern.rotatable && point.0 == 0 {
            format!(
                "Single panel {}",
                battle_attack_map_forward_span(point.1, point.1)
            )
        } else {
            format_battle_attack_map_relative_rows(&points, pattern.rotatable)?
        }
    } else if pattern.rotatable
        && battle_attack_map_points_match(&points, &[(0, 0), (-1, 1), (1, 1)])
    {
        "Three-panel forward fork: the anchor and both forward diagonals; forward-adjacent panel skipped".to_string()
    } else if pattern.rotatable
        && battle_attack_map_points_match(&points, &[(0, 1), (-1, 2), (0, 2), (1, 2)])
    {
        "Four-panel widening wedge: center panel one grid step in the selected direction, then a centered three-panel row two grid steps in the selected direction".to_string()
    } else if pattern.rotatable
        && battle_attack_map_points_match(&points, &[(-1, 2), (0, 2), (1, 2)])
    {
        "Three panels: the panel two spaces in the selected direction, plus one immediately on each side; anchor-adjacent panel skipped".to_string()
    } else if let Some(radius) = axis_cross_radius {
        format!(
            "{}-panel cross extending {} from the anchor",
            battle_number_word(count, true),
            battle_grid_step_phrase(radius)
        )
    } else if let Some(radius) = cardinal_spoke_radius {
        if anchor_included {
            format!(
                "{} panels: the anchor plus four cardinal panels exactly {} away",
                battle_number_word(count, true),
                battle_grid_step_phrase(radius)
            )
        } else {
            format!(
                "Four cardinal panels exactly {} from the anchor",
                battle_grid_step_phrase(radius)
            )
        }
    } else if let Some(radius) = diagonal_x_radius {
        format!(
            "{}-panel diagonal X extending {} diagonal {} from the anchor",
            battle_number_word(count, true),
            battle_number_word(radius, false),
            if radius == 1 { "step" } else { "steps" }
        )
    } else if let Some(radius) = outer_diagonal_radius {
        if anchor_included {
            format!(
                "{} panels: the anchor plus four diagonal panels exactly {} diagonal {} away",
                battle_number_word(count, true),
                battle_number_word(radius, false),
                if radius == 1 { "step" } else { "steps" }
            )
        } else {
            format!(
                "Four diagonal panels exactly {} diagonal {} from the anchor",
                battle_number_word(radius, false),
                if radius == 1 { "step" } else { "steps" }
            )
        }
    } else if let Some(radius) = manhattan_ring_radius {
        if anchor_included {
            format!(
                "{} panels: the anchor plus the {}-panel diamond ring exactly {} away",
                battle_number_word(count, true),
                battle_number_word(count.saturating_sub(1), false),
                battle_grid_step_phrase(radius)
            )
        } else {
            format!(
                "{}-panel diamond ring exactly {} from the anchor",
                battle_number_word(count, true),
                battle_grid_step_phrase(radius)
            )
        }
    } else if contiguous_line {
        if same_x && points[0].0 == 0 {
            format!(
                "{}-panel line, {}",
                battle_number_word(count, true),
                battle_attack_map_forward_span(min_y, max_y)
            )
        } else if same_y && min_x == -max_x {
            let y = points[0].1;
            if y == 0 {
                format!(
                    "{}-panel row through the anchor, extending {} each way",
                    battle_number_word(count, true),
                    battle_side_step_phrase(max_x.unsigned_abs() as usize)
                )
            } else {
                format!(
                    "{}-panel row centered {}",
                    battle_number_word(count, true),
                    battle_attack_map_row_location(y, pattern.rotatable)
                )
            }
        } else {
            format_battle_attack_map_relative_rows(&points, pattern.rotatable)?
        }
    } else if let Some(radius) = manhattan_diamond_radius {
        format!(
            "{}-panel diamond within {} grid {} of the anchor",
            battle_number_word(count, true),
            battle_number_word(radius, false),
            if radius == 1 { "step" } else { "steps" }
        )
    } else if width.checked_mul(height) == Some(count) {
        let shape = if width == height {
            "square"
        } else {
            "rectangle"
        };
        let mut label = format!(
            "{}-panel {} by {} {}",
            battle_number_word(count, true),
            battle_number_word(width, false),
            battle_number_word(height, false),
            shape
        );
        if pattern.rotatable && min_x == -max_x {
            label.push_str(&format!(
                " centered on the selected axis, spanning {}",
                battle_attack_map_forward_span(min_y, max_y)
            ));
        } else if !pattern.rotatable && min_x == -max_x && min_y == -max_y {
            label.push_str(" centered on the anchor");
        } else {
            return format_battle_attack_map_relative_rows(&points, pattern.rotatable).map(
                |description| {
                    format!(
                        "{}; anchor {}",
                        description,
                        if anchor_included {
                            "included"
                        } else {
                            "excluded"
                        }
                    )
                },
            );
        }
        label
    } else if !anchor_included
        && min_x <= 0
        && max_x >= 0
        && min_y <= 0
        && max_y >= 0
        && min_x == -max_x
        && min_y == -max_y
        && width.checked_mul(height) == count.checked_add(1)
    {
        format!(
            "{}-panel {} by {} area centered on the anchor, with only the anchor omitted",
            battle_number_word(count, true),
            battle_number_word(width, false),
            battle_number_word(height, false)
        )
    } else {
        format_battle_attack_map_relative_rows(&points, pattern.rotatable)?
    };
    Some(format!(
        "{}; anchor {}",
        base,
        if anchor_included {
            "included"
        } else {
            "excluded"
        }
    ))
}

pub(crate) fn battle_attack_map_absolute_cells(
    pattern: &BattleAttackMapPattern,
    orientation: u8,
    anchor_x: i32,
    anchor_y: i32,
) -> Vec<(i32, i32)> {
    let mut panels = Vec::new();
    for cell in &pattern.cells {
        let x = cell.relative_x as i32;
        let y = cell.relative_y as i32;
        let (rotated_x, rotated_y) = match orientation {
            0 => (x, y),
            1 => (y, -x),
            2 => (-x, -y),
            3 => (-y, x),
            _ => continue,
        };
        let panel = (anchor_x + rotated_x, anchor_y + rotated_y);
        if panel.0 < 0
            || panel.1 < 0
            || panel.0 as usize >= BATTLE_GRID_SIDE
            || panel.1 as usize >= BATTLE_GRID_SIDE
            || panels.contains(&panel)
        {
            continue;
        }
        panels.push(panel);
    }
    panels
}

pub(crate) fn format_battle_attack_map_panels(
    pattern: &BattleAttackMapPattern,
    orientation: u8,
    anchor_x: i32,
    anchor_y: i32,
) -> Option<String> {
    let panels = battle_attack_map_absolute_cells(pattern, orientation, anchor_x, anchor_y);
    if panels.is_empty() {
        return None;
    }
    if panels.len() <= 9 {
        return Some(format!(
            "Area panels: {}.",
            panels
                .iter()
                .map(|(x, y)| format!("{}, {}", x, y))
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    let min_x = panels.iter().map(|panel| panel.0).min()?;
    let max_x = panels.iter().map(|panel| panel.0).max()?;
    let min_y = panels.iter().map(|panel| panel.1).min()?;
    let max_y = panels.iter().map(|panel| panel.1).max()?;
    Some(format!(
        "Area covers {} panels, bounded by X {} through {} and Y {} through {}.",
        panels.len(),
        min_x,
        max_x,
        min_y,
        max_y
    ))
}
