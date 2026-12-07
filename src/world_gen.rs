//! Границы мира и коллизии: отбойники по земным краям карты, тела зданий
//! и проверки проходимости для пешехода и машины. Пляж открыт полностью:
//! машины и игрок проезжают линию песка и упираются только в воду.

use crate::*;

/// Visible world boundaries: metal guardrails on the east, west and south
/// edges, so the invisible collision limits read clearly. The beach stays
/// completely open — no fence, no posts; cars and the player drive onto the
/// sand freely and are stopped only by the water line.
pub fn spawn_world_boundaries(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let post_mesh = meshes.add(Cuboid::new(0.22, 1.0, 0.22));
    let rail_mesh = meshes.add(Cuboid::new(1.0, 0.12, 0.12));
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.57, 0.62),
        metallic: 0.85,
        perceptual_roughness: 0.38,
        ..default()
    });

    // Metal guardrails on the east, west and south edges.
    for edge in [-WORLD_EDGE, WORLD_EDGE] {
        for height in [0.55, 0.92] {
            commands.spawn((
                Mesh3d(rail_mesh.clone()),
                MeshMaterial3d(metal.clone()),
                Transform::from_xyz(edge, height, 0.0).with_scale(Vec3::new(
                    1.4,
                    1.0,
                    CITY_GROUND_SIZE,
                )),
            ));
        }
        let mut z = -CITY_GROUND_SIZE * 0.5 + 4.0;
        while z < CITY_GROUND_SIZE * 0.5 {
            commands.spawn((
                Mesh3d(post_mesh.clone()),
                MeshMaterial3d(metal.clone()),
                Transform::from_xyz(edge, 0.55, z),
            ));
            z += 16.0;
        }
    }
    for height in [0.55, 0.92] {
        commands.spawn((
            Mesh3d(rail_mesh.clone()),
            MeshMaterial3d(metal.clone()),
            Transform::from_xyz(0.0, height, -VILLAGE_SOUTH_EDGE).with_scale(Vec3::new(
                CITY_GROUND_SIZE,
                1.0,
                1.4,
            )),
        ));
    }
    let mut x = -CITY_GROUND_SIZE * 0.5 + 4.0;
    while x < CITY_GROUND_SIZE * 0.5 {
        commands.spawn((
            Mesh3d(post_mesh.clone()),
            MeshMaterial3d(metal.clone()),
            Transform::from_xyz(x, 0.55, -VILLAGE_SOUTH_EDGE),
        ));
        x += 16.0;
    }
}

/// Южная граница мира расширена деревней: игрок уходит в пригород за
/// прежнюю кромку города.
pub const VILLAGE_SOUTH_EDGE: f32 = WORLD_EDGE + 250.0;

/// Деревня / пригород: грунтовая дорога, дома с крышами, сараи и заборы
/// вдоль просёлка — светлый контраст неоновому центру.
pub fn spawn_village(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let dirt = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.32, 0.20),
        perceptual_roughness: 1.0,
        ..default()
    });
    let wall = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.79, 0.62),
        perceptual_roughness: 0.95,
        ..default()
    });
    let roof = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.19, 0.14),
        perceptual_roughness: 0.85,
        ..default()
    });
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.34, 0.20),
        perceptual_roughness: 0.95,
        ..default()
    });
    let ground = meshes.add(Cuboid::new(430.0, 0.08, 240.0));
    commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, -0.32, -(WORLD_EDGE + 125.0)),
    ));
    let road = meshes.add(Cuboid::new(430.0, 0.06, 7.0));
    commands.spawn((
        Mesh3d(road),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(0.0, -0.12, -(WORLD_EDGE + 125.0)),
    ));
    let hut = meshes.add(Cuboid::new(7.0, 3.0, 6.0));
    let roof_mesh = meshes.add(Cuboid::new(8.0, 0.55, 7.0));
    let barn = meshes.add(Cuboid::new(11.0, 4.2, 8.0));
    let fence_post = meshes.add(Cuboid::new(0.16, 1.1, 0.16));
    for index in 0..5_i32 {
        let x = -140.0 + index as f32 * 70.0;
        let z = -(WORLD_EDGE + 92.0) - (index % 2) as f32 * 30.0;
        commands.spawn((
            Mesh3d(hut.clone()),
            MeshMaterial3d(wall.clone()),
            Transform::from_xyz(x, 1.2, z),
        ));
        commands.spawn((
            Mesh3d(roof_mesh.clone()),
            MeshMaterial3d(roof.clone()),
            Transform::from_xyz(x, 2.95, z),
        ));
    }
    for x in [-95.0_f32, 105.0] {
        commands.spawn((
            Mesh3d(barn.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 1.8, -(WORLD_EDGE + 185.0)),
        ));
    }
    for post in -21..=21 {
        commands.spawn((
            Mesh3d(fence_post.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(post as f32 * 10.0, 0.25, -(WORLD_EDGE + 108.0)),
        ));
    }
}

