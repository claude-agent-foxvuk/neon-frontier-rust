use super::*;

use super::sim_traffic::{
    resolve_traffic_body_pairs, stuck_action, traffic_car_overlaps_body, StuckAction,
};
use crate::physics::bodies_overlap;

#[test]
fn traffic_jam_fallback_reverses_then_goes_ghost_then_despawns() {
    // Лестница фоллбека: без вмешательства игрока затор рассасывается
    // сдачей назад, «призрачным» проездом и тихим деспавном.
    assert_eq!(stuck_action(0.0), StuckAction::Drive);
    assert_eq!(stuck_action(1.9), StuckAction::Drive);
    assert_eq!(stuck_action(2.0), StuckAction::Reverse);
    assert_eq!(stuck_action(3.9), StuckAction::Reverse);
    assert_eq!(stuck_action(4.0), StuckAction::Ghost);
    assert_eq!(stuck_action(6.9), StuckAction::Ghost);
    assert_eq!(stuck_action(7.0), StuckAction::Despawn);
    assert_eq!(stuck_action(30.0), StuckAction::Despawn);
    assert_eq!(stuck_action(f32::NAN), StuckAction::Drive);
}

#[test]
fn officers_exit_by_gta_rules() {
    // Пешком рядом — выходят (уже с первого уровня розыска).
    assert!(officer_should_exit(1, 0.0, false, 0.0, 0.0));
    assert!(officer_should_exit(
        1,
        POLICE_OFFICER_DISEMBARK_DISTANCE,
        false,
        0.0,
        0.0,
    ));
    // Далеко — остаются в машине.
    assert!(!officer_should_exit(
        2,
        POLICE_OFFICER_DISEMBARK_DISTANCE + 0.01,
        false,
        0.0,
        0.0,
    ));
    // За рулём на скорости — не выходят; застрял/остановился — выходят.
    assert!(!officer_should_exit(2, 10.0, true, 15.0, 0.0));
    assert!(officer_should_exit(2, 10.0, true, 0.2, 0.0));
    // Застрявший патруль выпускает офицеров даже к едущему игроку.
    assert!(!officer_should_exit(1, 18.0, true, 10.0, 0.0));
    assert!(officer_should_exit(
        1,
        15.0,
        true,
        10.0,
        PATROL_STUCK_EXIT_SECONDS,
    ));
    // Без розыска и на нечисловых дистанциях — не выходят.
    assert!(!officer_should_exit(
        0,
        5.0,
        false,
        0.0,
        PATROL_STUCK_EXIT_SECONDS,
    ));
    assert!(!officer_should_exit(2, f32::NAN, false, 0.0, 0.0));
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
        shoot: false,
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

    world.get_mut::<Transform>(patrol).unwrap().translation = Vec3::new(15.0, 0.48, 0.0);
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
    // Офицеры выходят уже с первого уровня розыска — как в GTA.
    assert_eq!(foot_officer_count(0), 0);
    assert_eq!(foot_officer_count(1), 2);
    assert_eq!(foot_officer_count(2), 2);
    assert_eq!(foot_officer_count(3), 2);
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
        shoot: false,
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

#[test]
fn police_aim_delay_leaves_time_to_dodge() {
    for level in 0..=6u8 {
        let delay = police_aim_delay(level);
        assert!((0.6..=1.1).contains(&delay), "задержка {delay} вне коридора");
    }
    assert!(police_aim_delay(0) > police_aim_delay(6));
}

#[test]
fn officer_shots_respect_distance_and_speed_spread() {
    let mut close_hits = 0;
    let mut far_fast_hits = 0;
    for tick in 0..400 {
        let now = tick as f32 * 0.17;
        if officer_shot_hits(6.0, 0.0, now, 0) {
            close_hits += 1;
        }
        if officer_shot_hits(24.0, 16.0, now, 0) {
            far_fast_hits += 1;
        }
    }
    assert!(
        close_hits > far_fast_hits * 2,
        "разброс не работает: {close_hits} против {far_fast_hits}"
    );
    assert!(far_fast_hits < 80, "снайперский огонь: {far_fast_hits}");
}
