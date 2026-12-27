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

/// Стиль кузова: седан, маслкар, внедорожник или спортивное купе —
/// разные пропорции одного блочного конструктора.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CarStyle {
    Sedan,
    Muscle,
    Suv,
    Sport,
}

impl CarStyle {
    /// Разная высота посадки и длина капота — силуэты различаются сразу.
    fn ride(self) -> f32 {
        match self {
            CarStyle::Sedan => 0.0,
            CarStyle::Muscle => -0.06,
            CarStyle::Suv => 0.22,
            CarStyle::Sport => -0.14,
        }
    }

    fn hood_length(self) -> f32 {
        match self {
            CarStyle::Sedan => 1.55,
            CarStyle::Muscle => 1.95,
            CarStyle::Suv => 1.45,
            CarStyle::Sport => 1.75,
        }
    }

    fn cabin_height(self) -> f32 {
        match self {
            CarStyle::Sedan => 0.62,
            CarStyle::Muscle => 0.52,
            CarStyle::Suv => 0.86,
            CarStyle::Sport => 0.44,
        }
    }
}

/// Детали кузова с пропорциями компактного легкового автомобиля:
/// цельные бамперы, отдельные антикрыло и подсветка, широкие арки и
/// строгие прямоугольные фары.
pub struct CarMeshes {
    pub lower: Handle<Mesh>,
    pub hood: Handle<Mesh>,
    pub cabin: Handle<Mesh>,
    pub roof: Handle<Mesh>,
    pub windshield: Handle<Mesh>,
    pub fender: Handle<Mesh>,
    pub tire: Handle<Mesh>,
    pub rim: Handle<Mesh>,
    pub hubcap: Handle<Mesh>,
    pub bumper: Handle<Mesh>,
    pub wing: Handle<Mesh>,
    pub underbody: Handle<Mesh>,
    pub grille: Handle<Mesh>,
    pub trunk: Handle<Mesh>,
    pub headlight: Handle<Mesh>,
    pub taillight: Handle<Mesh>,
    pub mirror: Handle<Mesh>,
    pub bar: Handle<Mesh>,
    pub post: Handle<Mesh>,
    pub panel: Handle<Mesh>,
}

impl CarMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            lower: meshes.add(Cuboid::new(2.0, 0.55, 4.3)),
            hood: meshes.add(Cuboid::new(1.92, 0.34, 1.55)),
            trunk: meshes.add(Cuboid::new(1.92, 0.30, 1.30)),
            cabin: meshes.add(Cuboid::new(1.70, 0.62, 2.05)),
            roof: meshes.add(Cuboid::new(1.78, 0.18, 2.15)),
            windshield: meshes.add(Cuboid::new(1.55, 0.66, 0.12)),
            fender: meshes.add(Cuboid::new(0.30, 0.58, 1.62)),
            tire: meshes.add(Cylinder::new(0.36, 0.28)),
            rim: meshes.add(Cylinder::new(0.20, 0.30)),
            hubcap: meshes.add(Cuboid::new(0.24, 0.24, 0.06)),
            // Один бампер на весь кузов: ширина не выходит за кузов,
            // а не четыре overlapping-элемента по углам.
            bumper: meshes.add(Cuboid::new(1.96, 0.20, 0.18)),
            wing: meshes.add(Cuboid::new(1.72, 0.08, 0.30)),
            underbody: meshes.add(Cuboid::new(1.70, 0.035, 3.55)),
            grille: meshes.add(Cuboid::new(1.05, 0.24, 0.10)),
            headlight: meshes.add(Cuboid::new(0.46, 0.18, 0.10)),
            taillight: meshes.add(Cuboid::new(0.52, 0.16, 0.10)),
            mirror: meshes.add(Cuboid::new(0.12, 0.14, 0.24)),
            bar: meshes.add(Cuboid::new(1.0, 0.16, 0.30)),
            post: meshes.add(Cuboid::new(0.12, 0.44, 0.12)),
            panel: meshes.add(Cuboid::new(0.12, 0.44, 1.40)),
        }
    }
}

pub struct NatureMeshes {
    pub frond: Handle<Mesh>,
    pub coconut: Handle<Mesh>,
    pub pole: Handle<Mesh>,
    pub arm: Handle<Mesh>,
    pub lamp_head: Handle<Mesh>,
    pub bulb: Handle<Mesh>,
}

