use bevy::prelude::*;

/// Handles of shared materials animated every frame (water shimmer, foam
/// pulse, neon breathing). Only uniform data is touched — never textures.
#[derive(Resource, Default)]
pub(crate) struct CityGlowFx {
    pub(crate) water: Option<Handle<StandardMaterial>>,
    pub(crate) foam: Option<Handle<StandardMaterial>>,
    pub(crate) neon: Vec<(Handle<StandardMaterial>, LinearRgba)>,
}

/// Дыхание города: неоновые вывески и лампы пульсируют, вода плывёт, пена
/// у прибоя дышит. Троттлинг 10 Гц — материалы не пересоздают GPU-состояние
/// каждый кадр, а текстуры не трогаются вовсе (урок OOM: виноваты шрифты,
/// а не анимация — см. AGENTS.md).
pub(crate) fn animate_city_glow(
    real: Res<Time<Real>>,
    fx: Option<Res<CityGlowFx>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut tick: Local<f32>,
) {
    let Some(fx) = fx else {
        return;
    };
    *tick += real.delta_secs();
    if *tick < 0.1 {
        return;
    }
    *tick = 0.0;
    let t = real.elapsed_secs();
    if let Some(water) = &fx.water
        && let Some(mut material) = materials.get_mut(water)
    {
        let drift = t * 0.012;
        material.uv_transform = bevy::math::Affine2::from_scale_angle_translation(
            Vec2::new(48.0, 14.0),
            0.0,
            Vec2::new(drift, drift * 0.6),
        );
    }
    if let Some(foam) = &fx.foam
        && let Some(mut material) = materials.get_mut(foam)
    {
        let alpha = 0.5 + 0.14 * (t * 0.8).sin();
        material.base_color = Color::srgba(0.92, 0.97, 1.0, alpha);
    }
    for (index, (neon, base)) in fx.neon.iter().enumerate() {
        if let Some(mut material) = materials.get_mut(neon) {
            let breathe = 0.78 + 0.22 * (t * 1.3 + index as f32 * 1.9).sin();
            material.emissive = LinearRgba::rgb(
                base.red * breathe,
                base.green * breathe,
                base.blue * breathe,
            );
        }
    }
}

/// Покачивание листвы пальм: базовый поворот плюс мягкое дыхание ветра.
#[derive(Component)]
pub(crate) struct Sway {
    phase: f32,
    base: Quat,
}

pub(crate) fn sway_foliage(time: Res<Time>, mut fronds: Query<(&mut Transform, &Sway)>) {
    let t = time.elapsed_secs();
    for (mut transform, sway) in &mut fronds {
        transform.rotation = sway.base
            * Quat::from_rotation_z((t * 0.9 + sway.phase).sin() * 0.08)
            * Quat::from_rotation_x((t * 0.7 + sway.phase * 1.3).sin() * 0.05);
    }
}

const PARK_TILE_SIZE: f32 = 4.2;
const PARK_CORNER_OFFSET: f32 = 7.75;
const PARK_PATH_WIDTH: f32 = 0.34;
const PARK_BENCH_OFFSET: f32 = 0.68;
const PARK_TREE_COLLISION_RADIUS: f32 = 0.45;
const PARK_BENCH_HALF_LENGTH: f32 = 0.72;
const PARK_BENCH_HALF_WIDTH: f32 = 0.23;
const NORTH_BEACH_START: f32 = crate::NORTH_BEACH_START;
const NORTH_WATER_START: f32 = crate::NORTH_WATER_START;

#[derive(Clone, Copy)]
struct NeonDetail {
    position: Vec3,
    rotation: Quat,
    color: usize,
    sign: bool,
    length: f32,
}

#[cfg(test)]
const BUILDING_HALF: f32 = 14.0;