pub fn building_body(center: Vec2) -> physics::Body {
    let (half_x, half_z) = match district_layout::lot_at_center(center.x, center.y) {
        Some(district_layout::Lot {
            kind: district_layout::LotKind::Building { half_x, half_z },
            ..
        }) => (half_x, half_z),
        _ => (BUILDING_HALF, BUILDING_HALF),
    };
    physics::Body::new(center, half_x, half_z, 0.0)
}

pub fn walking_player_body(position: Vec2, clearance: f32) -> physics::Body {
    physics::Body::new(position, clearance, clearance, 0.0)
}

pub fn collides(pos: Vec2, radius: f32, buildings: &[Vec2]) -> bool {
    if !pos.is_finite()
        || !radius.is_finite()
        || pos.x.abs() + radius > WORLD_EDGE
        || pos.y - radius < -VILLAGE_SOUTH_EDGE
        || pos.y + radius > NORTH_WATER_START
    {
        return true;
    }
    let player = walking_player_body(pos, radius);
    buildings
        .iter()
        .any(|center| physics::bodies_overlap(&player, &building_body(*center)))
        || city_life::central_park_collision_bodies()
            .iter()
            .any(|obstacle| physics::bodies_overlap(&player, obstacle))
}

pub fn player_vehicle_body(position: Vec2, yaw: f32) -> physics::Body {
    physics::Body::vehicle(position, std::f32::consts::FRAC_PI_2 - yaw)
}

pub fn collides_vehicle(pos: Vec2, yaw: f32, buildings: &[Vec2]) -> bool {
    if !pos.is_finite() || !yaw.is_finite() {
        return true;
    }
    let body = player_vehicle_body(pos, yaw);
    let (sin_yaw, cos_yaw) = body.yaw.sin_cos();
    let extent_x =
        physics::VEHICLE_HALF_LENGTH * cos_yaw.abs() + physics::VEHICLE_HALF_WIDTH * sin_yaw.abs();
    let extent_z =
        physics::VEHICLE_HALF_LENGTH * sin_yaw.abs() + physics::VEHICLE_HALF_WIDTH * cos_yaw.abs();
    if pos.x.abs() + extent_x > WORLD_EDGE
        || pos.y - extent_z < -VILLAGE_SOUTH_EDGE
        || pos.y + extent_z > NORTH_WATER_START
    {
        return true;
    }
    buildings
        .iter()
        .any(|center| physics::bodies_overlap(&body, &building_body(*center)))
        || city_life::central_park_collision_bodies()
            .iter()
            .any(|obstacle| physics::bodies_overlap(&body, obstacle))
}

pub fn blocked_by_traffic(bodies: &[physics::Body], next: Vec3, clearance: f32) -> bool {
    let player = walking_player_body(Vec2::new(next.x, next.z), clearance);
    bodies
        .iter()
        .any(|body| physics::bodies_overlap(&player, body))
}

pub fn blocked_by_parked_car(next: Vec3, car: Vec3, yaw: f32, clearance: f32) -> bool {
    let player = walking_player_body(Vec2::new(next.x, next.z), clearance);
    let parked = player_vehicle_body(Vec2::new(car.x, car.z), yaw);
    physics::bodies_overlap(&player, &parked)
}

pub fn vehicle_movement_obstacles(bodies: &[physics::Body]) -> Vec<physics::Body> {
    bodies
        .iter()
        .copied()
        .filter(|body| {
            body.half_x > physics::PERSON_HALF_EXTENT || body.half_y > physics::PERSON_HALF_EXTENT
        })
        .collect()
}

pub fn vehicle_overlaps_any(position: Vec2, yaw: f32, obstacles: &[physics::Body]) -> bool {
    let vehicle = player_vehicle_body(position, yaw);
    obstacles
        .iter()
        .any(|obstacle| physics::bodies_overlap(&vehicle, obstacle))
}

