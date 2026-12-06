use super::*;

pub(super) const POLICE_SEARCH_MEMORY_SECONDS: f32 = 12.0;

#[derive(Clone, Copy, Default, Resource)]
pub(in crate::city_life::base) struct PoliceSearchMemory {
    pub(super) last_seen: Option<Vec2>,
    pub(super) remaining: f32,
}

pub(super) fn update_police_search_memory(
    memory: &mut PoliceSearchMemory,
    wanted_level: u8,
    player_position: Vec2,
    incident: bool,
    police_has_sight: bool,
    dt: f32,
) {
    if wanted_level == 0 {
        memory.last_seen = None;
        memory.remaining = 0.0;
    } else if incident || police_has_sight {
        memory.last_seen = Some(player_position);
        memory.remaining = POLICE_SEARCH_MEMORY_SECONDS;
    } else if memory.last_seen.is_some() {
        memory.remaining = (memory.remaining - dt.max(0.0)).max(0.0);
        if memory.remaining == 0.0 {
            memory.last_seen = None;
        }
    }
}

pub(super) fn police_search_target(
    level: u8,
    center: Vec2,
    patrol_position: Vec2,
    patrol_index: usize,
    phase: f32,
    now: f32,
    tactics: PoliceTactics,
    player_visible: bool,
) -> Vec2 {
    let search_phase = now * (0.45 + level as f32 * 0.08) + phase;
    let search_offset = Vec2::new(search_phase.cos(), search_phase.sin()) * tactics.search_radius;
    if level >= 2 {
        if player_visible {
            center
        } else {
            center + search_offset
        }
    } else {
        let to_target = center - patrol_position;
        let side = Vec2::new(-to_target.y, to_target.x).normalize_or_zero();
        let flank_side = if patrol_index % 2 == 0 { 1.0 } else { -1.0 };
        center + side * (tactics.flank_distance * flank_side) + search_offset
    }
}

pub(super) const POLICE_OFFICER_DISEMBARK_DISTANCE: f32 = 30.0;

pub(super) fn foot_officer_can_deploy(wanted_level: u8, patrol_position: Vec2, player_position: Vec2) -> bool {
    wanted_level >= 2
        && patrol_position.is_finite()
        && player_position.is_finite()
        && patrol_position.distance_squared(player_position)
            <= POLICE_OFFICER_DISEMBARK_DISTANCE * POLICE_OFFICER_DISEMBARK_DISTANCE
}

pub(super) fn foot_officer_count(level: u8) -> usize {
    match level {
        0..=1 => 0,
        _ => 2,
    }
}

pub(super) fn foot_officer_speed(level: u8) -> f32 {
    match level {
        0..=2 => OFFICER_SPEED,
        3 => 5.8,
        4 => 6.4,
        5 => 7.0,
        _ => 7.6,
    }
}

pub(super) fn police_shot_profile(level: u8) -> (f32, f32) {
    match level {
        0..=2 => (POLICE_SHOT_DAMAGE, POLICE_SHOT_COOLDOWN),
        3 => (8.0, 1.15),
        4 => (8.5, 1.05),
        5 => (9.0, 1.0),
        _ => (10.0, 0.9),
    }
}

pub(super) fn police_response_target(
    player_position: Vec2,
    last_seen: Option<Vec2>,
    patrol_position: Vec2,
    police_has_sight: bool,
) -> Vec2 {
    if police_has_sight {
        player_position
    } else {
        last_seen.unwrap_or(patrol_position)
    }
}

pub(super) fn police_vehicle_blocked(position: Vec2, yaw: f32, blockers: &[Body], player: &Body) -> bool {
    let patrol = Body::vehicle(position, yaw);
    bodies_overlap(&patrol, player) || blockers.iter().any(|body| bodies_overlap(&patrol, body))
}

pub(super) fn officer_blocked(position: Vec2, blockers: &[Body], player: &Body) -> bool {
    let officer = Body::person(position);
    bodies_overlap(&officer, player) || blockers.iter().any(|body| bodies_overlap(&officer, body))
}