fn city_neon_details() -> Vec<NeonDetail> {
    let mut details = Vec::with_capacity(640);
    for grid_x in crate::district_layout::GRID_MIN..=crate::district_layout::GRID_MAX {
        for grid_z in crate::district_layout::GRID_MIN..=crate::district_layout::GRID_MAX {
            let lot =
                crate::district_layout::lot_at_grid(grid_x, grid_z).expect("bounded city grid");
            let (half_x, half_z) = match lot.kind {
                crate::district_layout::LotKind::Park => continue,
                crate::district_layout::LotKind::Plaza
                | crate::district_layout::LotKind::Parking => continue,
                crate::district_layout::LotKind::Building { half_x, half_z } => (half_x, half_z),
            };
            let x = lot.center_x;
            let z = lot.center_z;
            let height = crate::district_layout::building_height(grid_x, grid_z);
            let color = (grid_x + 3 + (grid_z + 3) * 2).rem_euclid(3) as usize;
            for side in [-1.0_f32, 1.0] {
                // Вывески — на всех зданиях города.
                details.push(NeonDetail {
                    position: Vec3::new(x, 5.1, z + side * (half_z + 0.17)),
                    rotation: Quat::IDENTITY,
                    color: (color + 1) % 3,
                    sign: true,
                    length: 8.0,
                });
                // Неоновые карнизы — только на башнях даунтауна.
                if lot.district == crate::district_layout::District::Downtown {
                    details.push(NeonDetail {
                        position: Vec3::new(x, height + 0.18, z + side * half_z),
                        rotation: Quat::IDENTITY,
                        color,
                        sign: false,
                        length: half_x * 2.0,
                    });
                    details.push(NeonDetail {
                        position: Vec3::new(x + side * half_x, height + 0.18, z),
                        rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                        color,
                        sign: false,
                        length: half_z * 2.0,
                    });
                }
            }
        }
    }
    details
}

fn central_park_centers() -> [Vec2; 8] {
    [
        Vec2::new(-PARK_CORNER_OFFSET, -PARK_CORNER_OFFSET),
        Vec2::new(-PARK_CORNER_OFFSET, PARK_CORNER_OFFSET),
        Vec2::new(PARK_CORNER_OFFSET, -PARK_CORNER_OFFSET),
        Vec2::new(PARK_CORNER_OFFSET, PARK_CORNER_OFFSET),
        Vec2::new(17.0, 17.0),
        Vec2::new(17.0, 31.0),
        Vec2::new(31.0, 17.0),
        Vec2::new(31.0, 31.0),
    ]
}

pub(crate) fn central_park_collision_bodies() -> [crate::physics::Body; 24] {
    std::array::from_fn(|index| {
        let centers = central_park_centers();
        if index < centers.len() {
            crate::physics::Body::new(
                centers[index],
                PARK_TREE_COLLISION_RADIUS,
                PARK_TREE_COLLISION_RADIUS,
                0.0,
            )
        } else {
            let bench_index = index - centers.len();
            let park = centers[bench_index / 2];
            let side = if bench_index.is_multiple_of(2) {
                -1.0
            } else {
                1.0
            };
            let yaw = if side < 0.0 {
                std::f32::consts::FRAC_PI_2
            } else {
                -std::f32::consts::FRAC_PI_2
            };
            crate::physics::Body::new(
                park + Vec2::new(side * PARK_BENCH_OFFSET, 0.0),
                PARK_BENCH_HALF_LENGTH,
                PARK_BENCH_HALF_WIDTH,
                yaw,
            )
        }
    })
}

