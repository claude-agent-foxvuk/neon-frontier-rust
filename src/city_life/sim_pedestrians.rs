use super::*;

/// Радиус преследования и удара агрессивного жителя.
const AGGRESSIVE_CHASE_RANGE: f32 = 14.0;
const AGGRESSIVE_PUNCH_RANGE: f32 = 1.9;
const AGGRESSIVE_PUNCH_DAMAGE: f32 = 6.0;

/// Агрессивный житель (детерминированно ~четверть): вступает в драку
/// с игроком, а не убегает в панике.
pub(super) fn citizen_is_aggressive(phase: f32) -> bool {
    ((phase * 100.0) as i32).rem_euclid(4) == 0
}

/// Пульсирующая перезарядка удара — своя фаза у каждого жителя.
pub(super) fn citizen_strike_ready(phase: f32, now: f32) -> bool {
    (now * 0.8 + phase * 3.1).sin() > 0.93
}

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
    shock: Option<(Vec2, f32)>,
    player_probe: &mut PlayerProbe,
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
    // Твёрдые пропы мира: жители обходят стволы, припаркованные машины и
    // сараи — реестр публикует `publish_static_collision_bodies`.
    let prop_bodies = prop_collision_bodies();
    let citizen_positions: Vec<Vec3> = citizens
        .iter()
        .map(|(_, citizen)| {
            let offset = citizen_offset(now, citizen.phase, citizen.speed, citizen.range);
            let along = if citizen.along_x { Vec3::X } else { Vec3::Z };
            citizen.origin + along * offset + citizen.displacement
        })
        .collect();

    for (index, (mut transform, mut citizen)) in citizens.iter_mut().enumerate() {
        if citizen.dead {
            continue;
        }
        let _phase = now * citizen.speed + citizen.phase;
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
        if !in_vehicle
            && let Some(separation) =
                crate::physics::body_separation_vector(&person_body, player_contact_body)
            {
                citizen.displacement += Vec3::new(separation.x, 0.0, separation.y);
            }
        // Жители обходят твёрдые пропы: стволы, припаркованные машины, сараи.
        for prop in &prop_bodies {
            if prop.center.distance_squared(Vec2::new(current.x, current.z)) < 9.0
                && let Some(separation) = crate::physics::body_separation_vector(&person_body, prop)
            {
                citizen.displacement += Vec3::new(separation.x, 0.0, separation.y);
            }
        }
        let to_player = Vec2::new(current.x - player.x, current.z - player.z);
        let player_distance = to_player.length();
        if player_vehicle_body
            .as_ref()
            .is_some_and(|vehicle| bodies_overlap(vehicle, &person_body))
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
        // Ударная волна взрыва: сбивает с ног и убивает у эпицентра.
        if let Some((center, force)) = shock {
            let away = Vec2::new(current.x - center.x, current.z - center.y);
            let distance = away.length();
            if distance < 16.0 * force.max(0.15) && distance > 1.0e-4 {
                let blast = (1.0 - distance / (16.0 * force.max(0.15))).clamp(0.0, 1.0);
                let blast_velocity = Vec3::new(away.x, 0.0, away.y).normalize()
                    * KNOCK_SPEED
                    * (0.8 + blast)
                    + Vec3::Y * KNOCK_LIFT * (1.0 + blast);
                let blast_damage = if distance < 8.0 {
                    CITIZEN_HEALTH
                } else {
                    1.0
                };
                if blast_velocity.length_squared() > impact_velocity.length_squared() {
                    impact_velocity = blast_velocity;
                    impact_damage = blast_damage.max(impact_damage);
                }
            }
        }
        if impact_damage > 0.0 {
            damage_citizen(&mut citizen, impact_damage);
            citizen.knocked = KNOCK_SECONDS;
            citizen.knock_velocity = impact_velocity;
        }
        // Агрессивные жители идут на игрока и отвечают в ближнем бою.
        let player_distance = current.distance(player);
        if citizen_is_aggressive(citizen.phase)
            && !citizen.dead
            && !in_vehicle
            && player_distance < AGGRESSIVE_CHASE_RANGE
        {
            let toward = (Vec2::new(player.x, player.z) - Vec2::new(current.x, current.z))
                .normalize_or_zero();
            let step =
                (citizen.speed * 1.6 * dt).min((player_distance - AGGRESSIVE_PUNCH_RANGE).max(0.0));
            citizen.origin += Vec3::new(toward.x * step, 0.0, toward.y * step);
            if player_distance < AGGRESSIVE_PUNCH_RANGE + 0.4
                && citizen_strike_ready(citizen.phase, now)
            {
                damage_player(player_probe, AGGRESSIVE_PUNCH_DAMAGE);
                player_incident = true;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggressive_citizens_are_a_stable_quarter_of_the_crowd() {
        let aggressive = (0..400)
            .filter(|i| citizen_is_aggressive(*i as f32 * 0.37))
            .count();
        assert!(
            aggressive > 60 && aggressive < 140,
            "доля агрессивных: {aggressive}"
        );
        assert_eq!(
            citizen_is_aggressive(0.37),
            citizen_is_aggressive(0.37),
        );
    }

    #[test]
    fn strikes_repeat_with_a_cooldown() {
        let mut strikes = 0;
        for step in 0..300 {
            if citizen_strike_ready(1.23, step as f32 * 0.05) {
                strikes += 1;
            }
        }
        assert!(strikes > 3 && strikes < 40, "ударов за 15 сек: {strikes}");
    }
}
