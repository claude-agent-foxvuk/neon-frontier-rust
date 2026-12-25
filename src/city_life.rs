use bevy::prelude::*;

mod city_events;
mod city_neon;
pub(crate) use city_neon::central_park_collision_bodies;
#[cfg(test)]
pub(crate) use city_neon::{CityGlowFx, animate_city_glow, sway_foliage};
mod graphics_settings;
mod menu_clock;
mod police_reserve;

fn player_car_visual_yaw(yaw: f32) -> f32 {
    yaw
}

mod base {
    use super::*;

    #[path = "helpers.rs"]
    mod helpers;
    use helpers::*;

    #[path = "traffic_avoidance.rs"]
    mod traffic_avoidance;
    use traffic_avoidance::choose_real_width_traffic_offset as choose_safe_traffic_offset;
    use traffic_avoidance::turn_traffic_at_world_edge;

    #[path = "sim.rs"]
    mod sim;
    use sim::simulate_city_life;

    include!("city_life/core.rs");
    include!("city_life/officer_reinforcements.rs");
    include!("city_life/population_stream.rs");
    include!("city_life/witness_system.rs");

    const OFFICER_RETURN_DISTANCE: f32 = 42.0;
    const OFFICER_BOARD_DISTANCE: f32 = 3.0;
    const OFFICER_RETURN_SPEED: f32 = 8.0;
    const OFFICER_FLEE_SPEED: f32 = 6.0;
    const OFFICER_FLEE_DISTANCE: f32 = 24.0;

    /// Публикует коллайдеры статичных пропов (деревья, пальмы,
    /// припаркованные машины, сараи, вышки, валуны) в `TrafficBodies`,
    /// чтобы игрок не проезжал сквозь них ни пешком, ни за рулём.
    pub(super) fn publish_static_collision_bodies(
        game: Option<Res<crate::Game>>,
        props: Query<&crate::StaticProp>,
        mut bodies: ResMut<TrafficBodies>,
    ) {
        if game.as_ref().is_some_and(|game| !game.started) {
            return;
        }
        bodies
            .oriented
            .extend(super::city_neon::central_park_collision_bodies());
        let prop_bodies: Vec<Body> = props.iter().map(|prop| prop.body).collect();
        bodies.oriented.extend(prop_bodies.iter().copied());
        set_prop_collision_bodies(prop_bodies);
    }

    pub(super) fn constrain_citizens_to_land(
        time: Res<Time>,
        mut citizens: Query<(&mut Transform, &mut Citizen)>,
    ) {
        let shore_limit = crate::NORTH_WATER_START - CITIZEN_BODY_RADIUS;
        let now = time.elapsed_secs();
        for (mut transform, mut citizen) in &mut citizens {
            if transform.translation.z <= shore_limit {
                continue;
            }

            transform.translation.z = shore_limit;
            let offset = citizen_offset(now, citizen.phase, citizen.speed, citizen.range);
            let path_z = citizen.origin.z + if citizen.along_x { 0.0 } else { offset };
            citizen.displacement.z = shore_limit - path_z;
            if citizen.knock_velocity.z > 0.0 {
                citizen.knock_velocity.z = 0.0;
            }
        }
    }

    fn align_vehicle_visual_heading(
        game: Res<crate::Game>,
        mut cars: Query<&mut Transform, With<crate::CarVisual>>,
    ) {
        let yaw = super::player_car_visual_yaw(game.yaw);
        for mut transform in &mut cars {
            transform.rotation = Quat::from_rotation_y(yaw);
        }
    }

    /// GTA-возврат: офицеры садятся обратно в машину, когда розыск окончен
    /// или игрок улизнул — уехал далеко или набрал скорость на дистанции.
    fn officer_should_return_to_patrol(
        wanted_level: u8,
        player_position: Vec2,
        patrol_position: Vec2,
        player_in_vehicle: bool,
        player_speed: f32,
    ) -> bool {
        if !player_position.is_finite() || !patrol_position.is_finite() {
            return false;
        }
        let distance_squared = player_position.distance_squared(patrol_position);
        wanted_level == 0
            || distance_squared >= OFFICER_RETURN_DISTANCE * OFFICER_RETURN_DISTANCE
            || (player_in_vehicle
                && player_speed >= OFFICER_FLEE_SPEED
                && distance_squared >= OFFICER_FLEE_DISTANCE * OFFICER_FLEE_DISTANCE)
    }

