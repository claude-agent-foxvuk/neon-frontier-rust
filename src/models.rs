//! Сборка моделей из гладких примитивов (капсулы, сферы, торы, конусы):
//! люди, машины, деревья и фонари вместо «коробок и кругов».

use bevy::prelude::*;

pub struct HumanMeshes {
    pub head: Handle<Mesh>,
    pub hair: Handle<Mesh>,
    pub torso: Handle<Mesh>,
    pub arm: Handle<Mesh>,
    pub leg: Handle<Mesh>,
}

impl HumanMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            head: meshes.add(Sphere::new(0.17)),
            hair: meshes.add(Sphere::new(0.175)),
            torso: meshes.add(Capsule3d::new(0.21, 0.17)),
            arm: meshes.add(Capsule3d::new(0.075, 0.18)),
            leg: meshes.add(Capsule3d::new(0.095, 0.24)),
        }
    }
}

/// Детали кузова автомобиля: узнаваемый силуэт — низкая база, линия дверей,
/// капот и багажник, узкий остеклённый «гринхаус», арки над колёсами.
pub struct CarMeshes {
    pub lower: Handle<Mesh>,
    pub belt: Handle<Mesh>,
    pub hood: Handle<Mesh>,
    pub trunk: Handle<Mesh>,
    pub cabin: Handle<Mesh>,
    pub roof: Handle<Mesh>,
    pub fender: Handle<Mesh>,
    pub tire: Handle<Mesh>,
    pub rim: Handle<Mesh>,
    pub hubcap: Handle<Mesh>,
    pub bumper: Handle<Mesh>,
    pub grille: Handle<Mesh>,
    pub lamp_slim: Handle<Mesh>,
    pub mirror: Handle<Mesh>,
    pub bar: Handle<Mesh>,
    pub post: Handle<Mesh>,
    pub panel: Handle<Mesh>,
}

impl CarMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            lower: meshes.add(Sphere::new(1.0)),
            belt: meshes.add(Sphere::new(1.0)),
            hood: meshes.add(Sphere::new(1.0)),
            trunk: meshes.add(Sphere::new(1.0)),
            cabin: meshes.add(Sphere::new(1.0)),
            roof: meshes.add(Sphere::new(1.0)),
            fender: meshes.add(Sphere::new(1.0)),
            tire: meshes.add(Torus::new(0.18, 0.35)),
            rim: meshes.add(Cylinder::new(0.185, 0.17)),
            hubcap: meshes.add(Cone::new(0.11, 0.07)),
            bumper: meshes.add(Capsule3d::new(0.11, 0.62)),
            grille: meshes.add(Capsule3d::new(0.055, 0.40)),
            lamp_slim: meshes.add(Capsule3d::new(0.055, 0.26)),
            mirror: meshes.add(Capsule3d::new(0.05, 0.09)),
            bar: meshes.add(Capsule3d::new(0.075, 0.32)),
            post: meshes.add(Capsule3d::new(0.055, 0.10)),
            panel: meshes.add(Sphere::new(1.0)),
        }
    }
}

pub struct NatureMeshes {
    pub trunk: Handle<Mesh>,
    pub canopy: Handle<Mesh>,
    pub canopy_small: Handle<Mesh>,
    pub frond: Handle<Mesh>,
    pub coconut: Handle<Mesh>,
    pub rock: Handle<Mesh>,
    pub pole: Handle<Mesh>,
    pub arm: Handle<Mesh>,
    pub lamp_head: Handle<Mesh>,
    pub bulb: Handle<Mesh>,
}