fn spawn_central_park(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let lawn_mesh = meshes.add(Cuboid::new(PARK_TILE_SIZE, 0.12, PARK_TILE_SIZE));
    let curb_mesh = meshes.add(Cuboid::new(PARK_TILE_SIZE, 0.18, 0.16));
    let path_x_mesh = meshes.add(Cuboid::new(PARK_TILE_SIZE - 0.72, 0.06, PARK_PATH_WIDTH));
    let path_z_mesh = meshes.add(Cuboid::new(PARK_PATH_WIDTH, 0.06, PARK_TILE_SIZE - 0.72));
    let trunk_mesh = meshes.add(Cylinder::new(0.22, 1.8));
    let canopy_mesh = meshes.add(Sphere::new(1.0));
    let bench_seat_mesh = meshes.add(Cuboid::new(1.35, 0.26, 0.42));
    let bench_back_mesh = meshes.add(Cuboid::new(1.35, 0.7, 0.14));
    let flower_mesh = meshes.add(Sphere::new(0.16));
    let lawn_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.34, 0.20),
        perceptual_roughness: 0.94,
        ..default()
    });
    let curb_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.48, 0.48),
        perceptual_roughness: 0.82,
        ..default()
    });
    let path_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.57, 0.49),
        perceptual_roughness: 0.9,
        ..default()
    });
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.13, 0.07),
        perceptual_roughness: 0.9,
        ..default()
    });
    let canopy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.38, 0.21),
        perceptual_roughness: 0.88,
        ..default()
    });
    let bench_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.27, 0.12),
        perceptual_roughness: 0.78,
        ..default()
    });
    let flower_materials = [
        materials.add(Color::srgb(0.92, 0.30, 0.39)),
        materials.add(Color::srgb(0.98, 0.68, 0.20)),
        materials.add(Color::srgb(0.55, 0.34, 0.82)),
    ];

    // Keep the existing gardens and place the larger park in the reserved lot.
    let broad_lawn = meshes.add(Cuboid::new(28.0, 0.08, 28.0));
    let cross_x = meshes.add(Cuboid::new(28.0, 0.06, 2.0));
    let cross_z = meshes.add(Cuboid::new(2.0, 0.06, 28.0));
    commands.spawn((
        Mesh3d(broad_lawn),
        MeshMaterial3d(lawn_material.clone()),
        Transform::from_xyz(24.0, 0.06, 24.0),
    ));
    for path in [cross_x, cross_z] {
        commands.spawn((
            Mesh3d(path),
            MeshMaterial3d(path_material.clone()),
            Transform::from_xyz(24.0, 0.12, 24.0),
        ));
    }
    // Пруд с фонтаном, густые деревья и фонари — парк читается издалека.
    let pond_mesh = meshes.add(Cuboid::new(7.5, 0.05, 7.5));
    let pond_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.42, 0.62),
        metallic: 0.35,
        perceptual_roughness: 0.12,
        ..default()
    });
    let fountain_base = meshes.add(Cylinder::new(1.5, 0.32));
    let fountain_pillar = meshes.add(Cylinder::new(0.22, 1.4));
    let park_bark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.21, 0.11),
        perceptual_roughness: 0.95,
        ..default()
    });
    let dense_trunk = meshes.add(Cylinder::new(0.18, 2.2));
    let dense_canopy = meshes.add(Sphere::new(1.7));
    let lamp_pole = meshes.add(Cylinder::new(0.08, 2.8));
    let lamp_head = meshes.add(Cuboid::new(0.36, 0.2, 0.36));
    let lamp_glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.9, 0.6),
        emissive: LinearRgba::rgb(3.4, 2.9, 1.6),
        ..default()
    });
    for center in central_park_centers() {
        if !crate::world_gen::prop_is_clear(center, Vec2::splat(12.0)) {
            continue;
        }
        commands.spawn((
            Mesh3d(pond_mesh.clone()),
            MeshMaterial3d(pond_material.clone()),
            Transform::from_xyz(center.x + 7.5, 0.16, center.y + 7.5),
        ));
        commands.spawn((
            Mesh3d(fountain_base.clone()),
            MeshMaterial3d(bench_material.clone()),
            Transform::from_xyz(center.x + 7.5, 0.34, center.y + 7.5),
        ));
        commands.spawn((
            Mesh3d(fountain_pillar.clone()),
            MeshMaterial3d(bench_material.clone()),
            Transform::from_xyz(center.x + 7.5, 1.05, center.y + 7.5),
        ));
        for (dx, dz) in [
            (-9.5_f32, -9.5),
            (9.5, -9.5),
            (-9.5, 9.5),
            (9.5, 9.5),
            (0.0, -11.5),
            (0.0, 11.5),
            (-11.5, 0.0),
            (11.5, 0.0),
        ] {
            if !crate::world_gen::prop_is_clear(
                Vec2::new(center.x + dx, center.y + dz),
                Vec2::splat(1.8),
            ) {
                continue;
            }
            commands.spawn((
                Mesh3d(dense_trunk.clone()),
                MeshMaterial3d(park_bark.clone()),
                Transform::from_xyz(center.x + dx, 1.1, center.y + dz),
            ));
            commands.spawn((
                Mesh3d(dense_canopy.clone()),
                MeshMaterial3d(canopy_material.clone()),
                Transform::from_xyz(center.x + dx, 3.0, center.y + dz),
            ));
        }
        for (dx, dz) in [(-3.2_f32, -3.2), (3.2, -3.2), (-3.2, 3.2), (3.2, 3.2)] {
            if !crate::world_gen::prop_is_clear(
                Vec2::new(center.x + dx, center.y + dz),
                Vec2::splat(0.25),
            ) {
                continue;
            }
            commands.spawn((
                Mesh3d(lamp_pole.clone()),
                MeshMaterial3d(park_bark.clone()),
                Transform::from_xyz(center.x + dx, 1.4, center.y + dz),
            ));
            commands.spawn((
                Mesh3d(lamp_head.clone()),
                MeshMaterial3d(lamp_glow.clone()),
                Transform::from_xyz(center.x + dx, 2.9, center.y + dz),
            ));
        }
    }
    for (park_index, center) in central_park_centers().into_iter().enumerate() {
        if !crate::world_gen::prop_is_clear(center, Vec2::splat(14.0)) {
            continue;
        }
        commands.spawn((
            Mesh3d(lawn_mesh.clone()),
            MeshMaterial3d(lawn_material.clone()),
            Transform::from_xyz(center.x, 0.12, center.y),
        ));
        commands.spawn((
            Mesh3d(path_x_mesh.clone()),
            MeshMaterial3d(path_material.clone()),
            Transform::from_xyz(center.x, 0.22, center.y - 1.52),
        ));
        commands.spawn((
            Mesh3d(path_x_mesh.clone()),
            MeshMaterial3d(path_material.clone()),
            Transform::from_xyz(center.x, 0.22, center.y + 1.52),
        ));
        commands.spawn((
            Mesh3d(path_z_mesh.clone()),
            MeshMaterial3d(path_material.clone()),
            Transform::from_xyz(center.x - 1.52, 0.22, center.y),
        ));
        commands.spawn((
            Mesh3d(path_z_mesh.clone()),
            MeshMaterial3d(path_material.clone()),
            Transform::from_xyz(center.x + 1.52, 0.22, center.y),
        ));
        for (offset, rotation) in [
            (Vec3::new(0.0, 0.24, -2.02), Quat::IDENTITY),
            (Vec3::new(0.0, 0.24, 2.02), Quat::IDENTITY),
            (
                Vec3::new(-2.02, 0.24, 0.0),
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ),
            (
                Vec3::new(2.02, 0.24, 0.0),
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ),
        ] {
            commands.spawn((
                Mesh3d(curb_mesh.clone()),
                MeshMaterial3d(curb_material.clone()),
                Transform::from_translation(Vec3::new(center.x, 0.0, center.y) + offset)
                    .with_rotation(rotation),
            ));
        }
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_xyz(center.x, 1.08, center.y),
        ));
        commands.spawn((
            Mesh3d(canopy_mesh.clone()),
            MeshMaterial3d(canopy_material.clone()),
            Transform::from_xyz(center.x, 2.45, center.y),
        ));
        for (side, yaw) in [
            (-1.0, std::f32::consts::FRAC_PI_2),
            (1.0, -std::f32::consts::FRAC_PI_2),
        ] {
            let bench_position = Vec3::new(center.x + side * PARK_BENCH_OFFSET, 0.34, center.y);
            let bench_rotation = Quat::from_rotation_y(yaw);
            commands.spawn((
                Mesh3d(bench_seat_mesh.clone()),
                MeshMaterial3d(bench_material.clone()),
                Transform::from_translation(bench_position).with_rotation(bench_rotation),
            ));
            commands.spawn((
                Mesh3d(bench_back_mesh.clone()),
                MeshMaterial3d(bench_material.clone()),
                Transform::from_translation(bench_position + Vec3::new(0.0, 0.44, 0.0))
                    .with_rotation(bench_rotation),
            ));
        }
        for (flower_index, (x, z)) in [(-1.10, -1.10), (-1.10, 1.10), (1.10, -1.10), (1.10, 1.10)]
            .into_iter()
            .enumerate()
        {
            let color = (park_index + flower_index) % flower_materials.len();
            commands.spawn((
                Mesh3d(flower_mesh.clone()),
                MeshMaterial3d(flower_materials[color].clone()),
                Transform::from_xyz(center.x + x, 0.36, center.y + z)
                    .with_scale(Vec3::new(1.0, 0.55, 1.0)),
            ));
        }
    }
}

