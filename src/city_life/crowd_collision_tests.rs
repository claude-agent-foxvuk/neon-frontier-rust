use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{Time, Transform, Vec2, Vec3, World};
use std::time::Duration;

use super::*;
use crate::physics::{bodies_overlap, Body};

#[test]
fn live_overlapping_pedestrians_separate_by_obb_without_wanted_level() {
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

    for x in [0.0, 0.2] {
        let origin = Vec3::new(x, 0.82, 0.0);
        world.spawn((
            Transform::from_translation(origin),
            Citizen {
                origin,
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
    }

    world
        .run_system_once(simulate_city_life)
        .expect("live city simulation separates overlapping pedestrians");

    let mut query = world.query_filtered::<(&Transform, &Citizen), With<Citizen>>();
    let pedestrians: Vec<_> = query
        .iter(&world)
        .map(|(transform, citizen)| {
            assert!(!citizen.dead);
            Body::person(Vec2::new(transform.translation.x, transform.translation.z))
        })
        .collect();
    assert_eq!(pedestrians.len(), 2);
    assert!(!bodies_overlap(&pedestrians[0], &pedestrians[1]));
    assert_eq!(world.resource::<WorldState>().snapshot.wanted_level, 0);
}

#[test]
fn live_traffic_car_stops_clear_of_building_obb() {
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(50));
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

    world.spawn((
        Transform::from_xyz(10.7, 0.48, 72.0),
        TrafficCar {
            speed: 20.0,
            direction: 1.0,
            along_x: true,
            stop_timer: 0.0,
            lane_offset: 0.0,
            avoid_offset: 0.0,
        },
    ));

    world
        .run_system_once(simulate_city_life)
        .expect("live city simulation stops traffic before a building OBB");

    let mut query = world.query_filtered::<(&Transform, &TrafficCar), With<TrafficCar>>();
    let (transform, car) = query.single(&world).expect("one traffic car remains");
    let body = traffic_vehicle_body(transform, car.along_x, car.direction);
    let building = Body::new(Vec2::new(24.0, 72.0), 11.0, 14.0, 0.0);
    assert!(!bodies_overlap(&body, &building));
    assert!(!vehicle_city_collision(body.center, body.yaw));
    assert!(transform.translation.x <= 10.7 + 1.0e-4);
}

#[test]
fn live_citizen_path_and_knockback_stop_before_water() {
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(50));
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

    for knocked in [false, true] {
        let origin = Vec3::new(if knocked { 10.0 } else { -10.0 }, 0.82, 509.4);
        world.spawn((
            Transform::from_translation(origin),
            Citizen {
                origin,
                phase: std::f32::consts::FRAC_PI_2,
                speed: 0.0,
                range: if knocked { 0.0 } else { 2.0 },
                along_x: false,
                displacement: Vec3::ZERO,
                knock_velocity: if knocked { Vec3::Z * 20.0 } else { Vec3::ZERO },
                knocked: if knocked { 1.0 } else { 0.0 },
                health: CITIZEN_HEALTH,
                dead: false,
            },
        ));
    }

    for _ in 0..8 {
        world.resource_mut::<Time<()>>().advance_by(Duration::from_millis(50));
        world.run_system_once(simulate_city_life).expect("citizens stay on the shore");
        world
            .run_system_once(constrain_citizens_to_land)
            .expect("the live simulation keeps citizen paths and knockback on land");
        let mut query = world.query_filtered::<(&Transform, &Citizen), With<Citizen>>();
        let mut count = 0;
        for (transform, citizen) in query.iter(&world) {
            assert!(!citizen.dead);
            let position = Vec2::new(transform.translation.x, transform.translation.z);
            assert!(!city_collision(position, CITIZEN_BODY_RADIUS));
            assert!(position.y + CITIZEN_BODY_RADIUS <= crate::NORTH_WATER_START);
            count += 1;
        }
        assert_eq!(count, 2);
    }
}

#[test]
fn live_npc_traffic_stops_before_the_sand_and_north_water() {
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(50));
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

    world.spawn((
        Transform::from_xyz(0.0, 0.48, crate::NORTH_BEACH_START - 10.0),
        TrafficCar {
            speed: 20.0,
            direction: 1.0,
            along_x: false,
            stop_timer: 0.0,
            lane_offset: 0.0,
            avoid_offset: 0.0,
        },
    ));

    world
        .run_system_once(simulate_city_life)
        .expect("live traffic cannot enter the beach or the north water");

    let mut query = world.query_filtered::<(&Transform, &TrafficCar), With<TrafficCar>>();
    let (transform, car) = query.single(&world).expect("one traffic car remains");
    let body = traffic_vehicle_body(transform, car.along_x, car.direction);
    assert!(!vehicle_city_collision(body.center, body.yaw));
    assert!(
        body.center.y + crate::physics::VEHICLE_HALF_LENGTH
            <= crate::NORTH_BEACH_START + 0.01
    );
    assert!(
        body.center.y + crate::physics::VEHICLE_HALF_LENGTH
            <= crate::NORTH_WATER_START + 0.01
    );
}