    pub(super) fn return_foot_officers(
        time: Res<Time>,
        game: Option<Res<crate::Game>>,
        probe: Res<PlayerProbe>,
        wanted: Res<WantedState>,
        mut officers: Query<
            (&mut Transform, &mut FootOfficer, &mut Visibility),
            (
                Without<TrafficCar>,
                Without<Citizen>,
                Without<PolicePatrol>,
                Without<PoliceSirenLight>,
            ),
        >,
        patrols: Query<
            &Transform,
            (
                With<PolicePatrol>,
                Without<TrafficCar>,
                Without<Citizen>,
                Without<FootOfficer>,
            ),
        >,
    ) {
        let dt = time.delta_secs().clamp(0.0, 0.05);
        if dt <= 0.0 {
            return;
        }

        let player_position = Vec2::new(probe.position.x, probe.position.z);
        let patrol_positions: Vec<_> = patrols
            .iter()
            .map(|transform| Vec2::new(transform.translation.x, transform.translation.z))
            .collect();

        for (mut transform, mut officer, mut visibility) in &mut officers {
            if !officer.active {
                continue;
            }
            let Some(&patrol_position) = patrol_positions.get(officer.patrol_index) else {
                continue;
            };
            if !officer_should_return_to_patrol(
                wanted.level,
                player_position,
                patrol_position,
                probe.in_vehicle,
                game.as_ref().map_or(0.0, |game| game.speed.abs()),
            ) {
                continue;
            }

            let position = Vec2::new(transform.translation.x, transform.translation.z);
            let to_patrol = patrol_position - position;
            let distance = to_patrol.length();
            if distance <= OFFICER_BOARD_DISTANCE {
                officer.active = false;
                *visibility = Visibility::Hidden;
                continue;
            }

            let step = (OFFICER_RETURN_SPEED * dt).min(distance - OFFICER_BOARD_DISTANCE);
            let movement = to_patrol.normalize_or_zero() * step;
            let next = crate::physics::move_with_slide(position, movement, |point| {
                city_collision(point, OFFICER_BODY_RADIUS)
            });
            transform.translation.x = next.x;
            transform.translation.z = next.y;
            let facing = patrol_position - next;
            if facing.length_squared() > 1.0e-5 {
                transform.rotation = Quat::from_rotation_y(facing.x.atan2(facing.y));
            }
            if next.distance(patrol_position) <= OFFICER_BOARD_DISTANCE {
                officer.active = false;
                *visibility = Visibility::Hidden;
            }
        }
    }

    pub(super) fn add_followup_systems(app: &mut App) {
        app.init_resource::<OfficerReinforcementState>()
            .init_resource::<WantedWitnessSnapshot>()
            .add_systems(
                Update,
                publish_static_collision_bodies.after(simulate_city_life),
            )
            .add_systems(Update, constrain_citizens_to_land.after(simulate_city_life))
            .add_systems(
                Update,
                align_vehicle_visual_heading.after(crate::update_world),
            )
            .add_systems(
                Update,
                capture_wanted_before_incident
                    .after(crate::controls)
                    .before(advance_officer_reinforcements),
            )
            .add_systems(
                Update,
                recycle_city_population
                    .after(crate::controls)
                    .before(simulate_city_life),
            )
            .add_systems(
                Update,
                (advance_officer_reinforcements, register_officer_casualties)
                    .chain()
                    .after(crate::controls)
                    .before(simulate_city_life),
            )
            .add_systems(
                Update,
                suppress_unwitnessed_wanted_increase
                    .after(simulate_city_life)
                    .before(super::city_events::city_event_system),
            )
            .add_systems(
                Update,
                super::city_events::city_event_system
                    .after(simulate_city_life)
                    .after(crate::controls),
            )
            .add_systems(Update, turn_traffic_at_world_edge.after(simulate_city_life))
            .add_systems(Update, return_foot_officers.after(simulate_city_life))
            .add_systems(
                Update,
                (
                    hijack_nearest_vehicle.after(crate::controls),
                    spin_npc_wheels.after(simulate_city_life),
                    update_mission_world.after(simulate_city_life),
                ),
            )
            .add_systems(
                Update,
                super::police_reserve::update_reserve_cruiser_visibility
                    .after(simulate_city_life)
                    .after(crate::controls),
            );
    }