fn spawn_north_coast(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    fx: &mut CityGlowFx,
) {
    let (sand_texture, water_texture) = crate::procedural::add_coast_textures(images);
    let beach_width = NORTH_WATER_START - NORTH_BEACH_START;
    // Песок, прибой и океан — на всю ширину карты с запасом до горизонта,
    // чтобы слева и справа не было обрезанных краёв и пустоты.
    let surface_span = crate::world_gen::SURFACE_SPAN_X;
    let beach_mesh = meshes.add(Cuboid::new(surface_span, 0.08, beach_width));
    let wet_sand_mesh = meshes.add(Cuboid::new(surface_span, 0.035, 2.4));
    let foam_mesh = meshes.add(Cuboid::new(surface_span, 0.05, 1.2));
    let water_mesh = meshes.add(Cuboid::new(
        surface_span,
        0.08,
        crate::world_gen::OCEAN_VISUAL_DEPTH,
    ));
    let beach_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.92, 0.82),
        base_color_texture: Some(sand_texture),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(64.0, 16.0)),
        perceptual_roughness: 0.96,
        ..default()
    });
    let wet_sand_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.45, 0.34),
        perceptual_roughness: 0.82,
        ..default()
    });
    let foam_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.97, 1.0, 0.6),
        emissive: LinearRgba::rgb(0.35, 0.45, 0.5),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.5,
        ..default()
    });
    let water_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.9, 1.0),
        base_color_texture: Some(water_texture),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(48.0, 14.0)),
        metallic: 0.45,
        perceptual_roughness: 0.10,
        emissive: LinearRgba::rgb(0.05, 0.12, 0.18),
        ..default()
    });
    commands.spawn((
        Mesh3d(beach_mesh),
        MeshMaterial3d(beach_material),
        Transform::from_xyz(0.0, 0.025, (NORTH_BEACH_START + NORTH_WATER_START) * 0.5),
    ));
    fx.water = Some(water_material.clone());
    fx.foam = Some(foam_material.clone());
    commands.spawn((
        Mesh3d(wet_sand_mesh),
        MeshMaterial3d(wet_sand_material),
        Transform::from_xyz(0.0, 0.058, NORTH_WATER_START - 1.2),
    ));
    commands.spawn((
        Mesh3d(foam_mesh),
        MeshMaterial3d(foam_material),
        Transform::from_xyz(0.0, 0.075, NORTH_WATER_START + 0.4),
    ));
    commands.spawn((
        Mesh3d(water_mesh),
        MeshMaterial3d(water_material),
        Transform::from_xyz(
            0.0,
            0.04,
            NORTH_WATER_START + crate::world_gen::OCEAN_VISUAL_DEPTH * 0.5,
        ),
    ));

    // Удвоенный пляж наполнен жизнью: шезлонги с зонтами, вышки
    // спасателей и деревянный пирс, уходящий в воду.
    let lounger = meshes.add(Cuboid::new(1.9, 0.28, 0.8));
    let umbrella_pole = meshes.add(Cuboid::new(0.12, 2.2, 0.12));
    let umbrella_top = meshes.add(Cuboid::new(2.6, 0.14, 2.6));
    let tower_leg = meshes.add(Cuboid::new(0.18, 3.0, 0.18));
    let cabin = meshes.add(Cuboid::new(2.4, 1.6, 2.0));
    let plank = meshes.add(Cuboid::new(2.2, 0.16, 3.2));
    let hot = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.32, 0.34),
        perceptual_roughness: 0.7,
        ..default()
    });
    let cool = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.55, 0.86),
        perceptual_roughness: 0.7,
        ..default()
    });
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.38, 0.22),
        perceptual_roughness: 0.9,
        ..default()
    });
    for (index, z) in [455.0_f32, 480.0, 505.0, 530.0].into_iter().enumerate() {
        let x = -150.0 + index as f32 * 95.0;
        commands.spawn((
            Mesh3d(lounger.clone()),
            MeshMaterial3d(hot.clone()),
            Transform::from_xyz(x, 0.16, z),
        ));
        commands.spawn((
            Mesh3d(umbrella_pole.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x + 2.6, 1.15, z),
            crate::StaticProp {
                body: crate::physics::Body::new(Vec2::new(x + 2.6, z), 0.55, 0.55, 0.0),
                kind: crate::PropKind::Umbrella,
            },
        ));
        commands.spawn((
            Mesh3d(umbrella_top.clone()),
            MeshMaterial3d(cool.clone()),
            Transform::from_xyz(x + 2.6, 2.3, z),
        ));
    }
    for x in [-210.0_f32, 210.0] {
        for (dx, dz) in [(-0.9_f32, -0.8), (0.9, -0.8), (-0.9, 0.8), (0.9, 0.8)] {
            commands.spawn((
                Mesh3d(tower_leg.clone()),
                MeshMaterial3d(wood.clone()),
                Transform::from_xyz(x + dx, 1.5, 470.0 + dz),
            ));
        }
        commands.spawn((
            Mesh3d(cabin.clone()),
            MeshMaterial3d(hot.clone()),
            Transform::from_xyz(x, 3.7, 470.0),
            crate::StaticProp {
                body: crate::physics::Body::new(Vec2::new(x, 470.0), 1.3, 1.1, 0.0),
                kind: crate::PropKind::LifeguardTower,
            },
        ));
    }
    for step in 0..9 {
        commands.spawn((
            Mesh3d(plank.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(120.0, 0.2, NORTH_WATER_START - 4.0 + step as f32 * 3.1),
        ));
    }

    let nature = crate::models::NatureMeshes::new(meshes);
    let trunk_mesh = meshes.add(ConicalFrustum {
        radius_top: 0.13,
        radius_bottom: 0.24,
        height: 3.4,
    });
    let frond_mesh = nature.frond.clone();
    let coconut_mesh = nature.coconut.clone();
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.27, 0.14),
        perceptual_roughness: 0.92,
        ..default()
    });
    let frond_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.44, 0.18),
            perceptual_roughness: 0.86,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.52, 0.22),
            perceptual_roughness: 0.86,
            ..default()
        }),
    ];
    let coconut_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.24, 0.11),
        perceptual_roughness: 0.9,
        ..default()
    });
    for (index, (x, z)) in [
        (-134.0, 202.0),
        (-86.0, 230.0),
        (-38.0, 202.0),
        (10.0, 230.0),
        (58.0, 182.0),
        (106.0, 250.0),
        (154.0, 202.0),
        (-154.0, 250.0),
    ]
    .into_iter()
    .enumerate()
    {
        if !crate::world_gen::prop_is_clear(Vec2::new(x, z), Vec2::splat(1.2)) {
            continue;
        }
        let lean = (index as f32 * 1.7).sin() * 0.12;
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_xyz(x, 1.78, z).with_rotation(Quat::from_rotation_z(lean)),
            crate::StaticProp {
                body: crate::physics::Body::new(Vec2::new(x, z), 0.45, 0.45, 0.0),
                kind: crate::PropKind::Palm,
            },
        ));
        for frond in 0..6 {
            let angle = frond as f32 * std::f32::consts::TAU / 6.0 + index as f32 * 0.35;
            let base = Quat::from_rotation_y(angle) * Quat::from_rotation_z(-0.38);
            commands.spawn((
                Mesh3d(frond_mesh.clone()),
                MeshMaterial3d(frond_materials[(index + frond) % 2].clone()),
                Transform::from_xyz(x + angle.cos() * 1.05, 3.27, z + angle.sin() * 1.05)
                    .with_rotation(base),
                Sway {
                    phase: index as f32 * 0.7 + frond as f32 * 0.4,
                    base,
                },
            ));
        }
        for coconut in 0..3 {
            let angle = coconut as f32 * 2.1 + index as f32;
            commands.spawn((
                Mesh3d(coconut_mesh.clone()),
                MeshMaterial3d(coconut_material.clone()),
                Transform::from_xyz(x + angle.cos() * 0.3, 3.18, z + angle.sin() * 0.3),
            ));
        }
    }

    let rock_mesh = meshes.add(Sphere::new(1.0));
    let rock_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.38, 0.42),
            perceptual_roughness: 0.95,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.44, 0.40),
            perceptual_roughness: 0.95,
            ..default()
        }),
    ];
    for (index, (x, z, scale)) in [
        (-112.0, 182.0, 1.6),
        (-46.0, 252.0, 2.3),
        (26.0, 180.0, 1.2),
        (86.0, 258.0, 2.0),
        (138.0, 224.0, 1.5),
        (-142.0, 214.0, 1.1),
    ]
    .into_iter()
    .enumerate()
    {
        if !crate::world_gen::prop_is_clear(Vec2::new(x, z), Vec2::splat(scale)) {
            continue;
        }
        commands.spawn((
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(rock_materials[index % 2].clone()),
            Transform::from_xyz(x, 0.28, z).with_scale(Vec3::new(
                scale * 1.25,
                scale * 0.62,
                scale,
            )),
            crate::StaticProp {
                body: crate::physics::Body::new(Vec2::new(x, z), scale * 1.15, scale * 0.95, 0.0),
                kind: crate::PropKind::Rock,
            },
        ));
    }
}

