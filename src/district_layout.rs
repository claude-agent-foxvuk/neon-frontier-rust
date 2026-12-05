// Shared geometry for the planned central park and varied city blocks.
// The existing game still uses its original grid until rendering and every
// collision path are switched together to this layout.

pub const ROAD_SPACING: f32 = 48.0;
pub const GRID_MIN: i32 = -4;
pub const GRID_MAX: i32 = 3;
pub const PARK_GRID: (i32, i32) = (0, 0);
pub const PARK_HALF_SIZE: f32 = 14.0;
/// Outer world border: the outermost road plus clearance for vehicles and sidewalks.
pub const WORLD_EDGE: f32 = (GRID_MAX as f32 + 1.0) * ROAD_SPACING + 21.0;
/// Northern limit for wheeled traffic: everything beyond is beach sand.
pub const NORTH_BEACH_START: f32 = (GRID_MAX as f32 + 1.0) * ROAD_SPACING + 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LotKind {
    Park,
    Building { half_x: f32, half_z: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub grid_x: i32,
    pub grid_z: i32,
    pub center_x: f32,
    pub center_z: f32,
    pub kind: LotKind,
}

/// Returns one lot without allocating a whole city. Coordinates outside the grid
/// are rejected so callers do not accidentally invent buildings at world edges.
pub fn lot_at_grid(grid_x: i32, grid_z: i32) -> Option<Lot> {
    if !(GRID_MIN..=GRID_MAX).contains(&grid_x) || !(GRID_MIN..=GRID_MAX).contains(&grid_z) {
        return None;
    }
    let center_x = (grid_x as f32 + 0.5) * ROAD_SPACING;
    let center_z = (grid_z as f32 + 0.5) * ROAD_SPACING;
    let kind = if (grid_x, grid_z) == PARK_GRID {
        LotKind::Park
    } else {
        let shape = ((grid_x + 3) * 7 + (grid_z + 3) * 11).rem_euclid(4);
        let (half_x, half_z) = match shape {
            0 => (14.0, 14.0),
            1 => (11.0, 14.0),
            2 => (14.0, 11.0),
            _ => (11.0, 11.0),
        };
        LotKind::Building { half_x, half_z }
    };
    Some(Lot {
        grid_x,
        grid_z,
        center_x,
        center_z,
        kind,
    })
}

pub fn city_lots() -> Vec<Lot> {
    let mut lots = Vec::with_capacity(((GRID_MAX - GRID_MIN + 1) as usize).pow(2));
    for grid_x in GRID_MIN..=GRID_MAX {
        for grid_z in GRID_MIN..=GRID_MAX {
            lots.push(lot_at_grid(grid_x, grid_z).expect("bounded city grid"));
        }
    }
    lots
}

/// Look up an exact generated lot center, rejecting non-finite and off-grid inputs.
pub fn lot_at_center(center_x: f32, center_z: f32) -> Option<Lot> {
    if !center_x.is_finite() || !center_z.is_finite() {
        return None;
    }
    let grid_x = (center_x / ROAD_SPACING - 0.5).round() as i32;
    let grid_z = (center_z / ROAD_SPACING - 0.5).round() as i32;
    let lot = lot_at_grid(grid_x, grid_z)?;
    if (center_x - lot.center_x).abs() > 1.0e-4 || (center_z - lot.center_z).abs() > 1.0e-4 {
        return None;
    }
    Some(lot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn half_extents(lot: &Lot) -> (f32, f32) {
        match lot.kind {
            LotKind::Park => (PARK_HALF_SIZE, PARK_HALF_SIZE),
            LotKind::Building { half_x, half_z } => (half_x, half_z),
        }
    }

    #[test]
    fn one_central_lot_is_reserved_for_the_park() {
        let lots = city_lots();
        assert_eq!(lots.len(), 64);
        let parks: Vec<_> = lots
            .iter()
            .filter(|lot| lot.kind == LotKind::Park)
            .collect();
        assert_eq!(parks.len(), 1);
        assert_eq!((parks[0].grid_x, parks[0].grid_z), PARK_GRID);
        assert_eq!((parks[0].center_x, parks[0].center_z), (24.0, 24.0));
        assert_eq!(
            lots.iter()
                .filter(|lot| matches!(lot.kind, LotKind::Building { .. }))
                .count(),
            63
        );
    }

    #[test]
    fn buildings_have_distinct_footprints_and_all_lots_keep_road_clearance() {
        let lots = city_lots();
        let mut shapes = HashSet::new();
        for lot in lots {
            let (half_x, half_z) = match lot.kind {
                LotKind::Park => (PARK_HALF_SIZE, PARK_HALF_SIZE),
                LotKind::Building { half_x, half_z } => {
                    shapes.insert((half_x as i32, half_z as i32));
                    (half_x, half_z)
                }
            };
            assert!(half_x > 0.0 && half_z > 0.0);
            assert!(ROAD_SPACING * 0.5 - half_x >= 10.0);
            assert!(ROAD_SPACING * 0.5 - half_z >= 10.0);
            assert!(lot.center_x.abs() + half_x < super::WORLD_EDGE);
            assert!(lot.center_z.abs() + half_z < super::WORLD_EDGE);
        }
        assert_eq!(shapes.len(), 4);
    }

    #[test]
    fn layout_is_deterministic_with_unique_grid_cells() {
        let lots = city_lots();
        assert_eq!(lots, city_lots());
        let cells: HashSet<_> = lots.iter().map(|lot| (lot.grid_x, lot.grid_z)).collect();
        assert_eq!(cells.len(), 64);
    }

    #[test]
    fn park_and_building_footprints_never_overlap() {
        let lots = city_lots();
        for (index, first) in lots.iter().enumerate() {
            let (first_half_x, first_half_z) = half_extents(first);
            for second in lots.iter().skip(index + 1) {
                let (second_half_x, second_half_z) = half_extents(second);
                let gap_x = (first.center_x - second.center_x).abs() - first_half_x - second_half_x;
                let gap_z = (first.center_z - second.center_z).abs() - first_half_z - second_half_z;
                assert!(
                    gap_x >= 0.0 || gap_z >= 0.0,
                    "lots ({}, {}) and ({}, {}) overlap",
                    first.grid_x,
                    first.grid_z,
                    second.grid_x,
                    second.grid_z,
                );
            }
        }
    }

    #[test]
    fn single_lot_lookup_matches_the_complete_layout() {
        for lot in city_lots() {
            assert_eq!(lot_at_grid(lot.grid_x, lot.grid_z), Some(lot));
            assert_eq!(lot_at_center(lot.center_x, lot.center_z), Some(lot));
        }
        assert_eq!(lot_at_grid(-5, 0), None);
        assert_eq!(lot_at_grid(0, 4), None);
    }

    #[test]
    fn center_lookup_rejects_invalid_or_non_lot_positions() {
        assert_eq!(lot_at_center(f32::NAN, 24.0), None);
        assert_eq!(lot_at_center(24.0, f32::INFINITY), None);
        assert_eq!(lot_at_center(0.0, 0.0), None);
        assert_eq!(lot_at_center(24.01, 24.0), None);
        assert_eq!(lot_at_center(10000.0, 24.0), None);
        assert_eq!(lot_at_center(24.0, 24.0).unwrap().kind, LotKind::Park);
    }
}