    #[cfg(test)]
    mod police_return_tests {
        use super::*;

        #[test]
        fn every_city_system_initializes_without_ecs_conflicts() {
            use bevy::ecs::system::{IntoSystem, System};
            // Городские системы инициализируются здесь же — любой конфликт
            // запросов (B0001) ловится в cargo test, а не в CI-смоуке.
            let mut world = World::new();
            macro_rules! init {
                ($($system:expr),* $(,)?) => {
                    $({
                        let mut system = IntoSystem::<(), (), _>::into_system($system);
                        system.initialize(&mut world);
                    })*
                };
            }
            init!(
                simulate_city_life,
                return_foot_officers,
                recycle_city_population,
                advance_officer_reinforcements,
                register_officer_casualties,
                capture_wanted_before_incident,
                suppress_unwitnessed_wanted_increase,
                turn_traffic_at_world_edge,
                constrain_citizens_to_land,
                align_vehicle_visual_heading,
                publish_static_collision_bodies,
                super::city_neon::animate_city_glow,
                super::city_neon::sway_foliage,
                super::police_reserve::update_reserve_cruiser_visibility,
                super::city_events::city_event_system,
            );
        }

        #[test]
        fn officers_return_when_the_wanted_player_escapes_the_patrol() {
            // Игрок улизнул далеко — офицеры возвращаются на любом уровне розыска.
            assert!(officer_should_return_to_patrol(
                1,
                Vec2::new(OFFICER_RETURN_DISTANCE + 1.0, 0.0),
                Vec2::ZERO,
                false,
                0.0,
            ));
            assert!(officer_should_return_to_patrol(
                2,
                Vec2::new(OFFICER_RETURN_DISTANCE, 0.0),
                Vec2::ZERO,
                false,
                0.0,
            ));
            // Розыск окончен — тоже садятся обратно.
            assert!(officer_should_return_to_patrol(
                0,
                Vec2::ZERO,
                Vec2::ZERO,
                false,
                0.0,
            ));
            // Рядом — продолжают погоню пешком.
            assert!(!officer_should_return_to_patrol(
                2,
                Vec2::new(OFFICER_RETURN_DISTANCE - 0.01, 0.0),
                Vec2::ZERO,
                false,
                0.0,
            ));
            // Уехал на скорости — возвращаются, даже на средней дистанции.
            assert!(officer_should_return_to_patrol(
                3,
                Vec2::new(OFFICER_FLEE_DISTANCE, 0.0),
                Vec2::ZERO,
                true,
                OFFICER_FLEE_SPEED,
            ));
            assert!(!officer_should_return_to_patrol(
                3,
                Vec2::new(OFFICER_FLEE_DISTANCE - 5.0, 0.0),
                Vec2::ZERO,
                true,
                OFFICER_FLEE_SPEED,
            ));
            // Нечисловые позиции игнорируются.
            assert!(!officer_should_return_to_patrol(
                6,
                Vec2::new(f32::INFINITY, 0.0),
                Vec2::ZERO,
                false,
                0.0,
            ));
        }

        #[test]
        fn fleeing_officer_returns_to_car_and_hides_when_boarding() {
            use bevy::ecs::system::RunSystemOnce;
            use std::time::Duration;

            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(50));
            world.insert_resource(time);
            world.insert_resource(PlayerProbe {
                position: Vec3::new(100.0, 0.9, 0.0),
                vehicle_position: Vec3::new(100.0, 0.65, 0.0),
                forward: Vec3::NEG_Z,
                in_vehicle: true,
                punch: false,
                shoot: false,
                health: 100.0,
            });
            world.insert_resource(WantedState {
                level: 3,
                ..default()
            });

