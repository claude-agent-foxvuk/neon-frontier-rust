fn citizen() -> Citizen {
    Citizen {
        origin: Vec3::ZERO,
        phase: 0.0,
        speed: 0.0,
        range: 0.0,
        along_x: true,
        displacement: Vec3::ZERO,
        knock_velocity: Vec3::ZERO,
        knocked: 0.0,
        health: CITIZEN_HEALTH,
        dead: false,
    }
}

#[test]
fn traffic_models_face_the_direction_they_drive() {
    for (along_x, direction, expected) in [
        (true, 1.0, Vec3::X),
        (true, -1.0, Vec3::new(-1.0, 0.0, 0.0)),
        (false, 1.0, Vec3::Z),
        (false, -1.0, Vec3::new(0.0, 0.0, -1.0)),
    ] {
        assert!((traffic_rotation(along_x, direction) * Vec3::Z).distance(expected) < 1.0e-5);
    }
}

#[test]
fn oriented_vehicle_overlaps_pedestrian_on_its_footprint() {
    let vehicle = traffic_vehicle_body(&Transform::from_xyz(0.0, 0.0, 0.0), true, 1.0);
    let pedestrian = Body::person(Vec2::new(1.8, 0.0));
    assert!(bodies_overlap(&vehicle, &pedestrian));
}

#[test]
fn oriented_vehicle_does_not_hit_beyond_its_side_or_length() {
    let vehicle = traffic_vehicle_body(&Transform::from_xyz(0.0, 0.0, 0.0), true, 1.0);
    assert!(!bodies_overlap(&vehicle, &Body::person(Vec2::new(0.0, 1.5))));
    assert!(!bodies_overlap(&vehicle, &Body::person(Vec2::new(3.0, 0.0))));
}

#[test]
fn oriented_vehicle_footprint_respects_a_ninety_degree_rotation() {
    let vehicle = traffic_vehicle_body(&Transform::from_xyz(0.0, 0.0, 0.0), false, 1.0);
    assert!(bodies_overlap(&vehicle, &Body::person(Vec2::new(0.0, 1.8))));
    assert!(!bodies_overlap(&vehicle, &Body::person(Vec2::new(1.5, 0.0))));
}

#[test]
fn pedestrian_paths_fit_between_roads_and_buildings() {
    const _: () = assert!(SIDEWALK_OFFSET > ROAD_HALF_WIDTH);
    const _: () = assert!(SIDEWALK_OFFSET < BUILDING_EDGE_FROM_ROAD);
    assert!((6.0 * ROAD_SPACING - 144.0 + SIDEWALK_OFFSET).abs() < CITY_LIMIT);
}

#[test]
fn streets_keep_lights_and_windows_inside_the_city() {
    assert_eq!(streetlight_positions().len(), 100);
    assert_eq!(intersection_light_positions().len(), 9);
    let windows = facade_window_transforms();
    assert!(windows.len() > 400, "windows: {}", windows.len());
    assert!(windows.iter().all(|(p, _)| {
        p.x.abs() < CITY_LIMIT && p.z.abs() < CITY_LIMIT && p.y > 0.0
    }));
}

#[test]
fn traffic_and_police_cannot_drive_through_buildings() {
    // Квартал (1, -1) — с гарантированным зданием после прореживания города.
    assert!(city_collision(Vec2::new(72.0, -24.0), CAR_BODY_RADIUS));
    assert!(!city_collision(Vec2::new(0.0, 0.0), CAR_BODY_RADIUS));
}

#[test]
fn traffic_detects_parked_player_vehicle_after_exit() {
    let baseline = Vec2::ZERO;
    let forward = Vec2::Y;
    let player = Vec2::new(100.0, 0.0);
    let vehicle = Some(Vec2::new(0.0, 3.0));
    assert!(traffic_obstacle_ahead(baseline, forward, player, vehicle, false, &[], &[], 0));
    assert!(!traffic_obstacle_ahead(baseline, forward, player, vehicle, true, &[], &[], 0));
}

#[test]
fn traffic_detects_a_police_car_ahead() {
    let blocker = [Vec2::new(0.0, 4.0)];
    assert!(traffic_obstacle_ahead(
        Vec2::ZERO, Vec2::Y, Vec2::new(200.0, 0.0), None, false, &[], &blocker, 0,
    ));
    assert!(!traffic_obstacle_ahead(
        Vec2::ZERO, Vec2::Y, Vec2::new(200.0, 0.0), None, false, &[], &[Vec2::new(0.0, -4.0)], 0,
    ));
}

