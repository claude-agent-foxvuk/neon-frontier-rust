//! Единая схема мегаполиса: сетка 16×16 кварталов и выразительные районы.
//! Этот модуль — единический источник геометрии города для рендера,
//! коллизий, миссий и миникарты.

pub const ROAD_SPACING: f32 = 48.0;
pub const GRID_MIN: i32 = -8;
pub const GRID_MAX: i32 = 7;
pub const PARK_GRIDS: [(i32, i32); 2] = [(0, 0), (-6, 6)];

/// Внешняя граница мира: внешняя дорога плюс запас под тротуары и отбойники.
pub const WORLD_EDGE: f32 = (GRID_MAX as f32 + 1.0) * ROAD_SPACING + 21.0;
/// Северная граница асфальта: дальше начинается песок пляжа.
pub const NORTH_BEACH_START: f32 = (GRID_MAX as f32 + 1.0) * ROAD_SPACING + 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum District {
    /// Неоновый центр: высокие башни, вывески, витрины.
    Downtown,
    /// Промышленная зона: широкие низкие склады.
    Industrial,
    /// Жилые кварталы: средняя высота, балконы и магазины.
    Residential,
    /// Набережная: вид на воду и пляж.
    Waterfront,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LotKind {
    Park,
    /// Открытая площадь: ровное мощёное пространство без застройки.
    Plaza,
    /// Парковка: плоский асфальт без высотных объёмов.
    Parking,
    Building {
        half_x: f32,
        half_z: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub grid_x: i32,
    pub grid_z: i32,
    pub center_x: f32,
    pub center_z: f32,
    pub kind: LotKind,
    pub district: District,
}

/// Район квартала: центр — даунтаун, запад — промзона, север — набережная,
/// остальное — жилые кварталы.
pub fn district_at(grid_x: i32, grid_z: i32) -> District {
    if (-2..=1).contains(&grid_x) && (-2..=1).contains(&grid_z) {
        District::Downtown
    } else if grid_z >= 5 {
        District::Waterfront
    } else if grid_x <= -3 && (-3..=4).contains(&grid_z) {
        District::Industrial
    } else {
        District::Residential
    }
}

pub fn lot_at_grid(grid_x: i32, grid_z: i32) -> Option<Lot> {
    if !(GRID_MIN..=GRID_MAX).contains(&grid_x) || !(GRID_MIN..=GRID_MAX).contains(&grid_z) {
        return None;
    }
    let center_x = (grid_x as f32 + 0.5) * ROAD_SPACING;
    let center_z = (grid_z as f32 + 0.5) * ROAD_SPACING;
    let district = district_at(grid_x, grid_z);
    let kind = if PARK_GRIDS.contains(&(grid_x, grid_z)) {
        LotKind::Park
    } else {
        // Город дышит: каждый седьмой квартал — открытая площадь, каждый
        // седьмой со сдвигом — парковка. Плотность однотипных коробок падает,
        // появляются кварталы-«вдохи» и разнообразный силуэт застройки.
        let open = ((grid_x + 5) * 13 + (grid_z + 5) * 17).rem_euclid(7);
        if open == 0 {
            LotKind::Plaza
        } else if open == 3 {
            LotKind::Parking
        } else {
            // Единая таблица форм для всех районов: различия дают высоты и
            // отделка, а геометрия остаётся проверенной и стабильной.
            let shape = ((grid_x + 3) * 7 + (grid_z + 3) * 11).rem_euclid(4);
            let (half_x, half_z) = match shape {
                0 => (14.0, 14.0),
                1 => (11.0, 14.0),
                2 => (14.0, 11.0),
                _ => (11.0, 11.0),
            };
            LotKind::Building { half_x, half_z }
        }
    };
    Some(Lot {
        grid_x,
        grid_z,
        center_x,
        center_z,
        kind,
        district,
    })
}

pub fn city_lots() -> Vec<Lot> {
    let mut lots = Vec::with_capacity(256);
    for grid_x in GRID_MIN..=GRID_MAX {
        for grid_z in GRID_MIN..=GRID_MAX {
            lots.push(lot_at_grid(grid_x, grid_z).expect("bounded city grid"));
        }
    }
    lots
}

/// Высота здания: зависит от района и детерминирована координатами квартала.
pub fn building_height(grid_x: i32, grid_z: i32) -> f32 {
    let variation = ((grid_x + 8) * 7 + (grid_z + 8) * 11).rem_euclid(6) as f32;
    match district_at(grid_x, grid_z) {
        District::Downtown => 18.0 + variation * 5.5,
        District::Industrial => 6.0 + variation * 1.1,
        District::Waterfront => 9.0 + variation * 2.2,
        District::Residential => 8.0 + variation * 3.0,
    }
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

    #[test]
    fn megapolis_is_sixteen_by_sixteen_with_two_parks() {
        let lots = city_lots();
        assert_eq!(lots.len(), 256);
        let parks: Vec<_> = lots
            .iter()
            .filter(|lot| lot.kind == LotKind::Park)
            .collect();
        assert_eq!(parks.len(), PARK_GRIDS.len());
        // Город прорежен: часть кварталов — открытые площади и парковки,
        // а не однотипные коробки.
        let buildings = lots
            .iter()
            .filter(|lot| matches!(lot.kind, LotKind::Building { .. }))
            .count();
        assert!(
            buildings < 256 - PARK_GRIDS.len(),
            "город не прорежен: {buildings} зданий"
        );
        assert!(lots.iter().any(|lot| lot.kind == LotKind::Plaza));
        assert!(lots.iter().any(|lot| lot.kind == LotKind::Parking));
    }

    #[test]
    fn districts_cover_the_whole_city() {
        assert_eq!(district_at(0, 0), District::Downtown);
        assert_eq!(district_at(-6, 0), District::Industrial);
        assert_eq!(district_at(6, -6), District::Residential);
        assert_eq!(district_at(0, 6), District::Waterfront);
        let seen: HashSet<District> = city_lots().iter().map(|lot| lot.district).collect();
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn buildings_keep_road_clearance_and_fit_the_world() {
        for lot in city_lots() {
            let (half_x, half_z) = match lot.kind {
                LotKind::Park => (14.0, 14.0),
                LotKind::Plaza | LotKind::Parking => (0.0, 0.0),
                LotKind::Building { half_x, half_z } => (half_x, half_z),
            };
            assert!(NORTH_BEACH_START > GRID_MAX as f32 * ROAD_SPACING);
            assert!(ROAD_SPACING * 0.5 - half_x >= 10.0);
            assert!(ROAD_SPACING * 0.5 - half_z >= 10.0);
            assert!(lot.center_x.abs() + half_x < WORLD_EDGE);
            assert!(lot.center_z.abs() + half_z < WORLD_EDGE);
        }
    }

    #[test]
    fn downtown_towers_are_taller_than_the_rest() {
        let downtown = building_height(-1, -1);
        let warehouse = building_height(-6, 0);
        let house = building_height(6, -6);
        assert!(downtown > house && house > warehouse);
    }

    #[test]
    fn layout_is_deterministic_with_unique_grid_cells() {
        let lots = city_lots();
        assert_eq!(lots, city_lots());
        let cells: HashSet<_> = lots.iter().map(|lot| (lot.grid_x, lot.grid_z)).collect();
        assert_eq!(cells.len(), 256);
    }

    #[test]
    fn lot_lookups_reject_off_grid_and_invalid_input() {
        assert_eq!(lot_at_grid(-9, 0), None);
        assert_eq!(lot_at_grid(0, 8), None);
        assert_eq!(lot_at_center(f32::NAN, 24.0), None);
        assert_eq!(lot_at_center(0.0, 0.0), None);
        assert!(lot_at_center(24.0, 24.0).is_some());
    }
}