impl NatureMeshes {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            frond: meshes.add(Capsule3d::new(0.17, 0.95)),
            coconut: meshes.add(Sphere::new(0.16)),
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

/// Полный блочный кузов: база, капот, багажник, кабина со стёклами и крыша,
/// широкие арки над колёсами, диски, компактные бамперы, решётка и строгие
/// прямоугольные фары. Все поверхности разнесены по высоте с зазором —
/// без z-fighting. Кузов с маркером `CarShell` — первый ребёнок вызывающего
/// спавна: именно он участвует в обмене раскраской при угоне.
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
    style: CarStyle,
) {
    // front_sign = 1.0 — «нос» в -Z (машина игрока), -1.0 — зеркально для
    // трафика и полиции, чей нос смотрит в +Z.
    let z = |value: f32| value * front_sign;
    let ride = style.ride();
    let hood = style.hood_length();
    let cabin_h = style.cabin_height();
    let cabin_scale_y = cabin_h / 0.62;
    let roof_height = 0.18 * cabin_scale_y;
    // Крыша следует за верхом кабины: у SUV и спорткара она не
    // пересекается со стеклом и не висит над ним с зазором.
    let roof_y = ride + 0.72 + cabin_h * 0.5 + roof_height * 0.5 - 0.02;

    parent.spawn((
        Mesh3d(meshes.lower.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, ride - 0.05, 0.0),
        crate::CarShell,
    ));
    parent.spawn((
        Mesh3d(meshes.hood.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, ride + 0.38, z(-1.28)).with_scale(Vec3::new(
            1.0,
            1.0,
            hood / 1.55,
        )),
    ));
    parent.spawn((
        Mesh3d(meshes.trunk.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, ride + 0.37, z(1.50)),
    ));
    // Кабина лежит ровно на капоте и багажнике, крыша — чуть выше стекла.
    parent.spawn((
        Mesh3d(meshes.cabin.clone()),
        MeshMaterial3d(glass.clone()),
        Transform::from_xyz(0.0, ride + 0.72, z(0.10)).with_scale(Vec3::new(
            1.0,
            cabin_scale_y,
            1.0,
        )),
    ));
    parent.spawn((
        Mesh3d(meshes.roof.clone()),
        MeshMaterial3d(body.clone()),
        Transform::from_xyz(0.0, roof_y, z(0.10)).with_scale(Vec3::new(1.0, cabin_scale_y, 1.0)),
    ));
    parent.spawn((
        Mesh3d(meshes.windshield.clone()),
        MeshMaterial3d(glass.clone()),
        Transform::from_xyz(0.0, ride + 0.62 + (cabin_h - 0.62) * 0.35, z(-0.92))
            .with_rotation(Quat::from_rotation_x(z(0.55)))
            .with_scale(Vec3::new(1.0, cabin_scale_y, 1.0)),
    ));
    // Решётка утоплена за фарами, чтобы грани не совпадали.
    parent.spawn((
        Mesh3d(meshes.grille.clone()),
        MeshMaterial3d(trim.clone()),
        Transform::from_xyz(0.0, ride + 0.20, z(-2.04)),
    ));
    for side in [-1.0_f32, 1.0] {
        // Широкие квадратные арки над колёсами.
        for axle in [-1.32_f32, 1.38] {
            parent.spawn((
                Mesh3d(meshes.fender.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(side * 0.96, ride + 0.16, z(axle)),
            ));
            let mut wheel = parent.spawn((
                Mesh3d(meshes.tire.clone()),
                MeshMaterial3d(tire.clone()),
                Transform::from_xyz(side * 1.02, ride - 0.10, z(axle))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                Visibility::default(),
            ));
            if spin_wheels {
                wheel.insert(crate::WheelSpin {
                    front: axle < 0.0,
                    player: spin_wheels,
                    angle: 0.0,
                });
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
                    Transform::from_xyz(0.0, side * 0.16, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                ));
            });
        }
        // Строгие прямоугольные фары и стоп-сигналы — чуть впереди решётки.
        parent.spawn((
            Mesh3d(meshes.headlight.clone()),
            MeshMaterial3d(headlight.clone()),
            Transform::from_xyz(side * 0.66, ride + 0.32, z(-2.14)),
        ));
        parent.spawn((
            Mesh3d(meshes.taillight.clone()),
            MeshMaterial3d(taillight.clone()),
            Transform::from_xyz(side * 0.62, ride + 0.34, z(2.14)),
        ));
        parent.spawn((
            Mesh3d(meshes.mirror.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(side * 1.10, ride + 0.78, z(-0.55)),
        ));
    }
    // Два цельных бампера — спереди и сзади, без наложения угловых
    // копий и без увеличения ширины кузова.
    for axle in [-2.16_f32, 2.16] {
        parent.spawn((
            Mesh3d(meshes.bumper.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(0.0, ride + 0.02, z(axle)),
        ));
    }
    if style == CarStyle::Sport {
        // Антикрыло и неоновая подсветка днища — стартовая спортивная тачка.
        // Отдельные meshes не наследуют гигантскую ширину бампера.
        for side in [-0.72_f32, 0.72] {
            parent.spawn((
                Mesh3d(meshes.post.clone()),
                MeshMaterial3d(trim.clone()),
                Transform::from_xyz(side, ride + 0.72, z(2.05))
                    .with_scale(Vec3::new(1.0, 0.55, 1.0)),
            ));
        }
        parent.spawn((
            Mesh3d(meshes.wing.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(0.0, ride + 0.88, z(2.12)),
        ));
        parent.spawn((
            Mesh3d(meshes.underbody.clone()),
            MeshMaterial3d(headlight.clone()),
            Transform::from_xyz(0.0, ride - 0.12, 0.0),
        ));
    }
}

/// Полицейская ливрея и оборудование: белые двери, боковые полосы, массивный
/// кенгурятник, прожекторы и хромированное основание блочной люстры.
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
        // Белые двери — строгая чёрно-белая ливрея.
        parent.spawn((
            Mesh3d(meshes.panel.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_xyz(side * 1.02, 0.26, z(0.10)),
        ));
        parent.spawn((
            Mesh3d(meshes.bar.clone()),
            MeshMaterial3d(stripe.clone()),
            Transform::from_xyz(side * 1.06, 0.52, z(0.10)).with_scale(Vec3::new(1.4, 1.0, 1.0)),
        ));
        // Прожектор у стойки.
        parent.spawn((
            Mesh3d(meshes.post.clone()),
            MeshMaterial3d(spotlight.clone()),
            Transform::from_xyz(side * 0.92, 0.86, z(-0.70)).with_scale(Vec3::new(1.0, 0.6, 1.0)),
        ));
        // Массивный кенгурятник: две стойки.
        parent.spawn((
            Mesh3d(meshes.post.clone()),
            MeshMaterial3d(chrome.clone()),
            Transform::from_xyz(side * 0.62, 0.30, z(-2.34)).with_scale(Vec3::new(1.4, 1.7, 1.4)),
        ));
    }
    // Поперечины кенгурятника.
    for height in [0.10, 0.52] {
        parent.spawn((
            Mesh3d(meshes.grille.clone()),
            MeshMaterial3d(chrome.clone()),
            Transform::from_xyz(0.0, height, z(-2.38)).with_scale(Vec3::new(1.5, 1.2, 1.6)),
        ));
    }
    // Хромированное основание блочной люстры.
    parent.spawn((
        Mesh3d(meshes.bar.clone()),
        MeshMaterial3d(chrome.clone()),
        Transform::from_xyz(0.0, 1.28, z(-0.05)).with_scale(Vec3::new(1.65, 1.0, 1.0)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn mesh_width(handle: &Handle<Mesh>, meshes: &Assets<Mesh>) -> f32 {
        let mesh = meshes.get(handle).expect("car mesh exists");
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("car primitive has no float3 positions");
        };
        let min_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min);
        let max_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max);
        max_x - min_x
    }

    #[test]
    fn vehicle_details_fit_inside_the_body_width() {
        let mut meshes = Assets::<Mesh>::default();
        let car = CarMeshes::new(&mut meshes);
        let body_width = mesh_width(&car.lower, &meshes);
        for handle in [&car.bumper, &car.wing, &car.underbody] {
            assert!(
                mesh_width(handle, &meshes) <= body_width,
                "detail is wider than the car body"
            );
        }
    }
}
