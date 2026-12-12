//! Границы мира и коллизии: отбойники по земным краям карты, тела зданий
//! и проверки проходимости для пешехода и машины. Пляж открыт полностью:
//! машины и игрок проезжают линию песка и упираются только в воду.

use crate::*;

/// Visible world boundaries: metal guardrails on the east, west and south
/// edges, so the invisible collision limits read clearly. The beach stays
/// completely open — no fence, no posts; cars and the player drive onto the
/// sand freely and are stopped only by the water line.
pub fn spawn_world_boundaries(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let post_mesh = meshes.add(Cuboid::new(0.22, 1.0, 0.22));
    let rail_mesh = meshes.add(Cuboid::new(1.0, 0.12, 0.12));
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.57, 0.62),
        metallic: 0.85,
        perceptual_roughness: 0.38,
        ..default()
    });

    // Metal guardrails on the east, west and south edges.
    for edge in [-WORLD_EDGE, WORLD_EDGE] {
        for height in [0.55, 0.92] {
            commands.spawn((
                Mesh3d(rail_mesh.clone()),
                MeshMaterial3d(metal.clone()),
                Transform::from_xyz(edge, height, 0.0).with_scale(Vec3::new(
                    1.4,
                    1.0,
                    CITY_GROUND_SIZE,
                )),
            ));
        }
        let mut z = -CITY_GROUND_SIZE * 0.5 + 4.0;
        while z < CITY_GROUND_SIZE * 0.5 {
            commands.spawn((
                Mesh3d(post_mesh.clone()),
                MeshMaterial3d(metal.clone()),
                Transform::from_xyz(edge, 0.55, z),
            ));
            z += 16.0;
        }
    }
    for height in [0.55, 0.92] {
        commands.spawn((
            Mesh3d(rail_mesh.clone()),
            MeshMaterial3d(metal.clone()),
            Transform::from_xyz(0.0, height, -VILLAGE_SOUTH_EDGE).with_scale(Vec3::new(
                CITY_GROUND_SIZE,
                1.0,
                1.4,
            )),
        ));
    }
    let mut x = -CITY_GROUND_SIZE * 0.5 + 4.0;
    while x < CITY_GROUND_SIZE * 0.5 {
        commands.spawn((
            Mesh3d(post_mesh.clone()),
            MeshMaterial3d(metal.clone()),
            Transform::from_xyz(x, 0.55, -VILLAGE_SOUTH_EDGE),
        ));
        x += 16.0;
    }
}

/// Дорожная геометрия мира: единая проверка «объект не попадает в проезжую
/// часть, перекрёсток или обочину». Отступ-буфер 1.5 м от края полотна.
const ROAD_ASPHALT_HALF: f32 = 5.5;
const ROAD_BUFFER: f32 = 1.5;
const VILLAGE_ROAD_HALF: f32 = 3.5;
const VILLAGE_CROSS_HALF: f32 = 3.0;
pub const VILLAGE_ROAD_Z: f32 = -(crate::WORLD_EDGE + 125.0);
const VILLAGE_CROSS_X: f32 = -60.0;
const VILLAGE_CROSS_Z: f32 = VILLAGE_ROAD_Z - 30.0;

/// Расстояние от точки до ближайшей параллельной линии сетки шага `spacing`.
fn grid_distance(value: f32, spacing: f32) -> f32 {
    let phase = (value / spacing).fract().abs() * spacing;
    phase.min(spacing - phase)
}

/// Точная проверка дорожного коридора: городская сетка (дороги, магистрали,
/// перекрёстки), сельские грунтовки деревни и подъезд к гаражу — всё с
/// безопасным отступом обочины. `half` — полуразмеры объекта по X/Z.
pub fn is_on_road_or_intersection(center: Vec2, half: Vec2) -> bool {
    // Городская сетка дорог: линии каждые ROAD_SPACING вдоль обеих осей.
    if center.x.abs() <= crate::WORLD_EDGE
        && center.y > -crate::WORLD_EDGE
        && center.y < crate::NORTH_BEACH_START
    {
        let corridor_x = ROAD_ASPHALT_HALF + ROAD_BUFFER + half.x;
        let corridor_z = ROAD_ASPHALT_HALF + ROAD_BUFFER + half.y;
        if grid_distance(center.x, district_layout::ROAD_SPACING) < corridor_x
            || grid_distance(center.y, district_layout::ROAD_SPACING) < corridor_z
        {
            return true;
        }
    }
    // Просёлок деревни вдоль X.
    if center.x.abs() <= 215.0
        && (center.y - VILLAGE_ROAD_Z).abs() < VILLAGE_ROAD_HALF + ROAD_BUFFER + half.y
    {
        return true;
    }
    // Грунтовый перекрёсток деревни вдоль Z.
    if (center.x - VILLAGE_CROSS_X).abs() < VILLAGE_CROSS_HALF + ROAD_BUFFER + half.x
        && (center.y - VILLAGE_CROSS_Z).abs() < 65.0 + half.y
    {
        return true;
    }
    // Карман-подъезд к сельскому гаражу: по ближайшей точке объекта.
    let garage = crate::SERVICE_VILLAGE_GARAGE;
    let dx = (center.x - garage.x).abs() - half.x;
    let dz = (center.y - garage.y).abs() - half.y;
    if Vec2::new(dx.max(0.0), dz.max(0.0)).length() < 8.0 {
        return true;
    }
    false
}