            world.spawn((
                Transform::from_xyz(0.0, 0.48, 0.0),
                PolicePatrol {
                    home: Vec2::ZERO,
                    phase: 0.0,
                },
            ));
            let officer = world
                .spawn((
                    Transform::from_xyz(16.0, 0.82, 0.0),
                    FootOfficer {
                        patrol_index: 0,
                        active: true,
                        shot_timer: 0.5,
                    },
                    Visibility::Visible,
                ))
                .id();

            world
                .run_system_once(return_foot_officers)
                .expect("officer returns when the player escapes");
            assert!(world.get::<Transform>(officer).unwrap().translation.x < 16.0);
            assert!(world.get::<FootOfficer>(officer).unwrap().active);
            assert_eq!(
                *world.get::<Visibility>(officer).unwrap(),
                Visibility::Visible
            );

            world.get_mut::<Transform>(officer).unwrap().translation.x = 2.9;
            world
                .run_system_once(return_foot_officers)
                .expect("officer boards the patrol car after reaching it");
            assert!(!world.get::<FootOfficer>(officer).unwrap().active);
            assert_eq!(
                *world.get::<Visibility>(officer).unwrap(),
                Visibility::Hidden
            );
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        include!("city_life/tests.rs");
    }

    #[cfg(test)]
    mod restore_tests {
        include!("city_life/restore_tests.rs");
    }

    #[cfg(test)]
    mod traffic_regression_tests {
        include!("city_life/traffic_regression_tests.rs");
    }

    #[cfg(test)]
    mod traffic_avoidance_runtime_tests {
        include!("city_life/traffic_avoidance_runtime_tests.rs");
    }

    #[cfg(test)]
    mod player_collision_tests {
        include!("city_life/player_collision_tests.rs");
    }

    #[cfg(test)]
    mod crowd_collision_tests {
        include!("city_life/crowd_collision_tests.rs");
    }

    #[cfg(test)]
    mod police_progression_tests {
        include!("city_life/police_progression_tests.rs");
    }
}

pub use base::{
    BanditStatus, CitizenSave, HijackRequest, OfficerSave, PatrolSave, PlayerProbe, TrafficBodies,
    TrafficCar, TrafficSave, WantedState, WorldRestore, WorldSnapshot, WorldState,
};

pub struct CityLifePlugin;

impl Plugin for CityLifePlugin {
    fn build(&self, app: &mut App) {
        <base::CityLifePlugin as Plugin>::build(&base::CityLifePlugin, app);
        base::add_followup_systems(app);
        app.init_resource::<base::BanditStatus>()
            .init_resource::<city_events::CityEvents>()
            .init_resource::<city_neon::CityGlowFx>()
            .init_resource::<graphics_settings::GraphicsProfile>()
            .add_systems(PreUpdate, menu_clock::pause_menu_clock)
            .add_systems(
                Startup,
                (
                    city_neon::spawn_city_neon,
                    police_reserve::spawn_reserve_cruisers,
                ),
            )
            .add_systems(
                Update,
                (
                    city_neon::animate_city_glow,
                    city_neon::sway_foliage,
                    graphics_settings::toggle_graphics_profile
                        .after(crate::controls)
                        .before(crate::update_world),
                ),
            );
    }
}

#[cfg(test)]
mod player_car_heading_tests {
    use super::*;

    #[test]
    fn a_turns_left_and_d_turns_right_with_the_car_visual_matching_motion() {
        let left_steering = crate::vehicle_steering_step(0.0, 1.0, 0.05);
        let left_yaw = crate::vehicle_yaw_step(0.0, left_steering, 12.0, 0.1);
        let left_motion = Vec3::new(-left_yaw.sin(), 0.0, -left_yaw.cos());
        let left_visual = Quat::from_rotation_y(player_car_visual_yaw(left_yaw)) * Vec3::NEG_Z;
        assert!(left_motion.x < 0.0);
        assert!(left_visual.distance(left_motion) < 1.0e-5);

        let right_steering = crate::vehicle_steering_step(0.0, -1.0, 0.05);
        let right_yaw = crate::vehicle_yaw_step(0.0, right_steering, 12.0, 0.1);
        let right_motion = Vec3::new(-right_yaw.sin(), 0.0, -right_yaw.cos());
        let right_visual = Quat::from_rotation_y(player_car_visual_yaw(right_yaw)) * Vec3::NEG_Z;
        assert!(right_motion.x > 0.0);
        assert!(right_visual.distance(right_motion) < 1.0e-5);
    }
}

