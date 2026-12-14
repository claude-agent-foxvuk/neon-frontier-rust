
use crate::physics::{bodies_overlap, Body};

const CITY_LIMIT: f32 = 208.0;
const ROAD_SPACING: f32 = 48.0;
const ROAD_HALF_WIDTH: f32 = 5.5;
const SIDEWALK_OFFSET: f32 = 7.0;
const CAR_BODY_RADIUS: f32 = 2.2;
const CAR_BRAKE_DISTANCE: f32 = 7.5;
const CAR_LANE_OFFSET: f32 = 2.1;
const CAR_PASSING_OFFSET: f32 = CAR_BODY_RADIUS * 2.0 + 0.2;
const CAR_STOP_SECONDS: f32 = 1.1;
const OFFICER_BODY_RADIUS: f32 = 0.34;
const OFFICER_SPEED: f32 = 5.2;
const OFFICER_STOP_DISTANCE: f32 = 14.0;
const OFFICER_RETREAT_DISTANCE: f32 = 10.0;
const POLICE_SHOT_MIN_DISTANCE: f32 = 8.0;
const POLICE_SHOT_MAX_DISTANCE: f32 = 18.0;
const POLICE_SHOT_COOLDOWN: f32 = 1.25;
const POLICE_SHOT_DAMAGE: f32 = 8.0;
const POLICE_MUZZLE_FLASH_SECONDS: f32 = 0.14;
const LINE_OF_SIGHT_SAMPLE_SPACING: f32 = 1.0;
const CITIZEN_BODY_RADIUS: f32 = 0.42;
const BODY_PUSH: f32 = 1.2;
const KNOCK_SPEED: f32 = 7.5;
const KNOCK_LIFT: f32 = 2.8;
const KNOCK_GRAVITY: f32 = 20.0;
const KNOCK_SECONDS: f32 = 1.6;
const MAX_KNOCK_OFFSET: f32 = 10.0;
const PUNCH_RANGE: f32 = 2.8;
const PUNCH_CONE: f32 = 0.35;
const PUNCH_KNOCK: f32 = 9.5;
const SHOT_RANGE: f32 = 45.0;
const SHOT_CONE: f32 = 0.985;
const SHOT_KNOCK: f32 = 6.0;
const FALL_TILT: f32 = 0.55;
const CITIZEN_HEALTH: f32 = 3.0;
const WANTED_DECAY_START: f32 = 18.0;
const WANTED_DECAY_STEP: f32 = 8.0;
pub const WANTED_LEVEL_MAX: u8 = 6;

#[derive(Component)]
pub(super) struct TrafficCar {
    speed: f32,
    direction: f32,
    along_x: bool,
    stop_timer: f32,
    lane_offset: f32,
    avoid_offset: f32,
}

#[derive(Component)]
pub(super) struct PolicePatrol {
    home: Vec2,
    phase: f32,
}

#[derive(Component)]
pub(super) struct PoliceSirenLight {
    phase: f32,
}

fn police_siren_visible(wanted_level: u8, phase: f32, time_seconds: f32) -> bool {
    wanted_level > 0 && (time_seconds * 12.0 + phase).cos() >= 0.0
}

#[derive(Component)]
pub(super) struct FootOfficer {
    patrol_index: usize,
    active: bool,
    shot_timer: f32,
}

#[derive(Component)]
struct OfficerMuzzleFlash {
    patrol_index: usize,
    remaining: f32,
}

#[derive(Clone, Copy)]
struct PoliceTactics {
    speed: f32,
    stop_distance: f32,
    flank_distance: f32,
    search_radius: f32,
}

fn police_tactics(level: u8, patrol_index: usize, now: f32) -> PoliceTactics {
    let search_scale = 0.75 + 0.25 * (now * 0.8 + patrol_index as f32 * 1.7).sin().abs();
    let (speed, stop_distance, flank_distance, search_radius) = match level {
        1 => (5.5, 4.0, 0.0, 0.0),
        2 => (7.0, 4.5, 1.5, 1.5),
        3 => (8.5, 5.0, 5.0, 2.5),
        4 => (10.0, 5.5, 8.0, 3.5),
        5 => (11.5, 6.0, 12.0, 5.0),
        _ => (13.0, 6.5, 16.0, 7.0),
    };
    PoliceTactics {
        speed,
        stop_distance,
        flank_distance,
        search_radius: search_radius * search_scale,
    }
}

#[derive(Component)]
pub(super) struct Citizen {
    origin: Vec3,
    phase: f32,
    speed: f32,
    range: f32,
    along_x: bool,
    displacement: Vec3,
    knock_velocity: Vec3,
    knocked: f32,
    health: f32,
    dead: bool,
}

#[derive(Resource)]
pub struct PlayerProbe {
    pub position: Vec3,
    pub vehicle_position: Vec3,
    pub forward: Vec3,
    pub in_vehicle: bool,
    pub punch: bool,
    pub shoot: bool,
    pub health: f32,
}

impl Default for PlayerProbe {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            vehicle_position: Vec3::new(0.0, 0.65, 6.0),
            forward: Vec3::NEG_Z,
            in_vehicle: false,
            punch: false,
            shoot: false,
            health: 100.0,
        }
    }
}

/// Миссионные бандиты: враждебные цели для зачистки в промзоне и финале.
#[derive(Component)]
pub(crate) struct MissionBandit;

/// Сколько бандитов осталось в живых — читается игрой для завершения миссии.
#[derive(Resource, Default)]
pub struct BanditStatus {
    pub alive: usize,
}

/// Запрос на угон ближайшей машины: выставляется игрой по E и поглощается
/// системой `hijack_nearest_vehicle`.
#[derive(Resource, Default)]
pub struct HijackRequest(pub bool);