/// Проверка для генераторов пропсов: объект не спавнится на дороге.
pub fn prop_is_clear(center: Vec2, half: Vec2) -> bool {
    !is_on_road_or_intersection(center, half)
}

/// Южная граница мира расширена деревней: игрок уходит в пригород за
/// прежнюю кромку города.
pub const VILLAGE_SOUTH_EDGE: f32 = WORLD_EDGE + 250.0;

/// Визуальная ширина поверхностей по X: с большим запасом за физические
/// границы мира (±WORLD_EDGE), чтобы у песка, океана и земли деревни не
/// было обрезанных боков и пустоты по краям.
pub const SURFACE_SPAN_X: f32 = 1200.0;
/// Океан визуально уходит к горизонту за пределы физической глубины.
pub const OCEAN_VISUAL_DEPTH: f32 = 420.0;
/// Земля деревни накрывает всю ширину карты и южную границу с запасом.
pub const VILLAGE_GROUND_CENTER_Z: f32 = -(crate::WORLD_EDGE + 128.0);
pub const VILLAGE_GROUND_DEPTH: f32 = 260.0;

/// Деревня / пригород: грунтовая дорога, дома с крышами, сараи и заборы
/// вдоль просёлка — светлый контраст неоновому центру.
pub fn spawn_village(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let dirt = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.32, 0.20),
        perceptual_roughness: 1.0,
        ..default()
    });
    let wall = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.79, 0.62),
        perceptual_roughness: 0.95,
        ..default()
    });
    let roof = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.19, 0.14),
        perceptual_roughness: 0.85,
        ..default()
    });
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.34, 0.20),
        perceptual_roughness: 0.95,
        ..default()
    });
    let ground = meshes.add(Cuboid::new(SURFACE_SPAN_X, 0.08, VILLAGE_GROUND_DEPTH));
    commands.spawn((
        Mesh3d(ground),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, -0.32, VILLAGE_GROUND_CENTER_Z),
    ));
    let road = meshes.add(Cuboid::new(430.0, 0.06, 7.0));
    commands.spawn((
        Mesh3d(road),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(0.0, -0.12, -(WORLD_EDGE + 125.0)),
    ));
    let hut = meshes.add(Cuboid::new(7.0, 3.0, 6.0));
    let roof_mesh = meshes.add(Cuboid::new(8.0, 0.55, 7.0));
    let barn = meshes.add(Cuboid::new(11.0, 4.2, 8.0));
    let fence_post = meshes.add(Cuboid::new(0.16, 1.1, 0.16));
    for index in 0..5_i32 {
        let x = -140.0 + index as f32 * 70.0;
        let z = -(WORLD_EDGE + 92.0) + (index % 2) as f32 * 40.0;
        commands.spawn((
            Mesh3d(hut.clone()),
            MeshMaterial3d(wall.clone()),
            Transform::from_xyz(x, 1.2, z),
            StaticProp {
                body: physics::Body::new(Vec2::new(x, z), 3.5, 3.0, 0.0),
                kind: PropKind::Hut,
            },
        ));
        commands.spawn((
            Mesh3d(roof_mesh.clone()),
            MeshMaterial3d(roof.clone()),
            Transform::from_xyz(x, 2.95, z),
        ));
    }
    for x in [-95.0_f32, 105.0] {
        commands.spawn((
            Mesh3d(barn.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 1.8, -(WORLD_EDGE + 185.0)),
            StaticProp {
                body: physics::Body::new(Vec2::new(x, -(WORLD_EDGE + 185.0)), 5.5, 4.0, 0.0),
                kind: PropKind::Barn,
            },
        ));
    }
    // Живая провинция: грядки, кусты, тропинка, колодец с дровяником,
    // светящиеся окна и перила заборов.
    let grass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.42, 0.18),
        perceptual_roughness: 1.0,
        ..default()
    });
    let garden = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.22, 0.12),
        perceptual_roughness: 1.0,
        ..default()
    });
    let path_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.45, 0.28),
        perceptual_roughness: 1.0,
        ..default()
    });
    let window_glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.5),
        emissive: LinearRgba::rgb(1.7, 1.35, 0.75),
        ..default()
    });
    let plot_mesh = meshes.add(Cuboid::new(6.0, 0.05, 3.2));
    let path_mesh = meshes.add(Cuboid::new(2.2, 0.05, 60.0));
    let bush_mesh = meshes.add(Sphere::new(0.85));
    let well_mesh = meshes.add(Cylinder::new(0.85, 0.9));
    let well_roof = meshes.add(Cuboid::new(2.1, 0.14, 2.1));
    let log_mesh = meshes.add(Cuboid::new(0.55, 0.22, 0.22));
    let window_mesh = meshes.add(Cuboid::new(0.6, 0.5, 0.08));
    let rail_mesh = meshes.add(Cuboid::new(420.0, 0.12, 0.12));
    let village_road = -(WORLD_EDGE + 125.0);
    for (index, x) in [-180.0_f32, -60.0, 60.0, 180.0].into_iter().enumerate() {
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        commands.spawn((
            Mesh3d(plot_mesh.clone()),
            MeshMaterial3d(garden.clone()),
            Transform::from_xyz(x, -0.02, village_road + side * 15.0),
        ));
        commands.spawn((
            Mesh3d(bush_mesh.clone()),
            MeshMaterial3d(grass.clone()),
            Transform::from_xyz(x + 6.5, 0.55, village_road + side * 20.0),
        ));
    }
    commands.spawn((
        Mesh3d(path_mesh.clone()),
        MeshMaterial3d(path_mat.clone()),
        Transform::from_xyz(0.0, -0.05, village_road + 6.5),
    ));
    commands.spawn((
        Mesh3d(well_mesh.clone()),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(30.0, 0.45, village_road + 6.5),
        StaticProp {
            body: physics::Body::new(Vec2::new(30.0, village_road + 6.5), 1.0, 1.0, 0.0),
            kind: PropKind::Well,
        },
    ));
    commands.spawn((
        Mesh3d(well_roof.clone()),
        MeshMaterial3d(roof.clone()),
        Transform::from_xyz(30.0, 1.55, village_road + 6.5),
    ));
    for i in 0..5 {
        commands.spawn((
            Mesh3d(log_mesh.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(
                -40.0 + i as f32 * 0.58,
                0.12 + (i % 2) as f32 * 0.24,
                village_road - 6.5,
            ),
        ));
    }
    // Дровяник — твёрдая куча поленьев у дома.
    commands.spawn((
        Mesh3d(log_mesh.clone()),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(-38.85, 0.36, village_road - 6.5),
        StaticProp {
            body: physics::Body::new(Vec2::new(-38.85, village_road - 6.5), 1.7, 0.8, 0.0),
            kind: PropKind::Woodpile,
        },
    ));
    for index in 0..5 {
        let x = -140.0 + index as f32 * 70.0;
        let z = -(WORLD_EDGE + 92.0) + (index % 2) as f32 * 40.0;
        commands.spawn((
            Mesh3d(window_mesh.clone()),
            MeshMaterial3d(window_glow.clone()),
            Transform::from_xyz(x, 1.5, z + 3.06),
        ));
    }
    // Перила рвутся у грунтового перекрёстка — дорога должна быть проезжей.
    for y in [0.5, 0.78] {
        for (x0, x1) in [(-210.0_f32, -67.0), (-53.0, 68.0), (102.0, 210.0)] {
            commands.spawn((
                Mesh3d(rail_mesh.clone()),
                MeshMaterial3d(wood.clone()),
                Transform::from_xyz((x0 + x1) * 0.5, y, -(WORLD_EDGE + 108.0))
                    .with_scale(Vec3::new((x1 - x0) / 420.0, 1.0, 1.0)),
            ));
        }
    }
    // Расширенная деревня: второй просёлок, дома с верандами, стога,
    // придорожные фонари, деревья, водонапорная башня с лавками и
    // сельский гараж-мастерская.
    let cross_mesh = meshes.add(Cuboid::new(6.0, 0.05, 130.0));
    commands.spawn((
        Mesh3d(cross_mesh),
        MeshMaterial3d(path_mat.clone()),
        Transform::from_xyz(-60.0, -0.05, village_road - 30.0),
    ));
    let veranda = meshes.add(Cuboid::new(3.4, 0.12, 1.6));
    let haystack = meshes.add(Cylinder::new(1.15, 1.5));
    let lamp_pole = meshes.add(Cylinder::new(0.07, 2.6));
    let lamp_head = meshes.add(Cuboid::new(0.32, 0.16, 0.32));
    let tree_trunk = meshes.add(Cylinder::new(0.16, 1.9));
    let tree_canopy = meshes.add(Sphere::new(1.45));
    let tower_leg = meshes.add(Cylinder::new(0.12, 5.0));
    let tower_tank = meshes.add(Cylinder::new(1.8, 2.2));
    let stall = meshes.add(Cuboid::new(2.4, 1.0, 1.2));
    for (index, x) in [-195.0_f32, -105.0, -15.0, 75.0, 165.0]
        .into_iter()
        .enumerate()
    {
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        let z = village_road + side * 22.0;
        if !prop_is_clear(Vec2::new(x, z), Vec2::new(3.5, 3.0)) {
            continue;
        }
        commands.spawn((
            Mesh3d(hut.clone()),
            MeshMaterial3d(wall.clone()),
            Transform::from_xyz(x, 1.2, z),
            StaticProp {
                body: physics::Body::new(Vec2::new(x, z), 3.5, 3.0, 0.0),
                kind: PropKind::Hut,
            },
        ));
        commands.spawn((
            Mesh3d(roof_mesh.clone()),
            MeshMaterial3d(roof.clone()),
            Transform::from_xyz(x, 2.95, z),
        ));
        commands.spawn((
            Mesh3d(veranda.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 1.0, z - side * 3.9),
        ));
        commands.spawn((
            Mesh3d(haystack.clone()),
            MeshMaterial3d(garden.clone()),
            Transform::from_xyz(x + 5.0, 0.75, z - side * 5.5),
            StaticProp {
                body: physics::Body::new(Vec2::new(x + 5.0, z - side * 5.5), 1.15, 1.15, 0.0),
                kind: PropKind::Haystack,
            },
        ));
    }
    for (x, z) in [
        (-25.0_f32, -560.0),
        (40.0, -560.0),
        (-150.0, -560.0),
        (120.0, -560.0),
    ] {
        commands.spawn((
            Mesh3d(tree_trunk.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 0.95, z),
            StaticProp {
                body: physics::Body::new(Vec2::new(x, z), 0.45, 0.45, 0.0),
                kind: PropKind::Tree,
            },
        ));
        commands.spawn((
            Mesh3d(tree_canopy.clone()),
            MeshMaterial3d(grass.clone()),
            Transform::from_xyz(x, 2.6, z),
        ));
    }
    for x in [-160.0_f32, -80.0, 0.0, 80.0, 160.0] {
        if !prop_is_clear(Vec2::new(x, village_road + 6.5), Vec2::splat(0.2)) {
            continue;
        }
        commands.spawn((
            Mesh3d(lamp_pole.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 1.3, village_road + 6.5),
            StaticProp {
                body: physics::Body::new(Vec2::new(x, village_road + 6.5), 0.45, 0.45, 0.0),
                kind: PropKind::Lamp,
            },
        ));
        commands.spawn((
            Mesh3d(lamp_head.clone()),
            MeshMaterial3d(window_glow.clone()),
            Transform::from_xyz(x, 2.7, village_road + 6.5),
        ));
    }
    // Центральная площадь: водонапорная башня и рыночные лавки.
    for (dx, dz) in [(-1.6_f32, -1.6), (1.6, -1.6), (-1.6, 1.6), (1.6, 1.6)] {
        commands.spawn((
            Mesh3d(tower_leg.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(55.0 + dx, 2.5, village_road - 18.0 + dz),
        ));
    }
    commands.spawn((
        Mesh3d(tower_tank.clone()),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(55.0, 5.6, village_road - 18.0),
        StaticProp {
            body: physics::Body::new(Vec2::new(55.0, village_road - 18.0), 2.0, 2.0, 0.0),
            kind: PropKind::WaterTower,
        },
    ));
    for index in 0..3 {
        commands.spawn((
            Mesh3d(stall.clone()),
            MeshMaterial3d(wall.clone()),
            Transform::from_xyz(42.0 + index as f32 * 3.4, 0.5, village_road - 9.0),
            StaticProp {
                body: physics::Body::new(
                    Vec2::new(42.0 + index as f32 * 3.4, village_road - 9.0),
                    1.2,
                    0.6,
                    0.0,
                ),
                kind: PropKind::Stall,
            },
        ));
    }
    // Сельский гараж / автомастерская — точка починки и сброса розыска.
    commands.spawn((
        Mesh3d(barn.clone()),
        MeshMaterial3d(roof.clone()),
        Transform::from_xyz(85.0, 2.1, -(WORLD_EDGE + 112.0)),
        StaticProp {
            body: physics::Body::new(crate::SERVICE_VILLAGE_GARAGE, 4.5, 3.2, 0.0),
            kind: PropKind::Barn,
        },
    ));
    for post in -21..=21 {
        if ((post * 10) as f32 + 60.0).abs() < 7.0
            || (Vec2::new((post * 10) as f32, -(WORLD_EDGE + 108.0))
                - crate::SERVICE_VILLAGE_GARAGE)
                .length()
                < 9.0
        {
            continue;
        }
        commands.spawn((
            Mesh3d(fence_post.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(post as f32 * 10.0, 0.25, -(WORLD_EDGE + 108.0)),
        ));
    }
}

/// Оформление открытых кварталов: настоящие парковки с разметкой и
/// машинами либо уютные скверы с газоном, деревьями, скамейками и фонарями.
pub struct OpenLotKit {
    stripe: Handle<StandardMaterial>,
    lawn: Handle<StandardMaterial>,
    path: Handle<StandardMaterial>,
    bark: Handle<StandardMaterial>,
    leaves: Handle<StandardMaterial>,
    bench: Handle<StandardMaterial>,
    lamp_metal: Handle<StandardMaterial>,
    lamp_glow: Handle<StandardMaterial>,
    car_paint: Vec<Handle<StandardMaterial>>,
    car_glass: Handle<StandardMaterial>,
    stripe_mesh: Handle<Mesh>,
    lawn_mesh: Handle<Mesh>,
    path_mesh: Handle<Mesh>,
    trunk_mesh: Handle<Mesh>,
    canopy_mesh: Handle<Mesh>,
    bench_mesh: Handle<Mesh>,
    pole_mesh: Handle<Mesh>,
    lamp_mesh: Handle<Mesh>,
    car_body_mesh: Handle<Mesh>,
    car_cabin_mesh: Handle<Mesh>,
}

impl OpenLotKit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let simple = |materials: &mut Assets<StandardMaterial>, r: f32, g: f32, b: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: 0.9,
                ..default()
            })
        };
        Self {
            stripe: simple(materials, 0.86, 0.86, 0.82),
            lawn: simple(materials, 0.16, 0.42, 0.18),
            path: simple(materials, 0.55, 0.52, 0.46),
            bark: simple(materials, 0.36, 0.24, 0.13),
            leaves: simple(materials, 0.12, 0.38, 0.21),
            bench: simple(materials, 0.48, 0.27, 0.12),
            lamp_metal: simple(materials, 0.18, 0.2, 0.22),
            lamp_glow: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.92, 0.62),
                emissive: LinearRgba::rgb(3.6, 3.1, 1.7),
                ..default()
            }),
            car_paint: vec![
                simple(materials, 0.82, 0.2, 0.22),
                simple(materials, 0.2, 0.42, 0.8),
                simple(materials, 0.92, 0.72, 0.18),
            ],
            car_glass: simple(materials, 0.1, 0.14, 0.2),
            stripe_mesh: meshes.add(Cuboid::new(0.12, 0.02, 3.4)),
            lawn_mesh: meshes.add(Cuboid::new(36.0, 0.06, 36.0)),
            path_mesh: meshes.add(Cuboid::new(30.0, 0.05, 1.6)),
            trunk_mesh: meshes.add(Cylinder::new(0.16, 1.7)),
            canopy_mesh: meshes.add(Sphere::new(1.25)),
            bench_mesh: meshes.add(Cuboid::new(1.7, 0.32, 0.52)),
            pole_mesh: meshes.add(Cylinder::new(0.07, 2.6)),
            lamp_mesh: meshes.add(Cuboid::new(0.34, 0.18, 0.34)),
            car_body_mesh: meshes.add(Cuboid::new(1.9, 0.62, 4.1)),
            car_cabin_mesh: meshes.add(Cuboid::new(1.6, 0.52, 2.0)),
        }
    }

    /// Оформляет один открытый квартал по его типу.
    pub fn dress(&self, commands: &mut Commands, lot: &district_layout::Lot) {
        let center = Vec2::new(lot.center_x, lot.center_z);
        match lot.kind {
            district_layout::LotKind::Parking => self.park_cars(commands, center),
            _ => self.green_square(commands, center),
        }
    }

    /// Парковка: разметка мест, бордюрная кромка и припаркованные машины.
    fn park_cars(&self, commands: &mut Commands, center: Vec2) {
        for row in [-8.0_f32, 8.0] {
            for stall in -2..=2 {
                commands.spawn((
                    Mesh3d(self.stripe_mesh.clone()),
                    MeshMaterial3d(self.stripe.clone()),
                    Transform::from_xyz(center.x + stall as f32 * 3.4, 0.06, center.y + row),
                ));
            }
            for (index, stall) in [-1, 1].into_iter().enumerate() {
                let paint =
                    self.car_paint[(index + row.abs() as usize) % self.car_paint.len()].clone();
                let x = center.x + stall as f32 * 5.1;
                let z = center.y + row;
                commands
                    .spawn((
                        Mesh3d(self.car_body_mesh.clone()),
                        MeshMaterial3d(paint.clone()),
                        Transform::from_xyz(x, 0.42, z),
                        StaticProp {
                            body: physics::Body::new(Vec2::new(x, z), 0.95, 2.05, 0.0),
                            kind: PropKind::ParkedCar,
                        },
                    ))
                    .with_children(|car| {
                        car.spawn((
                            Mesh3d(self.car_cabin_mesh.clone()),
                            MeshMaterial3d(self.car_glass.clone()),
                            Transform::from_xyz(0.0, 0.5, -0.15),
                        ));
                    });
            }
        }
    }

    /// Сквер: газон, аллеи, деревья, скамейки и фонари.
    fn green_square(&self, commands: &mut Commands, center: Vec2) {
        commands.spawn((
            Mesh3d(self.lawn_mesh.clone()),
            MeshMaterial3d(self.lawn.clone()),
            Transform::from_xyz(center.x, 0.05, center.y),
        ));
        for (mesh, transform) in [
            (
                self.path_mesh.clone(),
                Transform::from_xyz(center.x, 0.09, center.y),
            ),
            (
                self.path_mesh.clone(),
                Transform::from_xyz(center.x, 0.09, center.y)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ),
        ] {
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(self.path.clone()), transform));
        }
        for (index, offset) in [(0.0_f32, -11.0), (11.0, 0.0), (0.0, 11.0), (-11.0, 0.0)]
            .into_iter()
            .enumerate()
        {
            let x = center.x + offset.0;
            let z = center.y + offset.1;
            if !prop_is_clear(Vec2::new(x, z), Vec2::splat(1.3)) {
                continue;
            }
            commands.spawn((
                Mesh3d(self.trunk_mesh.clone()),
                MeshMaterial3d(self.bark.clone()),
                Transform::from_xyz(x, 0.85, z),
                StaticProp {
                    body: physics::Body::new(Vec2::new(x, z), 0.45, 0.45, 0.0),
                    kind: PropKind::Tree,
                },
            ));
            commands.spawn((
                Mesh3d(self.canopy_mesh.clone()),
                MeshMaterial3d(self.leaves.clone()),
                Transform::from_xyz(x, 2.3, z),
            ));
            if index % 2 == 0 {
                commands.spawn((
                    Mesh3d(self.bench_mesh.clone()),
                    MeshMaterial3d(self.bench.clone()),
                    Transform::from_xyz(x + 2.2, 0.28, z + 2.2),
                    StaticProp {
                        body: physics::Body::new(Vec2::new(x + 2.2, z + 2.2), 0.85, 0.26, 0.0),
                        kind: PropKind::Bench,
                    },
                ));
            }
        }
        if !prop_is_clear(Vec2::new(center.x + 2.6, center.y - 2.6), Vec2::splat(0.25)) {
            return;
        }
        commands.spawn((
            Mesh3d(self.pole_mesh.clone()),
            MeshMaterial3d(self.lamp_metal.clone()),
            Transform::from_xyz(center.x + 2.6, 1.3, center.y - 2.6),
            StaticProp {
                body: physics::Body::new(
                    Vec2::new(center.x + 2.6, center.y - 2.6),
                    0.45,
                    0.45,
                    0.0,
                ),
                kind: PropKind::Lamp,
            },
        ));
        commands.spawn((
            Mesh3d(self.lamp_mesh.clone()),
            MeshMaterial3d(self.lamp_glow.clone()),
            Transform::from_xyz(center.x + 2.6, 2.7, center.y - 2.6),
        ));
    }
}