pub(super) fn simulate_police(
    dt: f32,
    now: f32,
    player_flat: Vec2,
    player_incident: bool,
    player_contact_body: &Body,
    traffic_vehicle_bodies: &[Body],
    patrol_vehicle_bodies: &mut Vec<Body>,
    car_bodies: &mut Vec<(Vec2, f32)>,
    probe: &mut PlayerProbe,
    wanted: &mut WantedState,
    mut search_memory: &mut Option<ResMut<'_, PoliceSearchMemory>>,
    commands: &mut Commands<'_, '_>,
    patrols: &mut Query<'_, '_, (&mut Transform, &mut PolicePatrol), (Without<TrafficCar>, Without<Citizen>, Without<FootOfficer>)>,
    officers: &mut Query<'_, '_, (&mut Transform, &mut FootOfficer, &mut Visibility), (Without<TrafficCar>, Without<Citizen>, Without<PolicePatrol>, Without<PoliceSirenLight>)>,
    siren_lights: &mut Query<'_, '_, (&mut Visibility, &PoliceSirenLight), (Without<FootOfficer>, Without<OfficerMuzzleFlash>)>,
    muzzle_flashes: &mut Query<'_, '_, (&mut Visibility, &mut OfficerMuzzleFlash), (Without<TrafficCar>, Without<Citizen>, Without<PolicePatrol>, Without<FootOfficer>, Without<PoliceSirenLight>)>,
) {
    let police_has_sight = wanted.level > 0
        && (patrols.iter().any(|(transform, _)| {
            police_line_of_sight_clear(
                Vec2::new(transform.translation.x, transform.translation.z),
                player_flat,
            )
        }) || officers.iter().any(|(transform, officer, _)| {
            officer.active
                && officer.patrol_index < foot_officer_count(wanted.level)
                && police_line_of_sight_clear(
                    Vec2::new(transform.translation.x, transform.translation.z),
                    player_flat,
                )
        }));
    wanted.tick(dt, player_incident);
    let search_position = if let Some(memory) = search_memory.as_deref_mut() {
        update_police_search_memory(
            memory,
            wanted.level,
            player_flat,
            player_incident,
            police_has_sight,
            dt,
        );
        memory.last_seen
    } else {
        let mut memory = PoliceSearchMemory::default();
        update_police_search_memory(
            &mut memory,
            wanted.level,
            player_flat,
            player_incident,
            police_has_sight,
            dt,
        );
        let last_seen = memory.last_seen;
        commands.insert_resource(memory);
        last_seen
    };
    for (mut visibility, siren) in siren_lights.iter_mut() {
        *visibility = if police_siren_visible(wanted.level, siren.phase, now) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (index, (mut transform, patrol)) in patrols.iter_mut().enumerate() {
        let position = Vec2::new(transform.translation.x, transform.translation.z);
        let tactics = if wanted.level > 0 {
            Some(police_tactics(wanted.level, index, now))
        } else {
            None
        };
        let target = if let Some(tactics) = tactics {
            let center = if police_has_sight {
                player_flat
            } else {
                search_position.unwrap_or(position)
            };
            police_search_target(
                wanted.level,
                center,
                position,
                index,
                patrol.phase,
                now,
                tactics,
                police_has_sight,
            )
        } else {
            patrol.home
                + Vec2::new(
                    (now * 0.35 + patrol.phase).sin() * 8.0,
                    (now * 0.28 + patrol.phase).cos() * 5.0,
                )
        };
        let delta = target - position;
        let distance = delta.length();
        let stop_distance = if wanted.level >= 2 {
            9.0
        } else {
            tactics.map_or(5.5, |tactics| tactics.stop_distance)
        };
        if distance > stop_distance {
            let speed = tactics.map_or(2.4, |tactics| tactics.speed);
            let movement = delta.normalize() * (speed * dt).min(distance - stop_distance);
            let vehicle_yaw = movement.y.atan2(movement.x);
            let mut blockers = traffic_vehicle_bodies.to_vec();
            blockers.extend(
                patrol_vehicle_bodies
                    .iter()
                    .enumerate()
                    .filter_map(|(other, body)| (other != index).then_some(*body)),
            );
            let next = crate::physics::move_with_slide(position, movement, |point| {
                vehicle_city_collision(point, vehicle_yaw)
                    || police_vehicle_blocked(point, vehicle_yaw, &blockers, player_contact_body)
            });
            let step = next - position;
            transform.translation.x = next.x;
            transform.translation.z = next.y;
            // Кузов всегда развёрнут по фактическому шагу: тело машины
            // совпадает с проверками коллизий, поэтому полиция физически
            // не может проехать сквозь стену или другую машину.
            if step.length_squared() > 1.0e-5 {
                transform.rotation = Quat::from_rotation_y(step.x.atan2(step.y));
            }
            patrol_vehicle_bodies[index] =
                vehicle_body_from_forward(transform.translation, transform.rotation * Vec3::Z);
        }
        car_bodies.push((
            Vec2::new(transform.translation.x, transform.translation.z),
            CAR_BODY_RADIUS + 0.25,
        ));
    }

    let updated_patrol_positions: Vec<Vec2> = patrols
        .iter()
        .map(|(transform, _)| Vec2::new(transform.translation.x, transform.translation.z))
        .collect();
    let mut officer_bodies: Vec<Option<Body>> = officers
        .iter()
        .map(|(transform, officer, _)| {
            officer.active.then(|| {
                Body::person(Vec2::new(
                    transform.translation.x,
                    transform.translation.z,
                ))
            })
        })
        .collect();
    let mut shots_fired = Vec::new();
    for (officer_index, (mut transform, mut officer, mut visibility)) in
        officers.iter_mut().enumerate()
    {
        if wanted.level < 2 || officer.patrol_index >= foot_officer_count(wanted.level) {
            officer.active = false;
            officer_bodies[officer_index] = None;
            *visibility = Visibility::Hidden;
            continue;
        }
        if !officer.active {
            let patrol_position = updated_patrol_positions
                .get(officer.patrol_index)
                .copied()
                .unwrap_or(player_flat);
            if !foot_officer_can_deploy(wanted.level, patrol_position, player_flat) {
                officer_bodies[officer_index] = None;
                *visibility = Visibility::Hidden;
                continue;
            }
            let side = if officer.patrol_index % 2 == 0 {
                Vec2::X
            } else {
                -Vec2::X
            };
            transform.translation = Vec3::new(
                patrol_position.x + side.x * (CAR_BODY_RADIUS + OFFICER_BODY_RADIUS + 0.35),
                0.82,
                patrol_position.y + side.y * (CAR_BODY_RADIUS + OFFICER_BODY_RADIUS + 0.35),
            );
            officer.active = true;
        }
        *visibility = Visibility::Visible;

        let position = Vec2::new(transform.translation.x, transform.translation.z);
        let patrol_position = updated_patrol_positions
            .get(officer.patrol_index)
            .copied()
            .unwrap_or(player_flat);
        let officer_target = police_response_target(
            player_flat,
            search_position,
            patrol_position,
            police_has_sight,
        );
        let to_target = officer_target - position;
        let distance = to_target.length();
        let speed = foot_officer_speed(wanted.level);
        let movement = if distance > OFFICER_STOP_DISTANCE {
            to_target.normalize() * (speed * dt).min(distance - OFFICER_STOP_DISTANCE)
        } else if distance < OFFICER_RETREAT_DISTANCE {
            -to_target.normalize() * (speed * dt).min(OFFICER_RETREAT_DISTANCE - distance)
        } else {
            Vec2::ZERO
        };
        let mut next = position;
        if movement.length_squared() > 0.0 {
            let mut blockers = traffic_vehicle_bodies.to_vec();
            blockers.extend(patrol_vehicle_bodies.iter().copied());
            blockers.extend(officer_bodies.iter().enumerate().filter_map(|(other, body)| {
                (other != officer_index).then_some(*body).flatten()
            }));
            next = crate::physics::move_with_slide(position, movement, |point| {
                city_collision(point, OFFICER_BODY_RADIUS)
                    || officer_blocked(point, &blockers, player_contact_body)
            });
        }
        transform.translation.x = next.x;
        transform.translation.z = next.y;
        officer_bodies[officer_index] = Some(Body::person(next));
        let facing_target = if police_has_sight {
            player_flat
        } else {
            officer_target
        };
        let facing = facing_target - next;
        if facing.length_squared() > 1.0e-5 {
            transform.rotation = Quat::from_rotation_y(facing.x.atan2(facing.y));
        }

        officer.shot_timer = (officer.shot_timer - dt).max(0.0);
        let officer_distance = next.distance(player_flat);
        let clear_line = police_line_of_sight_clear(next, player_flat);
        if officer.shot_timer <= 0.0 && can_police_shoot(officer_distance, clear_line) {
            let (shot_damage, shot_cooldown) = police_shot_profile(wanted.level);
            damage_player(probe, shot_damage);
            officer.shot_timer = shot_cooldown;
            shots_fired.push(officer.patrol_index);
        }
    }
    for (mut visibility, mut flash) in muzzle_flashes.iter_mut() {
        if wanted.level < 2 {
            flash.remaining = 0.0;
        } else if shots_fired.contains(&flash.patrol_index) {
            flash.remaining = POLICE_MUZZLE_FLASH_SECONDS;
        } else {
            flash.remaining = (flash.remaining - dt).max(0.0);
        }
        *visibility = if flash.remaining > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
