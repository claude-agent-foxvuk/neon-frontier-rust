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
#[path = "sim_tests.rs"]
mod tests;