pub fn building_body(center: Vec2) -> physics::Body {
    let (half_x, half_z) = match district_layout::lot_at_center(center.x, center.y) {
        Some(district_layout::Lot {
            kind: district_layout::LotKind::Building { half_x, half_z },
            ..
        }) => (half_x, half_z),
        _ => (BUILDING_HALF, BUILDING_HALF),
    };
    physics::Body::new(center, half_x, half_z, 0.0)
}

pub fn walking_player_body(position: Vec2, clearance: f32) -> physics::Body {
    physics::Body::new(position, clearance, clearance, 0.0)
}

pub fn collides(pos: Vec2, radius: f32, buildings: &[Vec2]) -> bool {
    if !pos.is_finite()
        || !radius.is_finite()
        || pos.x.abs() + radius > WORLD_EDGE
        || pos.y - radius < -VILLAGE_SOUTH_EDGE
        || pos.y + radius > NORTH_WATER_START
    {
        return true;
    }
    let player = walking_player_body(pos, radius);
    buildings
        .iter()
        .any(|center| physics::bodies_overlap(&player, &building_body(*center)))
        || city_life::central_park_collision_bodies()
            .iter()
            .any(|obstacle| physics::bodies_overlap(&player, obstacle))
}

pub fn player_vehicle_body(position: Vec2, yaw: f32) -> physics::Body {
    physics::Body::vehicle(position, std::f32::consts::FRAC_PI_2 - yaw)
}