#[test]
fn traffic_chooses_the_clear_adjacent_side() {
    let current = Vec2::new(0.0, CAR_LANE_OFFSET);
    let side = Vec2::Y;
    let offset = choose_safe_traffic_offset(current, current, side, 0.0, 10.0, |point| {
        point.y > current.y + 0.05
    });
    assert_eq!(offset, Some(-CAR_PASSING_OFFSET));
}

#[test]
fn traffic_brakes_when_both_sides_are_blocked() {
    let current = Vec2::ZERO;
    let offset = choose_safe_traffic_offset(current, current, Vec2::Y, 0.0, 10.0, |point| {
        point.y.abs() > 0.05
    });
    assert_eq!(offset, None);
}

#[test]
fn traffic_avoidance_stays_inside_the_road_width() {
    let current = Vec2::new(0.0, CAR_LANE_OFFSET);
    let side = Vec2::Y;
    let offset = choose_safe_traffic_offset(current, current, side, 0.0, ROAD_HALF_WIDTH, |_| false)
        .expect("the inner passing lane should fit");
    let target = current + side * offset;
    assert!((target.dot(side)).abs() + CAR_BODY_RADIUS <= ROAD_HALF_WIDTH);
}

#[test]
fn knock_moves_the_body_and_settles_on_the_ground() {
    let mut displacement = Vec3::ZERO;
    let mut velocity = Vec3::new(6.0, KNOCK_LIFT, 0.0);
    let mut knocked = KNOCK_SECONDS;
    for _ in 0..500 {
        if knocked <= 0.0 {
            break;
        }
        resolve_knock(&mut displacement, &mut velocity, &mut knocked, 0.02);
    }
    assert_eq!(knocked, 0.0);
    assert!(displacement.x > 0.5 && displacement.y >= 0.0);
    assert!(displacement.length() <= MAX_KNOCK_OFFSET + 1.0e-3);
}

#[test]
fn repeated_hits_kill_and_dead_npc_stays_dead() {
    let mut person = citizen();
    assert!(!damage_citizen(&mut person, 1.0));
    assert!(!damage_citizen(&mut person, 1.0));
    assert!(damage_citizen(&mut person, 1.0));
    assert!(person.dead);
    assert!(!damage_citizen(&mut person, 1.0));
    assert_eq!(person.health, 0.0);
}

#[test]
fn player_health_starts_full_and_never_drops_below_zero() {
    let mut probe = PlayerProbe::default();
    assert_eq!(probe.health, 100.0);
    damage_player(&mut probe, 120.0);
    assert_eq!(probe.health, 0.0);
}

#[test]
fn building_blocks_police_line_of_sight() {
    // Линия через квартал (1, -1) — там остаётся здание.
    assert!(!police_line_of_sight_clear(Vec2::new(48.0, -24.0), Vec2::new(96.0, -24.0)));
    assert!(police_line_of_sight_clear(Vec2::new(0.0, 0.0), Vec2::new(0.0, 20.0)));
}

#[test]
fn police_shooting_requires_clear_sight_and_valid_distance() {
    assert!(!can_police_shoot(7.9, true));
    assert!(can_police_shoot(POLICE_SHOT_MIN_DISTANCE, true));
    assert!(can_police_shoot(POLICE_SHOT_MAX_DISTANCE, true));
    assert!(!can_police_shoot(18.1, true));
    assert!(!can_police_shoot(12.0, false));
}

#[test]
fn police_siren_lights_stay_off_without_wanted_level() {
    assert!(!police_siren_visible(0, 0.0, 0.0));
    assert!(!police_siren_visible(0, std::f32::consts::PI, 0.25));
}

#[test]
fn police_siren_lights_alternate_with_active_wanted_level() {
    let red_phase = 0.0;
    let blue_phase = std::f32::consts::PI;
    assert!(police_siren_visible(1, red_phase, 0.0));
    assert!(!police_siren_visible(1, blue_phase, 0.0));
    let half_cycle = std::f32::consts::PI / 12.0;
    assert!(!police_siren_visible(1, red_phase, half_cycle));
    assert!(police_siren_visible(1, blue_phase, half_cycle));
}