/// Bodies that can hold the car inside them: nearby buildings, park objects
/// and traffic. Used to push the car out when a bad frame leaves it embedded.
pub fn vehicle_solid_obstacles(
    buildings: &[Vec2],
    blockers: &[physics::Body],
    near: Vec2,
) -> Vec<physics::Body> {
    let mut solids: Vec<physics::Body> = blockers.to_vec();
    solids.extend(city_life::central_park_collision_bodies());
    for center in buildings {
        if center.distance(near) < 42.0 {
            solids.push(building_body(*center));
        }
    }
    solids
}

/// Turning in place must not rotate the car body into a wall or another car.
pub fn vehicle_rotation_allowed(
    position: Vec3,
    yaw: f32,
    buildings: &[Vec2],
    traffic_bodies: &[physics::Body],
) -> bool {
    let center = Vec2::new(position.x, position.z);
    let body = player_vehicle_body(center, yaw);
    !buildings
        .iter()
        .filter(|building| building.distance(center) < 42.0)
        .map(|building| building_body(*building))
        .chain(vehicle_movement_obstacles(traffic_bodies))
        .any(|obstacle| physics::bodies_overlap(&body, &obstacle))
}

pub fn collides_walking_with_bodies(
    position: Vec2,
    buildings: &[Vec2],
    obstacles: &[physics::Body],
    clearance: f32,
) -> bool {
    collides(position, clearance, buildings)
        || obstacles.iter().any(|obstacle| {
            physics::bodies_overlap(&walking_player_body(position, clearance), obstacle)
        })
}