pub(super) fn spawn_city_neon(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    glow: Option<ResMut<CityGlowFx>>,
) {
    let roof_strip = meshes.add(Cuboid::new(1.0, 0.22, 0.22));
    let sign_strip = meshes.add(Cuboid::new(8.0, 1.0, 0.18));
    let colors = [
        (
            Color::srgb(0.05, 0.72, 0.95),
            LinearRgba::rgb(0.0, 2.4, 4.2),
        ),
        (
            Color::srgb(0.92, 0.16, 0.55),
            LinearRgba::rgb(4.0, 0.15, 1.7),
        ),
        (Color::srgb(1.0, 0.62, 0.13), LinearRgba::rgb(4.0, 1.7, 0.1)),
    ];
    let neon_base: Vec<LinearRgba> = colors.iter().map(|(_, emissive)| *emissive).collect();
    let neon_materials: Vec<_> = colors
        .into_iter()
        .map(|(base_color, emissive)| {
            materials.add(StandardMaterial {
                base_color,
                emissive,
                metallic: 0.2,
                perceptual_roughness: 0.4,
                ..default()
            })
        })
        .collect();
    for detail in city_neon_details() {
        let mesh = if detail.sign {
            &sign_strip
        } else {
            &roof_strip
        };
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(neon_materials[detail.color].clone()),
            Transform::from_translation(detail.position)
                .with_rotation(detail.rotation)
                .with_scale(Vec3::new(
                    if detail.sign { 1.0 } else { detail.length },
                    1.0,
                    1.0,
                )),
        ));
    }
    let mut fx = glow
        .map(|mut existing| std::mem::take(&mut *existing))
        .unwrap_or_default();
    fx.neon.extend(
        neon_base
            .into_iter()
            .zip(neon_materials.iter().cloned())
            .map(|(base, handle)| (handle, base)),
    );
    spawn_central_park(&mut commands, &mut meshes, &mut materials);
    spawn_north_coast(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        &mut fx,
    );
    commands.insert_resource(fx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{Body, bodies_overlap};
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn city_glow_animation_updates_emissives_without_new_materials() {
        let mut world = World::new();
        world.init_resource::<Assets<StandardMaterial>>();
        let mut real = bevy::time::Time::<bevy::time::Real>::default();
        real.advance_by(std::time::Duration::from_millis(1_000));
        world.insert_resource(real);
        let mut fx = CityGlowFx::default();
        let neon = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                emissive: LinearRgba::rgb(1.0, 2.0, 3.0),
                ..default()
            });
        fx.neon.push((neon.clone(), LinearRgba::rgb(1.0, 2.0, 3.0)));
        fx.water = Some(
            world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial::default()),
        );
        world.insert_resource(fx);

        for _ in 0..3 {
            world
                .run_system_once(animate_city_glow)
                .expect("дыхание города работает");
        }

        let materials = world.resource::<Assets<StandardMaterial>>();
        assert_eq!(materials.len(), 2, "анимация не создаёт материалов");
        let breathe = materials.get(&neon).expect("неон жив").emissive;
        assert_ne!(
            breathe,
            LinearRgba::rgb(1.0, 2.0, 3.0),
            "эмиссия неона должна пульсировать"
        );
        assert!(
            breathe.green < 2.0 && breathe.green > 1.0,
            "пульсация мягкая: {breathe:?}"
        );
    }

    #[test]
    fn frond_sway_stays_gentle_and_bounded() {
        let mut world = World::new();
        let mut frame = bevy::time::Time::<()>::default();
        frame.advance_by(std::time::Duration::from_millis(500));
        world.insert_resource(frame);
        let base = Quat::from_rotation_y(1.2) * Quat::from_rotation_z(-0.38);
        let frond = world
            .spawn((
                Transform::from_xyz(1.0, 3.2, 2.0).with_rotation(base),
                Sway { phase: 0.9, base },
            ))
            .id();

        world
            .run_system_once(sway_foliage)
            .expect("покачивание листвы работает");

        let rotation = world.get::<Transform>(frond).unwrap().rotation;
        assert!(rotation.is_finite(), "поворот конечен");
        let drift = rotation.angle_between(base);
        assert!(drift > 1.0e-3, "лист качается, а не стоит");
        assert!(drift < 0.25, "качание мягкое: {drift}");
    }

    #[test]
    fn every_building_gets_signs_and_only_downtown_gets_roof_strips() {
        let details = city_neon_details();
        let lots = crate::district_layout::city_lots();
        let buildings = lots
            .iter()
            .filter(|lot| matches!(lot.kind, crate::district_layout::LotKind::Building { .. }))
            .count();
        let downtown_buildings = lots
            .iter()
            .filter(|lot| {
                matches!(lot.kind, crate::district_layout::LotKind::Building { .. })
                    && lot.district == crate::district_layout::District::Downtown
            })
            .count();
        assert_eq!(
            details.iter().filter(|detail| detail.sign).count(),
            buildings * 2
        );
        assert_eq!(
            details.iter().filter(|detail| !detail.sign).count(),
            downtown_buildings * 4
        );
        assert!(details.iter().all(|detail| detail.color < 3));
        assert!(details.iter().all(|detail| detail.position.is_finite()));
    }

    #[test]
    fn signs_are_above_street_level_and_roof_trims_follow_building_heights() {
        for detail in city_neon_details() {
            if detail.sign {
                assert_eq!(detail.position.y, 5.1);
            } else {
                assert!(detail.position.y > 17.0);
            }
        }
    }

    #[test]
    fn park_paths_and_lawns_fit_in_the_open_corners_of_the_crossroads() {
        let road_half_width = 5.5;
        let building_edge = 10.0;
        let half_tile = PARK_TILE_SIZE * 0.5;
        let centers = central_park_centers();

        assert_eq!(centers.len(), 8);
        const _: () = assert!(PARK_PATH_WIDTH > 0.0 && PARK_PATH_WIDTH < PARK_TILE_SIZE);
        for center in centers.into_iter().take(4) {
            assert!(center.x.abs() - half_tile > road_half_width);
            assert!(center.y.abs() - half_tile > road_half_width);
            assert!(center.x.abs() + half_tile < building_edge);
            assert!(center.y.abs() + half_tile < building_edge);
            assert!(1.52 + PARK_PATH_WIDTH * 0.5 < half_tile);
            assert!((PARK_TILE_SIZE - 0.72) * 0.5 < half_tile);
            assert!(2.02 + 0.08 <= half_tile + 1.0e-5);
        }
    }

    #[test]
    fn park_trees_and_benches_block_walkers_while_cross_paths_stay_clear() {
        let centers = central_park_centers();
        let obstacles = central_park_collision_bodies();
        assert_eq!(obstacles.len(), 24);

        for (park_index, center) in centers.into_iter().enumerate() {
            let walker = |position: Vec2| Body::new(position, 0.45, 0.45, 0.0);
            assert!(bodies_overlap(&walker(center), &obstacles[park_index]));

            for side in [-1.0, 1.0] {
                let side_index = if side > 0.0 { 1 } else { 0 };
                let bench_index = centers.len() + park_index * 2 + side_index;
                let bench_position = center + Vec2::new(side * PARK_BENCH_OFFSET, 0.0);
                assert!(bodies_overlap(
                    &walker(bench_position),
                    &obstacles[bench_index]
                ));
            }

            for offset in [-1.52, 1.52] {
                assert!(
                    !obstacles
                        .iter()
                        .any(|body| bodies_overlap(&walker(center + Vec2::new(offset, 0.0)), body))
                );
                assert!(
                    !obstacles
                        .iter()
                        .any(|body| bodies_overlap(&walker(center + Vec2::new(0.0, offset)), body))
                );
            }
        }
    }

    #[test]
    fn north_shore_has_a_compact_beach_and_non_traversable_reduced_water() {
        let building_edge = 360.0 + BUILDING_HALF;
        let sidewalk_outer_edge = 391.2;
        assert!(building_edge < NORTH_BEACH_START);
        assert!(sidewalk_outer_edge < NORTH_BEACH_START);
        assert!((NORTH_WATER_START - NORTH_BEACH_START - 680.0 / 3.0).abs() < 1.0e-3);
        assert_eq!(crate::NORTH_WATER_DEPTH, 120.0);
        const _: () = assert!(NORTH_WATER_START < crate::NORTH_WATER_FAR_EDGE);
        const _: () =
            assert!(NORTH_WATER_START + crate::NORTH_WATER_DEPTH >= crate::NORTH_WATER_FAR_EDGE);

        let beach_step = (NORTH_BEACH_START + NORTH_WATER_START) * 0.5;
        let water_step = (NORTH_WATER_START + crate::NORTH_WATER_FAR_EDGE) * 0.5;
        assert!(!crate::collides(Vec2::new(0.0, beach_step), 0.45, &[]));
        assert!(crate::collides(Vec2::new(0.0, water_step), 0.45, &[]));
        assert!(crate::collides(
            Vec2::new(0.0, crate::NORTH_WATER_START),
            0.45,
            &[],
        ));
        assert!(crate::collides(
            Vec2::new(crate::WORLD_EDGE, water_step),
            0.45,
            &[],
        ));
    }
}

