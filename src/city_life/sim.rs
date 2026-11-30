use bevy::prelude::*;

use crate::physics::bodies_overlap;

use super::*;

#[path = "sim_traffic.rs"]
mod sim_traffic;
#[path = "sim_pedestrians.rs"]
mod sim_pedestrians;
#[path = "sim_police.rs"]
mod sim_police;
use sim_police::*;

fn traffic_vehicle_body_at(position: Vec2, along_x: bool, direction: f32) -> Body {
    traffic_vehicle_body(
        &Transform::from_xyz(position.x, 0.48, position.y),
        along_x,
        direction,
    )
}

fn traffic_car_overlaps_body(position: Vec2, along_x: bool, direction: f32, obstacle: &Body) -> bool {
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

fn resolve_traffic_body_pairs(bodies: &mut [Body], static_obstacles: &[Body]) -> Vec<bool> {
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

pub(super) fn simulate_city_life(
    time: Res<Time>,
    mut probe: ResMut<PlayerProbe>,
    game: Option<Res<crate::Game>>,
    mut bodies: ResMut<TrafficBodies>,
    mut wanted: ResMut<WantedState>,
    mut world: ResMut<WorldState>,
    mut restore: ResMut<WorldRestore>,
    mut commands: Commands,
    mut search_memory: Option<ResMut<PoliceSearchMemory>>,
    mut traffic: Query<
        (&mut Transform, &mut TrafficCar),
        (
            Without<Citizen>,
            Without<PolicePatrol>,
            Without<FootOfficer>,
        ),
    >,
    mut citizens: Query<
        (&mut Transform, &mut Citizen),
        (
            Without<TrafficCar>,
            Without<PolicePatrol>,
            Without<FootOfficer>,
        ),
    >,
    mut patrols: Query<
        (&mut Transform, &mut PolicePatrol),
        (Without<TrafficCar>, Without<Citizen>, Without<FootOfficer>),
    >,
    mut officers: Query<
        (&mut Transform, &mut FootOfficer, &mut Visibility),
        (
            Without<TrafficCar>,
            Without<Citizen>,
            Without<PolicePatrol>,
            Without<PoliceSirenLight>,
        ),
    >,
    mut siren_lights: Query<
        (&mut Visibility, &PoliceSirenLight),
        (Without<FootOfficer>, Without<OfficerMuzzleFlash>),
    >,
    mut muzzle_flashes: Query<
        (&mut Visibility, &mut OfficerMuzzleFlash),
        (
            Without<TrafficCar>,
            Without<Citizen>,
            Without<PolicePatrol>,
            Without<FootOfficer>,
            Without<PoliceSirenLight>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 || game.as_ref().is_some_and(|game| !game.started) {
        return;
    }
    if let Some(snapshot) = restore.0.take() {
        restore_world(
            &snapshot,
            &mut probe,
            &mut wanted,
            &mut traffic,
            &mut citizens,
            &mut patrols,
            &mut officers,
        );
    }
    let now = time.elapsed_secs();
    let player = probe.position;
    let player_flat = Vec2::new(player.x, player.z);
    let parked_vehicle = if probe.in_vehicle {
        None
    } else {
        let yaw = game.as_ref().map_or(0.0, |game| game.yaw);
        let forward = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        Some(vehicle_body_from_forward(probe.vehicle_position, forward))
    };
    let punching = probe.punch;
    let player_forward = if probe.forward.length_squared() > 1.0e-6 {
        probe.forward.normalize()
    } else {
        Vec3::NEG_Z
    };
    let player_vehicle_body = probe
        .in_vehicle
        .then(|| vehicle_body_from_forward(player, player_forward));
    let player_contact_body = player_vehicle_body.unwrap_or_else(|| Body::person(player_flat));
    let mut traffic_vehicle_bodies: Vec<Body> = traffic
        .iter()
        .map(|(transform, car)| traffic_vehicle_body(&transform, car.along_x, car.direction))
        .collect();
    let traffic_citizen_positions: Vec<Vec3> = citizens
        .iter()
        .map(|(transform, _)| transform.translation)
        .collect();
    let mut patrol_vehicle_bodies: Vec<Body> = patrols
        .iter()
        .map(|(transform, _)| {
            vehicle_body_from_forward(transform.translation, transform.rotation * Vec3::Z)
        })
        .collect();
    let mut knock_events: Vec<(usize, Vec3)> = Vec::with_capacity(4);
    let mut car_bodies: Vec<(Vec2, f32)> =
        Vec::with_capacity(traffic_vehicle_bodies.len() + patrol_vehicle_bodies.len());

    sim_traffic::simulate_traffic(
        dt,
        player_flat,
        player_forward,
        parked_vehicle,
        probe.in_vehicle,
        player_contact_body,
        &mut traffic_vehicle_bodies,
        &patrol_vehicle_bodies,
        &traffic_citizen_positions,
        &mut knock_events,
        &mut car_bodies,
        &mut traffic,
        &citizens,
    );
    let player_incident = sim_pedestrians::simulate_pedestrians(
        dt,
        now,
        player,
        player_forward,
        &player_vehicle_body,
        &player_contact_body,
        punching,
        probe.in_vehicle,
        &knock_events,
        &mut citizens,
    );

    sim_police::simulate_police(
        dt,
        now,
        player_flat,
        player_incident,
        &player_contact_body,
        &traffic_vehicle_bodies,
        &mut patrol_vehicle_bodies,
        &mut car_bodies,
        &mut *probe,
        &mut *wanted,
        &mut search_memory,
        &mut commands,
        &mut patrols,
        &mut officers,
        &mut siren_lights,
        &mut muzzle_flashes,
    );
    bodies.cars = car_bodies;
    bodies.oriented = traffic_vehicle_bodies;
    bodies.oriented.extend(patrols.iter().map(|(transform, _)| {
        vehicle_body_from_forward(transform.translation, transform.rotation * Vec3::Z)
    }));
    bodies.oriented.extend(citizens.iter().filter_map(|(transform, citizen)| {
        (!citizen.dead).then(|| {
            Body::person(Vec2::new(
                transform.translation.x,
                transform.translation.z,
            ))
        })
    }));
    bodies.oriented.extend(officers.iter().filter_map(|(transform, officer, _)| {
        officer.active.then(|| {
            Body::person(Vec2::new(
                transform.translation.x,
                transform.translation.z,
            ))
        })
    }));
    probe.punch = false;

    let mut snapshot = WorldSnapshot {
        health: probe.health,
        wanted_level: wanted.level,
        wanted_timer: wanted.decay_timer,
        ..Default::default()
    };
    for (transform, car) in &mut traffic {
        snapshot.traffic.push(TrafficSave {
            position: transform.translation,
            speed: car.speed,
            direction: car.direction,
            along_x: car.along_x,
            lane_offset: car.lane_offset,
            avoid_offset: car.avoid_offset,
            stop_timer: car.stop_timer,
        });
    }
    for (_, citizen) in &mut citizens {
        snapshot.citizens.push(CitizenSave {
            origin: citizen.origin,
            phase: citizen.phase,
            speed: citizen.speed,
            range: citizen.range,
            along_x: citizen.along_x,
            displacement: citizen.displacement,
            knock_velocity: citizen.knock_velocity,
            knocked: citizen.knocked,
            health: citizen.health,
            dead: citizen.dead,
        });
    }
    for (transform, patrol) in &mut patrols {
        snapshot.patrols.push(PatrolSave {
            position: transform.translation,
            phase: patrol.phase,
        });
    }
    for (transform, officer, _) in &mut officers {
        snapshot.officers.push(OfficerSave {
            position: transform.translation,
            active: officer.active,
            shot_timer: officer.shot_timer,
        });
    }
    world.snapshot = snapshot;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foot_officers_deploy_only_after_a_patrol_closes_to_standoff_range() {
        assert!(!foot_officer_can_deploy(1, Vec2::ZERO, Vec2::ZERO));
        assert!(!foot_officer_can_deploy(
            2,
            Vec2::new(POLICE_OFFICER_DISEMBARK_DISTANCE + 0.01, 0.0),
            Vec2::ZERO,
        ));
        assert!(foot_officer_can_deploy(
            2,
            Vec2::new(POLICE_OFFICER_DISEMBARK_DISTANCE, 0.0),
            Vec2::ZERO,
        ));
        assert!(!foot_officer_can_deploy(
            2,
            Vec2::new(f32::NAN, 0.0),
            Vec2::ZERO,
        ));
    }

    #[test]
    fn live_patrol_deploys_a_foot_officer_only_after_approaching_the_player() {
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;

        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(16));
        world.insert_resource(time);
        world.insert_resource(PlayerProbe {
            position: Vec3::new(0.0, 0.9, 0.0),
            vehicle_position: Vec3::new(100.0, 0.65, 100.0),
            forward: Vec3::NEG_Z,
            in_vehicle: false,
            punch: false,
            health: 100.0,
        });
        let mut wanted = WantedState::default();
        wanted.level = 2;
        wanted.decay_timer = 120.0;
        world.insert_resource(wanted);
        world.init_resource::<TrafficBodies>();
        world.init_resource::<WorldState>();
        world.init_resource::<WorldRestore>();

        let patrol = world
            .spawn((
                Transform::from_xyz(40.0, 0.48, 0.0),
                PolicePatrol {
                    home: Vec2::new(40.0, 0.0),
                    phase: 0.0,
                },
            ))
            .id();
        let officer = world
            .spawn((
                Transform::from_xyz(42.0, 0.82, 0.0),
                FootOfficer {
                    patrol_index: 0,
                    active: false,
                    shot_timer: 120.0,
                },
                Visibility::Hidden,
            ))
            .id();

        world
            .run_system_once(simulate_city_life)
            .expect("a distant patrol approaches before deploying its officer");
        assert!(!world.get::<FootOfficer>(officer).unwrap().active);
        assert_eq!(*world.get::<Visibility>(officer).unwrap(), Visibility::Hidden);

        world.get_mut::<Transform>(patrol).unwrap().translation = Vec3::new(22.0, 0.48, 0.0);
        world
            .resource_mut::<Time<()>>()
            .advance_by(Duration::from_millis(16));
        world
            .run_system_once(simulate_city_life)
            .expect("a nearby stopped patrol deploys its officer on foot");

        assert!(world.get::<FootOfficer>(officer).unwrap().active);
        assert_eq!(*world.get::<Visibility>(officer).unwrap(), Visibility::Visible);
        let patrol_transform = world.get::<Transform>(patrol).unwrap();
        let patrol_body = vehicle_body_from_forward(
            patrol_transform.translation,
            patrol_transform.rotation * Vec3::Z,
        );
        assert!(!bodies_overlap(&patrol_body, &Body::person(Vec2::ZERO)));

        for _ in 0..140 {
            world
                .resource_mut::<Time<()>>()
                .advance_by(Duration::from_millis(16));
            world
                .run_system_once(simulate_city_life)
                .expect("police patrol keeps a safe standoff while its officer engages on foot");
        }
        let patrol_transform = world.get::<Transform>(patrol).unwrap();
        let patrol_position = Vec2::new(patrol_transform.translation.x, patrol_transform.translation.z);
        assert!(patrol_position.distance(Vec2::ZERO) >= 9.0 - 1.0e-3);
        assert!(patrol_position.distance(Vec2::ZERO) < 9.2);
        let patrol_body = vehicle_body_from_forward(
            patrol_transform.translation,
            patrol_transform.rotation * Vec3::Z,
        );
        assert!(!bodies_overlap(&patrol_body, &Body::person(Vec2::ZERO)));
    }

    #[test]
    fn city_life_stays_frozen_while_the_main_menu_is_open() {
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;

        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(16));
        world.insert_resource(time);
        world.insert_resource(crate::Game::default());
        world.init_resource::<PlayerProbe>();
        world.init_resource::<TrafficBodies>();
        world.init_resource::<WantedState>();
        world.init_resource::<WorldState>();
        world.init_resource::<WorldRestore>();

        let car = world
            .spawn((
                Transform::from_xyz(-40.0, 0.48, 0.0),
                TrafficCar {
                    speed: 6.0,
                    direction: 1.0,
                    along_x: true,
                    stop_timer: 0.0,
                    lane_offset: 0.0,
                    avoid_offset: 0.0,
                },
            ))
            .id();
        let start = world.get::<Transform>(car).unwrap().translation;

        world
            .run_system_once(simulate_city_life)
            .expect("city simulation stays idle in the main menu");

        assert_eq!(world.get::<Transform>(car).unwrap().translation, start);
        assert!(world.resource::<WorldState>().snapshot.traffic.is_empty());
    }

    #[test]
    fn police_remembers_and_searches_the_last_visible_player_position() {
        let mut memory = PoliceSearchMemory::default();
        let last_seen = Vec2::new(12.0, -8.0);
        let hidden_player = Vec2::new(70.0, 40.0);
        update_police_search_memory(&mut memory, 3, last_seen, true, false, 0.016);
        update_police_search_memory(&mut memory, 3, hidden_player, false, false, 1.0);
        assert_eq!(memory.last_seen, Some(last_seen));
        assert_eq!(memory.remaining, POLICE_SEARCH_MEMORY_SECONDS - 1.0);

        let tactics = police_tactics(3, 0, 2.0);
        let target = police_search_target(
            3,
            memory.last_seen.unwrap(),
            Vec2::ZERO,
            0,
            0.0,
            2.0,
            tactics,
            false,
        );
        assert!(target.distance(last_seen) <= tactics.search_radius + 1.0e-5);
        assert!(target.distance(hidden_player) > 1.0);

        let patrol_without_memory = Vec2::new(-20.0, 14.0);
        let local_search = police_search_target(
            3,
            patrol_without_memory,
            patrol_without_memory,
            0,
            0.0,
            2.0,
            tactics,
            false,
        );
        assert!(local_search.distance(patrol_without_memory) <= tactics.search_radius + 1.0e-5);
        assert!(local_search.distance(hidden_player) > 1.0);

        update_police_search_memory(&mut memory, 3, hidden_player, false, true, 0.016);
        assert_eq!(memory.last_seen, Some(hidden_player));
        update_police_search_memory(
            &mut memory,
            3,
            hidden_player,
            false,
            false,
            POLICE_SEARCH_MEMORY_SECONDS,
        );
        assert_eq!(memory.last_seen, None);
        update_police_search_memory(&mut memory, 1, last_seen, true, true, 0.016);
        update_police_search_memory(&mut memory, 0, hidden_player, false, false, 0.016);
        assert_eq!(memory.last_seen, None);
        assert_eq!(memory.remaining, 0.0);
    }

    #[test]
    fn higher_wanted_levels_deploy_and_strengthen_foot_officers() {
        assert_eq!(foot_officer_count(1), 0);
        assert_eq!(foot_officer_count(2), 1);
        assert_eq!(foot_officer_count(3), 1);
        assert_eq!(foot_officer_count(4), 2);
        assert_eq!(foot_officer_count(6), 2);

        let mut previous_speed = 0.0;
        let mut previous_damage_rate = 0.0;
        for level in 2..=6 {
            let speed = foot_officer_speed(level);
            let (damage, cooldown) = police_shot_profile(level);
            assert!(speed > previous_speed);
            assert!(cooldown > 0.0);
            assert!(damage / cooldown > previous_damage_rate);
            previous_speed = speed;
            previous_damage_rate = damage / cooldown;
        }
    }

    #[test]
    fn foot_officers_search_last_seen_position_then_regroup() {
        let player = Vec2::new(70.0, 40.0);
        let last_seen = Vec2::new(12.0, -8.0);
        let patrol = Vec2::new(-20.0, 14.0);

        assert_eq!(
            police_response_target(player, Some(last_seen), patrol, false),
            last_seen
        );
        assert_eq!(
            police_response_target(player, None, patrol, false),
            patrol
        );
        assert_eq!(
            police_response_target(player, Some(last_seen), patrol, true),
            player
        );
    }

    #[test]
    fn traffic_avoidance_uses_oriented_vehicle_contacts() {
        let parallel_lane = Body::vehicle(Vec2::new(0.0, 2.0), 0.0);
        assert!(!traffic_car_overlaps_body(
            Vec2::ZERO,
            true,
            1.0,
            &parallel_lane,
        ));

        let crossing_vehicle =
            Body::vehicle(Vec2::new(0.0, 1.8), std::f32::consts::FRAC_PI_2);
        assert!(traffic_car_overlaps_body(
            Vec2::ZERO,
            true,
            1.0,
            &crossing_vehicle,
        ));

        let nearby_pedestrian = Body::person(Vec2::new(0.0, 1.2));
        assert!(traffic_car_overlaps_body(
            Vec2::ZERO,
            true,
            1.0,
            &nearby_pedestrian,
        ));
    }

    #[test]
    fn police_vehicle_and_officer_contacts_use_oriented_body_shapes() {
        let player = Body::person(Vec2::new(20.0, 20.0));
        let traffic_car = Body::vehicle(Vec2::new(0.0, 1.8), 0.0);
        assert!(police_vehicle_blocked(
            Vec2::ZERO,
            0.0,
            &[traffic_car],
            &player,
        ));
        assert!(!police_vehicle_blocked(
            Vec2::new(0.0, 10.0),
            0.0,
            &[traffic_car],
            &player,
        ));

        let nearby_car = Body::vehicle(Vec2::new(8.0, 0.0), 0.0);
        assert!(officer_blocked(
            Vec2::new(8.2, 0.0),
            &[nearby_car],
            &player,
        ));
        assert!(!officer_blocked(Vec2::new(12.0, 0.0), &[nearby_car], &player));
    }

    #[test]
    fn live_traffic_pair_separation_respects_pedestrian_bodies() {
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;

        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(16));
        world.insert_resource(time);
        world.insert_resource(PlayerProbe {
            position: Vec3::new(120.0, 0.9, 120.0),
            vehicle_position: Vec3::new(122.0, 0.65, 120.0),
            forward: Vec3::NEG_Z,
            in_vehicle: false,
            punch: false,
            health: 100.0,
        });
        world.init_resource::<TrafficBodies>();
        world.init_resource::<WantedState>();
        world.init_resource::<WorldState>();
        world.init_resource::<WorldRestore>();

        for z in [0.0, 1.5] {
            world.spawn((
                Transform::from_xyz(0.0, 0.48, z),
                TrafficCar {
                    speed: 0.0,
                    direction: 1.0,
                    along_x: true,
                    stop_timer: 120.0,
                    lane_offset: 0.0,
                    avoid_offset: 0.0,
                },
            ));
        }
        let pedestrian_origin = Vec3::new(0.0, 0.82, -1.45);
        world.spawn((
            Transform::from_translation(pedestrian_origin),
            Citizen {
                origin: pedestrian_origin,
                phase: 0.0,
                speed: 0.0,
                range: 0.0,
                along_x: true,
                displacement: Vec3::ZERO,
                knock_velocity: Vec3::ZERO,
                knocked: 0.0,
                health: CITIZEN_HEALTH,
                dead: false,
            },
        ));

        for _ in 0..2 {
            world
                .resource_mut::<Time<()>>()
                .advance_by(Duration::from_millis(16));
            world
                .run_system_once(simulate_city_life)
                .expect("live traffic pair separation respects pedestrian OBBs");

            let pedestrian_body = {
                let mut query = world.query_filtered::<(&Transform, &Citizen), With<Citizen>>();
                let (transform, citizen) = query.single(&world).expect("one pedestrian");
                assert!(!citizen.dead);
                assert_eq!(citizen.health, CITIZEN_HEALTH);
                Body::person(Vec2::new(transform.translation.x, transform.translation.z))
            };
            let mut query = world.query_filtered::<(&Transform, &TrafficCar), With<TrafficCar>>();
            for (transform, car) in query.iter(&world) {
                let vehicle = traffic_vehicle_body(transform, car.along_x, car.direction);
                assert!(!bodies_overlap(&vehicle, &pedestrian_body));
            }
        }
    }

    #[test]
    fn overlapping_traffic_vehicles_are_separated_symmetrically_by_obb() {
        let mut bodies = [
            Body::vehicle(Vec2::new(0.0, 0.0), 0.0),
            Body::vehicle(Vec2::new(0.0, 1.4), std::f32::consts::FRAC_PI_2),
        ];
        assert!(bodies_overlap(&bodies[0], &bodies[1]));

        let moved = resolve_traffic_body_pairs(&mut bodies, &[]);

        assert!(moved.iter().all(|did_move| *did_move));
        assert!(!bodies_overlap(&bodies[0], &bodies[1]));
        assert!(bodies.iter().all(|body| body.center.is_finite()));
    }

    #[test]
    fn traffic_pair_separation_does_not_push_a_car_into_a_pedestrian() {
        let mut bodies = [
            Body::vehicle(Vec2::ZERO, 0.0),
            Body::vehicle(Vec2::new(0.0, 1.5), 0.0),
        ];
        let pedestrian = Body::person(Vec2::new(0.0, -1.45));
        assert!(bodies_overlap(&bodies[0], &bodies[1]));
        assert!(!bodies_overlap(&bodies[0], &pedestrian));
        assert!(!bodies_overlap(&bodies[1], &pedestrian));

        let moved = resolve_traffic_body_pairs(&mut bodies, &[pedestrian]);

        assert!(!moved[0]);
        assert!(moved[1]);
        assert!(!bodies_overlap(&bodies[0], &bodies[1]));
        assert!(bodies.iter().all(|body| !bodies_overlap(body, &pedestrian)));
        assert!(bodies.iter().all(|body| body.center.is_finite()));

        let settled = bodies;
        for _ in 0..5 {
            assert!(resolve_traffic_body_pairs(&mut bodies, &[pedestrian])
                .iter()
                .all(|did_move| !did_move));
            assert_eq!(bodies, settled);
        }
    }

    #[test]
    fn traffic_pair_separation_uses_the_free_side_when_building_blocks_a_split() {
        let yaw = std::f32::consts::FRAC_PI_2;
        let mut bodies = [
            Body::vehicle(Vec2::new(58.5, 24.0), yaw),
            Body::vehicle(Vec2::new(60.0, 24.0), yaw),
        ];
        assert!(bodies_overlap(&bodies[0], &bodies[1]));
        assert!(bodies
            .iter()
            .all(|body| !vehicle_city_collision(body.center, body.yaw)));

        let moved = resolve_traffic_body_pairs(&mut bodies, &[]);
        assert!(moved[0]);
        assert!(!moved[1]);
        assert!(!bodies_overlap(&bodies[0], &bodies[1]));
        assert!(bodies
            .iter()
            .all(|body| !vehicle_city_collision(body.center, body.yaw)));

        let settled = bodies;
        for _ in 0..5 {
            assert!(resolve_traffic_body_pairs(&mut bodies, &[])
                .iter()
                .all(|did_move| !did_move));
            assert_eq!(bodies, settled);
        }
    }
}
