use super::*;

use crate::physics::bodies_overlap;

fn traffic_vehicle_body_at(position: Vec2, along_x: bool, direction: f32) -> Body {
    traffic_vehicle_body(
        &Transform::from_xyz(position.x, 0.48, position.y),
        along_x,
        direction,
    )
}

#[cfg(test)]
pub(super) fn traffic_car_overlaps_body(
    position: Vec2,
    along_x: bool,
    direction: f32,
    obstacle: &Body,
) -> bool {
    bodies_overlap(
        &traffic_vehicle_body_at(position, along_x, direction),
        obstacle,
    )
}

fn traffic_pair_candidate_clear(body: &Body, static_obstacles: &[Body]) -> bool {
    !vehicle_city_collision(body.center, body.yaw)
        && static_obstacles
            .iter()
            .all(|obstacle| !bodies_overlap(body, obstacle))
}

pub(super) fn resolve_traffic_body_pairs(
    bodies: &mut [Body],
    static_obstacles: &[Body],
) -> Vec<bool> {
    let original_centers: Vec<_> = bodies.iter().map(|body| body.center).collect();
    for _ in 0..16 {
        let mut moved = false;
        for first_index in 0..bodies.len() {
            for second_index in (first_index + 1)..bodies.len() {
                let first = bodies[first_index];
                let second = bodies[second_index];
                let Some(translation) = crate::physics::body_separation_vector(&first, &second)
                else {
                    continue;
                };

                let mut first_split = first;
                first_split.center += translation * 0.5;
                let mut second_split = second;
                second_split.center -= translation * 0.5;
                if traffic_pair_candidate_clear(&first_split, static_obstacles)
                    && traffic_pair_candidate_clear(&second_split, static_obstacles)
                {
                    bodies[first_index] = first_split;
                    bodies[second_index] = second_split;
                    moved = true;
                    continue;
                }

                let mut first_only = first;
                first_only.center += translation;
                if traffic_pair_candidate_clear(&first_only, static_obstacles) {
                    bodies[first_index] = first_only;
                    moved = true;
                    continue;
                }

                let mut second_only = second;
                second_only.center -= translation;
                if traffic_pair_candidate_clear(&second_only, static_obstacles) {
                    bodies[second_index] = second_only;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }

    bodies
        .iter()
        .zip(original_centers)
        .map(|(body, original)| body.center.distance_squared(original) > 1.0e-6)
        .collect()
}

/// Многоуровневый фоллбек заторов: сдача назад с выворотом, затем
/// «призрачный» разъезд без контакта между застрявшими, затем
/// тихий деспавн с респавном в другом квартале.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StuckAction {
    Drive,
    Reverse,
    Ghost,
    Despawn,
}

pub(super) fn stuck_action(stuck_seconds: f32) -> StuckAction {
    if !stuck_seconds.is_finite() || stuck_seconds < 2.0 {
        StuckAction::Drive
    } else if stuck_seconds < 4.0 {
        StuckAction::Reverse
    } else if stuck_seconds < 7.0 {
        StuckAction::Ghost
    } else {
        StuckAction::Despawn
    }
}

pub(super) fn simulate_traffic(
    dt: f32,
    player_flat: Vec2,
    player_forward: Vec3,
    parked_vehicle: Option<Body>,
    player_in_vehicle: bool,
    player_shooting: bool,
    wanted_level: u8,
    player_contact_body: Body,
    traffic_vehicle_bodies: &mut Vec<Body>,
    patrol_vehicle_bodies: &[Body],
    traffic_citizen_positions: &[Vec3],
    knock_events: &mut Vec<(usize, Vec3)>,
    shock: Option<(Vec2, f32)>,
    car_bodies: &mut Vec<(Vec2, f32)>,
    traffic_stuck: &mut Vec<f32>,
    traffic: &mut Query<
        (&mut Transform, &mut TrafficCar),
        (Without<Citizen>, Without<PolicePatrol>, Without<FootOfficer>),
    >,
    citizens: &Query<
        (&mut Transform, &mut Citizen),
        (Without<TrafficCar>, Without<PolicePatrol>, Without<FootOfficer>),
    >,
) {
    traffic_stuck.resize(traffic.iter().count(), 0.0);
    for (index, (mut transform, mut car)) in traffic.iter_mut().enumerate() {
        car.stop_timer = (car.stop_timer - dt).max(0.0);
        // Ударная волна взрыва: толкает машины от эпицентра и глушит их.
        if let Some((center, force)) = shock {
            let away = Vec2::new(transform.translation.x - center.x, transform.translation.z - center.y);
            let distance = away.length();
            if distance < 18.0 * force.max(0.15) && distance > 1.0e-4 {
                let blast = (1.0 - distance / (18.0 * force.max(0.15))).clamp(0.0, 1.0);
                let push = away.normalize() * blast * (1.5 + force * 2.0);
                transform.translation.x += push.x;
                transform.translation.z += push.y;
                car.stop_timer = 0.6;
            }
        }
        let was_moving = car.stop_timer <= 0.0 && car.speed.abs() > 0.1;
        // Анти-дедлок: застрявшие машины сначала сдают назад к своей полосе,
        // потом разворачиваются, а совсем глухие тихо уезжают из зоны
        // видимости — их подхватит штатный ресайкл населения.
        let stuck_seconds = traffic_stuck[index];
        match stuck_action(stuck_seconds) {
            StuckAction::Drive => {}
            StuckAction::Reverse => {
                // Встреча нос к носу или простой: сдаём назад с выворотом
                // в соседний коридор и повторяем разъезд.
                car.avoid_offset = CAR_PASSING_OFFSET;
                car.stop_timer = 0.0;
                car.speed = -car.speed.abs() * 0.45;
            }
            StuckAction::Ghost => {
                // Глобальный фоллбек: «призрачный» разъезд — застрявшие
                // на пару секунд проходят сквозь друг друга, и затор
                // рассасывается без вмешательства игрока.
                car.avoid_offset = 0.0;
                car.stop_timer = 0.0;
                car.speed = car.speed.abs() * 0.6;
            }
            StuckAction::Despawn => {
                // Пробка не рассосалась: тихий деспавн вне поля зрения,
                // штатный ресайкл вернёт машину в другом квартале.
                let to_car =
                    Vec2::new(transform.translation.x, transform.translation.z) - player_flat;
                if to_car.length() > 80.0 {
                    let away = to_car.normalize_or_zero();
                    transform.translation.x += away.x * 300.0;
                    transform.translation.z += away.y * 300.0;
                    car.speed = car.speed.abs();
                } else {
                    car.direction *= -1.0;
                    car.speed = car.speed.abs();
                }
                traffic_stuck[index] = 0.0;
            }
        }
        // Живой выбор маршрута: на перекрёстках машины иногда поворачивают,
        // вместо того чтобы ехать «по рельсам» до конца улицы.
        let here = Vec2::new(transform.translation.x, transform.translation.z);
        if car.stop_timer <= 0.0 && car.avoid_offset.abs() < 0.05 {
            let near_crossing = ((here.x / ROAD_SPACING).fract().abs() - 1.0).abs() < 0.06
                || ((here.y / ROAD_SPACING).fract().abs() - 1.0).abs() < 0.06;
            let at_intersection = ((here.x / ROAD_SPACING).fract().abs() - 1.0).abs() < 0.06
                && ((here.y / ROAD_SPACING).fract().abs() - 1.0).abs() < 0.06;
            if at_intersection || near_crossing {
                let cell = (here.x / ROAD_SPACING).round() as i32
                    + 7 * (here.y / ROAD_SPACING).round() as i32;
                let dice = (cell as u32)
                    .wrapping_add(index as u32 * 31)
                    .wrapping_mul(2_654_435_761);
                if dice % 5 == 0 && car.along_x == ((dice / 5) % 2 == 0) {
                    let turn = if dice / 10 % 2 == 0 { 1.0 } else { -1.0 };
                    // Перестроение только если кузов в новой ориентации
                    // не влезает в стену — машина не «режет» углы зданий
                    // и не уезжает сквозь фасад после смены оси.
                    let new_yaw = traffic_yaw(!car.along_x, turn);
                    if !vehicle_city_collision(here, new_yaw) {
                        car.along_x = !car.along_x;
                        car.direction = turn;
                        car.lane_offset = 0.0;
                        car.avoid_offset = 0.0;
                        // Перед перестроением машина притормаживает — поворот
                        // выглядит естественно и не вырезает углы.
                        car.stop_timer = car.stop_timer.max(0.35);
                    }
                }
            }
        }
        let along_x = car.along_x;
        let direction = car.direction;
        let forward = (if along_x { Vec3::X } else { Vec3::Z }) * direction;
        let forward = Vec2::new(forward.x, forward.z);
        let side = Vec2::new(-forward.y, forward.x);
        let current = Vec2::new(transform.translation.x, transform.translation.z);
        let baseline = current - side * car.lane_offset;
        let road_center = (baseline.dot(side) / ROAD_SPACING).round() * ROAD_SPACING;
        let blocked_ahead = traffic_obstacle_ahead_with_player_forward(
            baseline,
            forward,
            player_flat,
            Vec2::new(player_forward.x, player_forward.z),
            parked_vehicle,
            player_in_vehicle,
            &traffic_vehicle_bodies,
            &patrol_vehicle_bodies,
            index,
        );
        let blocks_movement = |point: Vec2| {
            let moving_body = traffic_vehicle_body_at(point, along_x, direction);
            bodies_overlap(&moving_body, &player_contact_body)
                || parked_vehicle
                    .as_ref()
                    .map_or(false, |vehicle| bodies_overlap(&moving_body, vehicle))
                || patrol_vehicle_bodies
                    .iter()
                    .any(|body| bodies_overlap(&moving_body, body))
                || traffic_vehicle_bodies.iter().enumerate().any(|(other, body)| {
                    other != index && bodies_overlap(&moving_body, body)
                })
        };

        if blocked_ahead {
            match choose_safe_traffic_offset(
                current,
                baseline,
                side,
                road_center,
                ROAD_HALF_WIDTH,
                |point| blocks_movement(point),
            ) {
                Some(offset) => car.avoid_offset = offset,
                None => {
                    car.avoid_offset = car.lane_offset;
                    car.stop_timer = car.stop_timer.max(0.2);
                }
            }
        } else {
            car.avoid_offset = 0.0;
        }

        // Живые водители: пропускают погоню с сиреной (прижимаются вправо
        // и притормаживают), ускоряются от выстрелов, осторожно объезжают
        // заторы.
        let to_here = here - player_flat;
        let siren_near = wanted_level > 0
            && patrol_vehicle_bodies
                .iter()
                .any(|body| (Vec2::new(body.center.x, body.center.y) - here).length() < 45.0);
        let panic_near = player_shooting && to_here.length() < 28.0;
        let mut cruise = car.speed;
        if siren_near {
            cruise *= 0.55;
            car.lane_offset = (car.lane_offset + CAR_LANE_OFFSET * dt * 0.8).min(CAR_LANE_OFFSET);
        }
        if panic_near {
            cruise *= 1.4;
        }
        if car.avoid_offset.abs() > 0.05 {
            cruise *= 0.75;
        }
        let mut moved_distance = 0.0_f32;
        if car.stop_timer <= 0.0 {
            let lateral_step = (car.avoid_offset - car.lane_offset)
                .clamp(-car.speed.abs() * dt, car.speed.abs() * dt);
            let lateral_target = current + side * lateral_step;
            let vehicle_yaw = traffic_vehicle_body_at(current, along_x, direction).yaw;
            let shifted = crate::physics::move_with_slide(current, side * lateral_step, |point| {
                vehicle_city_collision(point, vehicle_yaw) || blocks_movement(point)
            });
            let lateral_clear = shifted.distance(lateral_target) < 0.05;
            car.lane_offset += (shifted - current).dot(side);
            let mut candidate = shifted;

            // Do not move forward into the obstacle while still crossing lanes.
            let has_passing_clearance = car.lane_offset.abs() >= CAR_PASSING_OFFSET - 0.1;
            if lateral_clear && (!blocked_ahead || has_passing_clearance) {
                let delta = forward * cruise * dt;
                candidate = crate::physics::move_with_slide(candidate, delta, |point| {
                    vehicle_city_collision(point, vehicle_yaw) || blocks_movement(point)
                });
                if candidate.distance(shifted) < delta.length() * 0.5 && blocked_ahead {
                    car.stop_timer = 0.2;
                }
            }
            moved_distance = candidate.distance(current);
            transform.translation.x = candidate.x;
            transform.translation.z = candidate.y;
        }
        // Счётчик застревания: машина хочет ехать, но стоит на месте.
        if was_moving {
            if moved_distance < 0.02 {
                traffic_stuck[index] = (traffic_stuck[index] + dt).min(30.0);
            } else {
                traffic_stuck[index] = 0.0;
            }
        } else {
            traffic_stuck[index] = 0.0;
        }
        // Кузов плавно доворачивается к направлению движения: никакой
        // «езды боком» после перестроений и мгновенных щелчков на 90°.
        // Физ. тело остаётся осевым (по флагам) — коллизии детерминированы.
        let (visual_yaw, _, _) = transform.rotation.to_euler(bevy::math::EulerRot::YXZ);
        let target_yaw = traffic_yaw(car.along_x, car.direction);
        transform.rotation = Quat::from_rotation_y(smooth_yaw(visual_yaw, target_yaw, dt));
        traffic_vehicle_bodies[index] = traffic_vehicle_body(&transform, car.along_x, car.direction);
        for (citizen_index, position) in traffic_citizen_positions.iter().enumerate() {
            let person_body = Body::person(Vec2::new(position.x, position.z));
            if bodies_overlap(&traffic_vehicle_bodies[index], &person_body) {
                let flat = Vec2::new(
                    transform.translation.x - position.x,
                    transform.translation.z - position.z,
                );
                let push = if flat.length() > 1.0e-4 {
                    flat.normalize()
                } else {
                    Vec2::Y
                };
                let velocity = Vec3::new(push.x, 0.0, push.y) * (KNOCK_SPEED + car.speed * 0.35)
                    + Vec3::Y * KNOCK_LIFT;
                knock_events.push((citizen_index, velocity));
                car.stop_timer = CAR_STOP_SECONDS;
            }
        }
        car_bodies.push((
            Vec2::new(transform.translation.x, transform.translation.z),
            CAR_BODY_RADIUS,
        ));
    }

    let mut pair_bodies: Vec<Body> = traffic
        .iter_mut()
        .map(|(transform, car)| traffic_vehicle_body(&transform, car.along_x, car.direction))
        .collect();
    let mut pair_obstacles = Vec::with_capacity(
        1 + usize::from(parked_vehicle.is_some()) + patrol_vehicle_bodies.len(),
    );
    pair_obstacles.push(player_contact_body);
    if let Some(parked) = parked_vehicle {
        pair_obstacles.push(parked);
    }
    pair_obstacles.extend(patrol_vehicle_bodies.iter().copied());
    pair_obstacles.extend(citizens.iter().filter_map(|(transform, citizen)| {
        (!citizen.dead).then(|| {
            Body::person(Vec2::new(
                transform.translation.x,
                transform.translation.z,
            ))
        })
    }));
    let pair_moved = resolve_traffic_body_pairs(&mut pair_bodies, &pair_obstacles);
    for (index, ((mut transform, mut car), body)) in
        traffic.iter_mut().zip(pair_bodies.into_iter()).enumerate()
    {
        if pair_moved[index] {
            let current = Vec2::new(transform.translation.x, transform.translation.z);
            let forward = (if car.along_x { Vec2::X } else { Vec2::Y }) * car.direction;
            let side = Vec2::new(-forward.y, forward.x);
            car.lane_offset += (body.center - current).dot(side);
            car.stop_timer = car.stop_timer.max(0.15);
            transform.translation.x = body.center.x;
            transform.translation.z = body.center.y;
        }
        traffic_vehicle_bodies[index] = traffic_vehicle_body(&transform, car.along_x, car.direction);
        car_bodies[index] = (
            Vec2::new(transform.translation.x, transform.translation.z),
            CAR_BODY_RADIUS,
        );
    }
}