#[cfg(test)]
mod district_neon_tests {
    use super::*;
    #[test]
    fn roof_strips_match_downtown_buildings_and_signs_cover_everything() {
        let details = city_neon_details();
        for lot in crate::district_layout::city_lots() {
            if let crate::district_layout::LotKind::Building { half_x, half_z } = lot.kind {
                let roof: Vec<_> = details
                    .iter()
                    .filter(|detail| {
                        !detail.sign
                            && (detail.position.x - lot.center_x).abs() <= half_x + 0.01
                            && (detail.position.z - lot.center_z).abs() <= half_z + 0.01
                    })
                    .collect();
                let signs = details
                    .iter()
                    .filter(|detail| {
                        detail.sign
                            && (detail.position.x - lot.center_x).abs() <= half_x + 0.5
                            && (detail.position.z - lot.center_z).abs() <= half_z + 0.5
                    })
                    .count();
                assert_eq!(signs, 2);
                if lot.district == crate::district_layout::District::Downtown {
                    assert_eq!(roof.len(), 4);
                } else {
                    assert_eq!(roof.len(), 0);
                }
            }
        }
        assert!(
            !details
                .iter()
                .any(|detail| (detail.position.x - 24.0).abs() < 14.0
                    && (detail.position.z - 24.0).abs() < 14.0)
        );
    }
}