pub fn collides_vehicle(pos: Vec2, yaw: f32, buildings: &[Vec2]) -> bool {
    if !pos.is_finite() || !yaw.is_finite() {
        return true;
    }
    let body = player_vehicle_body(pos, yaw);
    let (sin_yaw, cos_yaw) = body.yaw.sin_cos();
    let extent_x =
        physics::VEHICLE_HALF_LENGTH * cos_yaw.abs() + physics::VEHICLE_HALF_WIDTH * sin_yaw.abs();
    let extent_z =
        physics::VEHICLE_HALF_LENGTH * sin_yaw.abs() + physics::VEHICLE_HALF_WIDTH * cos_yaw.abs();
    if pos.x.abs() + extent_x > WORLD_EDGE
        || pos.y - extent_z < -VILLAGE_SOUTH_EDGE
        || pos.y + extent_z > NORTH_WATER_START
    {
        return true;
    }
    buildings
        .iter()
        .any(|center| physics::bodies_overlap(&body, &building_body(*center)))
        || city_life::central_park_collision_bodies()
            .iter()
            .any(|obstacle| physics::bodies_overlap(&body, obstacle))
}

pub fn blocked_by_traffic(bodies: &[physics::Body], next: Vec3, clearance: f32) -> bool {
    let player = walking_player_body(Vec2::new(next.x, next.z), clearance);
    bodies
        .iter()
        .any(|body| physics::bodies_overlap(&player, body))
}