#[test]
fn police_tactics_distinguish_all_wanted_levels() {
    let tactics: Vec<_> = (1..=WANTED_LEVEL_MAX)
        .map(|level| police_tactics(level, 0, 0.0))
        .collect();
    for index in 0..tactics.len() {
        assert!(tactics[..index].iter().all(|other| other.speed != tactics[index].speed));
        assert!(tactics[..index]
            .iter()
            .all(|other| other.stop_distance != tactics[index].stop_distance));
        assert!(tactics[..index]
            .iter()
            .all(|other| other.flank_distance != tactics[index].flank_distance));
    }
    assert!(tactics[5].speed > tactics[0].speed);
}

#[test]
fn wanted_caps_at_six_and_decays_in_stages() {
    let mut wanted = WantedState::default();
    for _ in 0..8 {
        wanted.report_incident();
    }
    assert_eq!(wanted.level, WANTED_LEVEL_MAX);
    for _ in 0..7 {
        wanted.tick(WANTED_DECAY_START + 0.1, false);
    }
    assert_eq!(wanted.level, 0);
}

/// Полная генерация мира одним вызовом: город 16×16, пляж, парки, деревня.
fn generated_world() -> World {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Assets<Font>>();
    world.init_resource::<Assets<bevy::light::atmosphere::ScatteringMedium>>();
    world.insert_resource(crate::Game::default());
    world
        .run_system_once(crate::setup)
        .expect("генерация города, пляжа и деревни");
    world
        .run_system_once(super::super::city_neon::spawn_city_neon)
        .expect("генерация неона, парков и побережья");
    world
}

/// Мировые прямоугольники плоских поверхностей (земля, песок, вода):
/// точные AABB по вершинам мешей с учётом поворотов.
fn surface_rects(world: &mut World) -> Vec<(Vec2, Vec2, f32)> {
    let mut query =
        world.query_filtered::<(&Transform, &Mesh3d), Without<bevy::ecs::hierarchy::ChildOf>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut rects = Vec::new();
    for (transform, mesh3d) in query.iter(world) {
        let Some(mesh) = meshes.get(&mesh3d.0) else {
            continue;
        };
        let Some(values) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            continue;
        };
        let bevy::mesh::VertexAttributeValues::Float32x3(points) = values else {
            continue;
        };
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for point in points {
            let world_point =
                transform.transform_point(Vec3::new(point[0], point[1], point[2]));
            min = min.min(world_point);
            max = max.max(world_point);
        }
        // Плоские покрытия — сама топография; всё выше — стволы,
        // навесы, вывески и небо, а не земля под колёсами.
        if max.y > 0.35 {
            continue;
        }
        rects.push((Vec2::new(min.x, min.z), Vec2::new(max.x, max.z), max.y));
    }
    rects
}

