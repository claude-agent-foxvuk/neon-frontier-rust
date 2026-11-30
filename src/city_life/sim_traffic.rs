use super::*;

pub(super) fn simulate_traffic(
    dt: f32,
    player_flat: Vec2,
    player_forward: Vec3,
    parked_vehicle: Option<Body>,
    player_in_vehicle: bool,
    player_contact_body: Body,
    traffic_vehicle_bodies: &mut Vec<Body>,
    patrol_vehicle_bodies: &[Body],
    traffic_citizen_positions: &[Vec3],
    knock_events: &mut Vec<(usize, Vec3)>,
    car_bodies: &mut Vec<(Vec2, f32)>,
    traffic: &mut Query<
        (&mut Transform, &mut TrafficCar),
        (Without<Citizen>, Without<PolicePatrol>, Without<FootOfficer>),
    >,
    citizens: &Query<
        (&mut Transform, &mut Citizen),
        (Without<TrafficCar>, Without<PolicePatrol>, Without<FootOfficer>),
    >,
) {
    for (index, (mut transform, mut car)) in traffic.iter_mut().enumerate() {
        car.stop_timer = (car.stop_timer - dt).max(0.0);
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
                let delta = forward * car.speed * dt;
                candidate = crate::physics::move_with_slide(candidate, delta, |point| {
                    vehicle_city_collision(point, vehicle_yaw) || blocks_movement(point)
                });
                if candidate.distance(shifted) < delta.length() * 0.5 && blocked_ahead {
                    car.stop_timer = 0.2;
                }
            }
            transform.translation.x = candidate.x;
            transform.translation.z = candidate.y;
        }
        traffic_vehicle_bodies[index] =
            traffic_vehicle_body(&transform, car.along_x, car.direction);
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
        traffic_vehicle_bodies[index] =
            traffic_vehicle_body(&transform, car.along_x, car.direction);
        car_bodies[index] = (
            Vec2::new(transform.translation.x, transform.translation.z),
            CAR_BODY_RADIUS,
        );
    }
}
