use super::*;

const NORTH_SHORE_FAR_EDGE: f32 = crate::NORTH_WATER_START;
const VEHICLE_WATER_LIMIT: f32 = crate::NORTH_WATER_START;
/// Южная граница с деревней: пригород открыт для жителей и трафика.
const SOUTH_LIMIT: f32 = crate::world_gen::VILLAGE_SOUTH_EDGE;

/// Плавное «блуждание» пешехода: две медленные синусоиды с неравномерной
/// скоростью дают естественные остановки и смену направления вместо
/// механического маятника. Детерминировано — тесты воспроизводимы.
pub(super) fn citizen_offset(now: f32, phase: f32, speed: f32, range: f32) -> f32 {
    let t = now * speed * 0.62 + phase;
    range * (0.58 * (t * 0.83).sin() + 0.42 * (t * 0.29 + phase * 1.7).sin())
}

/// Плавный доворот угла к цели по кратчайшей дуге: кузов машины
/// поворачивается за ~четверть секунды, а не щёлкает мгновенно.
/// Детерминировано — тесты воспроизводимы.
pub(super) fn smooth_yaw(current: f32, target: f32, dt: f32) -> f32 {
    if !current.is_finite() || !target.is_finite() {
        return current;
    }
    if !dt.is_finite() || dt <= 0.0 {
        return target;
    }
    let delta = (target - current + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    current + delta * (1.0 - (-9.0 * dt).exp())
}

pub(super) fn resolve_knock(displacement: &mut Vec3, velocity: &mut Vec3, knocked: &mut f32, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    // Integrate drag analytically so the impact travels similarly at different frame rates.
    let damping = (-4.0 * dt).exp();
    let horizontal_distance = (1.0 - damping) / 4.0;
    displacement.x += velocity.x * horizontal_distance;
    displacement.z += velocity.z * horizontal_distance;
    velocity.x *= damping;
    velocity.z *= damping;
    displacement.y += velocity.y * dt - 0.5 * KNOCK_GRAVITY * dt * dt;
    velocity.y -= KNOCK_GRAVITY * dt;
    if displacement.y <= 0.0 {
        displacement.y = 0.0;
        velocity.y = 0.0;
    }
    if displacement.length() > MAX_KNOCK_OFFSET {
        *displacement = displacement.normalize() * MAX_KNOCK_OFFSET;
    }
    *knocked = (*knocked - dt).max(0.0);
    // An expired knock timer must not make an airborne pedestrian stand up in midair.
    if displacement.y > 0.0 && *knocked == 0.0 {
        *knocked = 0.001;
    }
}

pub(super) fn damage_citizen(citizen: &mut Citizen, damage: f32) -> bool {
    if citizen.dead || damage <= 0.0 {
        return false;
    }
    citizen.health = (citizen.health - damage).max(0.0);
    if citizen.health == 0.0 {
        citizen.dead = true;
        return true;
    }
    false
}

pub(super) fn city_collision(position: Vec2, radius: f32) -> bool {
    if !position.is_finite()
        || !radius.is_finite()
        || radius < 0.0
        || position.x.abs() + radius > CITY_LIMIT
        || position.y - radius < -SOUTH_LIMIT
        || position.y + radius > NORTH_SHORE_FAR_EDGE
    {
        return true;
    }
    let body = Body::new(position, radius, radius, 0.0);
    district_obstacle_overlap(&body)
}

pub(super) fn vehicle_city_collision(position: Vec2, yaw: f32) -> bool {
    if !position.is_finite() || !yaw.is_finite() {
        return true;
    }
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let extent_x = crate::physics::VEHICLE_HALF_LENGTH * cos_yaw.abs()
        + crate::physics::VEHICLE_HALF_WIDTH * sin_yaw.abs();
    let extent_z = crate::physics::VEHICLE_HALF_LENGTH * sin_yaw.abs()
        + crate::physics::VEHICLE_HALF_WIDTH * cos_yaw.abs();
    if position.x.abs() + extent_x > CITY_LIMIT
        || position.y - extent_z < -SOUTH_LIMIT
        || position.y + extent_z > VEHICLE_WATER_LIMIT
    {
        return true;
    }

    let vehicle = Body::vehicle(position, yaw);
    district_obstacle_overlap(&vehicle)
}

fn district_obstacle_overlap(body: &Body) -> bool {
    (-4_i32..=3).any(|x| (-4_i32..=3).any(|z| {
        let lot = crate::district_layout::lot_at_grid(x, z).expect("bounded city grid");
        match lot.kind {
            crate::district_layout::LotKind::Park
            | crate::district_layout::LotKind::Plaza
            | crate::district_layout::LotKind::Parking => false,
            crate::district_layout::LotKind::Building { half_x, half_z } => {
                let building = Body::new(Vec2::new(lot.center_x, lot.center_z), half_x, half_z, 0.0);
                bodies_overlap(body, &building)
            }
        }
    })) || super::city_neon::central_park_collision_bodies().iter().any(|obstacle| bodies_overlap(body, obstacle))
}

fn building_contains(position: Vec2) -> bool {
    (-4_i32..=3).any(|x| (-4_i32..=3).any(|z| {
        let lot = crate::district_layout::lot_at_grid(x, z).expect("bounded city grid");
        match lot.kind {
            crate::district_layout::LotKind::Park
            | crate::district_layout::LotKind::Plaza
            | crate::district_layout::LotKind::Parking => false,
            crate::district_layout::LotKind::Building { half_x, half_z } => {
                (position.x - lot.center_x).abs() < half_x && (position.y - lot.center_z).abs() < half_z
            }
        }
    })) || super::city_neon::central_park_collision_bodies()[..8].iter().any(|tree| tree.contains_point(position, 0.0))
}

pub(super) fn police_line_of_sight_clear(start: Vec2, end: Vec2) -> bool {
    let distance = start.distance(end);
    let sample_count = (distance / LINE_OF_SIGHT_SAMPLE_SPACING).ceil().max(1.0) as usize;
    (0..=sample_count).all(|sample| {
        let point = start.lerp(end, sample as f32 / sample_count as f32);
        !building_contains(point)
    })
}

pub(super) fn can_police_shoot(distance: f32, line_of_sight_clear: bool) -> bool {
    line_of_sight_clear && (POLICE_SHOT_MIN_DISTANCE..=POLICE_SHOT_MAX_DISTANCE).contains(&distance)
}

pub(super) fn damage_player(probe: &mut PlayerProbe, damage: f32) {
    if damage > 0.0 {
        probe.health = (probe.health - damage).max(0.0);
    }
}

#[cfg(test)]
pub(super) fn traffic_obstacle_ahead(
    baseline: Vec2,
    forward: Vec2,
    player: Vec2,
    vehicle: Option<Vec2>,
    in_vehicle: bool,
    car_positions: &[Vec3],
    police_positions: &[Vec2],
    car_index: usize,
) -> bool {
    let side = Vec2::new(-forward.y, forward.x);
    let blocks_path = |position: Vec2| {
        let relative = position - baseline;
        let ahead = relative.dot(forward);
        ahead > 0.0 && ahead < CAR_BRAKE_DISTANCE && relative.dot(side).abs() < CAR_LANE_GAP
    };
    blocks_path(player)
        || (!in_vehicle && vehicle.map_or(false, |position| blocks_path(position)))
        || police_positions
            .iter()
            .any(|position| blocks_path(*position))
        || car_positions.iter().enumerate().any(|(other, position)| {
            other != car_index && blocks_path(Vec2::new(position.x, position.z))
        })
}

pub(super) fn traffic_obstacle_ahead_with_bodies(
    baseline: Vec2,
    forward: Vec2,
    player: Vec2,
    vehicle: Option<crate::physics::Body>,
    in_vehicle: bool,
    traffic_bodies: &[crate::physics::Body],
    patrol_bodies: &[crate::physics::Body],
    car_index: usize,
) -> bool {
    traffic_obstacle_ahead_with_player_forward(
        baseline,
        forward,
        player,
        forward,
        vehicle,
        in_vehicle,
        traffic_bodies,
        patrol_bodies,
        car_index,
    )
}

pub(super) fn traffic_obstacle_ahead_with_player_forward(
    baseline: Vec2,
    forward: Vec2,
    player: Vec2,
    player_forward: Vec2,
    vehicle: Option<crate::physics::Body>,
    in_vehicle: bool,
    traffic_bodies: &[crate::physics::Body],
    patrol_bodies: &[crate::physics::Body],
    car_index: usize,
) -> bool {
    let detection_yaw = forward.y.atan2(forward.x);
    let braking_probe = crate::physics::Body::new(
        baseline + forward * (CAR_BRAKE_DISTANCE * 0.5),
        CAR_BRAKE_DISTANCE * 0.5 + crate::physics::VEHICLE_HALF_LENGTH,
        crate::physics::VEHICLE_HALF_WIDTH,
        detection_yaw,
    );
    let player_yaw = if player_forward.is_finite() && player_forward.length_squared() > 1.0e-6 {
        player_forward.y.atan2(player_forward.x)
    } else {
        detection_yaw
    };
    let player_body = if in_vehicle {
        crate::physics::Body::vehicle(player, player_yaw)
    } else {
        crate::physics::Body::person(player)
    };
    let current_forward = forward.normalize_or_zero();
    crate::physics::bodies_overlap(&braking_probe, &player_body)
        || (!in_vehicle
            && vehicle
                .as_ref()
                .map_or(false, |parked| crate::physics::bodies_overlap(&braking_probe, parked)))
        || patrol_bodies
            .iter()
            .any(|patrol| crate::physics::bodies_overlap(&braking_probe, patrol))
        || traffic_bodies.iter().enumerate().any(|(other, body)| {
            if other == car_index || !crate::physics::bodies_overlap(&braking_probe, body) {
                return false;
            }
            let other_forward = Vec2::new(body.yaw.cos(), body.yaw.sin()).normalize_or_zero();
            let conflicting_approach = current_forward.length_squared() > 1.0e-6
                && current_forward.dot(other_forward) < 0.5;
            // Traffic query order gives crossing and opposing approaches a stable right-of-way:
            // a later car yields to an earlier one, so simultaneous arrivals cannot all wait.
            !(other > car_index && conflicting_approach)
        })
}

pub(super) fn choose_safe_traffic_offset(
    current: Vec2,
    baseline: Vec2,
    side: Vec2,
    road_center: f32,
    road_half_width: f32,
    mut blocked: impl FnMut(Vec2) -> bool,
) -> Option<f32> {
    let forward = Vec2::new(side.y, -side.x);
    let vehicle_yaw = forward.y.atan2(forward.x);
    let passing_offset = CAR_PASSING_OFFSET.min(
        (road_half_width - crate::physics::VEHICLE_HALF_WIDTH - 0.05).max(0.0),
    );
    for direction in [1.0, -1.0] {
        let offset = direction * passing_offset;
        let target = baseline + side * offset;
        if (target.dot(side) - road_center).abs() + crate::physics::VEHICLE_HALF_WIDTH
            > road_half_width
        {
            continue;
        }
        let candidate = crate::physics::move_with_slide(current, target - current, |point| {
            vehicle_city_collision(point, vehicle_yaw) || blocked(point)
        });
        if candidate.distance(target) < 0.05 {
            return Some(offset);
        }
    }
    None
}

#[cfg(test)]
mod oriented_traffic_tests {
    use super::*;

    fn has_car_ahead(body: crate::physics::Body) -> bool {
        traffic_obstacle_ahead_with_bodies(
            Vec2::ZERO,
            Vec2::X,
            Vec2::new(200.0, 200.0),
            None,
            false,
            &[body],
            &[],
            1,
        )
    }

    fn has_obstacle_at(
        position: Vec2,
        in_vehicle: bool,
        parked_vehicle: Option<crate::physics::Body>,
        police: &[crate::physics::Body],
    ) -> bool {
        traffic_obstacle_ahead_with_bodies(
            Vec2::ZERO,
            Vec2::X,
            position,
            parked_vehicle,
            in_vehicle,
            &[],
            police,
            0,
        )
    }

    #[test]
    fn traffic_braking_sensor_respects_vehicle_orientation_and_clear_adjacent_lanes() {
        let same_lane = crate::physics::Body::vehicle(Vec2::new(4.0, 0.0), 0.0);
        assert!(has_car_ahead(same_lane));

        let clear_adjacent_lane = crate::physics::Body::vehicle(Vec2::new(4.0, 2.0), 0.0);
        assert!(!has_car_ahead(clear_adjacent_lane));

        let crossing_lane =
            crate::physics::Body::vehicle(Vec2::new(4.0, 1.8), std::f32::consts::FRAC_PI_2);
        assert!(has_car_ahead(crossing_lane));
    }

    #[test]
    fn higher_priority_traffic_can_enter_a_crossing_before_later_arrivals() {
        let crossing = crate::physics::Body::vehicle(
            Vec2::new(4.0, 1.8),
            std::f32::consts::FRAC_PI_2,
        );
        let cars = [crate::physics::Body::vehicle(Vec2::ZERO, 0.0), crossing];
        let far_away = Vec2::splat(200.0);

        assert!(!traffic_obstacle_ahead_with_bodies(
            Vec2::ZERO,
            Vec2::X,
            far_away,
            None,
            false,
            &cars,
            &[],
            0,
        ));
        assert!(traffic_obstacle_ahead_with_bodies(
            Vec2::ZERO,
            Vec2::X,
            far_away,
            None,
            false,
            &cars,
            &[],
            1,
        ));
    }

    #[test]
    fn braking_sensor_uses_the_players_actual_vehicle_heading() {
        let player = Vec2::new(11.0, 0.0);
        let sideways_forward = Vec2::Y;
        assert!(!traffic_obstacle_ahead_with_player_forward(
            Vec2::ZERO,
            Vec2::X,
            player,
            sideways_forward,
            None,
            true,
            &[],
            &[],
            0,
        ));
        assert!(traffic_obstacle_ahead_with_player_forward(
            Vec2::ZERO,
            Vec2::X,
            player,
            Vec2::X,
            None,
            true,
            &[],
            &[],
            0,
        ));
    }

    #[test]
    fn traffic_braking_sensor_uses_body_shapes_for_player_parked_car_and_patrol() {
        let adjacent_lane = Vec2::new(4.0, 2.0);
        let same_lane = Vec2::new(4.0, 0.0);
        let far_away = Vec2::splat(200.0);

        assert!(!has_obstacle_at(adjacent_lane, false, None, &[]));
        assert!(has_obstacle_at(same_lane, false, None, &[]));
        assert!(!has_obstacle_at(
            far_away,
            false,
            Some(crate::physics::Body::vehicle(adjacent_lane, 0.0)),
            &[],
        ));
        assert!(has_obstacle_at(
            far_away,
            false,
            Some(crate::physics::Body::vehicle(same_lane, 0.0)),
            &[],
        ));
        assert!(!has_obstacle_at(
            far_away,
            false,
            None,
            &[crate::physics::Body::vehicle(adjacent_lane, 0.0)],
        ));
        assert!(has_obstacle_at(
            far_away,
            false,
            None,
            &[crate::physics::Body::vehicle(same_lane, 0.0)],
        ));
        assert!(!has_obstacle_at(adjacent_lane, true, None, &[]));
        assert!(has_obstacle_at(same_lane, true, None, &[]));

        let across_lane_car =
            crate::physics::Body::vehicle(adjacent_lane, std::f32::consts::FRAC_PI_2);
        assert!(has_obstacle_at(far_away, false, Some(across_lane_car), &[]));
        assert!(has_obstacle_at(far_away, false, None, &[across_lane_car]));
    }

    #[test]
    fn vehicle_building_collision_uses_the_oriented_footprint() {
        let near_building_wall = Vec2::new(-40.1, -24.0);
        assert!(city_collision(near_building_wall, CAR_BODY_RADIUS));
        assert!(vehicle_city_collision(near_building_wall, 0.0));
        assert!(!vehicle_city_collision(
            near_building_wall,
            std::f32::consts::FRAC_PI_2,
        ));
    }

    #[test]
    fn pedestrian_city_collision_uses_obb_footprint_at_building_corners() {
        let corner_contact = Vec2::new(-9.7, -9.7);
        assert!(city_collision(corner_contact, 0.4));
        assert!(!city_collision(Vec2::ZERO, 0.4));
        assert!(city_collision(Vec2::new(f32::NAN, 0.0), 0.4));
        assert!(city_collision(Vec2::ZERO, f32::NAN));
        assert!(city_collision(Vec2::ZERO, -0.4));
    }

    #[test]
    fn beach_is_open_to_everyone_and_only_water_blocks() {
        let beach = Vec2::new(
            0.0,
            (crate::NORTH_BEACH_START + crate::NORTH_WATER_START) * 0.5,
        );
        assert!(!city_collision(beach, 0.45));
        assert!(!vehicle_city_collision(beach, 0.0));
        assert!(!vehicle_city_collision(Vec2::new(0.0, 120.0), 0.0));
        assert!(city_collision(Vec2::new(0.0, NORTH_SHORE_FAR_EDGE), 0.45));
        assert!(vehicle_city_collision(Vec2::new(0.0, NORTH_SHORE_FAR_EDGE), 0.0));
        // Юг открыт до деревни: бывшая кромка города проходима, стена стоит
        // только на внешней границе пригорода.
        assert!(!city_collision(Vec2::new(0.0, -CITY_LIMIT), 0.45));
        assert!(!vehicle_city_collision(Vec2::new(0.0, -CITY_LIMIT), 0.0));
        assert!(city_collision(Vec2::new(0.0, -SOUTH_LIMIT), 0.45));
        assert!(vehicle_city_collision(Vec2::new(0.0, -SOUTH_LIMIT), 0.0));
        assert!(city_collision(Vec2::new(CITY_LIMIT, 192.0), 0.45));
        assert!(vehicle_city_collision(Vec2::new(CITY_LIMIT, 192.0), 0.0));
    }

    #[test]
    fn vehicle_city_collision_rejects_invalid_pose_and_world_edge_overlap() {
        assert!(vehicle_city_collision(Vec2::new(f32::NAN, 0.0), 0.0));
        assert!(vehicle_city_collision(Vec2::new(CITY_LIMIT - 1.0, 0.0), 0.0));
        assert!(!vehicle_city_collision(Vec2::ZERO, 0.0));
    }

    #[test]
    fn offset_planning_uses_vehicle_width_to_fit_a_centered_road() {
        let selected = choose_safe_traffic_offset(
            Vec2::ZERO,
            Vec2::ZERO,
            Vec2::Y,
            0.0,
            ROAD_HALF_WIDTH,
            |_| false,
        )
        .expect("the vehicle footprint fits inside one side of the road");

        assert!((selected.abs() - (ROAD_HALF_WIDTH - crate::physics::VEHICLE_HALF_WIDTH - 0.05)).abs() < 1.0e-5);
        assert!(selected.abs() >= CAR_PASSING_OFFSET - 0.1);
        assert!(selected.abs() + crate::physics::VEHICLE_HALF_WIDTH <= ROAD_HALF_WIDTH - 0.049);
    }

    #[test]
    fn offset_planning_rejects_an_oriented_car_body_inside_a_building() {
        let current = Vec2::new(-39.5, -43.0);
        let side = Vec2::Y;
        let selected = choose_safe_traffic_offset(current, current, side, -48.0, 10.0, |_| false);
        assert_eq!(selected, Some(-CAR_PASSING_OFFSET));

        let toward_building = current + side * CAR_PASSING_OFFSET;
        assert!(vehicle_city_collision(toward_building, 0.0));
    }

    #[test]
    fn knockback_travel_is_consistent_across_frame_rates() {
        let integrate = |dt: f32, frames: usize| {
            let mut position = Vec3::ZERO;
            let mut velocity = Vec3::new(8.0, KNOCK_LIFT, 3.0);
            let mut timer = KNOCK_SECONDS;
            for _ in 0..frames {
                resolve_knock(&mut position, &mut velocity, &mut timer, dt);
            }
            (position, velocity)
        };
        let (slow, slow_velocity) = integrate(0.05, 4);
        let (fast, fast_velocity) = integrate(0.01, 20);
        assert!(slow.distance(fast) < 1.0e-4);
        assert!(slow_velocity.distance(fast_velocity) < 1.0e-4);
    }

    #[test]
    fn knocked_pedestrian_stays_down_until_landing() {
        let mut position = Vec3::new(0.0, 1.0, 0.0);
        let mut velocity = Vec3::new(0.0, 1.0, 0.0);
        let mut timer = 0.01;
        resolve_knock(&mut position, &mut velocity, &mut timer, 0.05);
        assert!(position.y > 0.0);
        assert!(timer > 0.0);
        for _ in 0..100 {
            if timer <= 0.0 {
                break;
            }
            resolve_knock(&mut position, &mut velocity, &mut timer, 0.05);
        }
        assert_eq!(position.y, 0.0);
        assert_eq!(velocity.y, 0.0);
        assert_eq!(timer, 0.0);
    }

    #[test]
    fn smooth_yaw_converges_to_target_and_takes_the_short_arc() {
        let turned = smooth_yaw(0.0, std::f32::consts::FRAC_PI_2, 1.0 / 60.0);
        assert!(turned > 0.0 && turned < std::f32::consts::FRAC_PI_2);

        // Через ±π выбирается короткая дуга, а не длинный путь.
        let wrapped = smooth_yaw(-3.0, 3.0, 0.05);
        assert!(wrapped < -3.0);

        // К цели возвращается монотонно и не перелетает.
        let mut yaw = 0.0;
        for _ in 0..240 {
            yaw = smooth_yaw(yaw, 1.2, 1.0 / 60.0);
        }
        assert!((yaw - 1.2).abs() < 1.0e-3);
    }

    #[test]
    fn smooth_yaw_is_safe_for_degenerate_inputs() {
        assert!(smooth_yaw(f32::NAN, 1.0, 0.05).is_nan());
        assert_eq!(smooth_yaw(0.5, 1.0, 0.0), 1.0);
        assert_eq!(smooth_yaw(0.5, 1.0, f32::NAN), 1.0);
    }
}