pub fn blocked_by_parked_car(next: Vec3, car: Vec3, yaw: f32, clearance: f32) -> bool {
    let player = walking_player_body(Vec2::new(next.x, next.z), clearance);
    let parked = player_vehicle_body(Vec2::new(car.x, car.z), yaw);
    physics::bodies_overlap(&player, &parked)
}

pub fn vehicle_movement_obstacles(bodies: &[physics::Body]) -> Vec<physics::Body> {
    bodies
        .iter()
        .copied()
        .filter(|body| {
            body.half_x > physics::PERSON_HALF_EXTENT || body.half_y > physics::PERSON_HALF_EXTENT
        })
        .collect()
}

pub fn vehicle_overlaps_any(position: Vec2, yaw: f32, obstacles: &[physics::Body]) -> bool {
    let vehicle = player_vehicle_body(position, yaw);
    obstacles
        .iter()
        .any(|obstacle| physics::bodies_overlap(&vehicle, obstacle))
}

/// Bodies that can hold the car inside them: nearby buildings, park objects
/// and traffic. Used to push the car out when a bad frame leaves it embedded.
pub fn vehicle_solid_obstacles(
    buildings: &[Vec2],
    blockers: &[physics::Body],
    near: Vec2,
) -> Vec<physics::Body> {
    let mut solids: Vec<physics::Body> = blockers.to_vec();
    solids.extend(city_life::central_park_collision_bodies());
    for center in buildings {
        if center.distance(near) < 42.0 {
            solids.push(building_body(*center));
        }
    }
    solids
}