#[derive(Resource, Default)]
pub struct TrafficBodies {
    pub cars: Vec<(Vec2, f32)>,
    pub oriented: Vec<Body>,
}

#[derive(Resource, Default)]
pub struct WantedState {
    pub level: u8,
    /// Таймер затухания розыска; pub(crate) для тестовых фикстур (FRU).
    pub(crate) decay_timer: f32,
}

impl WantedState {
    fn report_incident(&mut self) {
        self.level = (self.level + 1).min(WANTED_LEVEL_MAX);
        self.decay_timer = WANTED_DECAY_START;
    }

    fn tick(&mut self, dt: f32, incident: bool) {
        if incident {
            self.report_incident();
        } else if self.level > 0 {
            self.decay_timer -= dt;
            if self.decay_timer <= 0.0 {
                self.level -= 1;
                self.decay_timer = WANTED_DECAY_STEP;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CitizenSave {
    pub origin: Vec3,
    pub phase: f32,
    pub speed: f32,
    pub range: f32,
    pub along_x: bool,
    pub displacement: Vec3,
    pub knock_velocity: Vec3,
    pub knocked: f32,
    pub health: f32,
    pub dead: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrafficSave {
    pub position: Vec3,
    pub speed: f32,
    pub direction: f32,
    pub along_x: bool,
    pub lane_offset: f32,
    pub avoid_offset: f32,
    pub stop_timer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatrolSave {
    pub position: Vec3,
    pub phase: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OfficerSave {
    pub position: Vec3,
    pub active: bool,
    pub shot_timer: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldSnapshot {
    pub health: f32,
    pub wanted_level: u8,
    pub wanted_timer: f32,
    pub traffic: Vec<TrafficSave>,
    pub citizens: Vec<CitizenSave>,
    pub patrols: Vec<PatrolSave>,
    pub officers: Vec<OfficerSave>,
}

#[derive(Resource, Default)]
pub struct WorldState {
    pub snapshot: WorldSnapshot,
}

#[derive(Resource, Default)]
pub struct WorldRestore(pub Option<WorldSnapshot>);

fn restore_world(
    snapshot: &WorldSnapshot,
    probe: &mut PlayerProbe,
    wanted: &mut WantedState,
    traffic: &mut Query<
        (&mut Transform, &mut TrafficCar),
        (
            Without<Citizen>,
            Without<PolicePatrol>,
            Without<FootOfficer>,
        ),
    >,
    citizens: &mut Query<
        (&mut Transform, &mut Citizen),
        (
            Without<TrafficCar>,
            Without<PolicePatrol>,
            Without<FootOfficer>,
        ),
    >,
    patrols: &mut Query<
        (&mut Transform, &mut PolicePatrol),
        (Without<TrafficCar>, Without<Citizen>, Without<FootOfficer>),
    >,
    officers: &mut Query<
        (&mut Transform, &mut FootOfficer, &mut Visibility),
        (
            Without<TrafficCar>,
            Without<Citizen>,
            Without<PolicePatrol>,
            Without<PoliceSirenLight>,
        ),
    >,
) -> bool {
    if !crate::save::restore_counts_match(
        snapshot,
        traffic.iter().count(),
        citizens.iter().count(),
        patrols.iter().count(),
        officers.iter().count(),
    ) {
        return false;
    }
    probe.health = snapshot.health.clamp(0.0, 100.0);
    wanted.level = snapshot.wanted_level.min(WANTED_LEVEL_MAX);
    wanted.decay_timer = snapshot.wanted_timer.max(0.0);
    for ((mut transform, mut car), saved) in traffic.iter_mut().zip(snapshot.traffic.iter()) {
        transform.translation = saved.position;
        transform.rotation = traffic_rotation(saved.along_x, saved.direction);
        car.speed = saved.speed;
        car.direction = saved.direction;
        car.along_x = saved.along_x;
        car.lane_offset = saved.lane_offset;
        car.avoid_offset = saved.avoid_offset;
        car.stop_timer = saved.stop_timer;
    }
    for ((mut transform, mut citizen), saved) in citizens.iter_mut().zip(snapshot.citizens.iter()) {
        citizen.origin = saved.origin;
        citizen.phase = saved.phase;
        citizen.speed = saved.speed;
        citizen.range = saved.range;
        citizen.along_x = saved.along_x;
        citizen.displacement = saved.displacement;
        citizen.knock_velocity = saved.knock_velocity;
        citizen.knocked = saved.knocked;
        citizen.health = saved.health;
        citizen.dead = saved.dead;
        transform.translation = saved.origin + saved.displacement;
        transform.rotation = pedestrian_rotation(saved.along_x, 1.0);
    }
    for ((mut transform, mut patrol), saved) in patrols.iter_mut().zip(snapshot.patrols.iter()) {
        transform.translation = saved.position;
        patrol.phase = saved.phase;
    }
    for ((mut transform, mut officer, mut visibility), saved) in
        officers.iter_mut().zip(snapshot.officers.iter())
    {
        transform.translation = saved.position;
        officer.active = saved.active;
        officer.shot_timer = saved.shot_timer;
        *visibility = if saved.active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    true
}

pub struct CityLifePlugin;

impl Plugin for CityLifePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerProbe>()
            .init_resource::<HijackRequest>()
            .init_resource::<TrafficBodies>()
            .init_resource::<WantedState>()
            .init_resource::<WorldState>()
            .init_resource::<WorldRestore>()
            .add_systems(Startup, spawn_city_life)
            .add_systems(Update, simulate_city_life);
    }
}

/// Угон ближайшей машины (в том числе полицейской): игрок и машина меняются
/// местами и раскраской, NPC продолжает свой путь уже из старой машины игрока.
pub(super) fn hijack_nearest_vehicle(
    mut request: ResMut<HijackRequest>,
    probe: Res<PlayerProbe>,
    mut game: ResMut<crate::Game>,
    mut wanted: ResMut<WantedState>,
    player_roots: Query<&Children, With<crate::CarVisual>>,
    mut npcs: Query<
        (Entity, &mut Transform, &Children, Has<PolicePatrol>),
        (Or<(With<TrafficCar>, With<PolicePatrol>)>, Without<crate::CarVisual>),
    >,
    mut shells: Query<&mut MeshMaterial3d<StandardMaterial>, With<crate::CarShell>>,
) {
    if !request.0 {
        return;
    }
    request.0 = false;
    if !game.started || game.driving || game.paused {
        return;
    }
    let player = Vec2::new(probe.position.x, probe.position.z);
    let mut best: Option<(Entity, f32)> = None;
    for (entity, transform, _, _) in npcs.iter() {
        let distance =
            Vec2::new(transform.translation.x, transform.translation.z).distance(player);
        if distance <= 4.5 && best.is_none_or(|(_, best)| distance < best) {
            best = Some((entity, distance));
        }
    }
    let Some((entity, _)) = best else {
        return;
    };
    let Ok((_, mut npc_transform, npc_children, is_police)) = npcs.get_mut(entity) else {
        return;
    };
    let Some(player_children) = player_roots.iter().next() else {
        return;
    };
    let find_shell = |children: &Children| children.iter().find(|child| shells.get(*child).is_ok());
    let Some(npc_shell) = find_shell(npc_children) else {
        return;
    };
    let Some(player_shell) = find_shell(player_children) else {
        return;
    };

    let npc_position = npc_transform.translation;
    let (npc_yaw, _, _) = npc_transform.rotation.to_euler(bevy::math::EulerRot::YXZ);
    let player_position = game.car;
    let player_yaw = game.yaw;

    npc_transform.translation = player_position;
    npc_transform.rotation = Quat::from_rotation_y(player_yaw);
    game.car = npc_position;
    game.yaw = npc_yaw;
    game.speed = 0.0;
    game.lateral_speed = 0.0;
    game.steering = 0.0;
    game.player = game.car;

    // Обмен раскраской кузовов — видимая часть угона.
    if let Ok([mut player_shell_material, mut npc_shell_material]) =
        shells.get_many_mut([player_shell, npc_shell])
    {
        std::mem::swap(
            &mut player_shell_material.0,
            &mut npc_shell_material.0,
        );
    }
    if is_police {
        wanted.report_incident();
    }
    game.notice = crate::i18n::t(
        game.settings.language,
        crate::i18n::Message::NoticeCarStolen,
    )
    .to_string();
    game.notice_timer = 3.0;
}

/// Колёса гражданского трафика и полиции крутятся по скорости их машин.
pub(super) fn spin_npc_wheels(
    time: Res<Time>,
    traffic: Query<(&Children, &TrafficCar), Without<PolicePatrol>>,
    patrols: Query<(&Children, &PolicePatrol), Without<TrafficCar>>,
    mut wheels: Query<&mut crate::WheelSpin>,
    mut transforms: Query<&mut Transform, With<crate::WheelSpin>>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);
    let mut spin_wheel = |children: &Children, speed: f32| {
        for child in children.iter() {
            if let Ok(mut wheel) = wheels.get_mut(child) {
                if wheel.player {
                    continue;
                }
                wheel.angle = (wheel.angle + speed / 0.36 * dt).rem_euclid(std::f32::consts::TAU);
                if let Ok(mut transform) = transforms.get_mut(child) {
                    transform.rotation = Quat::from_rotation_x(wheel.angle)
                        * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                }
            }
        }
    };
    for (children, car) in &traffic {
        spin_wheel(children, car.speed * car.direction);
    }
    for (children, _patrol) in &patrols {
        // Патрули крутят колёса с номинальной скоростью погони.
        spin_wheel(children, 8.0);
    }
}

/// Живой мир миссий: бандиты появляются у цели задания и стреляют по игроку,
/// а погоня поддерживает принудительный уровень розыска.
pub(super) fn update_mission_world(
    time: Res<Time>,
    game: ResMut<crate::Game>,
    mut wanted: ResMut<WantedState>,
    mut probe: ResMut<PlayerProbe>,
    mut status: ResMut<BanditStatus>,
    mut bandits: Query<
        (&mut Transform, &mut Visibility, &mut Citizen),
        With<MissionBandit>,
    >,
    mut last_mission: Local<usize>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);
    let plan = crate::missions::stage_plan(game.stage);
    let def = crate::missions::mission_def(plan.mission_index);
    if game.started
        && let Some(level) = def.forced_wanted
            && wanted.level < level {
                wanted.level = level;
            }

    let active = game.started && def.bandits > 0;
    if active && *last_mission != plan.mission_index {
        // Новая миссия с бандитами — выставляем отряд у цели.
        *last_mission = plan.mission_index;
        if let Some(anchor) = def.waypoints.last() {
            for (index, (mut transform, _, mut citizen)) in bandits.iter_mut().enumerate() {
                let offset = Vec3::new(
                    (index as f32 * 1.9).sin() * 6.0,
                    0.0,
                    (index as f32 * 2.7).cos() * 6.0,
                );
                let position = *anchor + offset;
                transform.translation = position;
                citizen.origin = position;
                citizen.dead = false;
                citizen.health = CITIZEN_HEALTH;
                citizen.knocked = 0.0;
                citizen.displacement = Vec3::ZERO;
            }
        }
    }
    if !active {
        *last_mission = usize::MAX;
    }

    let player = Vec2::new(probe.position.x, probe.position.z);
    let mut alive = 0;
    for (transform, mut visibility, mut citizen) in &mut bandits {
        if !active {
            // Скрытые бандиты неуязвимы и не участвуют в игре.
            citizen.dead = false;
            citizen.health = CITIZEN_HEALTH;
            *visibility = Visibility::Hidden;
            continue;
        }
        if citizen.dead {
            *visibility = Visibility::Hidden;
            continue;
        }
        alive += 1;
        *visibility = Visibility::Visible;
        // Бандиты пугают игрока: урон на дистанции при прямой видимости.
        let bandit = Vec2::new(transform.translation.x, transform.translation.z);
        let distance = bandit.distance(player);
        if distance < 16.0 && police_line_of_sight_clear(bandit, player) {
            probe.health = (probe.health - dt * 5.0).max(0.0);
        }
    }
    status.alive = alive;
}

/// Геометрия города для тестов и внутренних проверок симуляции.
#[cfg(test)]
pub(super) const BUILDING_EDGE_FROM_ROAD: f32 = 10.0;
#[cfg(test)]
pub(super) const CAR_LANE_GAP: f32 = 4.0;

/// Разнообразие трафика: седаны, маслкары и внедорожники вперемешку.
fn car_style_for(seed: usize) -> crate::models::CarStyle {
    match seed % 4 {
        0 | 1 => crate::models::CarStyle::Sedan,
        2 => crate::models::CarStyle::Muscle,
        _ => crate::models::CarStyle::Suv,
    }
}

pub(super) fn traffic_yaw(along_x: bool, direction: f32) -> f32 {
    let forward = (if along_x { Vec3::X } else { Vec3::Z }) * direction;
    forward.x.atan2(forward.z)
}

fn traffic_rotation(along_x: bool, direction: f32) -> Quat {
    Quat::from_rotation_y(traffic_yaw(along_x, direction))
}

fn vehicle_body_from_forward(position: Vec3, forward: Vec3) -> Body {
    let forward = Vec2::new(forward.x, forward.z);
    let forward = if forward.length_squared() > 1.0e-6 {
        forward.normalize()
    } else {
        Vec2::Y
    };
    Body::vehicle(
        Vec2::new(position.x, position.z),
        forward.y.atan2(forward.x),
    )
}

fn traffic_vehicle_body(transform: &Transform, along_x: bool, direction: f32) -> Body {
    let forward = (if along_x { Vec2::X } else { Vec2::Y }) * direction;
    vehicle_body_from_forward(transform.translation, Vec3::new(forward.x, 0.0, forward.y))
}

fn pedestrian_rotation(along_x: bool, direction: f32) -> Quat {
    let forward = (if along_x { Vec3::X } else { Vec3::Z }) * direction;
    Quat::from_rotation_y(forward.x.atan2(forward.z))
}

fn streetlight_positions() -> Vec<Vec3> {
    let mut positions = Vec::with_capacity(36);
    for road_x in [-384.0, -192.0, 0.0, 192.0, 384.0] {
        for road_z in [-384.0, -192.0, 0.0, 192.0, 384.0] {
            for side_x in [-1.0, 1.0] {
                for side_z in [-1.0, 1.0] {
                    positions.push(Vec3::new(road_x + side_x * 7.4, 0.0, road_z + side_z * 7.4));
                }
            }
        }
    }
    positions
}

fn intersection_light_positions() -> Vec<Vec3> {
    // Только девять центральных перекрёстков освещаются настоящими
    // источниками: остальное делают эмиссивные фонари без затрат на свет.
    let mut positions = Vec::with_capacity(9);
    for road_x in [-96.0, 0.0, 96.0] {
        for road_z in [-96.0, 0.0, 96.0] {
            positions.push(Vec3::new(road_x, 5.5, road_z));
        }
    }
    positions
}

fn facade_window_transforms() -> Vec<(Vec3, Quat)> {
    let mut windows = Vec::with_capacity(63 * 6 * 8);
    for grid_x in -4_i32..=3 {
        for grid_z in -4_i32..=3 {
            let lot = crate::district_layout::lot_at_grid(grid_x, grid_z)
                .expect("bounded city grid");
            let (half_x, half_z) = match lot.kind {
                crate::district_layout::LotKind::Park
                | crate::district_layout::LotKind::Plaza
                | crate::district_layout::LotKind::Parking => continue,
                crate::district_layout::LotKind::Building { half_x, half_z } => (half_x, half_z),
            };
            let center_x = lot.center_x;
            let center_z = lot.center_z;
            let height = 8.0 + (((grid_x + 3) * 7 + (grid_z + 3) * 11).rem_euclid(6)) as f32 * 4.0;
            let mut y = 3.4;
            while y < height - 1.0 {
                for column in [-0.5_f32, 0.5] {
                    let window_x = center_x + column * half_x;
                    let window_z = center_z + column * half_z;
                    windows.push((
                        Vec3::new(window_x, y, center_z - half_z - 0.08),
                        Quat::IDENTITY,
                    ));
                    windows.push((
                        Vec3::new(window_x, y, center_z + half_z + 0.08),
                        Quat::IDENTITY,
                    ));
                    windows.push((
                        Vec3::new(center_x - half_x - 0.08, y, window_z),
                        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                    ));
                    windows.push((
                        Vec3::new(center_x + half_x + 0.08, y, window_z),
                        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                    ));
                }
                y += 4.6;
            }
        }
    }
    windows
}

#[cfg(test)]
mod facade_window_tests {
    use super::*;

    #[test]
    fn windows_follow_variable_building_footprints_and_skip_the_park() {
        let lots = crate::district_layout::city_lots();
        let windows = facade_window_transforms();
        assert!(!windows.is_empty());

        for (position, _) in &windows {
            assert!(position.is_finite());
            assert!(!((position.x - 24.0).abs() < 14.0 && (position.z - 24.0).abs() < 14.0));
            let on_building = lots.iter().any(|lot| {
                let crate::district_layout::LotKind::Building { half_x, half_z } = lot.kind else {
                    return false;
                };
                let local_x = (position.x - lot.center_x).abs();
                let local_z = (position.z - lot.center_z).abs();
                let on_z_wall = (local_z - (half_z + 0.08)).abs() < 1.0e-4
                    && local_x < half_x;
                let on_x_wall = (local_x - (half_x + 0.08)).abs() < 1.0e-4
                    && local_z < half_z;
                on_z_wall || on_x_wall
            });
            assert!(on_building, "window at {:?} is detached from a building", position);
        }
    }
}

fn spawn_city_life(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let car_meshes = crate::models::CarMeshes::new(&mut meshes);
    let human = crate::models::HumanMeshes::new(&mut meshes);
    let traffic_glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.14, 0.20),
        metallic: 0.8,
        perceptual_roughness: 0.12,
        ..default()
    });
    let traffic_tire = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.06, 0.07),
        perceptual_roughness: 0.95,
        ..default()
    });
    let traffic_trim = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.20, 0.23),
        metallic: 0.7,
        perceptual_roughness: 0.35,
        ..default()
    });
    let traffic_rim = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.66, 0.72),
        metallic: 0.88,
        perceptual_roughness: 0.26,
        ..default()
    });
    let traffic_headlight = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.82),
        emissive: LinearRgba::rgb(4.2, 3.8, 2.6),
        ..default()
    });
    let traffic_taillight = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.06, 0.05),
        emissive: LinearRgba::rgb(2.2, 0.05, 0.03),
        ..default()
    });
    let citizen_skin = materials.add(Color::srgb(0.82, 0.62, 0.48));
    let citizen_hair = materials.add(Color::srgb(0.12, 0.09, 0.08));
    let car_colors = [
        Color::srgb(0.78, 0.20, 0.12),
        Color::srgb(0.12, 0.44, 0.72),
        Color::srgb(0.77, 0.60, 0.16),
        Color::srgb(0.34, 0.68, 0.53),
    ];
    let car_materials: Vec<_> = car_colors
        .into_iter()
        .map(|color| {
            materials.add(StandardMaterial {
                base_color: color,
                metallic: 0.48,
                perceptual_roughness: 0.34,
                ..default()
            })
        })
        .collect();
    let citizen_materials = [
        materials.add(Color::srgb(0.86, 0.40, 0.24)),
        materials.add(Color::srgb(0.24, 0.67, 0.78)),
        materials.add(Color::srgb(0.79, 0.70, 0.48)),
        materials.add(Color::srgb(0.49, 0.39, 0.73)),
    ];
    let beacon_materials: Vec<_> = [
        (
            Color::srgb(0.05, 0.55, 0.72),
            LinearRgba::rgb(0.0, 2.2, 4.0),
        ),
        (
            Color::srgb(0.72, 0.36, 0.08),
            LinearRgba::rgb(4.0, 1.4, 0.1),
        ),
        (
            Color::srgb(0.58, 0.16, 0.62),
            LinearRgba::rgb(2.8, 0.2, 3.5),
        ),
        (
            Color::srgb(0.18, 0.58, 0.32),
            LinearRgba::rgb(0.2, 3.2, 0.6),
        ),
    ]
    .into_iter()
    .map(|(base_color, emissive)| {
        materials.add(StandardMaterial {
            base_color,
            emissive,
            metallic: 0.35,
            perceptual_roughness: 0.25,
            ..default()
        })
    })
    .collect();

    for road in 0..9 {
        let lane = road as f32 * ROAD_SPACING * 2.0 - 384.0;
        for slot in 0..2 {
            let direction = if (road + slot) % 2 == 0 { 1.0 } else { -1.0 };
            let along_x = Vec3::new(
                -324.0 + road as f32 * 72.0 + slot as f32 * 13.0,
                0.48,
                lane + CAR_LANE_OFFSET,
            );
        commands
            .spawn((
                Transform::from_translation(along_x).with_rotation(traffic_rotation(true, direction)),
                Visibility::default(),
                TrafficCar {
                    speed: 6.0 + (road % 3) as f32 * 1.2,
                    direction,
                    along_x: true,
                    stop_timer: 0.0,
                    lane_offset: 0.0,
                    avoid_offset: 0.0,
                },
            ))
            .with_children(|car| {
                crate::models::spawn_car_body(
                    car,
                    &car_meshes,
                    car_materials[road % car_materials.len()].clone(),
                    traffic_glass.clone(),
                    traffic_trim.clone(),
                    traffic_tire.clone(),
                    traffic_rim.clone(),
                    traffic_headlight.clone(),
                    traffic_taillight.clone(),
                    false,
                    -1.0,
                    car_style_for(road + slot),
                );
            });
            let direction_z = -direction;
            let along_z = Vec3::new(
                lane - CAR_LANE_OFFSET,
                0.48,
                -306.0 + road as f32 * 68.0 + slot as f32 * 13.0,
            );
        commands
            .spawn((
                Transform::from_translation(along_z)
                    .with_rotation(traffic_rotation(false, direction_z)),
                Visibility::default(),
                TrafficCar {
                    speed: 6.6 + (road % 2) as f32 * 1.4,
                    direction: direction_z,
                    along_x: false,
                    stop_timer: 0.0,
                    lane_offset: 0.0,
                    avoid_offset: 0.0,
                },
            ))
            .with_children(|car| {
                crate::models::spawn_car_body(
                    car,
                    &car_meshes,
                    car_materials[(road + 1) % car_materials.len()].clone(),
                    traffic_glass.clone(),
                    traffic_trim.clone(),
                    traffic_tire.clone(),
                    traffic_rim.clone(),
                    traffic_headlight.clone(),
                    traffic_taillight.clone(),
                    false,
                    -1.0,
                    car_style_for(road + slot),
                );
            });
        }
    }

    // Гуляющие в центральном парке.
    for index in 0..3 {
        let origin = Vec3::new(
            16.0 + index as f32 * 7.0,
            0.82,
            16.0 + (index % 2) as f32 * 9.0,
        );
        let clothing = citizen_materials[index % citizen_materials.len()].clone();
        commands
            .spawn((
                Mesh3d(human.torso.clone()),
                MeshMaterial3d(clothing.clone()),
                Transform::from_translation(origin),
                Citizen {
                    origin,
                    phase: 2.4 + index as f32 * 0.53,
                    speed: 0.28,
                    range: 6.0,
                    along_x: index % 2 == 0,
                    displacement: Vec3::ZERO,
                    knock_velocity: Vec3::ZERO,
                    knocked: 0.0,
                    health: CITIZEN_HEALTH,
                    dead: false,
                },
            ))
            .with_children(|person| {
                person.spawn((
                    Mesh3d(human.head.clone()),
                    MeshMaterial3d(citizen_skin.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0),
                ));
            });
    }

    // Деревня / пригород: сельчане вдоль просёлочной дороги и дворов.
    for index in 0..8 {
        let origin = Vec3::new(
            -120.0 + index as f32 * 45.0,
            0.82,
            -(crate::world_gen::VILLAGE_SOUTH_EDGE - 128.0) + (index % 2) as f32 * 18.0,
        );
        let clothing = citizen_materials[index % citizen_materials.len()].clone();
        commands
            .spawn((
                Mesh3d(human.torso.clone()),
                MeshMaterial3d(clothing.clone()),
                Transform::from_translation(origin),
                Citizen {
                    origin,
                    phase: index as f32 * 1.13,
                    speed: 0.3,
                    range: 9.0,
                    along_x: index % 2 == 0,
                    displacement: Vec3::ZERO,
                    knock_velocity: Vec3::ZERO,
                    knocked: 0.0,
                    health: CITIZEN_HEALTH,
                    dead: false,
                },
            ))
            .with_children(|person| {
                person.spawn((
                    Mesh3d(human.head.clone()),
                    MeshMaterial3d(citizen_skin.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0),
                ));
            });
    }
    // Деревня: редкий трафик — пикапы, внедорожники и седаны.
    for slot in 0..4 {
        let direction = if slot % 2 == 0 { 1.0 } else { -1.0 };
        commands
            .spawn((
                Transform::from_xyz(
                    -160.0 + slot as f32 * 300.0,
                    0.48,
                    -(crate::world_gen::VILLAGE_SOUTH_EDGE - 125.0) + CAR_LANE_OFFSET,
                )
                .with_rotation(traffic_rotation(true, direction)),
                Visibility::default(),
                TrafficCar {
                    speed: 4.5,
                    direction,
                    along_x: true,
                    stop_timer: 0.0,
                    lane_offset: 0.0,
                    avoid_offset: 0.0,
                },
            ))
            .with_children(|car| {
                crate::models::spawn_car_body(
                    car,
                    &car_meshes,
                    car_materials[slot % car_materials.len()].clone(),
                    traffic_glass.clone(),
                    traffic_trim.clone(),
                    traffic_tire.clone(),
                    traffic_rim.clone(),
                    traffic_headlight.clone(),
                    traffic_taillight.clone(),
                    false,
                    -1.0,
                    car_style_for(slot),
                );
            });
    }

    for index in 0..30 {
        let road = (index % 10) as f32;
        let side = if (index / 10) % 2 == 0 { 1.0 } else { -1.0 };
        let slot = (index / 10) as f32 * 7.5;
        let lane = road * ROAD_SPACING * 2.0 - 384.0;
        let along_x = (index / 3) % 2 == 0;
        let origin = if along_x {
            Vec3::new(-300.0 + road * 62.0 + slot, 0.82, lane + side * SIDEWALK_OFFSET)
        } else {
            Vec3::new(lane + side * SIDEWALK_OFFSET, 0.82, -300.0 + road * 62.0 + slot)
        };
        let clothing = citizen_materials[index % citizen_materials.len()].clone();
        commands
            .spawn((
                Mesh3d(human.torso.clone()),
                MeshMaterial3d(clothing.clone()),
                Transform::from_translation(origin),
                Citizen {
                    origin,
                    phase: index as f32 * 0.71,
                    speed: 0.35 + (index % 4) as f32 * 0.08,
                    range: 7.0,
                    along_x,
                    displacement: Vec3::ZERO,
                    knock_velocity: Vec3::ZERO,
                    knocked: 0.0,
                    health: CITIZEN_HEALTH,
                    dead: false,
                },
            ))
            .with_children(|person| {
                person.spawn((
                    Mesh3d(human.head.clone()),
                    MeshMaterial3d(citizen_skin.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0),
                ));
                person.spawn((
                    Mesh3d(human.hair.clone()),
                    MeshMaterial3d(citizen_hair.clone()),
                    Transform::from_xyz(0.0, 0.68, 0.0).with_scale(Vec3::new(1.0, 0.62, 1.0)),
                ));
                for side in [-0.30_f32, 0.30] {
                    person.spawn((
                        Mesh3d(human.arm.clone()),
                        MeshMaterial3d(clothing.clone()),
                        Transform::from_xyz(side, 0.18, 0.0),
                    ));
                }
            });
    }

    let police_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.035, 0.065, 0.11),
        metallic: 0.55,
        perceptual_roughness: 0.3,
        ..default()
    });
    let red_light = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.08, 0.08),
        emissive: LinearRgba::rgb(3.2, 0.05, 0.03),
        ..default()
    });
    let blue_light = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.25, 0.95),
        emissive: LinearRgba::rgb(0.04, 0.35, 3.5),
        ..default()
    });
    let officer_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.035, 0.12, 0.28),
        metallic: 0.15,
        perceptual_roughness: 0.62,
        ..default()
    });
    let officer_skin = materials.add(Color::srgb(0.78, 0.53, 0.36));
    let officer_gun_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.035, 0.045, 0.055),
        metallic: 0.62,
        perceptual_roughness: 0.28,
        ..default()
    });
    let muzzle_flash_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.78, 0.18),
        emissive: LinearRgba::rgb(9.0, 4.2, 0.35),
        ..default()
    });
    let officer_gun_mesh = meshes.add(Capsule3d::new(0.05, 0.16));
    let muzzle_flash_mesh = meshes.add(Sphere::new(0.17));
    let bar_mesh = meshes.add(Cuboid::new(0.45, 0.14, 0.32));
    let _badge_mesh = meshes.add(Cuboid::new(0.08, 0.28, 0.68));
    let _police_stripe_mesh = meshes.add(Cuboid::new(0.06, 0.16, 2.6));
    let _police_spotlight_mesh = meshes.add(Cuboid::new(0.16, 0.16, 0.16));
    let police_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.88, 0.92),
        metallic: 0.35,
        perceptual_roughness: 0.42,
        ..default()
    });
    let police_chrome = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.60, 0.66),
        metallic: 0.9,
        perceptual_roughness: 0.22,
        ..default()
    });
    let police_spotlight = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.96, 0.86),
        emissive: LinearRgba::rgb(2.6, 2.3, 1.7),
        ..default()
    });
    for (index, home) in [Vec2::new(-48.0, -2.0), Vec2::new(48.0, 2.0)]
        .into_iter()
        .enumerate()
    {
        let center = Vec3::new(home.x, 0.48, home.y);
        let patrol = commands
            .spawn((
                Transform::from_translation(center),
                Visibility::default(),
                PolicePatrol {
                    home,
                    phase: index as f32 * 2.7,
                },
            ))
            .id();
        commands.entity(patrol).with_children(|parent| {
            crate::models::spawn_car_body(
                parent,
                &car_meshes,
                police_body.clone(),
                traffic_glass.clone(),
                police_chrome.clone(),
                traffic_tire.clone(),
                traffic_rim.clone(),
                traffic_headlight.clone(),
                red_light.clone(),
                false,
                -1.0,
                crate::models::CarStyle::Sedan,
            );
            crate::models::spawn_police_extras(
                parent,
                &car_meshes,
                police_chrome.clone(),
                police_white.clone(),
                police_body.clone(),
                police_spotlight.clone(),
                -1.0,
            );
            for (lamp_offset, phase) in [
                (-0.48, 0.0),
                (-0.16, std::f32::consts::PI),
                (0.16, 0.0),
                (0.48, std::f32::consts::PI),
            ] {
                parent.spawn((
                    Mesh3d(bar_mesh.clone()),
                    MeshMaterial3d(if phase == 0.0 {
                        red_light.clone()
                    } else {
                        blue_light.clone()
                    }),
                    Transform::from_translation(Vec3::new(lamp_offset, 1.40, 0.05))
                        .with_scale(Vec3::new(0.9, 1.0, 1.0)),
                    Visibility::Hidden,
                    PoliceSirenLight { phase },
                ));
            }
        });
        let officer = commands
            .spawn((
                Mesh3d(human.torso.clone()),
                MeshMaterial3d(officer_material.clone()),
                Transform::from_translation(Vec3::new(home.x + 2.8, 0.82, home.y)),
                Visibility::Hidden,
                FootOfficer {
                    patrol_index: index,
                    active: false,
                    shot_timer: 0.6 + index as f32 * 0.2,
                },
            ))
            .id();
        commands.entity(officer).with_children(|parent| {
            parent.spawn((
                Mesh3d(human.head.clone()),
                MeshMaterial3d(officer_skin.clone()),
                Transform::from_xyz(0.0, 0.62, 0.0),
            ));
            parent.spawn((
                Mesh3d(human.hair.clone()),
                MeshMaterial3d(officer_gun_material.clone()),
                Transform::from_xyz(0.0, 0.69, 0.0).with_scale(Vec3::new(1.05, 0.55, 1.05)),
            ));
            for side in [-0.30_f32, 0.30] {
                parent.spawn((
                    Mesh3d(human.arm.clone()),
                    MeshMaterial3d(officer_material.clone()),
                    Transform::from_xyz(side, 0.18, 0.0),
                ));
            }
            parent.spawn((
                Mesh3d(officer_gun_mesh.clone()),
                MeshMaterial3d(officer_gun_material.clone()),
                Transform::from_translation(Vec3::new(0.2, 0.32, 0.32))
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
            parent.spawn((
                Mesh3d(muzzle_flash_mesh.clone()),
                MeshMaterial3d(muzzle_flash_material.clone()),
                Transform::from_translation(Vec3::new(0.2, 0.32, 0.62)),
                Visibility::Hidden,
                OfficerMuzzleFlash {
                    patrol_index: index,
                    remaining: 0.0,
                },
            ));
        });
    }

    let landmark_mesh = meshes.add(Cuboid::default());
    for (index, (grid_x, grid_z)) in [(-1_i32, -1_i32), (-1, 1), (1, -1), (1, 1)]
        .into_iter()
        .enumerate()
    {
        let x = grid_x as f32 * ROAD_SPACING + ROAD_SPACING * 0.5;
        let z = grid_z as f32 * ROAD_SPACING + ROAD_SPACING * 0.5;
        let height = 8.0 + (((grid_x + 3) * 7 + (grid_z + 3) * 11).rem_euclid(6)) as f32 * 4.0;
        commands.spawn((
            Mesh3d(landmark_mesh.clone()),
            MeshMaterial3d(beacon_materials[index].clone()),
            Transform::from_xyz(x, height + 2.0, z).with_scale(Vec3::new(1.5, 4.0, 1.5)),
        ));
    }

    let nature = crate::models::NatureMeshes::new(&mut meshes);
    let lamp_post_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.12, 0.17),
        metallic: 0.78,
        perceptual_roughness: 0.32,
        ..default()
    });
    let lamp_glow_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.06, 0.52, 0.72),
            emissive: LinearRgba::rgb(0.05, 2.0, 4.2),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.18, 0.62),
            emissive: LinearRgba::rgb(2.5, 0.1, 2.2),
            ..default()
        }),
    ];
    for (index, position) in streetlight_positions().into_iter().enumerate() {
        let side_x = if position.x < 0.0 { -1.0 } else { 1.0 };
        let bulb = lamp_glow_materials[index % lamp_glow_materials.len()].clone();
        commands.spawn((
            Mesh3d(nature.pole.clone()),
            MeshMaterial3d(lamp_post_material.clone()),
            Transform::from_translation(position + Vec3::Y * 3.1).with_scale(Vec3::new(1.0, 6.2, 1.0)),
        ));
        commands.spawn((
            Mesh3d(nature.arm.clone()),
            MeshMaterial3d(lamp_post_material.clone()),
            Transform::from_translation(
                position + Vec3::Y * 6.0 + Vec3::new(-side_x * 0.42, 0.0, 0.0),
            )
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        commands.spawn((
            Mesh3d(nature.lamp_head.clone()),
            MeshMaterial3d(lamp_post_material.clone()),
            Transform::from_translation(
                position + Vec3::Y * 5.92 + Vec3::new(-side_x * 0.95, 0.0, 0.0),
            ),
        ));
        commands.spawn((
            Mesh3d(nature.bulb.clone()),
            MeshMaterial3d(bulb),
            Transform::from_translation(
                position + Vec3::Y * 5.72 + Vec3::new(-side_x * 0.95, 0.0, 0.0),
            ),
        ));
    }
    for (index, position) in intersection_light_positions().into_iter().enumerate() {
        let color = if index % 2 == 0 {
            Color::srgb(0.28, 0.72, 0.92)
        } else {
            Color::srgb(0.88, 0.30, 0.70)
        };
        commands.spawn((
            PointLight {
                color,
                intensity: 1_000.0,
                range: 26.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(position),
        ));
    }
    let window_mesh = meshes.add(Cuboid::new(1.3, 1.2, 0.12));
    let window_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.59, 0.25),
            emissive: LinearRgba::rgb(1.5, 0.78, 0.22),
            metallic: 0.12,
            perceptual_roughness: 0.48,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.48, 0.62),
            emissive: LinearRgba::rgb(0.08, 1.25, 1.75),
            metallic: 0.18,
            perceptual_roughness: 0.38,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.58, 0.22, 0.52),
            emissive: LinearRgba::rgb(1.1, 0.16, 0.9),
            metallic: 0.15,
            perceptual_roughness: 0.4,
            ..default()
        }),
    ];
    for (index, (position, rotation)) in facade_window_transforms().into_iter().enumerate() {
        commands.spawn((
            Mesh3d(window_mesh.clone()),
            MeshMaterial3d(window_materials[index % window_materials.len()].clone()),
            Transform::from_translation(position).with_rotation(rotation),
        ));
    }

    // Бандиты миссий: скрываются до своей миссии, их позиции выставляет
    // `update_mission_world` рядом с целью текущего задания.
    let bandit_material = materials.add(Color::srgb(0.52, 0.12, 0.12));
    for index in 0..5 {
        commands
            .spawn((
                Mesh3d(human.torso.clone()),
                MeshMaterial3d(bandit_material.clone()),
                Transform::from_xyz(-288.0, 0.82, 24.0),
                Visibility::Hidden,
                Citizen {
                    origin: Vec3::new(-288.0, 0.82, 24.0),
                    phase: index as f32 * 1.3,
                    speed: 0.0,
                    range: 0.0,
                    along_x: true,
                    displacement: Vec3::ZERO,
                    knock_velocity: Vec3::ZERO,
                    knocked: 0.0,
                    health: CITIZEN_HEALTH,
                    dead: false,
                },
                MissionBandit,
            ))
            .with_children(|bandit| {
                bandit.spawn((
                    Mesh3d(human.head.clone()),
                    MeshMaterial3d(citizen_skin.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0),
                ));
                bandit.spawn((
                    Mesh3d(officer_gun_mesh.clone()),
                    MeshMaterial3d(officer_gun_material.clone()),
                    Transform::from_xyz(0.28, 0.32, 0.30)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));
            });
    }
}