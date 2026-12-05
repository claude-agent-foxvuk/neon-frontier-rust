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

/// Детали кузова: все части скруглены сферами и капсулами.
pub struct CarMeshes {
    pub lower: Handle<Mesh>,
    pub hood: Handle<Mesh>,
    pub cabin: Handle<Mesh>,
    pub roof: Handle<Mesh>,
    pub tire: Handle<Mesh>,
    pub rim: Handle<Mesh>,
    pub bumper: Handle<Mesh>,
    pub lamp: Handle<Mesh>,
    pub bar: Handle<Mesh>,
    pub post: Handle<Mesh>,
}

impl CarMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            lower: meshes.add(Sphere::new(1.0)),
            hood: meshes.add(Sphere::new(1.0)),
            cabin: meshes.add(Sphere::new(1.0)),
            roof: meshes.add(Sphere::new(1.0)),
            tire: meshes.add(Torus::new(0.17, 0.34)),
            rim: meshes.add(Cylinder::new(0.175, 0.16)),
            bumper: meshes.add(Capsule3d::new(0.10, 0.68)),
            lamp: meshes.add(Sphere::new(0.12)),
            bar: meshes.add(Capsule3d::new(0.075, 0.32)),
            post: meshes.add(Capsule3d::new(0.055, 0.10)),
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

/// Машина целиком: кузов из скруглённых сфер, стеклянная кабина, колёса
/// с дисками и шинами, бамперы-капсулы и фары-сферы.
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
) {
    parent.spawn((
        Mesh3d(meshes.lower.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, -0.02, 0.0).with_scale(Vec3::new(0.97, 0.34, 2.08)),
        crate::CarShell,
    ));
    parent.spawn((
        Mesh3d(meshes.hood.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(0.90, 0.26, 1.72)),
    ));
    parent.spawn((
        Mesh3d(meshes.cabin.clone()),
        MeshMaterial3d(glass),
        Transform::from_xyz(0.0, 0.62, -0.10).with_scale(Vec3::new(0.76, 0.42, 1.02)),
    ));
    parent.spawn((
        Mesh3d(meshes.roof.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, 0.86, -0.10).with_scale(Vec3::new(0.80, 0.36, 1.06)),
    ));
    for side in [-1.0_f32, 1.0] {
        for front in [-1.28_f32, 1.32] {
            let mut entity = parent.spawn((
                Mesh3d(meshes.tire.clone()),
                MeshMaterial3d(tire.clone()),
                Transform::from_xyz(side * 0.98, -0.14, front)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                Visibility::default(),
            ));
            if spin_wheels {
                entity.insert(crate::WheelSpin { front: front < 0.0 });
            }
            entity.with_children(|wheel| {
                wheel.spawn((
                    Mesh3d(meshes.rim.clone()),
                    MeshMaterial3d(rim.clone()),
                    Transform::default(),
                ));
            });
        }
        parent.spawn((
            Mesh3d(meshes.bumper.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(side * 0.58, -0.10, -2.02)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        parent.spawn((
            Mesh3d(meshes.bumper.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(side * 0.58, -0.10, 2.02)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        parent.spawn((
            Mesh3d(meshes.lamp.clone()),
            MeshMaterial3d(headlight.clone()),
            Transform::from_xyz(side * 0.60, 0.16, -1.98).with_scale(Vec3::new(1.25, 0.75, 0.55)),
        ));
        parent.spawn((
            Mesh3d(meshes.lamp.clone()),
            MeshMaterial3d(taillight.clone()),
            Transform::from_xyz(side * 0.60, 0.16, 1.98).with_scale(Vec3::new(1.25, 0.75, 0.55)),
        ));
    }
}

/// Полицейские детали: световая планка, отбойник, прожекторы, боковые полосы.
pub fn spawn_police_extras(
    parent: &mut ChildSpawnerCommands,
    meshes: &CarMeshes,
    chrome: Handle<StandardMaterial>,
    white: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    blue: Handle<StandardMaterial>,
    spotlight: Handle<StandardMaterial>,
) {
    parent.spawn((
        Mesh3d(meshes.bar.clone()),
        MeshMaterial3d(chrome.clone()),
        Transform::from_xyz(0.0, 1.18, -0.10),
    ));
    parent.spawn((
        Mesh3d(meshes.post.clone()),
        MeshMaterial3d(red.clone()),
        Transform::from_xyz(-0.30, 1.26, -0.10),
    ));
    parent.spawn((
        Mesh3d(meshes.post.clone()),
        MeshMaterial3d(blue.clone()),
        Transform::from_xyz(0.30, 1.26, -0.10),
    ));
    for side in [-1.0_f32, 1.0] {
        parent.spawn((
            Mesh3d(meshes.post.clone()),
            MeshMaterial3d(chrome.clone()),
            Transform::from_xyz(side * 0.62, 0.18, -2.14),
        ));
        parent.spawn((
            Mesh3d(meshes.bar.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_xyz(side * 0.99, 0.30, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        parent.spawn((
            Mesh3d(meshes.post.clone()),
            MeshMaterial3d(spotlight.clone()),
            Transform::from_xyz(side * 0.82, 0.78, -0.92),
        ));
    }
}
