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
        let flank_side = if patrol_index.is_multiple_of(2) { 1.0 } else { -1.0 };
        center + side * (tactics.flank_distance * flank_side) + search_offset
    }
}

pub(super) const POLICE_OFFICER_DISEMBARK_DISTANCE: f32 = 18.0;
/// Магазин и перезарядка табельного оружия офицеров.
pub(super) const OFFICER_MAG_SIZE: u32 = 8;
pub(super) const OFFICER_RELOAD_SECONDS: f32 = 2.2;

/// Задержка прицеливания перед выстрелом: 0.6–1.1 секунды в зависимости
/// от уровня розыска — время на укрытие и уход из-под огня.
pub(super) fn police_aim_delay(level: u8) -> f32 {
    (1.1 - level as f32 * 0.08).clamp(0.6, 1.1)
}

/// Реалистичный разброс: точность падает с дистанцией и скоростью цели,
/// выстрел детерминированно «шумит» по времени и номеру офицера.
pub(super) fn officer_shot_hits(distance: f32, target_speed: f32, now: f32, index: usize) -> bool {
    let noise = ((now * 37.0 + index as f32 * 17.3).sin() * 43_758.547)
        .fract()
        .abs();
    let accuracy = (1.0 - distance / 26.0).clamp(0.25, 0.92)
        * (1.0 - (target_speed / 18.0).clamp(0.0, 0.55));
    noise < accuracy
}
pub(super) const OFFICER_EXIT_STOPPED_DISTANCE: f32 = 14.0;
pub(super) const OFFICER_EXIT_STUCK_DISTANCE: f32 = 16.0;
pub(super) const OFFICER_EXIT_SECONDS: f32 = 0.5;
pub(super) const PATROL_STUCK_EXIT_SECONDS: f32 = 2.5;

/// GTA-логика выхода офицеров из машины: они покидают патруль, когда игрок
/// идёт пешком рядом, застрял/остановился за рулём или сам крейсер увяз
/// (застревание — единственная «поломка» у патрулей, прочности у них нет).
pub(super) fn officer_should_exit(
    wanted_level: u8,
    patrol_distance: f32,
    player_in_vehicle: bool,
    player_speed: f32,
    patrol_stuck_seconds: f32,
) -> bool {
    if wanted_level == 0 || !patrol_distance.is_finite() || patrol_distance < 0.0 {
        return false;
    }
    let player_on_foot = !player_in_vehicle;
    let player_stopped = player_in_vehicle && player_speed <= 1.5;
    (player_on_foot && patrol_distance <= POLICE_OFFICER_DISEMBARK_DISTANCE)
        || (player_stopped && patrol_distance <= OFFICER_EXIT_STOPPED_DISTANCE)
        || (patrol_stuck_seconds >= PATROL_STUCK_EXIT_SECONDS
            && patrol_distance <= OFFICER_EXIT_STUCK_DISTANCE)
}