impl NatureMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            trunk: meshes.add(Cylinder::new(0.17, 1.0)),
            canopy: meshes.add(Sphere::new(1.05)),
            canopy_small: meshes.add(Sphere::new(0.78)),
            frond: meshes.add(Capsule3d::new(0.17, 0.95)),
            coconut: meshes.add(Sphere::new(0.16)),
            rock: meshes.add(Sphere::new(1.0)),
            pole: meshes.add(Cylinder::new(0.09, 1.0)),
            arm: meshes.add(Capsule3d::new(0.055, 0.42)),
            lamp_head: meshes.add(ConicalFrustum {
                radius_top: 0.10,
                radius_bottom: 0.27,
                height: 0.26,
            }),
            bulb: meshes.add(Sphere::new(0.13)),
        }
    }
}

/// Полный кузов машины в едином стиле: база, дверная линия, капот, багажник,
/// остеклённая кабина с крышей, арки над колёсами, диски, бамперы, фары и зеркала.
/// Кузов-сфера с маркером `CarShell` остаётся на корне вызывающего спавна —
/// именно она участвует в обмене раскраской при угоне.
pub fn spawn_car_body(
    parent: &mut ChildSpawnerCommands,
    meshes: &CarMeshes,
    body: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    tire: Handle<StandardMaterial>,
    rim: Handle<StandardMaterial>,
    headlight: Handle<StandardMaterial>,
    taillight: Handle<StandardMaterial>,
    spin_wheels: bool,
    front_sign: f32,
) {
    // front_sign = 1.0 — «нос» в -Z (как у машины игрока), -1.0 — зеркально
    // для трафика и полиции, чей нос смотрит в +Z.
    let z = |value: f32| value * front_sign;
    parent.spawn((
        Mesh3d(meshes.lower.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, -0.12, 0.0).with_scale(Vec3::new(0.98, 0.30, 2.15)),
        crate::CarShell,
    ));
    parent.spawn((
        Mesh3d(meshes.belt.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, 0.20, 0.0).with_scale(Vec3::new(1.02, 0.24, 1.92)),
    ));
    parent.spawn((
        Mesh3d(meshes.hood.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, 0.38, z(-1.12)).with_scale(Vec3::new(0.88, 0.16, 1.05)),
    ));
    parent.spawn((
        Mesh3d(meshes.trunk.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, 0.40, z(1.28)).with_scale(Vec3::new(0.88, 0.16, 0.95)),
    ));
    parent.spawn((
        Mesh3d(meshes.cabin.clone()),
        MeshMaterial3d(glass),
        Transform::from_xyz(0.0, 0.62, z(0.02)).with_scale(Vec3::new(0.76, 0.36, 1.12)),
    ));
    parent.spawn((
        Mesh3d(meshes.roof.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, 0.88, z(0.06)).with_scale(Vec3::new(0.72, 0.30, 1.08)),
    ));
    parent.spawn((
        Mesh3d(meshes.grille.clone()),
        MeshMaterial3d(trim.clone()),
        Transform::from_xyz(0.0, 0.10, z(-2.06))
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    ));
    for side in [-1.0_f32, 1.0] {
        // Арки над колёсами.
        parent.spawn((
            Mesh3d(meshes.fender.clone()),
            MeshMaterial3d(body.clone()),
            Transform::from_xyz(side * 0.94, 0.12, z(-1.32))
                .with_scale(Vec3::new(0.30, 0.52, 1.24)),
        ));
        parent.spawn((
            Mesh3d(meshes.fender.clone()),
            MeshMaterial3d(body.clone()),
            Transform::from_xyz(side * 0.94, 0.12, z(1.38)).with_scale(Vec3::new(0.30, 0.52, 1.24)),
        ));
        // Колёса: шина-тор, диск и колпак.
        for front in [-1.32_f32, 1.38] {
            let mut wheel = parent.spawn((
                Mesh3d(meshes.tire.clone()),
                MeshMaterial3d(tire.clone()),
                Transform::from_xyz(side * 1.00, -0.16, z(front))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                Visibility::default(),
            ));
            if spin_wheels {
                wheel.insert(crate::WheelSpin { front: front < 0.0 });
            }
            wheel.with_children(|wheel_parts| {
                wheel_parts.spawn((
                    Mesh3d(meshes.rim.clone()),
                    MeshMaterial3d(rim.clone()),
                    Transform::default(),
                ));
                wheel_parts.spawn((
                    Mesh3d(meshes.hubcap.clone()),
                    MeshMaterial3d(rim.clone()),
                    Transform::from_xyz(0.0, side * 0.10, 0.0)
                        .with_rotation(Quat::from_rotation_x(-side * std::f32::consts::FRAC_PI_2)),
                ));
            });
        }
        // Фары и стоп-сигналы — тонкие световые полосы.
        parent.spawn((
            Mesh3d(meshes.lamp_slim.clone()),
            MeshMaterial3d(headlight.clone()),
            Transform::from_xyz(side * 0.58, 0.30, z(-2.02))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        parent.spawn((
            Mesh3d(meshes.lamp_slim.clone()),
            MeshMaterial3d(taillight.clone()),
            Transform::from_xyz(side * 0.58, 0.34, z(2.08))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        // Зеркала и бамперы.
        parent.spawn((
            Mesh3d(meshes.mirror.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(side * 1.06, 0.62, z(-0.74)),
        ));
        parent.spawn((
            Mesh3d(meshes.bumper.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(side * 0.62, -0.06, z(-2.10))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        parent.spawn((
            Mesh3d(meshes.bumper.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(side * 0.62, -0.06, z(2.12))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
    }
}

/// Полицейская ливрея и оборудование: белые двери, боковые полосы,
/// световая планка на хромированном основании, отбойник и прожекторы.
/// Красные/синие лампы самой планки добавляет вызывающий код — у них
/// маркеры сирены.
pub fn spawn_police_extras(
    parent: &mut ChildSpawnerCommands,
    meshes: &CarMeshes,
    chrome: Handle<StandardMaterial>,
    white: Handle<StandardMaterial>,
    stripe: Handle<StandardMaterial>,
    spotlight: Handle<StandardMaterial>,
    front_sign: f32,
) {
    let z = |value: f32| value * front_sign;
    for side in [-1.0_f32, 1.0] {
        // Белые двери — узнаваемая полицейская раскраска.
        parent.spawn((
            Mesh3d(meshes.panel.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_xyz(side * 1.00, 0.24, z(0.30)).with_scale(Vec3::new(0.12, 0.32, 1.30)),
        ));
        // Контрастная полоса вдоль борта.
        parent.spawn((
            Mesh3d(meshes.bar.clone()),
            MeshMaterial3d(stripe.clone()),
            Transform::from_xyz(side * 1.04, 0.48, z(0.10))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(3.6, 1.0, 1.0)),
        ));
        // Прожектор у стойки.
        parent.spawn((
            Mesh3d(meshes.post.clone()),
            MeshMaterial3d(spotlight.clone()),
            Transform::from_xyz(side * 0.86, 0.72, z(-0.86)),
        ));
        // Отбойник спереди: две стойки и две перекладины.
        parent.spawn((
            Mesh3d(meshes.post.clone()),
            MeshMaterial3d(chrome.clone()),
            Transform::from_xyz(side * 0.58, 0.16, z(-2.24)).with_scale(Vec3::new(1.0, 2.2, 1.0)),
        ));
    }
    for height in [-0.02_f32, 0.34] {
        parent.spawn((
            Mesh3d(meshes.bar.clone()),
            MeshMaterial3d(chrome.clone()),
            Transform::from_xyz(0.0, height, z(-2.28))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(1.9, 1.0, 1.0)),
        ));
    }
    // Хромированное основание световой планки.
    parent.spawn((
        Mesh3d(meshes.bar.clone()),
        MeshMaterial3d(chrome.clone()),
        Transform::from_xyz(0.0, 1.10, z(-0.05))
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(2.6, 1.0, 1.0)),
    ));
}