pub fn collides_vehicle_with_bodies(
    position: Vec2,
    yaw: f32,
    buildings: &[Vec2],
    obstacles: &[physics::Body],
) -> bool {
    collides_vehicle(position, yaw, buildings) || vehicle_overlaps_any(position, yaw, obstacles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_collision_and_clear_road() {
        let buildings = vec![Vec2::new(24.0, 24.0)];
        assert!(collides(Vec2::new(24.0, 24.0), 0.5, &buildings));
        assert!(!collides(Vec2::new(0.0, 0.0), 0.5, &buildings));
    }

    #[test]
    fn world_boundary_blocks_escape_except_through_the_north_coast() {
        assert!(collides(Vec2::new(WORLD_EDGE, 0.0), 1.0, &[]));
        assert!(collides(Vec2::new(0.0, -VILLAGE_SOUTH_EDGE), 1.0, &[]));
        // Деревня открыта для игрока южнее прежней кромки города.
        assert!(!collides(Vec2::new(0.0, -(WORLD_EDGE + 120.0)), 1.0, &[]));
        assert!(collides(Vec2::new(0.0, NORTH_WATER_FAR_EDGE), 1.0, &[]));
        assert!(!collides(Vec2::new(0.0, WORLD_EDGE), 1.0, &[]));
        assert!(!collides(Vec2::new(0.0, 0.0), 1.0, &[]));
    }

    #[test]
    fn walking_crosses_the_full_beach_but_stops_before_water() {
        let start = Vec2::new(0.0, NORTH_BEACH_START - 1.0);
        let destination = Vec2::new(0.0, NORTH_WATER_START + 20.0);
        let crossed = physics::move_with_slide(start, destination - start, |point| {
            collides(point, PLAYER_BODY_RADIUS, &[])
        });
        assert!(crossed.y > NORTH_WATER_START - 1.0);
        assert!(crossed.y <= NORTH_WATER_START - PLAYER_BODY_RADIUS + 0.01);
        assert!(!collides(crossed, PLAYER_BODY_RADIUS, &[]));
        assert!(collides(
            Vec2::new(0.0, NORTH_WATER_START + 1.0),
            PLAYER_BODY_RADIUS,
            &[]
        ));
    }

    #[test]
    fn car_drives_freely_on_sand_and_stops_only_before_deep_water() {
        let start = Vec2::new(0.0, NORTH_BEACH_START - 8.0);
        let blocked = physics::move_with_slide(start, Vec2::new(0.0, 400.0), |point| {
            collides_vehicle(point, 0.0, &[])
        });
        // Пляж открыт: машина проходит линию песка и упирается только в воду.
        assert!(blocked.y > NORTH_BEACH_START);
        assert!(blocked.y <= NORTH_WATER_START - physics::VEHICLE_HALF_LENGTH + 0.01);
        assert!(!collides_vehicle(blocked, 0.0, &[]));
        assert!(!collides_vehicle(
            Vec2::new(0.0, NORTH_BEACH_START + 1.0),
            0.0,
            &[]
        ));
        assert!(collides_vehicle(
            Vec2::new(0.0, NORTH_WATER_START),
            0.0,
            &[]
        ));
    }

    #[test]
    fn beach_is_twice_as_wide_as_the_original_strip() {
        assert!((NORTH_BEACH_WIDTH - 680.0 / 3.0).abs() < 1.0e-3);
        assert!((NORTH_WATER_START - NORTH_BEACH_START - NORTH_BEACH_WIDTH).abs() < 1.0e-3);
    }

    #[test]
    fn player_vehicle_building_contact_uses_its_oriented_obb() {
        let buildings = [Vec2::new(24.0, 24.0)];
        let near_wall = Vec2::new(39.5, 24.0);

        assert!(collides(near_wall, 2.2, &buildings));
        assert!(!collides_vehicle(near_wall, 0.0, &buildings));
        assert!(collides_vehicle(
            near_wall,
            std::f32::consts::FRAC_PI_2,
            &buildings,
        ));

        let start = Vec2::new(42.0, 24.0);
        let stopped = physics::move_with_slide(start, Vec2::new(-5.0, 0.0), |position| {
            collides_vehicle(position, std::f32::consts::FRAC_PI_2, &buildings)
        });
        assert!(stopped.x < start.x);
        assert!(stopped.x > 40.0);
        assert!(!collides_vehicle(
            stopped,
            std::f32::consts::FRAC_PI_2,
            &buildings,
        ));
    }

    #[test]
    fn parked_own_car_blocks_the_walking_player() {
        let car = SPAWN_CAR;
        assert!(blocked_by_parked_car(
            Vec3::new(0.0, 0.9, 8.0),
            car,
            0.0,
            PLAYER_BODY_RADIUS,
        ));
        assert!(!blocked_by_parked_car(
            Vec3::new(2.0, 0.9, 6.0),
            car,
            0.0,
            PLAYER_BODY_RADIUS,
        ));
    }

    #[test]
    fn spawn_points_start_on_the_ground_and_on_the_road() {
        assert_eq!(SPAWN_PLAYER.y, PLAYER_GROUND_Y);
        assert!(!collides(
            Vec2::new(SPAWN_PLAYER.x, SPAWN_PLAYER.z),
            PLAYER_BODY_RADIUS,
            &[]
        ));
        assert!(!collides_vehicle(
            Vec2::new(SPAWN_CAR.x, SPAWN_CAR.z),
            0.0,
            &[],
        ));
    }

    #[test]
    fn oriented_traffic_and_pedestrians_block_a_walking_player() {
        let car = physics::Body::vehicle(Vec2::new(4.0, 0.0), std::f32::consts::FRAC_PI_2);
        let pedestrian = physics::Body::person(Vec2::new(12.0, 0.0));
        let bodies = [car, pedestrian];
        assert!(blocked_by_traffic(&bodies, Vec3::new(5.0, 0.0, 0.0), 0.45));
        assert!(blocked_by_traffic(&bodies, Vec3::new(12.0, 0.0, 0.0), 0.45));
        assert!(!blocked_by_traffic(
            &bodies,
            Vec3::new(12.0, 0.0, 2.0),
            0.45
        ));
    }

    #[test]
    fn player_vehicle_obb_matches_visual_heading_at_diagonal_yaw() {
        let yaw = std::f32::consts::FRAC_PI_4;
        let forward = Vec2::new(-yaw.sin(), -yaw.cos());
        let side = Vec2::new(yaw.cos(), -yaw.sin());
        let body = player_vehicle_body(Vec2::ZERO, yaw);

        assert!(body.contains_point(forward * 1.8, 0.0));
        assert!(!body.contains_point(side * 1.8, 0.0));
    }

    #[test]
    fn turning_in_place_is_blocked_only_by_real_obstacles() {
        let buildings = vec![Vec2::new(24.0, 24.0)];
        let open = Vec3::new(0.0, 0.65, 0.0);
        assert!(vehicle_rotation_allowed(open, 0.0, &buildings, &[]));
        assert!(vehicle_rotation_allowed(
            open,
            std::f32::consts::FRAC_PI_2,
            &buildings,
            &[]
        ));
        let near_wall = Vec3::new(8.5, 0.65, 24.0);
        assert!(vehicle_rotation_allowed(near_wall, 0.0, &buildings, &[]));
        assert!(!vehicle_rotation_allowed(
            near_wall,
            std::f32::consts::FRAC_PI_2,
            &buildings,
            &[]
        ));
    }
}