pub(super) fn foot_officer_count(level: u8) -> usize {
    match level {
        0 => 0,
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
    player_speed: f32,
    player_contact_body: &Body,
    traffic_vehicle_bodies: &[Body],
    patrol_vehicle_bodies: &mut [Body],
    car_bodies: &mut Vec<(Vec2, f32)>,
    probe: &mut PlayerProbe,
    wanted: &mut WantedState,
    search_memory: &mut Option<ResMut<'_, PoliceSearchMemory>>,
    commands: &mut Commands<'_, '_>,
    patrol_history: &mut Vec<(Vec2, f32)>,
    exit_timers: &mut Vec<f32>,
    aim_timers: &mut Vec<f32>,
    ammo: &mut Vec<u32>,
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
        // Тактика перехвата: экипажи упреждают траекторию игрока и на 2+
        // звёздах заходят с разных сторон, а не топчутся в хвосте.
        let target = if police_has_sight {
            let lead = Vec2::new(probe.forward.x, probe.forward.z)
                * player_speed
                * if wanted.level >= 2 { 0.6 } else { 0.35 };
            let flank = if wanted.level >= 2 && index % 2 == 1 {
                let to_player = (player_flat - position).normalize_or_zero();
                Vec2::new(-to_player.y, to_player.x) * 10.0
            } else {
                Vec2::ZERO
            };
            player_flat + lead + flank
        } else {
            target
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
            let mut movement = delta.normalize() * (speed * dt).min(distance - stop_distance);
            // Застряли в углу или на бордюре — мгновенно сдаём назад
            // с выворотом руля и возвращаемся в погоню.
            let stuck = patrol_history.get(index).map_or(0.0, |entry| entry.1);
            if stuck > 1.2 {
                let sideways = Vec2::new(-movement.y, movement.x)
                    * 0.45
                    * if index % 2 == 0 { 1.0 } else { -1.0 };
                movement = -movement * 0.6 + sideways;
            }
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
    // Застревание патрулей: крейсер хочет ехать, но не двигается. Застрявшая
    // машина — сигнал выйти из неё и продолжить погоню пешком.
    patrol_history.resize(updated_patrol_positions.len(), (Vec2::NAN, 0.0));
    for (index, position) in updated_patrol_positions.iter().enumerate() {
        let entry = &mut patrol_history[index];
        if !entry.0.is_finite() {
            *entry = (*position, 0.0);
            continue;
        }
        let moved = (*position - entry.0).length();
        entry.0 = *position;
        entry.1 = if moved < 0.05 {
            (entry.1 + dt).min(30.0)
        } else {
            0.0
        };
    }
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
    let officer_count = officers.iter().count();
    exit_timers.resize(officer_count, 0.0);
    aim_timers.resize(officer_count, 0.0);
    if ammo.len() < officer_count {
        ammo.extend((ammo.len()..officer_count).map(|_| OFFICER_MAG_SIZE));
    }
    let mut shots_fired = Vec::new();
    for (officer_index, (mut transform, mut officer, mut visibility)) in
        officers.iter_mut().enumerate()
    {
        let patrol_position = updated_patrol_positions
            .get(officer.patrol_index)
            .copied()
            .unwrap_or(player_flat);
        if officer.active {
            // Игрок улизнул или розыск окончен — офицер идёт обратно к машине
            // (движение делает return_foot_officers), погоню не продолжает.
            if officer_should_return_to_patrol(
                wanted.level,
                player_flat,
                patrol_position,
                probe.in_vehicle,
                player_speed,
            ) {
                officer.shot_timer = (officer.shot_timer - dt).max(0.0);
                officer_bodies[officer_index] = Some(Body::person(Vec2::new(
                    transform.translation.x,
                    transform.translation.z,
                )));
                continue;
            }
            // Выход из машины: модель за полсекунды вышагивает от кузова к двери.
            if exit_timers[officer_index] > 0.0 {
                let progress =
                    1.0 - (exit_timers[officer_index] / OFFICER_EXIT_SECONDS).clamp(0.0, 1.0);
                let side = if officer.patrol_index % 2 == 0 {
                    Vec2::X
                } else {
                    -Vec2::X
                };
                let door = side * (CAR_BODY_RADIUS + OFFICER_BODY_RADIUS + 0.35);
                let flat = patrol_position + door * progress;
                transform.translation = Vec3::new(flat.x, 0.82, flat.y);
                exit_timers[officer_index] = (exit_timers[officer_index] - dt).max(0.0);
                officer_bodies[officer_index] = Some(Body::person(flat));
                continue;
            }
        } else {
            // Офицер в машине и выходит только по правилам GTA: игрок пешком
            // рядом, застрял за рулём или сам патруль увяз. Слоты резерва
            // (patrol_index = usize::MAX) остаются ждать в машине.
            let stuck = patrol_history
                .get(officer.patrol_index)
                .map_or(0.0, |entry| entry.1);
            if officer.patrol_index >= foot_officer_count(wanted.level)
                || !officer_should_exit(
                    wanted.level,
                    patrol_position.distance(player_flat),
                    probe.in_vehicle,
                    player_speed,
                    stuck,
                )
            {
                officer_bodies[officer_index] = None;
                *visibility = Visibility::Hidden;
                continue;
            }
            // Выход из машины: модель появляется в кузове и вышагивает к двери.
            officer.active = true;
            exit_timers[officer_index] = OFFICER_EXIT_SECONDS;
            // Выход решительный: офицер сразу берёт игрока на прицел.
            aim_timers[officer_index] = (police_aim_delay(wanted.level) - 0.5).max(0.0);
            transform.translation = Vec3::new(patrol_position.x, 0.82, patrol_position.y);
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
        // Тактика пеших: держат огневую дистанцию, заходят с флангов
        // и на перезарядке уходят в сторону, не сбиваясь в кучу.
        let to_officer_line = (position - player_flat).normalize_or_zero();
        let flank = Vec2::new(-to_officer_line.y, to_officer_line.x)
            * if officer.patrol_index % 2 == 0 { 5.0 } else { -5.0 };
        let to_target = officer_target + flank - position;
        let distance = to_target.length();
        let speed = foot_officer_speed(wanted.level);
        let mut movement = if distance > OFFICER_STOP_DISTANCE {
            to_target.normalize() * (speed * dt).min(distance - OFFICER_STOP_DISTANCE)
        } else if distance < OFFICER_RETREAT_DISTANCE {
            -to_target.normalize() * (speed * dt).min(OFFICER_RETREAT_DISTANCE - distance)
        } else {
            Vec2::ZERO
        };
        if officer.shot_timer > 1.2 {
            let strafe = Vec2::new(-to_target.y, to_target.x).normalize_or_zero()
                * (speed * dt * 0.6)
                * if officer_index % 2 == 0 { 1.0 } else { -1.0 };
            movement += strafe;
        }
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
        let in_range = can_police_shoot(officer_distance, clear_line);
        // Прицеливание: коп не бьёт как электрошокер — нужна задержка
        // реакции, а огонь ведётся с разбросом и через магазин.
        if in_range {
            aim_timers[officer_index] = (aim_timers[officer_index] + dt).min(3.0);
        } else {
            aim_timers[officer_index] = 0.0;
        }
        let delay = police_aim_delay(wanted.level);
        if officer.shot_timer <= 0.0 && in_range && aim_timers[officer_index] >= delay {
            aim_timers[officer_index] = delay * 0.35;
            if officer_shot_hits(officer_distance, player_speed, now, officer.patrol_index) {
                let (shot_damage, shot_cooldown) = police_shot_profile(wanted.level);
                damage_player(probe, shot_damage);
                officer.shot_timer = shot_cooldown;
            } else {
                officer.shot_timer = 0.55;
            }
            ammo[officer_index] = ammo[officer_index].saturating_sub(1);
            if ammo[officer_index] == 0 {
                ammo[officer_index] = OFFICER_MAG_SIZE;
                officer.shot_timer = officer.shot_timer.max(OFFICER_RELOAD_SECONDS);
            }
            shots_fired.push(officer.patrol_index);
            // Выстрел слышен: дульная вспышка уже есть, добавляем звук.
            commands.queue(|world: &mut World| {
                world.resource_mut::<crate::audio::AudioCue>().shot = true;
            });
        }
    }
    for (mut visibility, mut flash) in muzzle_flashes.iter_mut() {
        if wanted.level == 0 {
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