#[test]
fn static_prop_colliders_cover_trees_parked_cars_and_landmarks() {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = generated_world();
    let mut query = world.query::<&crate::StaticProp>();
    let props: Vec<crate::StaticProp> = query.iter(&world).copied().collect();
    let count = |kind: crate::PropKind| props.iter().filter(|prop| prop.kind == kind).count();
    for (kind, at_least) in [
        (crate::PropKind::Tree, 4),
        (crate::PropKind::Palm, 6),
        (crate::PropKind::ParkedCar, 4),
        (crate::PropKind::Bench, 2),
        (crate::PropKind::Lamp, 5),
        (crate::PropKind::Hut, 5),
        (crate::PropKind::Barn, 3),
        (crate::PropKind::Well, 1),
        (crate::PropKind::Woodpile, 1),
        (crate::PropKind::Haystack, 3),
        (crate::PropKind::WaterTower, 1),
        (crate::PropKind::Stall, 3),
        (crate::PropKind::LifeguardTower, 2),
        (crate::PropKind::Umbrella, 4),
        (crate::PropKind::Rock, 3),
    ] {
        assert!(
            count(kind) >= at_least,
            "мало коллайдеров {kind:?}: {} < {at_least}",
            count(kind)
        );
    }
    // Каждый проп блокирует пешехода и проходит в фильтр машин,
    // поэтому остановит и машину игрока, и её выталкивание.
    for prop in &props {
        let one = [prop.body];
        assert!(
            crate::world_gen::collides_walking_with_bodies(
                prop.body.center,
                &[],
                &one,
                crate::PLAYER_BODY_RADIUS,
            ),
            "пешеход проходит сквозь {:?} {:?}",
            prop.kind,
            prop.body.center,
        );
        assert!(
            !crate::world_gen::vehicle_movement_obstacles(&one).is_empty(),
            "машина проезжает сквозь {:?} {:?}",
            prop.kind,
            prop.body.center,
        );
        assert!(
            crate::world_gen::collides_vehicle_with_bodies(prop.body.center, 0.0, &[], &one),
            "машина не останавливается у {:?} {:?}",
            prop.kind,
            prop.body.center,
        );
    }
    // Публикация в TrafficBodies: путь коллизий игрока видит все пропы.
    world.init_resource::<TrafficBodies>();
    world.resource_mut::<crate::Game>().started = true;
    world
        .run_system_once(super::publish_static_collision_bodies)
        .expect("статичные коллайдеры публикуются для движения игрока");
    let published = &world.resource::<TrafficBodies>().oriented;
    for prop in &props {
        assert!(
            published.contains(&prop.body),
            "{:?} {:?} не опубликован в TrafficBodies",
            prop.kind,
            prop.body.center,
        );
    }
    // Сервис сельского гаража доступен несмотря на коллайдер сарая.
    let garage = crate::SERVICE_VILLAGE_GARAGE;
    let approach = Vec2::new(garage.x, garage.y - 6.0);
    assert!(approach.distance(garage) < 6.5);
    assert!(!crate::world_gen::collides_walking_with_bodies(
        approach,
        &[],
        published,
        crate::PLAYER_BODY_RADIUS,
    ));
}

#[test]
fn prop_registry_makes_police_los_and_colliders_see_world_props() {
    use bevy::ecs::system::RunSystemOnce;
    // Регрессия аудита: полиция стреляла сквозь дома деревни и не замечала
    // припаркованные машины, а жители могли спавниться внутри пропов.
    let mut world = generated_world();
    world.init_resource::<TrafficBodies>();
    world.resource_mut::<crate::Game>().started = true;
    world
        .run_system_once(super::publish_static_collision_bodies)
        .expect("пропы публикуются в реестр коллизий");
    let props: Vec<crate::StaticProp> = world
        .query::<&crate::StaticProp>()
        .iter(&world)
        .copied()
        .collect();
    assert!(props.len() > 50, "мир наполнен пропами: {}", props.len());

    // Дом деревни перекрывает линию огня полиции.
    let hut = props
        .iter()
        .find(|prop| prop.kind == crate::PropKind::Hut)
        .expect("хижина деревни существует");
    let center = hut.body.center;
    assert!(!super::police_line_of_sight_clear(
        center + Vec2::new(-6.0, 0.0),
        center + Vec2::new(6.0, 0.0),
    ), "полиция не должна стрелять сквозь дом");

    // Припаркованная машина — препятствие для машин и пешеходов-симуляций.
    let parked = props
        .iter()
        .find(|prop| prop.kind == crate::PropKind::ParkedCar)
        .expect("припаркованная машина существует");
    assert!(super::city_collision(parked.body.center, 0.3));
    assert!(super::vehicle_city_collision(parked.body.center, 0.0));
    assert!(super::city_collision(hut.body.center, 0.3));
}

