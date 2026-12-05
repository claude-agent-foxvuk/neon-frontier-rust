use super::*;

pub(super) fn simulate_pedestrians(
    dt: f32,
    now: f32,
    player: Vec3,
    player_forward: Vec3,
    player_vehicle_body: &Option<Body>,
    player_contact_body: &Body,
    punching: bool,
    shooting: bool,
    in_vehicle: bool,
    knock_events: &[(usize, Vec3)],
    citizens: &mut Query<
        (&mut Transform, &mut Citizen),
        (Without<TrafficCar>, Without<PolicePatrol>, Without<FootOfficer>),
    >,
) -> bool {
    let mut player_incident = false;
    for (_, mut citizen) in citizens.iter_mut() {
        if !citizen.dead && citizen.knocked <= 0.0 {
            citizen.displacement = citizen.displacement.lerp(Vec3::ZERO, (dt * 3.0).min(1.0));
            citizen.knock_velocity = Vec3::ZERO;
        }
    }
    let citizen_positions: Vec<Vec3> = citizens
        .iter()
        .map(|(_, citizen)| {
            let offset = citizen_offset(now, citizen.phase, citizen.speed, citizen.range);
            let along = if citizen.along_x { Vec3::X } else { Vec3::Z };
            citizen.origin + along * offset + citizen.displacement
        })
        .collect();

    let mut citizen_index = 0;
    for (mut transform, mut citizen) in citizens.iter_mut() {
        let index = citizen_index;
        citizen_index += 1;
        if citizen.dead {
            continue;
        }
        let phase = now * citizen.speed + citizen.phase;
        let offset = citizen_offset(now, citizen.phase, citizen.speed, citizen.range);
        let ahead = citizen_offset(
            now + 0.08,
            citizen.phase,
            citizen.speed,
            citizen.range,
        );
        let direction = if ahead >= offset { 1.0 } else { -1.0 };
        let along = if citizen.along_x { Vec3::X } else { Vec3::Z };
        let base = citizen.origin + along * offset;
        let current = base + citizen.displacement;
        let mut impact_velocity = Vec3::ZERO;
        let mut impact_damage = 0.0;
        for (target, velocity) in knock_events {
            if *target == index {
                impact_velocity = *velocity;
                impact_damage = CITIZEN_HEALTH;
            }
        }
        let person_body = Body::person(Vec2::new(current.x, current.z));
        for (other, position) in citizen_positions.iter().enumerate() {
            if other == index {
                continue;
            }
            let other_body = Body::person(Vec2::new(position.x, position.z));
            if let Some(mut separation) =
                crate::physics::body_separation_vector(&person_body, &other_body)
            {
                if person_body.center.distance_squared(other_body.center) <= 1.0e-8
                    && index > other
                {
                    separation = -separation;
                }
                citizen.displacement += Vec3::new(separation.x, 0.0, separation.y) * 0.5;
            }
        }
        if !in_vehicle {
            if let Some(separation) =
                crate::physics::body_separation_vector(&person_body, &player_contact_body)
            {
                citizen.displacement += Vec3::new(separation.x, 0.0, separation.y);
            }
        }
        let to_player = Vec2::new(current.x - player.x, current.z - player.z);
        let player_distance = to_player.length();
        if player_vehicle_body
            .as_ref()
            .map_or(false, |vehicle| bodies_overlap(vehicle, &person_body))
        {
            let push = if player_distance > 1.0e-4 {
                to_player.normalize()
            } else {
                Vec2::Y
            };
            impact_velocity = Vec3::new(push.x, 0.0, push.y) * KNOCK_SPEED + Vec3::Y * KNOCK_LIFT;
            impact_damage = CITIZEN_HEALTH;
            player_incident = true;
        } else if punching && player_distance < PUNCH_RANGE && player_distance > 1.0e-4 {
            let to_citizen = Vec3::new(current.x - player.x, 0.0, current.z - player.z);
            let aim = to_citizen.normalize().dot(player_forward);
            if aim > PUNCH_CONE || player_distance < BODY_PUSH {
                impact_velocity = to_citizen.normalize() * PUNCH_KNOCK + Vec3::Y * KNOCK_LIFT;
                impact_damage = 1.0;
                player_incident = true;
            }
        } else if shooting && player_distance < SHOT_RANGE && player_distance > 1.0e-4 {
            let to_citizen = Vec3::new(current.x - player.x, 0.0, current.z - player.z);
            let aim = to_citizen.normalize().dot(player_forward);
            if aim > SHOT_CONE {
                impact_velocity = to_citizen.normalize() * SHOT_KNOCK + Vec3::Y * KNOCK_LIFT;
                impact_damage = CITIZEN_HEALTH;
                player_incident = true;
            }
        }
        if impact_damage > 0.0 {
            damage_citizen(&mut citizen, impact_damage);
            citizen.knocked = KNOCK_SECONDS;
            citizen.knock_velocity = impact_velocity;
        }
        if citizen.knocked > 0.0 {
            let mut displacement = citizen.displacement;
            let mut velocity = citizen.knock_velocity;
            let mut knocked = citizen.knocked;
            resolve_knock(&mut displacement, &mut velocity, &mut knocked, dt);
            citizen.displacement = displacement;
            citizen.knock_velocity = velocity;
            citizen.knocked = knocked;
        }
        let fallen = if citizen.dead {
            1.0
        } else if citizen.knocked > 0.0 {
            (citizen.knocked / KNOCK_SECONDS).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let path_rotation = pedestrian_rotation(citizen.along_x, direction);
        transform.translation = base + citizen.displacement - Vec3::Y * (FALL_TILT * fallen);
        transform.rotation =
            path_rotation * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2 * fallen);
    }
    player_incident
}