#[cfg(test)]
mod plugin_tests {
    use super::*;
    use bevy::time::Virtual;
    use std::time::Duration;

    #[test]
    fn city_life_plugin_initializes_every_resource_used_by_game_systems() {
        // Регрессия: отсутствующий ресурс ронял `controls` при запуске (CI smoke).
        let mut app = App::new();
        app.insert_resource(Time::<Virtual>::default());
        app.insert_resource(Time::<()>::default());
        app.insert_resource(crate::Game::default());
        app.add_plugins(CityLifePlugin);
        assert!(app.world().get_resource::<HijackRequest>().is_some());
        assert!(app.world().get_resource::<PlayerProbe>().is_some());
        assert!(app.world().get_resource::<TrafficBodies>().is_some());
        assert!(app.world().get_resource::<WantedState>().is_some());
    }

    #[test]
    fn city_life_plugin_pauses_menu_clock_and_resumes_after_start() {
        let mut app = App::new();
        app.insert_resource(Time::<Virtual>::default());
        app.insert_resource(Time::<()>::default());
        app.insert_resource(crate::Game::default());
        app.add_plugins(CityLifePlugin);

        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_millis(16));
        app.world_mut()
            .resource_mut::<Time<()>>()
            .advance_by(Duration::from_millis(16));
        app.world_mut().run_schedule(PreUpdate);

        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        assert_eq!(
            app.world().resource::<Time<Virtual>>().delta(),
            Duration::ZERO
        );
        assert_eq!(app.world().resource::<Time<()>>().delta(), Duration::ZERO);

        app.world_mut().resource_mut::<crate::Game>().started = true;
        app.world_mut().run_schedule(PreUpdate);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    }
}

#[cfg(test)]
mod park_collision_publication_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn player_collision_resource_includes_central_park_obstacles() {
        let mut world = World::new();
        world.init_resource::<TrafficBodies>();

        world
            .run_system_once(base::publish_static_collision_bodies)
            .expect("park collision bodies publish for player movement");

        let published = &world.resource::<TrafficBodies>().oriented;
        let expected = city_neon::central_park_collision_bodies();
        assert_eq!(published.as_slice(), expected.as_slice());
    }

    #[test]
    fn static_prop_bodies_publish_into_the_player_collision_resource() {
        let mut world = World::new();
        world.init_resource::<TrafficBodies>();
        world.insert_resource(crate::Game::default());
        world.resource_mut::<crate::Game>().started = true;
        let tree = crate::physics::Body::new(Vec2::new(4.0, 8.0), 0.45, 0.45, 0.0);
        let car = crate::physics::Body::new(Vec2::new(-6.0, 2.0), 0.95, 2.05, 0.0);
        world.spawn(crate::StaticProp {
            body: tree,
            kind: crate::PropKind::Tree,
        });
        world.spawn(crate::StaticProp {
            body: car,
            kind: crate::PropKind::ParkedCar,
        });

        world
            .run_system_once(base::publish_static_collision_bodies)
            .expect("prop collision bodies publish for player movement");

        let published = &world.resource::<TrafficBodies>().oriented;
        assert!(published.contains(&tree));
        assert!(published.contains(&car));
    }

    #[test]
    fn park_collision_publisher_does_not_accumulate_bodies_in_the_main_menu() {
        let mut world = World::new();
        world.init_resource::<TrafficBodies>();
        world.insert_resource(crate::Game::default());
        world.spawn(crate::StaticProp {
            body: crate::physics::Body::new(Vec2::new(0.0, 0.0), 0.45, 0.45, 0.0),
            kind: crate::PropKind::Tree,
        });

        for _ in 0..3 {
            world
                .run_system_once(base::publish_static_collision_bodies)
                .expect("menu leaves the park collision list untouched");
            assert!(world.resource::<TrafficBodies>().oriented.is_empty());
        }
    }
}