#[test]
fn world_surfaces_cover_every_reachable_point_and_the_open_sides() {
    let mut world = generated_world();
    let rects = surface_rects(&mut world);
    let covered = |point: Vec2| {
        rects
            .iter()
            .any(|(min, max, _)| point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y)
    };
    // Каждая доступная игроку точка стоит на отрисованной поверхности:
    // земля города, песок пляжа или земля деревни — пустоты нет.
    let mut x = -404.0;
    while x <= 404.0 {
        let mut z = -654.0;
        while z <= crate::NORTH_WATER_START - 1.0 {
            let point = Vec2::new(x, z);
            assert!(covered(point), "пустота под доступной точкой {point:?}");
            z += 20.0;
        }
        x += 20.0;
    }
    // Бока пляжа и деревни уходят за физическую границу без обрезанных
    // краёв: видимая поверхность есть и за пределами ±WORLD_EDGE.
    for side in [-1.0_f32, 1.0] {
        let mut x = 406.0;
        while x <= 500.0 {
            let mut z = 417.0;
            while z <= crate::NORTH_WATER_START - 1.0 {
                let point = Vec2::new(side * x, z);
                assert!(covered(point), "обрезанный край пляжа {point:?}");
                z += 20.0;
            }
            let mut z = -654.0;
            while z <= -417.0 {
                let point = Vec2::new(side * x, z);
                assert!(covered(point), "обрезанный край деревни {point:?}");
                z += 20.0;
            }
            x += 18.0;
        }
    }
    // Океан тянется к горизонту по всей ширине карты.
    let horizon = crate::NORTH_WATER_START + crate::world_gen::OCEAN_VISUAL_DEPTH - 15.0;
    let mut x = -500.0;
    while x <= 500.0 {
        let mut z = crate::NORTH_WATER_START + 4.0;
        while z <= horizon {
            let point = Vec2::new(x, z);
            assert!(covered(point), "обрезанный край океана {point:?}");
            z += 24.0;
        }
        x += 25.0;
    }
}

#[test]
fn no_world_props_or_buildings_overlap_roads() {
    let mut world = generated_world();

    // Каждый заспавненный объём выше покрытия — здание, дерево, фонарь,
    // скамейка, проп — проверяется на пересечение с дорожным коридором.
    // Полуразмеры меша в мировых осях — из вершинных позиций.
    fn mesh_half(mesh: &Mesh, scale: Vec3) -> Option<Vec3> {
        let values = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?;
        let bevy::mesh::VertexAttributeValues::Float32x3(points) = values else {
            return None;
        };
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for point in points {
            let value = Vec3::new(point[0], point[1], point[2]);
            min = min.min(value);
            max = max.max(value);
        }
        let half = (max - min) * 0.5;
        Some(half * scale.abs())
    }

    let mut query =
        world.query_filtered::<(&Transform, &Mesh3d), Without<bevy::ecs::hierarchy::ChildOf>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut offenders = Vec::new();
    for (transform, mesh3d) in query.iter(&world) {
        let Some(mesh) = meshes.get(&mesh3d.0) else {
            continue;
        };
        let Some(extents) = mesh_half(mesh, transform.scale) else {
            continue;
        };
        // Поворот на 90° меняет местами полуразмеры по осям.
        let axis = transform.rotation * Vec3::X;
        let (half_x, half_z) = if axis.z.abs() > axis.x.abs() {
            (extents.z, extents.x)
        } else {
            (extents.x, extents.z)
        };
        let half = Vec2::new(half_x, half_z);
        let top = transform.translation.y + extents.y;
        // Плоские покрытия (дороги, разметка, тротуары, газоны, вода) —
        // это сама топография, а не пропсы; всё выше фонарных голов —
        // небо, луна, звёзды, вывески и окна над зданиями.
        if top < 0.35 || transform.translation.y > 3.6 {
            continue;
        }
        let center = Vec2::new(transform.translation.x, transform.translation.z);
        // Стартовая машина игрока — транспорт, а не препятствие.
        if center.distance(Vec2::new(crate::SPAWN_CAR.x, crate::SPAWN_CAR.z)) < 4.5 {
            continue;
        }
        // Трамплины, отбойники мира и карман гаража — дорожная обстановка.
        if crate::RAMP_SPOTS
            .iter()
            .any(|spot| center.distance(*spot) < 5.0)
        {
            continue;
        }
        if center.x.abs() >= crate::WORLD_EDGE - 1.0
            || center.y <= -crate::world_gen::VILLAGE_SOUTH_EDGE + 1.0
        {
            continue;
        }
        if center.distance(crate::SERVICE_VILLAGE_GARAGE) < 2.5 {
            continue;
        }
        // Маяки заданий — игровые ориентиры над точками миссий на дорогах.
        if (0..24).any(|stage| {
            let target = crate::missions::current_target(stage);
            center.distance(Vec2::new(target.x, target.z)) < 2.5
        }) {
            continue;
        }
        if crate::world_gen::is_on_road_or_intersection(center, half) {
            offenders.push(format!(
                "{center:?} half={half:?} top={top:.2} y={:.2}",
                transform.translation.y
            ));
        }
    }
    assert!(
        offenders.is_empty(),
        "объекты на дорогах или обочинах: {offenders:?}"
    );
}