/// Turning in place must not rotate the car body into a wall or another car.
pub fn vehicle_rotation_allowed(
    position: Vec3,
    yaw: f32,
    buildings: &[Vec2],
    traffic_bodies: &[physics::Body],
) -> bool {
    let center = Vec2::new(position.x, position.z);
    let body = player_vehicle_body(center, yaw);
    !buildings
        .iter()
        .filter(|building| building.distance(center) < 42.0)
        .map(|building| building_body(*building))
        .chain(vehicle_movement_obstacles(traffic_bodies))
        .any(|obstacle| physics::bodies_overlap(&body, &obstacle))
}

pub fn collides_walking_with_bodies(
    position: Vec2,
    buildings: &[Vec2],
    obstacles: &[physics::Body],
    clearance: f32,
) -> bool {
    collides(position, clearance, buildings)
        || obstacles.iter().any(|obstacle| {
            physics::bodies_overlap(&walking_player_body(position, clearance), obstacle)
        })
}

pub fn collides_vehicle_with_bodies(
    position: Vec2,
    yaw: f32,
    buildings: &[Vec2],
    obstacles: &[physics::Body],
) -> bool {
    collides_vehicle(position, yaw, buildings) || vehicle_overlaps_any(position, yaw, obstacles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_collision_and_clear_road() {
        let buildings = vec![Vec2::new(24.0, 24.0)];
        assert!(collides(Vec2::new(24.0, 24.0), 0.5, &buildings));
        assert!(!collides(Vec2::new(0.0, 0.0), 0.5, &buildings));
    }

    #[test]
    fn world_boundary_blocks_escape_except_through_the_north_coast() {
        assert!(collides(Vec2::new(WORLD_EDGE, 0.0), 1.0, &[]));
        assert!(collides(Vec2::new(0.0, -VILLAGE_SOUTH_EDGE), 1.0, &[]));
        // Деревня открыта для игрока южнее прежней кромки города.
        assert!(!collides(Vec2::new(0.0, -(WORLD_EDGE + 120.0)), 1.0, &[]));
        assert!(collides(Vec2::new(0.0, NORTH_WATER_FAR_EDGE), 1.0, &[]));
        assert!(!collides(Vec2::new(0.0, WORLD_EDGE), 1.0, &[]));
        assert!(!collides(Vec2::new(0.0, 0.0), 1.0, &[]));
    }

    #[test]
    fn walking_crosses_the_full_beach_but_stops_before_water() {
        let start = Vec2::new(0.0, NORTH_BEACH_START - 1.0);
        let destination = Vec2::new(0.0, NORTH_WATER_START + 20.0);
        let crossed = physics::move_with_slide(start, destination - start, |point| {
            collides(point, PLAYER_BODY_RADIUS, &[])
        });
        assert!(crossed.y > NORTH_WATER_START - 1.0);
        assert!(crossed.y <= NORTH_WATER_START - PLAYER_BODY_RADIUS + 0.01);
        assert!(!collides(crossed, PLAYER_BODY_RADIUS, &[]));
        assert!(collides(
            Vec2::new(0.0, NORTH_WATER_START + 1.0),
            PLAYER_BODY_RADIUS,
            &[]
        ));
    }

    #[test]
    fn car_drives_freely_on_sand_and_stops_only_before_deep_water() {
        let start = Vec2::new(0.0, NORTH_BEACH_START - 8.0);
        let blocked = physics::move_with_slide(start, Vec2::new(0.0, 400.0), |point| {
            collides_vehicle(point, 0.0, &[])
        });
        // Пляж открыт: машина проходит линию песка и упирается только в воду.
        assert!(blocked.y > NORTH_BEACH_START);
        assert!(blocked.y <= NORTH_WATER_START - physics::VEHICLE_HALF_LENGTH + 0.01);
        assert!(!collides_vehicle(blocked, 0.0, &[]));
        assert!(!collides_vehicle(
            Vec2::new(0.0, NORTH_BEACH_START + 1.0),
            0.0,
            &[]
        ));
        assert!(collides_vehicle(
            Vec2::new(0.0, NORTH_WATER_START),
            0.0,
            &[]
        ));
    }

    #[test]
    fn beach_is_twice_as_wide_as_the_original_strip() {
        assert!((NORTH_BEACH_WIDTH - 680.0 / 3.0).abs() < 1.0e-3);
        assert!((NORTH_WATER_START - NORTH_BEACH_START - NORTH_BEACH_WIDTH).abs() < 1.0e-3);
    }

    #[test]
    fn player_vehicle_building_contact_uses_its_oriented_obb() {
        let buildings = [Vec2::new(24.0, 24.0)];
        let near_wall = Vec2::new(39.5, 24.0);

        assert!(collides(near_wall, 2.2, &buildings));
        assert!(!collides_vehicle(near_wall, 0.0, &buildings));
        assert!(collides_vehicle(
            near_wall,
            std::f32::consts::FRAC_PI_2,
            &buildings,
        ));

        let start = Vec2::new(42.0, 24.0);
        let stopped = physics::move_with_slide(start, Vec2::new(-5.0, 0.0), |position| {
            collides_vehicle(position, std::f32::consts::FRAC_PI_2, &buildings)
        });
        assert!(stopped.x < start.x);
        assert!(stopped.x > 40.0);
        assert!(!collides_vehicle(
            stopped,
            std::f32::consts::FRAC_PI_2,
            &buildings,
        ));
    }

    #[test]
    fn parked_own_car_blocks_the_walking_player() {
        let car = SPAWN_CAR;
        assert!(blocked_by_parked_car(
            Vec3::new(0.0, 0.9, 8.0),
            car,
            0.0,
            PLAYER_BODY_RADIUS,
        ));
        assert!(!blocked_by_parked_car(
            Vec3::new(2.0, 0.9, 6.0),
            car,
            0.0,
            PLAYER_BODY_RADIUS,
        ));
    }

    #[test]
    fn spawn_points_start_on_the_ground_and_on_the_road() {
        assert_eq!(SPAWN_PLAYER.y, PLAYER_GROUND_Y);
        assert!(!collides(
            Vec2::new(SPAWN_PLAYER.x, SPAWN_PLAYER.z),
            PLAYER_BODY_RADIUS,
            &[]
        ));
        assert!(!collides_vehicle(
            Vec2::new(SPAWN_CAR.x, SPAWN_CAR.z),
            0.0,
            &[],
        ));
    }

    #[test]
    fn oriented_traffic_and_pedestrians_block_a_walking_player() {
        let car = physics::Body::vehicle(Vec2::new(4.0, 0.0), std::f32::consts::FRAC_PI_2);
        let pedestrian = physics::Body::person(Vec2::new(12.0, 0.0));
        let bodies = [car, pedestrian];
        assert!(blocked_by_traffic(&bodies, Vec3::new(5.0, 0.0, 0.0), 0.45));
        assert!(blocked_by_traffic(&bodies, Vec3::new(12.0, 0.0, 0.0), 0.45));
        assert!(!blocked_by_traffic(
            &bodies,
            Vec3::new(12.0, 0.0, 2.0),
            0.45
        ));
    }

    #[test]
    fn player_vehicle_obb_matches_visual_heading_at_diagonal_yaw() {
        let yaw = std::f32::consts::FRAC_PI_4;
        let forward = Vec2::new(-yaw.sin(), -yaw.cos());
        let side = Vec2::new(yaw.cos(), -yaw.sin());
        let body = player_vehicle_body(Vec2::ZERO, yaw);

        assert!(body.contains_point(forward * 1.8, 0.0));
        assert!(!body.contains_point(side * 1.8, 0.0));
    }

    #[test]
    fn turning_in_place_is_blocked_only_by_real_obstacles() {
        let buildings = vec![Vec2::new(24.0, 24.0)];
        let open = Vec3::new(0.0, 0.65, 0.0);
        assert!(vehicle_rotation_allowed(open, 0.0, &buildings, &[]));
        assert!(vehicle_rotation_allowed(
            open,
            std::f32::consts::FRAC_PI_2,
            &buildings,
            &[]
        ));
        let near_wall = Vec3::new(8.5, 0.65, 24.0);
        assert!(vehicle_rotation_allowed(near_wall, 0.0, &buildings, &[]));
        assert!(!vehicle_rotation_allowed(
            near_wall,
            std::f32::consts::FRAC_PI_2,
            &buildings,
            &[]
        ));
    }
}
