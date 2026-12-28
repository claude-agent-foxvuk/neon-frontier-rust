// Идиомы bevy ECS: параметры систем содержат богатые `Query<...>`-типы и
// по природе принимают много аргументов — это норма движка, а не
// перегруженная логика. Осознанный allow для clippy.
#![allow(clippy::type_complexity)]
#![allow(clippy::too_many_arguments)]

mod audio;
mod city_life;
mod district_layout;
mod i18n;
mod menu;
mod missions;
mod models;
mod physics;
mod procedural;
mod save;
mod ui;
mod updater;
mod vehicle;
mod weapon_wheel;
mod world_gen;

use vehicle::*;
use world_gen::*;

use bevy::{
    anti_alias::fxaa::Fxaa,
    camera::Hdr,
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::MouseMotion,
    light::Atmosphere,
    light::atmosphere::ScatteringMedium,
    pbr::AtmosphereSettings,
    post_process::bloom::Bloom,
    prelude::*,
    render::view::Msaa,
    window::{CursorGrabMode, CursorOptions},
};
use std::io;

const WORLD_EDGE: f32 = district_layout::WORLD_EDGE;
const NORTH_BEACH_START: f32 = district_layout::NORTH_BEACH_START;
const NORTH_BEACH_WIDTH: f32 = 680.0 / 3.0;
const NORTH_WATER_START: f32 = NORTH_BEACH_START + NORTH_BEACH_WIDTH;
const CITY_GROUND_SIZE: f32 = 830.0;
const NORTH_WATER_DEPTH: f32 = 120.0;
const NORTH_WATER_FAR_EDGE: f32 = NORTH_WATER_START + NORTH_WATER_DEPTH;
/// Дороги и разметка обрываются строго до пляжа: ни метра полотна на
/// песке и тем более в воде.
const ROAD_NORTH_LIMIT: f32 = NORTH_BEACH_START - 3.0;
const ROAD_Z_CENTER: f32 = (ROAD_NORTH_LIMIT - CITY_GROUND_SIZE * 0.5) * 0.5;
const ROAD_Z_SPAN: f32 = ROAD_NORTH_LIMIT + CITY_GROUND_SIZE * 0.5;
const PLAYER_HEADLIGHT_LOCAL_Z: f32 = -2.02;
const PLAYER_TAILLIGHT_LOCAL_Z: f32 = 2.02;
const ROAD_SPACING: f32 = 48.0;
const ROAD_ASPHALT_HALF_WIDTH: f32 = 5.5;
const ROAD_HEIGHT: f32 = 0.04;
// Пересекающиеся поверхности получают разные высоты. Это не маскировка
// z-fighting через polygon offset: у пересекающегося асфальта, разметки,
// тротуаров, бордюров и переходов нет копланарных видимых граней.
const ROAD_NS_Y: f32 = 0.01;
const ROAD_EW_Y: f32 = 0.04;
const LANE_HEIGHT: f32 = 0.02;
const LANE_NS_Y: f32 = 0.045;
const LANE_EW_Y: f32 = 0.08;
const SIDEWALK_HEIGHT: f32 = 0.12;
const SIDEWALK_NS_Y: f32 = 0.045;
const SIDEWALK_EW_Y: f32 = 0.025;
const CURB_HEIGHT: f32 = 0.12;
const CURB_NS_Y: f32 = 0.08;
const CURB_EW_Y: f32 = 0.065;
const CROSSWALK_HEIGHT: f32 = 0.01;
const CROSSWALK_Y: f32 = 0.16;
const BUILDING_HALF: f32 = 14.0;
const MOUSE_SENSITIVITY: f32 = 0.0035;
const PLAYER_GROUND_Y: f32 = 0.9;
const PLAYER_JUMP_SPEED: f32 = 9.9;
const PLAYER_GRAVITY: f32 = 25.0;
const PLAYER_WALK_SPEED: f32 = 5.4;
const PLAYER_RUN_SPEED: f32 = 9.2;
const PUNCH_COOLDOWN: f32 = 0.45;
const MISSION_MARKER_PULSE: f32 = 0.12;
const PLAYER_BODY_RADIUS: f32 = 0.45;

/// На перекрёстке две разметки не должны перекрывать друг друга:
/// пропускаем dash целиком, а не ставим два куба в одну точку.
fn dash_is_at_intersection(d: f32) -> bool {
    if !d.is_finite() {
        return true;
    }
    let nearest_road = (d / ROAD_SPACING).round() * ROAD_SPACING;
    (d - nearest_road).abs() <= ROAD_ASPHALT_HALF_WIDTH + 2.5
}

const WALK_LIMB_SWING: f32 = 0.55;
const RUN_LIMB_SWING: f32 = 0.95;
const DAY_LENGTH_SECONDS: f32 = 240.0;
const STAR_COUNT: usize = 150;
const SPAWN_PLAYER: Vec3 = Vec3::new(2.0, PLAYER_GROUND_Y, 2.0);
/// Полный, но управляемый диапазон обзора: небо сверху и улица снизу.
/// Крайние углы не отрывают персонажа от кадра.
const CAMERA_PITCH_MIN: f32 = -0.65;
const CAMERA_PITCH_MAX: f32 = 0.95;
const CAMERA_GROUND_CLEARANCE: f32 = 0.65;
const CAMERA_LOOK_UP_LIFT: f32 = 3.0;
// Тряска — только небольшой визуальный шейк поверх стабильного rig.
// Позиция камеры при этом не накапливает смещение между кадрами.
const CAMERA_SHAKE_POSITION: f32 = 0.035;
const CAMERA_SHAKE_ROTATION: f32 = 0.008;
/// Короткая пауза после взрыва: камера остаётся у места разрушения,
/// пока видны вспышка и обломки, и только потом героя возвращают на спавн.
const EXPLOSION_RESPAWN_DELAY: f32 = 1.25;
const SPAWN_CAR: Vec3 = Vec3::new(0.0, 0.65, 6.0);

#[derive(Component)]
struct PlayerVisual {
    facing_yaw: f32,
}

#[derive(Component)]
struct CarVisual;

#[derive(Component)]
struct FollowCamera;

#[derive(Component)]
struct MissionMarker;

#[derive(Component)]
struct SunLight;

#[derive(Component)]
struct Star;

#[derive(Component)]
struct Moon;

#[derive(Component)]
struct WheelSpin {
    front: bool,
    /// Колёса машины игрока крутятся от её скорости, NPC — от своей.
    player: bool,
    /// Накопленный угол вращения колеса.
    angle: f32,
}

#[derive(Component)]
struct CarBrakeLight;

#[derive(Component)]
struct CarShell;

#[derive(Component)]
struct PlayerPistol;

#[derive(Component)]
struct PlayerRifle;

#[derive(Component)]
struct PlayerMuzzle;

#[derive(Component)]
struct ServiceMarker {
    phase: f32,
}

/// Твёрдый статичный проп мира: ствол дерева или пальмы, припаркованная
/// машина, сарай, колодец, вышка, валун. Публикуется в `TrafficBodies`,
/// поэтому блокирует и пешехода, и машину игрока наравне со зданиями.
#[derive(Component, Clone, Copy)]
pub(crate) struct StaticProp {
    pub body: physics::Body,
    pub kind: PropKind,
}

/// Виды твёрдых пропов — для аудита коллизий и регрессионных тестов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PropKind {
    Tree,
    Palm,
    ParkedCar,
    Bench,
    Lamp,
    Hut,
    Barn,
    Well,
    Woodpile,
    Haystack,
    WaterTower,
    Stall,
    LifeguardTower,
    Umbrella,
    Rock,
}

#[derive(Component)]
struct CarSmoke;

/// Дым из-под колёс при заносе.
#[derive(Component)]
struct DriftSmoke;

/// Осколок взрыва: баллистическая полёта с авто-деспавном.
#[derive(Component)]
struct Debris {
    velocity: Vec3,
    ttl: f32,
}

#[derive(Component)]
struct ExplosionFlash {
    timer: f32,
    duration: f32,
    max_scale: f32,
}

impl ExplosionFlash {
    fn scale(&self) -> f32 {
        let duration = self.duration.max(0.001);
        let progress = (1.0 - self.timer / duration).clamp(0.0, 1.0);
        1.0 + progress * (self.max_scale.max(1.0) - 1.0)
    }
}

#[derive(Resource)]
struct PaintPalette(Vec<Handle<StandardMaterial>>);

#[derive(Resource)]
struct EffectsAssets {
    flash: Handle<Mesh>,
    flash_mat: Handle<StandardMaterial>,
    debris_mesh: Handle<Mesh>,
    debris_mat: Handle<StandardMaterial>,
}

/// Точки сервиса: (автосервис, оружейный тайник).
const SERVICE_SPRAY: Vec2 = Vec2::new(120.0, -72.0);
const SERVICE_STASH: Vec2 = Vec2::new(-72.0, 120.0);
/// Сельский гараж: починка и сброс розыска прямо в деревне.
const SERVICE_VILLAGE_GARAGE: Vec2 = Vec2::new(85.0, -(WORLD_EDGE + 112.0));
const SPRAY_PRICE: u32 = 250;
const STASH_PRICE: u32 = 200;

/// Трамплины на магистралях и дюнах пляжа.
const RAMP_SPOTS: [Vec2; 6] = [
    Vec2::new(192.0, -96.0),
    Vec2::new(-192.0, 96.0),
    Vec2::new(96.0, 192.0),
    Vec2::new(-96.0, -192.0),
    Vec2::new(60.0, 470.0),
    Vec2::new(-140.0, 545.0),
];

#[derive(Component)]
struct HeadlightFlare;

#[derive(Component)]
struct CarReverseLight;

#[derive(Resource)]
struct VehicleFxLights {
    dim: Handle<StandardMaterial>,
    bright: Handle<StandardMaterial>,
    reverse_off: Handle<StandardMaterial>,
    reverse_on: Handle<StandardMaterial>,
}

#[derive(Component)]
struct Limb {
    phase_offset: f32,
}

#[derive(Resource)]
struct Game {
    player: Vec3,
    car: Vec3,
    yaw: f32,
    speed: f32,
    steering: f32,
    lateral_speed: f32,
    player_facing_yaw: f32,
    player_moving: bool,
    player_running: bool,
    player_vertical_speed: f32,
    player_grounded: bool,
    punch_cooldown: f32,
    started: bool,
    driving: bool,
    paused: bool,
    bloom: bool,
    menu_screen: ui::MenuScreen,
    menu_index: usize,
    settings: ui::GameSettings,
    /// Путь к общему файлу настроек; тесты используют временный файл.
    settings_path: std::path::PathBuf,
    pending_action: Option<ui::MenuAction>,
    pending_adjust: Option<(ui::SettingsRow, i32)>,
    wheel_spin: f32,
    braking: bool,
    shake: f32,
    mission_timer: f32,
    car_health: f32,
    car_max_speed: f32,
    jump_t: f32,
    jump_duration: f32,
    jump_speed: f32,
    service_cooldown: f32,
    explosion_t: f32,
    /// Точка последнего взрыва и остаток ударной волны (сек).
    explosion_at: Vec3,
    explosion_wave: f32,
    /// Отдельное событие искр столкновения. Camera shake к нему не привязан:
    /// удар кулаком или выстрел не может создать взрыв у машины.
    impact_fx: bool,
    impact_at: Vec3,
    /// Остаток паузы перед респавном после взрыва; 0 — респавн не отложен.
    respawn_delay: f32,
    weapon: ui::Weapon,
    mag: u32,
    reload: f32,
    fire_cooldown: f32,
    stage: usize,
    credits: u32,
    world_time: f32,
    buildings: Vec<Vec2>,
    notice: String,
    notice_timer: f32,
    /// Последняя миссия, брифинг которой показан игроку.
    briefed_mission: i32,
    camera_yaw: f32,
    camera_orbit: f32,
    camera_pitch: f32,
    mouse_captured: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            player: SPAWN_PLAYER,
            car: SPAWN_CAR,
            yaw: 0.0,
            speed: 0.0,
            steering: 0.0,
            lateral_speed: 0.0,
            player_facing_yaw: 0.0,
            player_moving: false,
            player_running: false,
            player_vertical_speed: 0.0,
            player_grounded: true,
            punch_cooldown: 0.0,
            started: false,
            driving: false,
            paused: false,
            bloom: true,
            menu_screen: ui::MenuScreen::Main,
            menu_index: 0,
            settings: ui::GameSettings::default(),
            settings_path: std::path::PathBuf::from(save::SETTINGS_FILE_NAME),
            pending_action: None,
            pending_adjust: None,
            wheel_spin: 0.0,
            braking: false,
            shake: 0.0,
            mission_timer: 180.0,
            car_health: 100.0,
            car_max_speed: ui::MAX_CAR_SPEED,
            jump_t: 0.0,
            jump_duration: 0.0,
            jump_speed: 0.0,
            service_cooldown: 0.0,
            explosion_t: 0.0,
            explosion_at: Vec3::ZERO,
            explosion_wave: 0.0,
            impact_fx: false,
            impact_at: Vec3::ZERO,
            respawn_delay: 0.0,
            weapon: ui::Weapon::Fists,
            mag: ui::WEAPON_MAG_SIZE,
            reload: 0.0,
            fire_cooldown: 0.0,
            stage: 0,
            credits: 0,
            world_time: 0.88,
            buildings: Vec::new(),
            notice: String::new(),
            notice_timer: 0.0,
            briefed_mission: -1,
            camera_yaw: 0.0,
            camera_orbit: 0.0,
            camera_pitch: 0.38,
            mouse_captured: false,
        }
    }
}

fn reset_run(game: &mut Game) {
    let buildings = std::mem::take(&mut game.buildings);
    let settings = game.settings;
    let settings_path = game.settings_path.clone();
    *game = Game::default();
    game.buildings = buildings;
    game.settings = settings;
    game.settings_path = settings_path;
    game.bloom = settings.bloom;
    game.world_time = settings.time_of_day.world_time();
    game.mission_timer = missions::mission_timer(0);
    game.started = true;
}

impl Game {
    pub(crate) fn persist_settings(&self) -> io::Result<()> {
        if self.settings_path.as_path() == std::path::Path::new(save::SETTINGS_FILE_NAME) {
            save::save_settings(&self.settings)
        } else {
            save::save_settings_at(&self.settings_path, &self.settings)
        }
    }
}

fn day_phase(world_time: f32) -> f32 {
    world_time.rem_euclid(1.0)
}

fn sun_height(world_time: f32) -> f32 {
    -(day_phase(world_time) * std::f32::consts::TAU).cos()
}

fn night_factor(world_time: f32) -> f32 {
    ((0.05 - sun_height(world_time)) / 0.45).clamp(0.0, 1.0)
}

fn daylight_factor(world_time: f32) -> f32 {
    (1.0 - night_factor(world_time)).clamp(0.0, 1.0)
}

fn advance_clock(world_time: f32, delta_seconds: f32) -> f32 {
    (world_time + delta_seconds / DAY_LENGTH_SECONDS).rem_euclid(1.0)
}

pub(crate) fn clock_label(world_time: f32) -> String {
    let hours = day_phase(world_time) * 24.0;
    let whole = hours.floor() as u32;
    let minutes = ((hours - whole as f32) * 60.0).floor() as u32;
    format!("{:02}:{:02}", whole.min(23), minutes.min(59))
}

fn sun_direction(world_time: f32) -> Vec3 {
    let phase = (day_phase(world_time) - 0.25) * std::f32::consts::TAU;
    Vec3::new(phase.cos() * 0.45, phase.sin(), phase.cos() * 0.89).normalize()
}

fn camera_fov(speed: f32) -> f32 {
    let boost = ui::speed_fill(speed);
    0.88 + boost * 0.16
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CameraRig {
    position: Vec3,
    look_target: Vec3,
}

/// Стабильное состояние камеры без визуального шейка. Отдельный render
/// transform не даёт смещению тряски накапливаться в позиции следования.
#[derive(Clone, Copy)]
struct CameraMotion {
    position: Vec3,
    rotation: Quat,
}

#[derive(Default)]
struct CameraMotionState {
    by_entity: std::collections::HashMap<Entity, CameraMotion>,
}

fn camera_shake_offset(strength: f32, elapsed: f32) -> Vec3 {
    let strength = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if strength == 0.0 {
        return Vec3::ZERO;
    }
    Vec3::new(
        (elapsed * 31.0).sin() * CAMERA_SHAKE_POSITION * strength,
        0.0,
        (elapsed * 37.0).cos() * CAMERA_SHAKE_POSITION * strength,
    )
}

fn camera_shake_rotation(strength: f32, elapsed: f32) -> Quat {
    let strength = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if strength == 0.0 {
        return Quat::IDENTITY;
    }
    Quat::from_euler(
        EulerRot::XYZ,
        (elapsed * 29.0).sin() * CAMERA_SHAKE_ROTATION * strength,
        (elapsed * 23.0).cos() * CAMERA_SHAKE_ROTATION * 0.75 * strength,
        (elapsed * 31.0).sin() * CAMERA_SHAKE_ROTATION * 0.5 * strength,
    )
}

impl CameraMotion {
    fn step(self, desired: CameraRig, blend: f32, shake: f32, elapsed: f32) -> (Self, Vec3, Quat) {
        let blend = if blend.is_finite() {
            blend.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let position = self.position.lerp(desired.position, blend);
        let desired_rotation = Transform::from_translation(position)
            .looking_at(desired.look_target, Vec3::Y)
            .rotation;
        let rotation = self.rotation.slerp(desired_rotation, blend);
        let render_position = position + camera_shake_offset(shake, elapsed);
        let render_rotation = rotation * camera_shake_rotation(shake, elapsed);
        (
            Self { position, rotation },
            render_position,
            render_rotation,
        )
    }
}

/// GTA-like third-person orbit: pitch moves the boom around a stable pivot.
/// At the lower limit the look target rises only a little, so the character
/// stays in frame instead of being replaced by an artificial sky-only view.
fn camera_rig(target: Vec3, yaw: f32, pitch: f32, radius: f32, look_height: f32) -> CameraRig {
    let pitch = pitch.clamp(CAMERA_PITCH_MIN, CAMERA_PITCH_MAX);
    let offset = Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    ) * radius;
    let mut position = target + offset;
    position.y = position.y.max(CAMERA_GROUND_CLEARANCE);
    let look_up_lift = (-pitch).max(0.0) * CAMERA_LOOK_UP_LIFT;
    CameraRig {
        position,
        look_target: target + Vec3::Y * (look_height + look_up_lift),
    }
}

/// Bloom preset tuned to fit into a small VRAM budget together with the sky.
pub(crate) const GAME_BLOOM: Bloom = Bloom {
    intensity: 0.16,
    low_frequency_boost: 0.72,
    low_frequency_boost_curvature: 0.95,
    high_pass_frequency: 1.0,
    prefilter: bevy::post_process::bloom::BloomPrefilter {
        threshold: 0.0,
        threshold_softness: 0.0,
    },
    composite_mode: bevy::post_process::bloom::BloomCompositeMode::EnergyConserving,
    max_mip_dimension: 256,
    scale: Vec2::ONE,
};

/// Compact atmosphere LUTs: the same sky at a fraction of the VRAM.
fn game_atmosphere_settings() -> AtmosphereSettings {
    AtmosphereSettings {
        transmittance_lut_size: UVec2::new(128, 64),
        transmittance_lut_samples: 24,
        multiscattering_lut_size: UVec2::new(16, 16),
        multiscattering_lut_dirs: 32,
        multiscattering_lut_samples: 12,
        sky_view_lut_size: UVec2::new(256, 128),
        sky_view_lut_samples: 12,
        aerial_view_lut_size: UVec3::new(16, 16, 16),
        aerial_view_lut_samples: 6,
        aerial_view_lut_max_distance: 1.6e4,
        sky_max_samples: 10,
        ..Default::default()
    }
}

static RENDER_ERROR_TOTAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Файл диагностики рядом с игрой: критические ошибки и бюджет текстур
/// дублируются сюда, чтобы игрок мог прислать лог без консоли.
fn diag_log_path() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("neon_frontier_diag.log")))
}

fn diag_log_append(path: &std::path::Path, line: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{line}")
}

fn diag_log(line: &str) {
    if let Some(path) = diag_log_path() {
        let _ = diag_log_append(&path, line);
    }
}

/// Ошибки рендера (включая нехватку VRAM) не должны убивать игру: печатаем
/// первые ошибки и затем редкие контрольные, чтобы консоль не заливал
/// поток «ui_material_bind_group is invalid». Истинная причина таких ошибок —
/// исчерпание видеопамяти, поэтому бюджет текстур доказан тестами и отчётом
/// `mem-diag: tex ...` при старте, а не костылями в рендере.
fn survive_render_errors(
    error: &bevy::render::error_handler::RenderError,
    _main_world: &mut World,
    _render_world: &mut World,
) -> bevy::render::error_handler::RenderErrorPolicy {
    use std::sync::atomic::Ordering;
    let total = RENDER_ERROR_TOTAL.fetch_add(1, Ordering::Relaxed) + 1;
    if total <= 50 || total.is_multiple_of(100) {
        diag_log(&format!("render error #{total}: {error:?}"));
    }
    if total <= 3 || total.is_multiple_of(300) {
        error!("mem-diag: render error #{total}: {error:?}");
    }
    bevy::render::error_handler::RenderErrorPolicy::Ignore
}

/// mem-diag: полный список текстур с размерами и весом — по нему видно,
/// какая именно текстура превышает бюджет, если на слабом GPU кончается VRAM.
fn texture_report(images: &Assets<Image>) -> String {
    let mut rows: Vec<(String, u64)> = images
        .iter()
        .map(|(id, image)| {
            let label = image
                .texture_descriptor
                .label
                .map(str::to_string)
                .unwrap_or_else(|| format!("{id:?}"));
            let pixel = image
                .texture_descriptor
                .format
                .block_copy_size(None)
                .unwrap_or(4) as u64;
            let bytes = u64::from(image.width()) * u64::from(image.height()) * pixel;
            (
                format!(
                    "mem-diag: tex {label} {}x{} {:.2} MB",
                    image.width(),
                    image.height(),
                    bytes as f32 / (1024.0 * 1024.0)
                ),
                bytes,
            )
        })
        .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.1));
    let total: u64 = rows.iter().map(|(_, bytes)| bytes).sum();
    let mut report = String::new();
    for (row, _) in &rows {
        report.push_str(row);
        report.push('\n');
    }
    report.push_str(&format!(
        "mem-diag: tex-total {} images, {:.2} MB",
        rows.len(),
        total as f32 / (1024.0 * 1024.0)
    ));
    report
}

/// Одноразовый дамп текстур через пару секунд после старта — к этому моменту
/// растеризованы шрифтовые атласы меню и виден полный бюджет текстур.
fn dump_startup_textures(
    time: Res<Time<Real>>,
    images: Res<Assets<Image>>,
    mut elapsed: Local<f32>,
    mut dumped: Local<bool>,
) {
    if *dumped {
        return;
    }
    *elapsed += time.delta_secs();
    if *elapsed < 2.0 {
        return;
    }
    *dumped = true;
    for line in texture_report(&images).lines() {
        info!("{line}");
        diag_log(line);
    }
}

/// mem-diag: каждая новая текстура в рантайме видна сразу — рост числа
/// страниц шрифтовых атласов невозможно не заметить.
fn watch_new_textures(
    images: Res<Assets<Image>>,
    mut events: MessageReader<AssetEvent<Image>>,
    mut counter: Local<u32>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = event else {
            continue;
        };
        let (label, size) = images.get(*id).map_or_else(
            || (String::from("<gone>"), String::new()),
            |image| {
                let label = image
                    .texture_descriptor
                    .label
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("{id:?}"));
                (label, format!("{}x{}", image.width(), image.height()))
            },
        );
        *counter += 1;
        let line = format!("mem-diag: new texture #{} {label} {size}", *counter);
        info!("{line}");
        diag_log(&line);
    }
}

/// Периодический снимок счётчиков ресурсов — помогает локализовать утечки памяти.
/// Когда фоновое обновление готово — перезапуск новым билдом; до тех пор
/// игра стоит на паузе, а ввод заблокирован.
fn apply_game_update(mut flow: ResMut<updater::UpdateFlow>, mut game: ResMut<Game>) {
    if flow.blocks_input() {
        game.paused = true;
    }
    if flow.stage == updater::UpdateStage::Ready {
        if updater::install_and_restart(&mut flow) {
            return;
        }
        // Не удалось подменить файл — остаёмся в игре и пробуем позже.
        flow.stage = updater::UpdateStage::Idle;
    }
}

fn log_render_stats(
    time: Res<Time<Real>>,
    images: Res<Assets<Image>>,
    materials: Res<Assets<StandardMaterial>>,
    meshes: Res<Assets<Mesh>>,
    entities: Query<Entity>,
    props: Query<&StaticProp>,
    mut accumulator: Local<f32>,
    mut image_events: MessageReader<AssetEvent<Image>>,
    mut counters: Local<(u32, u32)>,
) {
    for event in image_events.read() {
        match event {
            AssetEvent::Added { .. } => counters.0 += 1,
            AssetEvent::Modified { .. } => counters.1 += 1,
            _ => {}
        }
    }
    *accumulator += time.delta_secs();
    if *accumulator < 15.0 {
        return;
    }
    let (added, modified) = *counters;
    *counters = (0, 0);
    *accumulator = 0.0;
    // Стабильные счётчики ассетов и нулевой поток событий текстур —
    // признак отсутствия утечки. Рост любого числа называет виновника.
    // Аудит коллайдеров окружения: деревья/пальмы и припаркованные
    // машины — твёрдые пропы, защищённые от проезда насквозь.
    let (prop_count, prop_wood, prop_cars) =
        props
            .iter()
            .fold((0_usize, 0_usize, 0_usize), |(all, wood, cars), prop| {
                (
                    all + 1,
                    wood + usize::from(matches!(prop.kind, PropKind::Tree | PropKind::Palm)),
                    cars + usize::from(prop.kind == PropKind::ParkedCar),
                )
            });
    info!(
        "mem-diag: images={} materials={} meshes={} entities={} props={} (wood={} cars={}) image_events=+{added}/~{modified}",
        images.len(),
        materials.len(),
        meshes.len(),
        entities.iter().count(),
        prop_count,
        prop_wood,
        prop_cars,
    );
}

fn main() {
    let saved_settings = save::load_settings();
    // Тихое самообновление — всегда, до создания окна и загрузки ресурсов.
    updater::startup_update();
    let mut game = Game::default();
    if let Some(settings) = saved_settings {
        game.settings = settings;
        game.bloom = settings.bloom;
        game.world_time = settings.time_of_day.world_time();
    }
    game.menu_screen = ui::initial_menu_screen(saved_settings);
    App::new()
        .insert_resource(game)
        .insert_resource(bevy::render::error_handler::RenderErrorHandler(
            survive_render_errors,
        ))
        .add_plugins(DefaultPlugins)
        .add_plugins(city_life::CityLifePlugin)
        .add_plugins(audio::GameAudioPlugin)
        .init_resource::<updater::UpdateFlow>()
        .add_systems(
            Update,
            (updater::tick_update_flow, apply_game_update)
                .chain()
                .after(controls),
        )
        .add_plugins(menu::InterfacePlugin)
        .add_plugins(weapon_wheel::WeaponWheelPlugin)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                controls,
                update_sky,
                update_world,
                update_vehicle_fx,
                service_points,
                vehicle_effects,
                bob_service_markers,
                update_player_weapon,
                log_render_stats,
            )
                .chain(),
        )
        .add_systems(Update, (dump_startup_textures, watch_new_textures))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
    mut scattering_media: ResMut<Assets<ScatteringMedium>>,
    mut game: ResMut<Game>,
) {
    // Единый набор шрифтов на всю игру — единственный источник текста.
    commands.insert_resource(ui::UiFonts::install(&mut fonts));
    // Иконка звезды розыска — одна процедурная текстура на весь HUD.
    let wanted_star = images.add(procedural::wanted_star_icon());
    commands.insert_resource(menu::UiIcons { star: wanted_star });
    info!(
        "mem-diag: локализация проверена: {} строк",
        ui::validate_localization()
    );
    let cube = meshes.add(Cuboid::default());
    let surfaces = procedural::add_surface_textures(&mut images);
    let ground = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.66, 0.60),
        base_color_texture: Some(surfaces.ground.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(240.0)),
        perceptual_roughness: 0.98,
        ..default()
    });
    let asphalt = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.54, 0.62),
        base_color_texture: Some(surfaces.asphalt.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(15.0, 300.0)),
        // Мокрый асфальт: тёмное полотно ловит отблески витрин
        // и вывесок (однократная настройка материала, без циклов).
        metallic: 0.32,
        perceptual_roughness: 0.34,
        ..default()
    });
    let stripe = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.65, 0.18),
        emissive: LinearRgba::rgb(0.18, 0.09, 0.02),
        perceptual_roughness: 0.72,
        ..default()
    });
    let sidewalk = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.78, 0.82),
        base_color_texture: Some(surfaces.pavement.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(32.0, 5.0)),
        metallic: 0.08,
        perceptual_roughness: 0.88,
        ..default()
    });
    let curb = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.54, 0.58),
        perceptual_roughness: 0.78,
        ..default()
    });
    let crosswalk = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.84, 0.85),
        emissive: LinearRgba::rgb(0.04, 0.06, 0.07),
        perceptual_roughness: 0.82,
        ..default()
    });
    // Фасады по районам: тёмные башни даунтауна, плоские склады, тёплые
    // жилые дома и светлая набережная.
    let district_palette: [(&str, Color, f32, f32); 8] = [
        ("downtown-a", Color::srgb(0.26, 0.31, 0.38), 0.42, 0.46),
        ("downtown-b", Color::srgb(0.20, 0.25, 0.34), 0.48, 0.42),
        ("industrial-a", Color::srgb(0.38, 0.39, 0.40), 0.08, 0.78),
        ("industrial-b", Color::srgb(0.31, 0.34, 0.36), 0.08, 0.80),
        ("residential-a", Color::srgb(0.66, 0.50, 0.40), 0.03, 0.78),
        ("residential-b", Color::srgb(0.58, 0.44, 0.36), 0.03, 0.80),
        ("waterfront-a", Color::srgb(0.72, 0.78, 0.80), 0.12, 0.58),
        ("waterfront-b", Color::srgb(0.60, 0.72, 0.76), 0.12, 0.56),
    ];
    let facade_scales = [
        Vec2::new(3.0, 4.6),
        Vec2::new(4.4, 5.4),
        Vec2::new(5.2, 3.0),
        Vec2::new(4.2, 3.2),
    ];
    let district_materials: Vec<_> = district_palette
        .into_iter()
        .enumerate()
        .map(|(index, (_, color, metallic, roughness))| {
            materials.add(StandardMaterial {
                base_color: color,
                base_color_texture: Some(surfaces.facade.clone()),
                uv_transform: bevy::math::Affine2::from_scale(
                    facade_scales[index % facade_scales.len()],
                ),
                metallic,
                perceptual_roughness: roughness,
                ..default()
            })
        })
        .collect();
    let building_trim_mesh = meshes.add(Cuboid::new(0.28, 1.0, 0.28));
    let building_trim_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.30, 0.38),
        metallic: 0.72,
        perceptual_roughness: 0.28,
        ..default()
    });
    let roof_prop_mesh = meshes.add(Cuboid::new(1.6, 1.0, 1.6));
    let roof_tank_mesh = meshes.add(Cylinder::new(1.1, 1.9));
    let antenna_mesh = meshes.add(Cuboid::new(0.16, 4.4, 0.16));
    let roof_prop_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.35, 0.42),
        metallic: 0.55,
        perceptual_roughness: 0.55,
        ..default()
    });
    let antenna_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.20, 0.26),
        metallic: 0.75,
        perceptual_roughness: 0.35,
        ..default()
    });
    let storefront_mesh = meshes.add(Cuboid::new(1.0, 0.24, 0.22));
    let storefront_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.72, 0.32),
            emissive: LinearRgba::rgb(3.2, 1.9, 0.55),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.86, 1.0),
            emissive: LinearRgba::rgb(0.45, 2.6, 3.9),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.42, 0.72),
            emissive: LinearRgba::rgb(3.6, 0.7, 1.9),
            ..default()
        }),
    ];
    let body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.38, 0.58),
        metallic: 0.72,
        perceptual_roughness: 0.24,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.14, 0.20),
        metallic: 0.65,
        perceptual_roughness: 0.12,
        ..default()
    });
    let rubber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.035, 0.04, 0.045),
        perceptual_roughness: 0.92,
        ..default()
    });
    let headlight = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.82),
        emissive: LinearRgba::rgb(6.0, 5.2, 3.6),
        ..default()
    });
    let taillight = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.045, 0.035),
        emissive: LinearRgba::rgb(2.4, 0.035, 0.02),
        ..default()
    });
    let brake_glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.10, 0.06),
        emissive: LinearRgba::rgb(7.5, 0.22, 0.12),
        ..default()
    });
    let reverse_off = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.34, 0.36),
        perceptual_roughness: 0.55,
        ..default()
    });
    let reverse_on = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.90),
        emissive: LinearRgba::rgb(4.4, 4.4, 3.8),
        ..default()
    });
    commands.insert_resource(VehicleFxLights {
        dim: taillight.clone(),
        bright: brake_glow.clone(),
        reverse_off: reverse_off.clone(),
        reverse_on: reverse_on.clone(),
    });
    let player_mat = materials.add(Color::srgb(0.94, 0.61, 0.22));
    let skin_mat = materials.add(Color::srgb(0.96, 0.78, 0.62));
    let marker_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.03, 0.7, 0.95),
        emissive: LinearRgba::rgb(0.0, 3.0, 5.0),
        ..default()
    });
    let star_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(7.0, 7.4, 8.6),
        ..default()
    });

    commands.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(ground),
        Transform::from_xyz(0.0, -0.25, 0.0).with_scale(Vec3::new(
            CITY_GROUND_SIZE,
            0.5,
            CITY_GROUND_SIZE,
        )),
    ));
    for n in -8..=8 {
        let c = n as f32 * ROAD_SPACING;
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(asphalt.clone()),
            Transform::from_xyz(c, ROAD_NS_Y, ROAD_Z_CENTER).with_scale(Vec3::new(
                11.0,
                ROAD_HEIGHT,
                ROAD_Z_SPAN,
            )),
        ));
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(asphalt.clone()),
            Transform::from_xyz(0.0, ROAD_EW_Y, c).with_scale(Vec3::new(
                CITY_GROUND_SIZE,
                ROAD_HEIGHT,
                11.0,
            )),
        ));
        // Разметка — только на магистральных улицах, чтобы город оставался лёгким.
        if n % 4 == 0 {
            for dash in -33..=33 {
                let d = dash as f32 * 12.0;
                if d > ROAD_NORTH_LIMIT || dash_is_at_intersection(d) {
                    continue;
                }
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stripe.clone()),
                    Transform::from_xyz(c, LANE_NS_Y, d).with_scale(Vec3::new(
                        0.18,
                        LANE_HEIGHT,
                        5.0,
                    )),
                ));
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stripe.clone()),
                    Transform::from_xyz(d, LANE_EW_Y, c).with_scale(Vec3::new(
                        5.0,
                        LANE_HEIGHT,
                        0.18,
                    )),
                ));
            }
        }
    }

    let sidewalk_mesh = meshes.add(Cuboid::new(ROAD_Z_SPAN, SIDEWALK_HEIGHT, 1.8));
    let side_curb_mesh = meshes.add(Cuboid::new(ROAD_Z_SPAN, CURB_HEIGHT, 0.18));
    let crosswalk_x_mesh = meshes.add(Cuboid::new(0.42, CROSSWALK_HEIGHT, 6.2));
    let crosswalk_z_mesh = meshes.add(Cuboid::new(6.2, CROSSWALK_HEIGHT, 0.42));
    for road in -8..=8 {
        let c = road as f32 * ROAD_SPACING;
        for side in [-1.0, 1.0] {
            commands.spawn((
                Mesh3d(sidewalk_mesh.clone()),
                MeshMaterial3d(sidewalk.clone()),
                Transform::from_xyz(c + side * 7.2, SIDEWALK_NS_Y, 0.0),
            ));
            commands.spawn((
                Mesh3d(sidewalk_mesh.clone()),
                MeshMaterial3d(sidewalk.clone()),
                Transform::from_xyz(0.0, SIDEWALK_EW_Y, c + side * 7.2)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
            commands.spawn((
                Mesh3d(side_curb_mesh.clone()),
                MeshMaterial3d(curb.clone()),
                Transform::from_xyz(c + side * 5.9, CURB_NS_Y, 0.0),
            ));
            commands.spawn((
                Mesh3d(side_curb_mesh.clone()),
                MeshMaterial3d(curb.clone()),
                Transform::from_xyz(0.0, CURB_EW_Y, c + side * 5.9)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }
    for intersection_x in [-96.0, 0.0, 96.0] {
        for intersection_z in [-96.0, 0.0, 96.0] {
            for offset in [-3.3, -1.1, 1.1, 3.3] {
                for side in [-1.0, 1.0] {
                    commands.spawn((
                        Mesh3d(crosswalk_x_mesh.clone()),
                        MeshMaterial3d(crosswalk.clone()),
                        Transform::from_xyz(
                            intersection_x + offset,
                            CROSSWALK_Y,
                            intersection_z + side * 8.0,
                        ),
                    ));
                    commands.spawn((
                        Mesh3d(crosswalk_z_mesh.clone()),
                        MeshMaterial3d(crosswalk.clone()),
                        Transform::from_xyz(
                            intersection_x + side * 8.0,
                            CROSSWALK_Y,
                            intersection_z + offset,
                        ),
                    ));
                }
            }
        }
    }

    let lot_kit = world_gen::OpenLotKit::new(&mut meshes, &mut materials);
    let plaza = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.34, 0.40),
        perceptual_roughness: 0.9,
        ..default()
    });
    let parking = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.15, 0.18),
        perceptual_roughness: 0.95,
        ..default()
    });
    for x in district_layout::GRID_MIN..=district_layout::GRID_MAX {
        for z in district_layout::GRID_MIN..=district_layout::GRID_MAX {
            let px = x as f32 * ROAD_SPACING + ROAD_SPACING * 0.5;
            let pz = z as f32 * ROAD_SPACING + ROAD_SPACING * 0.5;
            let lot = district_layout::lot_at_grid(x, z).expect("bounded city grid");
            let (half_x, half_z) = match lot.kind {
                district_layout::LotKind::Park => continue,
                district_layout::LotKind::Plaza | district_layout::LotKind::Parking => {
                    // Открытые пространства оживают: парковки с машинами
                    // и разметкой, скверы с газоном, деревьями и фонарями.
                    let tile = if matches!(lot.kind, district_layout::LotKind::Parking) {
                        parking.clone()
                    } else {
                        plaza.clone()
                    };
                    commands.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(tile),
                        Transform::from_xyz(px, 0.02, pz).with_scale(Vec3::new(38.0, 0.04, 38.0)),
                    ));
                    lot_kit.dress(&mut commands, &lot);
                    continue;
                }
                district_layout::LotKind::Building { half_x, half_z } => (half_x, half_z),
            };
            let height = district_layout::building_height(x, z);
            let district_offset = match lot.district {
                district_layout::District::Downtown => 0,
                district_layout::District::Industrial => 2,
                district_layout::District::Residential => 4,
                district_layout::District::Waterfront => 6,
            };
            let tint = ((x + 8) + 3 * (z + 8)).rem_euclid(2) as usize;
            let facade = district_materials[district_offset + tint].clone();
            game.buildings.push(Vec2::new(px, pz));
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(facade.clone()),
                Transform::from_xyz(px, height / 2.0, pz).with_scale(Vec3::new(
                    half_x * 2.0,
                    height,
                    half_z * 2.0,
                )),
            ));
            if lot.district == district_layout::District::Downtown {
                // Башни даунтауна: угловые рёбра и антенны на крышах.
                for trim_x in [-1.0, 1.0] {
                    for trim_z in [-1.0, 1.0] {
                        commands.spawn((
                            Mesh3d(building_trim_mesh.clone()),
                            MeshMaterial3d(building_trim_material.clone()),
                            Transform::from_xyz(
                                px + trim_x * (half_x - 0.05),
                                height / 2.0,
                                pz + trim_z * (half_z - 0.05),
                            )
                            .with_scale(Vec3::new(1.0, height, 1.0)),
                        ));
                    }
                }
                commands.spawn((
                    Mesh3d(roof_tank_mesh.clone()),
                    MeshMaterial3d(roof_prop_material.clone()),
                    Transform::from_xyz(px, height + 1.2, pz),
                ));
                commands.spawn((
                    Mesh3d(antenna_mesh.clone()),
                    MeshMaterial3d(antenna_material.clone()),
                    Transform::from_xyz(px + half_x * 0.7, height + 2.2, pz + half_z * 0.7),
                ));
            }
            if lot.district == district_layout::District::Industrial {
                // Склады: широкие погрузочные ворота и вентиляция.
                commands.spawn((
                    Mesh3d(storefront_mesh.clone()),
                    MeshMaterial3d(building_trim_material.clone()),
                    Transform::from_xyz(px, 1.4, pz - half_z - 0.12).with_scale(Vec3::new(
                        half_x * 1.1,
                        2.6,
                        1.0,
                    )),
                ));
                commands.spawn((
                    Mesh3d(roof_prop_mesh.clone()),
                    MeshMaterial3d(roof_prop_material.clone()),
                    Transform::from_xyz(px + half_x * 0.3, height + 0.5, pz),
                ));
            } else {
                // Витрины на первом этаже — кроме складов.
                let store =
                    ((x + 8) + (z + 8)).rem_euclid(storefront_materials.len() as i32) as usize;
                for (side_x, side_z, width) in [(0.0, -1.0, half_x * 1.5), (0.0, 1.0, half_x * 1.5)]
                {
                    commands.spawn((
                        Mesh3d(storefront_mesh.clone()),
                        MeshMaterial3d(storefront_materials[store].clone()),
                        Transform::from_xyz(
                            px + side_x * (half_x + 0.12),
                            2.3,
                            pz + side_z * (half_z + 0.12),
                        )
                        .with_scale(Vec3::new(width, 1.0, 1.0)),
                    ));
                }
                if lot.district == district_layout::District::Residential {
                    // Балконы жилых кварталов.
                    commands.spawn((
                        Mesh3d(roof_prop_mesh.clone()),
                        MeshMaterial3d(roof_prop_material.clone()),
                        Transform::from_xyz(px, 3.4, pz + half_z + 0.18).with_scale(Vec3::new(
                            half_x * 0.8,
                            0.24,
                            0.5,
                        )),
                    ));
                }
            }
        }
    }

    // Палитра красок для автосервиса.
    let palette: Vec<_> = [
        Color::srgb(0.80, 0.16, 0.14),
        Color::srgb(0.12, 0.42, 0.78),
        Color::srgb(0.92, 0.72, 0.16),
        Color::srgb(0.20, 0.62, 0.36),
        Color::srgb(0.58, 0.24, 0.72),
        Color::srgb(0.90, 0.90, 0.92),
    ]
    .into_iter()
    .map(|color| {
        materials.add(StandardMaterial {
            base_color: color,
            metallic: 0.62,
            perceptual_roughness: 0.30,
            ..default()
        })
    })
    .collect();
    commands.insert_resource(PaintPalette(palette));

    // Дым из капота и материал вспышки взрыва.
    let smoke_mesh = meshes.add(Sphere::new(1.0));
    let smoke_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.35, 0.35, 0.36, 0.55),
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        perceptual_roughness: 1.0,
        ..default()
    });
    let flash_mesh = meshes.add(Sphere::new(1.0));
    let flash_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.62, 0.18),
        emissive: LinearRgba::rgb(9.0, 4.0, 0.8),
        ..default()
    });
    commands.spawn((
        Mesh3d(smoke_mesh.clone()),
        MeshMaterial3d(smoke_material.clone()),
        Transform::from_translation(game.car + Vec3::new(0.0, 1.35, -1.2)),
        Visibility::Hidden,
        CarSmoke,
    ));
    let debris_mesh = meshes.add(Cuboid::new(0.28, 0.18, 0.24));
    let debris_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.14, 0.13),
        perceptual_roughness: 0.85,
        ..default()
    });
    commands.insert_resource(EffectsAssets {
        flash: flash_mesh,
        flash_mat: flash_material,
        debris_mesh,
        debris_mat,
    });
    // Дым заноса следует за машиной и включается на сносе.
    commands.spawn((
        Mesh3d(smoke_mesh.clone()),
        MeshMaterial3d(smoke_material.clone()),
        Transform::from_translation(game.car + Vec3::new(0.0, 0.55, 1.9)),
        Visibility::Hidden,
        DriftSmoke,
    ));

    // Точки сервиса: светящиеся маркеры над автосервисом и тайником.
    let service_mesh = meshes.add(Cylinder::new(1.6, 5.2));
    let service_glow = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.86, 0.52),
            emissive: LinearRgba::rgb(0.2, 3.0, 1.2),
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.62, 0.16),
            emissive: LinearRgba::rgb(3.2, 1.8, 0.2),
            ..default()
        }),
    ];
    for (index, spot) in [SERVICE_SPRAY, SERVICE_STASH, SERVICE_VILLAGE_GARAGE]
        .into_iter()
        .enumerate()
    {
        commands.spawn((
            Mesh3d(service_mesh.clone()),
            MeshMaterial3d(service_glow[index % service_glow.len()].clone()),
            Transform::from_xyz(spot.x, 2.6, spot.y),
            ServiceMarker {
                phase: index as f32 * 2.1,
            },
        ));
    }

    // Трамплины на магистралях.
    let ramp_mesh = meshes.add(Cuboid::new(5.2, 0.35, 7.0));
    let ramp_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.42, 0.16),
        metallic: 0.35,
        perceptual_roughness: 0.55,
        ..default()
    });
    for spot in RAMP_SPOTS {
        commands.spawn((
            Mesh3d(ramp_mesh.clone()),
            MeshMaterial3d(ramp_material.clone()),
            Transform::from_xyz(spot.x, 0.18, spot.y).with_rotation(Quat::from_rotation_x(-0.18)),
        ));
    }

    debug_assert_eq!(
        game.buildings.len(),
        district_layout::city_lots()
            .iter()
            .filter(|lot| matches!(lot.kind, district_layout::LotKind::Building { .. }))
            .count(),
        "game.buildings рассинхронизирован с раскладкой города"
    );
    spawn_world_boundaries(&mut commands, &mut meshes, &mut materials);
    spawn_village(&mut commands, &mut meshes, &mut materials);

    let human = models::HumanMeshes::new(&mut meshes);
    commands
        .spawn((
            Transform::from_translation(game.player),
            Visibility::default(),
            PlayerVisual {
                facing_yaw: game.player_facing_yaw,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(human.torso.clone()),
                MeshMaterial3d(player_mat.clone()),
                Transform::from_xyz(0.0, 0.30, 0.0),
            ));
            parent.spawn((
                Mesh3d(human.head.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, 0.85, 0.0),
            ));
            parent.spawn((
                Mesh3d(human.hair.clone()),
                MeshMaterial3d(rubber.clone()),
                Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::new(1.0, 0.62, 1.0)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent
                    .spawn((
                        Transform::from_xyz(side * 0.36, 0.52, 0.0),
                        Visibility::default(),
                        Limb {
                            phase_offset: if side < 0.0 {
                                0.0
                            } else {
                                std::f32::consts::PI
                            },
                        },
                    ))
                    .with_children(|arm| {
                        arm.spawn((
                            Mesh3d(human.arm.clone()),
                            MeshMaterial3d(player_mat.clone()),
                            Transform::from_xyz(0.0, -0.28, 0.0),
                        ));
                    });
            }
            for side in [-1.0_f32, 1.0] {
                parent
                    .spawn((
                        Transform::from_xyz(side * 0.15, -0.05, 0.0),
                        Visibility::default(),
                        Limb {
                            phase_offset: if side < 0.0 {
                                std::f32::consts::PI
                            } else {
                                0.0
                            },
                        },
                    ))
                    .with_children(|leg| {
                        leg.spawn((
                            Mesh3d(human.leg.clone()),
                            MeshMaterial3d(glass.clone()),
                            Transform::from_xyz(0.0, -0.37, 0.0),
                        ));
                    });
            }
            let pistol_grip = meshes.add(Cuboid::new(0.07, 0.14, 0.09));
            let pistol_slide = meshes.add(Cuboid::new(0.075, 0.10, 0.30));
            let muzzle_mesh = meshes.add(Sphere::new(0.09));
            let pistol_metal = materials.add(StandardMaterial {
                base_color: Color::srgb(0.09, 0.10, 0.12),
                metallic: 0.82,
                perceptual_roughness: 0.32,
                ..default()
            });
            let muzzle_glow = materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.82, 0.42),
                emissive: LinearRgba::rgb(11.0, 6.2, 1.6),
                ..default()
            });
            let rifle_body = meshes.add(Cuboid::new(0.075, 0.11, 0.62));
            let rifle_barrel = meshes.add(Cuboid::new(0.045, 0.045, 0.34));
            let rifle_stock = meshes.add(Cuboid::new(0.07, 0.13, 0.18));
            let rifle_mag = meshes.add(Cuboid::new(0.055, 0.17, 0.09));
            parent
                .spawn((
                    Transform::from_xyz(0.42, 0.28, 0.22),
                    Visibility::Hidden,
                    PlayerRifle,
                ))
                .with_children(|gun| {
                    gun.spawn((
                        Mesh3d(rifle_body),
                        MeshMaterial3d(pistol_metal.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.10),
                    ));
                    gun.spawn((
                        Mesh3d(rifle_barrel),
                        MeshMaterial3d(pistol_metal.clone()),
                        Transform::from_xyz(0.0, 0.02, 0.52),
                    ));
                    gun.spawn((
                        Mesh3d(rifle_stock),
                        MeshMaterial3d(pistol_metal.clone()),
                        Transform::from_xyz(0.0, -0.03, -0.28),
                    ));
                    gun.spawn((
                        Mesh3d(rifle_mag),
                        MeshMaterial3d(pistol_metal.clone()),
                        Transform::from_xyz(0.0, -0.16, 0.12),
                    ));
                });
            parent
                .spawn((
                    Transform::from_xyz(0.42, 0.26, 0.16),
                    Visibility::Hidden,
                    PlayerPistol,
                ))
                .with_children(|gun| {
                    gun.spawn((
                        Mesh3d(pistol_grip),
                        MeshMaterial3d(pistol_metal.clone()),
                        Transform::from_xyz(0.0, -0.10, -0.05)
                            .with_rotation(Quat::from_rotation_x(0.35)),
                    ));
                    gun.spawn((
                        Mesh3d(pistol_slide),
                        MeshMaterial3d(pistol_metal),
                        Transform::from_xyz(0.0, 0.02, 0.10),
                    ));
                    gun.spawn((
                        Mesh3d(muzzle_mesh),
                        MeshMaterial3d(muzzle_glow),
                        Transform::from_xyz(0.0, 0.02, 0.30),
                        Visibility::Hidden,
                        PlayerMuzzle,
                    ));
                });
        });

    let car_meshes = models::CarMeshes::new(&mut meshes);
    commands
        .spawn((
            Transform::from_translation(game.car),
            Visibility::default(),
            CarVisual,
        ))
        .with_children(|parent| {
            models::spawn_car_body(
                parent,
                &car_meshes,
                body.clone(),
                glass.clone(),
                rubber.clone(),
                rubber.clone(),
                roof_prop_material.clone(),
                headlight.clone(),
                taillight.clone(),
                true,
                1.0,
                crate::models::CarStyle::Sport,
            );
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(taillight.clone()),
                    Transform::from_xyz(side * 0.62, 0.10, PLAYER_TAILLIGHT_LOCAL_Z)
                        .with_scale(Vec3::new(0.34, 0.16, 0.10)),
                    CarBrakeLight,
                ));
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(reverse_off.clone()),
                    Transform::from_xyz(side * 0.30, 0.10, PLAYER_TAILLIGHT_LOCAL_Z + 0.01)
                        .with_scale(Vec3::new(0.22, 0.10, 0.10)),
                    CarReverseLight,
                ));
                parent.spawn((
                    SpotLight {
                        color: Color::srgb(1.0, 0.95, 0.84),
                        intensity: 0.0,
                        range: 46.0,
                        outer_angle: 0.62,
                        inner_angle: 0.34,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(side * 0.62, 0.24, PLAYER_HEADLIGHT_LOCAL_Z - 0.30)
                        .with_rotation(Quat::from_rotation_x(-0.14)),
                    HeadlightFlare,
                ));
            }
        });

    commands.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(marker_mat),
        PointLight {
            color: Color::srgb(0.15, 0.72, 1.0),
            intensity: 850.0,
            range: 20.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(missions::current_target(0))
            .with_scale(mission_marker_scale(0.0)),
        MissionMarker,
    ));
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.82, 0.89, 1.0),
            illuminance: 11_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_translation(sun_direction(game.world_time) * 120.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        SunLight,
    ));
    let moon_mesh = meshes.add(Sphere::new(1.0));
    let moon_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.95, 1.0),
        emissive: LinearRgba::rgb(2.6, 2.9, 3.6),
        perceptual_roughness: 0.85,
        ..default()
    });
    commands.spawn((
        Mesh3d(moon_mesh),
        MeshMaterial3d(moon_material),
        Transform::from_xyz(0.0, 620.0, -680.0).with_scale(Vec3::splat(46.0)),
        Visibility::Hidden,
        Moon,
    ));
    let scattering_medium = scattering_media.add(ScatteringMedium::earth(128, 64));
    commands.spawn(Atmosphere::earth(scattering_medium));
    // Чёткие тени солнца: карта 2048 — вопрос пары мегабайт, а не VRAM-ома
    // (истинная причина OOM — шрифтовые атласы, см. AGENTS.md).
    commands.insert_resource(bevy::light::DirectionalLightShadowMap { size: 2048 });
    for index in 0..STAR_COUNT {
        let step = index as f32;
        let azimuth = step * 2.399_963;
        let elevation = 0.05 + (step * 0.618_034).fract() * 0.95;
        let horizontal = 320.0 * (1.0 - elevation).sqrt();
        let size = 1.4 + (step * 0.372_1).fract() * 2.0;
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(star_mat.clone()),
            Transform::from_xyz(
                azimuth.cos() * horizontal,
                40.0 + elevation * 220.0,
                azimuth.sin() * horizontal,
            )
            .with_scale(Vec3::splat(size)),
            Visibility::Hidden,
            Star,
        ));
    }
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Fxaa::default(),
        Hdr,
        game_atmosphere_settings(),
        // Neutral PBR keeps daylight and paint natural without another LUT texture.
        Tonemapping::KhronosPbrNeutral,
        GAME_BLOOM,
        DistanceFog {
            color: Color::srgb(0.035, 0.06, 0.10),
            directional_light_color: Color::srgba(0.35, 0.55, 0.80, 0.18),
            directional_light_exponent: 12.0,
            falloff: FogFalloff::from_visibility_colors(
                190.0,
                Color::srgb(0.04, 0.06, 0.10),
                Color::srgb(0.10, 0.15, 0.22),
            ),
        },
        Transform::from_xyz(0.0, 6.0, 14.0).looking_at(game.player, Vec3::Y),
        FollowCamera,
    ));
}

/// Shift Lock (Roblox-style): the character always faces the camera.
fn facing_yaw_with_shift_lock(
    shift_lock: bool,
    camera_yaw: f32,
    movement_yaw: Option<f32>,
    current: f32,
) -> f32 {
    if shift_lock {
        camera_yaw
    } else {
        movement_yaw.unwrap_or(current)
    }
}

fn walk_direction(horizontal: f32, forward: f32, yaw: f32) -> Vec3 {
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let ahead = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    (right * horizontal + ahead * forward).normalize_or_zero()
}

fn facing_yaw(direction: Vec3) -> Option<f32> {
    if direction.length_squared() > 1.0e-6 {
        Some(direction.x.atan2(direction.z))
    } else {
        None
    }
}

fn limb_swing(phase: f32, offset: f32, amplitude: f32, moving: bool) -> f32 {
    if moving {
        (phase + offset).sin() * amplitude
    } else {
        0.0
    }
}

fn integrate_jump(
    y: f32,
    vertical_speed: f32,
    grounded: bool,
    jump_pressed: bool,
    dt: f32,
) -> (f32, f32, bool) {
    let mut speed = vertical_speed;
    let mut is_grounded = grounded;
    if is_grounded && jump_pressed {
        speed = PLAYER_JUMP_SPEED;
        is_grounded = false;
    }
    if !is_grounded {
        speed -= PLAYER_GRAVITY * dt;
        let next_y = y + speed * dt;
        if next_y <= PLAYER_GROUND_Y {
            return (PLAYER_GROUND_Y, 0.0, true);
        }
        return (next_y, speed, false);
    }
    (PLAYER_GROUND_Y, 0.0, true)
}

fn mission_marker_scale(elapsed_secs: f32) -> Vec3 {
    let pulse = 1.0 + (elapsed_secs * 2.2).sin() * MISSION_MARKER_PULSE;
    Vec3::new(1.1, 2.6, 1.1) * pulse
}

fn mission_marker_light_intensity(elapsed_secs: f32) -> f32 {
    850.0 + (elapsed_secs * 2.2).sin() * 250.0
}

fn snapshot_from_game(game: &Game) -> save::Snapshot {
    save::Snapshot {
        player: game.player,
        car: game.car,
        yaw: game.yaw,
        speed: game.speed,
        steering: game.steering,
        lateral_speed: game.lateral_speed,
        player_facing_yaw: game.player_facing_yaw,
        player_moving: game.player_moving,
        player_running: game.player_running,
        player_vertical_speed: game.player_vertical_speed,
        player_grounded: game.player_grounded,
        punch_cooldown: game.punch_cooldown,
        camera_yaw: game.camera_yaw,
        camera_orbit: game.camera_orbit,
        camera_pitch: game.camera_pitch,
        stage: game.stage,
        credits: game.credits,
        driving: game.driving,
        car_health: game.car_health,
        mag: game.mag,
        world_time: game.world_time,
        world: city_life::WorldSnapshot::default(),
    }
}

fn save_game(game: &Game, world: &city_life::WorldSnapshot) -> io::Result<()> {
    // Ручное сохранение тоже фиксирует актуальные настройки, включая
    // изменения, сделанные горячими клавишами.
    game.persist_settings()?;
    let mut snapshot = snapshot_from_game(game);
    snapshot.world = world.clone();
    save::save_snapshot(&snapshot)
}

fn load_game(
    game: &mut Game,
    probe: &mut city_life::PlayerProbe,
    restore: &mut city_life::WorldRestore,
) -> io::Result<()> {
    let snapshot = save::load_snapshot()?;
    let stage = snapshot.stage;
    if collides(
        Vec2::new(snapshot.player.x, snapshot.player.z),
        PLAYER_BODY_RADIUS,
        &game.buildings,
    ) || collides_vehicle(
        Vec2::new(snapshot.car.x, snapshot.car.z),
        snapshot.yaw,
        &game.buildings,
    ) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Save position or progress is outside the supported game state",
        ));
    }
    game.player = snapshot.player;
    game.car = snapshot.car;
    game.yaw = snapshot.yaw;
    game.speed = snapshot.speed;
    game.steering = snapshot.steering;
    game.lateral_speed = snapshot.lateral_speed;
    game.player_facing_yaw = snapshot.player_facing_yaw;
    game.player_moving = snapshot.player_moving;
    game.player_running = snapshot.player_running;
    game.player_vertical_speed = snapshot.player_vertical_speed;
    game.player_grounded = snapshot.player_grounded;
    game.punch_cooldown = snapshot.punch_cooldown;
    game.stage = stage;
    game.mission_timer = missions::mission_timer(stage);
    game.credits = snapshot.credits;
    game.car_health = snapshot.car_health;
    game.mag = snapshot.mag;
    game.reload = 0.0;
    game.driving = snapshot.driving;
    game.paused = false;
    game.respawn_delay = 0.0;
    game.impact_fx = false;
    game.bloom = game.settings.bloom;
    game.world_time = snapshot.world_time;
    game.camera_yaw = snapshot.camera_yaw;
    game.camera_orbit = snapshot.camera_orbit;
    game.camera_pitch = snapshot.camera_pitch;
    game.mouse_captured = false;
    game.notice = i18n::t(game.settings.language, i18n::Message::NoticeLoaded).to_string();
    game.notice_timer = 3.0;
    probe.health = snapshot.world.health.clamp(0.0, 100.0);
    probe.position = if game.driving { game.car } else { game.player };
    probe.in_vehicle = game.driving;
    probe.vehicle_position = game.car;
    probe.forward = if game.driving {
        vehicle_forward(game.yaw)
    } else {
        walk_direction(0.0, 1.0, game.camera_yaw)
    };
    restore.0 = Some(snapshot.world.clone());
    Ok(())
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut cursor_options: Single<&mut CursorOptions>,
    time: Res<Time>,
    traffic: Res<city_life::TrafficBodies>,
    world: Res<city_life::WorldState>,
    mut probe: ResMut<city_life::PlayerProbe>,
    mut restore: ResMut<city_life::WorldRestore>,
    mut hijack_request: ResMut<city_life::HijackRequest>,
    update_flow: Res<updater::UpdateFlow>,
    bandit_status: Res<city_life::BanditStatus>,
    mut audio_cues: ResMut<audio::AudioCue>,
    mut wheel_state: ResMut<weapon_wheel::WheelState>,
    mut game: ResMut<Game>,
) {
    if !game.started {
        cursor_options.visible = true;
        cursor_options.grab_mode = CursorGrabMode::None;
        return;
    }
    if update_flow.blocks_input() {
        // Идёт обновление: все горячие клавиши (F5/F9/Esc/LКМ и боевые)
        // жёстко заблокированы до перезапуска.
        cursor_options.visible = true;
        cursor_options.grab_mode = CursorGrabMode::None;
        return;
    }

    let mut attack_pressed = false;
    if mouse_buttons.just_pressed(MouseButton::Left) && game.started && !game.paused {
        if !game.mouse_captured {
            game.mouse_captured = true;
        } else {
            // ЛКМ — универсальная атака: выстрел с оружием или удар кулаком.
            attack_pressed = true;
        }
    }
    if game.paused || wheel_state.open {
        game.mouse_captured = false;
    }
    cursor_options.visible = !game.mouse_captured;
    cursor_options.grab_mode = if game.mouse_captured {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    // Колесо оружия управляет паузой боя: замедление, курсор и выбор сектора.
    if wheel_state.open {
        game.player_moving = false;
        game.player_running = false;
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let mouse_delta = mouse_motion
        .read()
        .fold(Vec2::ZERO, |delta, event| delta + event.delta);
    if game.mouse_captured && !game.paused {
        let sensitivity = MOUSE_SENSITIVITY * game.settings.sensitivity;
        if game.driving {
            if game.settings.shift_lock {
                // Shift Lock: the camera snaps back behind the car.
                game.camera_orbit *= (1.0 - dt * 5.0).max(0.0);
            } else {
                game.camera_orbit -= mouse_delta.x * sensitivity;
                // Как только мышь стоит, камера мягко возвращается за корму
                // и смотрит по курсу машины — как в GTA.
                game.camera_orbit *= (1.0 - dt * 1.6).max(0.0);
            }
        } else {
            game.camera_yaw -= mouse_delta.x * sensitivity;
        }
        // Инверсия Y: Вкл — привычное поведение, Выкл — мышь вверх
        // поднимает камеру вверх.
        let pitch_mouse = if game.settings.invert_mouse_y {
            mouse_delta.y
        } else {
            -mouse_delta.y
        };
        // Стиль GTA: камера смотрит и вниз, и вверх — полный обзор неба
        // и крыш, а не только полоса сверху вниз.
        game.camera_pitch = (game.camera_pitch - pitch_mouse * sensitivity)
            .clamp(CAMERA_PITCH_MIN, CAMERA_PITCH_MAX);
    }

    if keys.just_pressed(KeyCode::KeyB) {
        game.settings.bloom = !game.settings.bloom;
        game.bloom = game.settings.bloom;
        if game.persist_settings().is_err() {
            game.notice =
                i18n::t(game.settings.language, i18n::Message::NoticeSaveFailed).to_string();
            game.notice_timer = 3.0;
        }
    }
    if keys.just_pressed(KeyCode::F5) {
        let saved = save_game(&game, &world.snapshot).is_ok();
        game.notice = if saved {
            ui::notice_saved(game.settings.language, save::SAVE_FILE_NAME)
        } else {
            i18n::t(game.settings.language, i18n::Message::NoticeSaveFailed).to_string()
        };
        game.notice_timer = 3.0;
    }
    if keys.just_pressed(KeyCode::F9) {
        let loaded = load_game(&mut game, &mut probe, &mut restore).is_ok();
        if !loaded {
            game.notice = ui::notice_load_failed(game.settings.language, save::SAVE_FILE_NAME);
            game.notice_timer = 3.0;
        }
    }
    if game.paused {
        game.player_moving = false;
        game.player_running = false;
        return;
    }

    game.punch_cooldown = (game.punch_cooldown - dt).max(0.0);
    game.fire_cooldown = (game.fire_cooldown - dt).max(0.0);
    if game.reload > 0.0 {
        game.reload -= dt;
        if game.reload <= 0.0 {
            game.reload = 0.0;
            game.mag = ui::WEAPON_MAG_SIZE;
            audio_cues.click = true;
        }
    }
    if !game.driving && keys.just_pressed(KeyCode::Digit1) {
        weapon_wheel::equip_weapon(
            &mut game,
            &mut wheel_state,
            ui::Weapon::Fists,
            &mut audio_cues,
        );
    }
    if !game.driving && keys.just_pressed(KeyCode::Digit2) {
        weapon_wheel::equip_weapon(
            &mut game,
            &mut wheel_state,
            ui::Weapon::Pistol,
            &mut audio_cues,
        );
    }
    if !game.driving && keys.just_pressed(KeyCode::Digit3) {
        weapon_wheel::equip_weapon(
            &mut game,
            &mut wheel_state,
            ui::Weapon::Rifle,
            &mut audio_cues,
        );
    }
    if !game.driving
        && game.reload <= 0.0
        && game.mag < game.weapon.mag_size()
        && keys.just_pressed(KeyCode::KeyR)
    {
        game.reload = game.weapon.reload_time();
        audio_cues.reload = true;
    }
    // Автомат стреляет очередью при зажатой ЛКМ, остальное оружие — по нажатию.
    let attack_held = game.mouse_captured && mouse_buttons.pressed(MouseButton::Left);
    let wants_fire = if game.weapon == ui::Weapon::Rifle {
        attack_held
    } else {
        attack_pressed
    };
    if !game.driving && game.fire_cooldown <= 0.0 && wants_fire {
        match game.weapon {
            ui::Weapon::Fists => {
                game.punch_cooldown = PUNCH_COOLDOWN;
                game.fire_cooldown = ui::Weapon::Fists.fire_cooldown();
                game.shake = 0.18;
                audio_cues.punch = true;
                probe.punch = true;
            }
            ui::Weapon::Pistol => {
                if game.reload <= 0.0 && game.mag > 0 {
                    game.mag -= 1;
                    game.fire_cooldown = ui::Weapon::Pistol.fire_cooldown();
                    game.shake = 0.24;
                    audio_cues.shot = true;
                    probe.shoot = true;
                    if game.mag == 0 {
                        game.reload = ui::Weapon::Pistol.reload_time();
                    }
                } else if game.mag == 0 && game.reload <= 0.0 {
                    game.reload = ui::Weapon::Pistol.reload_time();
                    audio_cues.reload = true;
                }
            }
            ui::Weapon::Rifle => {
                if game.reload <= 0.0 && game.mag > 0 {
                    game.mag -= 1;
                    game.fire_cooldown = ui::Weapon::Rifle.fire_cooldown();
                    game.shake = 0.18;
                    audio_cues.shot_rifle = true;
                    probe.shoot = true;
                    if game.mag == 0 {
                        game.reload = ui::Weapon::Rifle.reload_time();
                    }
                } else if game.mag == 0 && game.reload <= 0.0 {
                    game.reload = ui::Weapon::Rifle.reload_time();
                    audio_cues.reload = true;
                }
            }
        }
    }

    if keys.just_pressed(KeyCode::KeyE) {
        if !game.driving && game.player_grounded && game.player.distance(game.car) >= 4.5 {
            hijack_request.0 = true;
        }
        if game.driving {
            if game.speed.abs() < 2.0 {
                let side = Vec3::new(-game.yaw.cos(), 0.0, game.yaw.sin()) * 3.0;
                let candidates = [game.car + side, game.car - side];
                if let Some(exit) = candidates.into_iter().find(|exit| {
                    !collides(
                        Vec2::new(exit.x, exit.z),
                        PLAYER_BODY_RADIUS,
                        &game.buildings,
                    ) && !blocked_by_traffic(&traffic.oriented, *exit, PLAYER_BODY_RADIUS)
                        && !blocked_by_parked_car(*exit, game.car, game.yaw, PLAYER_BODY_RADIUS)
                }) {
                    game.player = Vec3::new(exit.x, PLAYER_GROUND_Y, exit.z);
                    game.camera_yaw = game.yaw + game.camera_orbit;
                    game.driving = false;
                    game.speed = 0.0;
                    game.lateral_speed = 0.0;
                    game.player_moving = false;
                    game.player_vertical_speed = 0.0;
                    game.player_grounded = true;
                }
            }
        } else if game.player_grounded && game.player.distance(game.car) < 4.5 {
            game.driving = true;
            game.lateral_speed = 0.0;
            game.player_moving = false;
            game.camera_orbit = 0.0;
            game.player_vertical_speed = 0.0;
            game.player_grounded = true;
        }
    }

    game.player_running = false;
    if game.respawn_delay > 0.0 {
        // Во время взрыва управление и движение заморожены. Камера
        // продолжает следовать за wreck, а не за точкой возрождения.
        game.speed = 0.0;
        game.lateral_speed = 0.0;
        game.player = game.car;
    } else if game.driving {
        game.player_moving = false;
        let accelerating = keys.pressed(KeyCode::KeyW);
        let braking = keys.pressed(KeyCode::KeyS);
        let steer_input =
            vehicle_steering_input(keys.pressed(KeyCode::KeyA), keys.pressed(KeyCode::KeyD));
        game.braking = braking && game.speed > 0.2;
        game.speed = vehicle_speed_step(game.speed, accelerating, braking, dt, game.car_max_speed);
        game.steering = vehicle_steering_step(game.steering, steer_input, dt);
        let speed_ratio = (game.speed.abs() / ui::MAX_CAR_SPEED).clamp(0.0, 1.0);
        // Ручной тормоз (Space) — управляемый занос: сцепление падает,
        // машина охотнее поворачивает и срывается в дрифт.
        let handbrake = keys.pressed(KeyCode::Space);
        let base_yaw = vehicle_yaw_step(game.yaw, game.steering, game.speed, dt);
        let candidate_yaw = game.yaw + (base_yaw - game.yaw) * drift_yaw_boost(handbrake);
        // Кузов не проворачивается внутрь стены или соседней машины.
        if vehicle_rotation_allowed(game.car, candidate_yaw, &game.buildings, &traffic.oriented)
            || handbrake && game.speed.abs() > 6.0
        {
            game.yaw = candidate_yaw;
        } else {
            game.speed *= 0.55;
        }
        let direction = vehicle_forward(game.yaw);
        let right = vehicle_right(game.yaw);
        let on_sand = game.car.z > NORTH_BEACH_START;
        let grip = tire_grip(handbrake, speed_ratio, on_sand);
        let slide_gain = 0.28 * speed_ratio + if handbrake { 0.55 } else { 0.0 };
        game.lateral_speed = (game.lateral_speed
            + game.steering * game.speed.abs() * slide_gain * dt)
            .clamp(-3.5, 3.5);
        game.lateral_speed *= (1.0 - grip * dt).max(0.0);
        let intended = (Vec2::new(direction.x, direction.z) * game.speed
            + Vec2::new(right.x, right.z) * game.lateral_speed)
            * dt;
        let start = Vec2::new(game.car.x, game.car.z);
        let blockers = vehicle_movement_obstacles(&traffic.oriented);
        let _separated =
            physics::resolve_body_overlaps(player_vehicle_body(start, game.yaw), &blockers).center;
        let solid = vehicle_solid_obstacles(&game.buildings, &blockers, start);
        let separated =
            physics::resolve_body_overlaps(player_vehicle_body(start, game.yaw), &solid).center;
        let moved = if game.jump_t > 0.0 {
            // В воздухе машина не цепляется за препятствия.
            separated + intended
        } else {
            physics::move_with_slide(separated, intended, |point| {
                collides_vehicle_with_bodies(point, game.yaw, &game.buildings, &blockers)
            })
        };
        let contact = Vec2::new(moved.x - separated.x, moved.y - separated.y);
        let (speed, lateral) = impact_response(game.speed, game.lateral_speed, contact, intended);
        let damage = impact_damage(game.speed, contact, intended);
        if damage > 0.0 {
            game.car_health = (game.car_health - damage).clamp(0.0, 100.0);
        }
        let hard_impact = game.speed.abs() > 1.0 && speed.abs() < game.speed.abs() * 0.5;
        let mut exploded = false;
        if hard_impact || damage > 0.0 {
            audio_cues.impact = true;
            game.shake = (game.shake + 0.20).min(0.8);
            // Искры запрашиваются только реальным контактом машины:
            // тряска от кулаков, оружия и миссий этот FX не инициирует.
            game.impact_fx = true;
            game.impact_at = game.car;
            if damage > 0.0 && game.car_health <= 0.0 {
                // Полноценный взрыв: вспышка и дым, звук, ударная волна,
                // гибель игрока внутри и новая машина в городе.
                let wreck = game.car;
                game.explosion_t += 1.0;
                game.explosion_at = wreck;
                game.explosion_wave = 1.0;
                game.shake = 1.3;
                audio_cues.impact = true;
                audio_cues.explosion = true;
                let distance =
                    Vec2::new(probe.position.x - wreck.x, probe.position.z - wreck.z).length();
                if game.driving {
                    // Взрыв внутри машины убивает героя, но респавн
                    // отложен, чтобы камера осталась у взрыва.
                    probe.health = 0.0;
                } else {
                    probe.health = (probe.health - explosion_damage(distance)).max(0.0);
                }
                if probe.health <= 0.0 {
                    // Не телепортируем камеру к спавну до показа эффекта.
                    // Машина остаётся на месте wreck до конца паузы.
                    game.respawn_delay = EXPLOSION_RESPAWN_DELAY;
                    game.player = wreck;
                } else {
                    // Если герой пешком и вне радиуса гибели, машина
                    // восстанавливается сразу, а эффект остаётся на месте.
                    game.car = SPAWN_CAR;
                    game.car_health = 100.0;
                }
                game.speed = 0.0;
                game.lateral_speed = 0.0;
                game.notice =
                    i18n::t(game.settings.language, i18n::Message::ExplosionNotice).to_string();
                game.notice_timer = 3.5;
                exploded = true;
            }
        }
        if !exploded {
            game.speed = speed;
            game.lateral_speed = lateral;
            game.car.x = moved.x;
            game.car.z = moved.y;
            if game.jump_t > 0.0 {
                let t = 1.0 - game.jump_t / game.jump_duration.max(0.01);
                game.car.y = SPAWN_CAR.y + 4.2 * t * (1.0 - t);
            } else {
                game.car.y = SPAWN_CAR.y;
            }
        }
        game.player = game.car;
    } else {
        let horizontal =
            (keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32) as f32;
        let forward =
            (keys.pressed(KeyCode::KeyW) as i32 - keys.pressed(KeyCode::KeyS) as i32) as f32;
        let direction = walk_direction(horizontal, forward, game.camera_yaw);
        let run = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
            PLAYER_RUN_SPEED
        } else {
            PLAYER_WALK_SPEED
        };
        let mut blockers = traffic.oriented.clone();
        blockers.push(player_vehicle_body(
            Vec2::new(game.car.x, game.car.z),
            game.yaw,
        ));
        let start = Vec2::new(game.player.x, game.player.z);
        let separated = physics::resolve_body_overlaps(
            walking_player_body(start, PLAYER_BODY_RADIUS),
            &blockers,
        )
        .center;
        let delta = Vec2::new(direction.x, direction.z) * run * dt;
        let moved = physics::move_with_slide(separated, delta, |point| {
            collides_walking_with_bodies(point, &game.buildings, &blockers, PLAYER_BODY_RADIUS)
        });
        game.braking = false;
        game.player.x = moved.x;
        game.player.z = moved.y;
        let movement = Vec3::new(moved.x - start.x, 0.0, moved.y - start.y);
        game.player_moving = movement.length_squared() > 1.0e-6;
        game.player_running = game.player_moving && run > PLAYER_WALK_SPEED;
        game.player_facing_yaw = facing_yaw_with_shift_lock(
            game.settings.shift_lock,
            game.camera_yaw,
            facing_yaw(movement),
            game.player_facing_yaw,
        );
        let (y, vertical_speed, grounded) = integrate_jump(
            game.player.y,
            game.player_vertical_speed,
            game.player_grounded,
            keys.just_pressed(KeyCode::Space),
            dt,
        );
        game.player.y = y;
        game.player_vertical_speed = vertical_speed;
        game.player_grounded = grounded;
    }
    // Трамплины: разгон на рампе даёт прыжок и бонус за длину.
    game.service_cooldown = (game.service_cooldown - dt).max(0.0);
    if game.driving && game.jump_t <= 0.0 && game.speed.abs() > 12.0 {
        let here = Vec2::new(game.car.x, game.car.z);
        for ramp in RAMP_SPOTS {
            if here.distance(ramp) < 4.5 {
                game.jump_duration = 0.85 + game.speed.abs() * 0.035;
                game.jump_t = game.jump_duration;
                game.jump_speed = game.speed.abs();
                audio_cues.impact = true;
                game.shake = (game.shake + 0.3).min(1.0);
                break;
            }
        }
    }
    if game.jump_t > 0.0 {
        game.jump_t = (game.jump_t - dt).max(0.0);
        if game.jump_t == 0.0 {
            let air = game.jump_duration * game.jump_speed;
            let bonus = (air * 1.6) as u32 / 10 * 10;
            if bonus > 0 {
                game.credits += bonus;
                audio_cues.reward = true;
                game.notice = i18n::t(game.settings.language, i18n::Message::RampNotice)
                    .replace("{}", &bonus.to_string());
                game.notice_timer = 3.0;
            }
        }
    }

    // Миссии: цепочка заданий, затем бесконечный режим фарма.
    {
        let position = if game.driving { game.car } else { game.player };
        let target = missions::current_target(game.stage);
        let reached = Vec2::new(position.x - target.x, position.z - target.z).length() < 4.0;
        let plan = missions::stage_plan(game.stage);
        let def = missions::mission_def(plan.mission_index);
        // Сюжетная подача: краткий брифинг новой миссии в плашке HUD —
        // после того, как уляжется реплика завершения предыдущей.
        if game.briefed_mission != plan.mission_index as i32 && game.notice_timer <= 0.0 {
            game.briefed_mission = plan.mission_index as i32;
            let lang = game.settings.language;
            game.notice = format!(
                "{} — {}",
                missions::mission_badge(lang, game.stage),
                i18n::t(lang, def.brief)
            );
            game.notice_timer = 7.0;
        }
        let finale_blocked =
            plan.waypoint + 1 >= def.waypoints.len() && def.bandits > 0 && bandit_status.alive > 0;
        if reached && !finale_blocked {
            let (next_stage, reward, event) = missions::advance_stage(game.stage);
            game.stage = next_stage;
            game.credits += reward;
            game.mission_timer = missions::mission_timer(game.stage);
            audio_cues.reward = true;
            game.shake = (game.shake + 0.5).min(1.2);
            let lang = game.settings.language;
            game.notice = match event {
                missions::StageEvent::Waypoint => {
                    i18n::t(lang, i18n::Message::MissionCompleteNotice)
                        .replace("{}", &reward.to_string())
                }
                missions::StageEvent::MissionComplete => {
                    // Реплика по завершении миссии; следом покажется
                    // брифинг следующей.
                    let outro = i18n::t(lang, def.outro).to_string();
                    format!("{outro} (+{reward})")
                }
                missions::StageEvent::EndlessStarted => {
                    i18n::t(lang, i18n::Message::EndlessStartedNotice).to_string()
                }
                missions::StageEvent::ContractComplete => {
                    i18n::t(lang, i18n::Message::ContractCompleteNotice)
                        .replace("{}", &reward.to_string())
                }
            };
            game.notice_timer = 4.5;
        }
        game.mission_timer -= dt;
        if game.mission_timer <= 0.0 {
            game.stage = missions::restart_stage(game.stage);
            game.mission_timer = missions::mission_timer(game.stage);
            game.notice =
                i18n::t(game.settings.language, i18n::Message::MissionExpiredNotice).to_string();
            game.notice_timer = 4.0;
        }
    }

    probe.position = if game.driving { game.car } else { game.player };
    probe.forward = if game.driving {
        vehicle_forward(game.yaw)
    } else {
        walk_direction(0.0, 1.0, game.camera_yaw)
    };
    probe.in_vehicle = game.driving;
    probe.vehicle_position = game.car;

    advance_respawn(&mut game, &mut probe, dt);
}

/// Отсчитывает паузу после взрыва и выполняет респавн только после неё.
/// Отдельная функция позволяет проверить, что камера не телепортируется
/// раньше показа вспышки и обломков.
fn advance_respawn(game: &mut Game, probe: &mut city_life::PlayerProbe, dt: f32) {
    if game.respawn_delay > 0.0 {
        game.respawn_delay = (game.respawn_delay - dt.max(0.0)).max(0.0);
    }
    if probe.health <= 0.0 && game.respawn_delay <= 0.0 {
        respawn_after_death(game, probe);
    }
}

/// Урон от взрывной волны: максимум у эпицентра, затухает к 14 метрам.
fn explosion_damage(distance: f32) -> f32 {
    if !distance.is_finite() {
        return 0.0;
    }
    (60.0 * (1.0 - distance / 14.0).clamp(0.0, 1.0)).max(0.0)
}

/// Стандартный цикл смерти: полное восстановление героя и новой машины.
fn respawn_after_death(game: &mut Game, probe: &mut city_life::PlayerProbe) {
    probe.health = 100.0;
    game.driving = false;
    game.speed = 0.0;
    game.steering = 0.0;
    game.lateral_speed = 0.0;
    game.player = SPAWN_PLAYER;
    game.car = SPAWN_CAR;
    game.car_health = 100.0;
    game.player_vertical_speed = 0.0;
    game.player_grounded = true;
    game.player_moving = false;
    game.respawn_delay = 0.0;
    game.explosion_wave = 0.0;
    game.camera_yaw = 0.0;
    game.camera_orbit = 0.0;
    game.mouse_captured = false;
    game.notice = i18n::t(game.settings.language, i18n::Message::NoticeRespawn).to_string();
    game.notice_timer = 3.0;
    probe.position = game.player;
    probe.forward = walk_direction(0.0, 1.0, game.camera_yaw);
    probe.in_vehicle = false;
    probe.vehicle_position = game.car;
}

fn update_sky(
    game: Res<Game>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Single<(&mut DirectionalLight, &mut Transform), (With<SunLight>, Without<Moon>)>,
    mut fog: Single<&mut DistanceFog, With<FollowCamera>>,
    mut stars: Query<&mut Visibility, (With<Star>, Without<Moon>)>,
    mut moons: Query<
        (&mut Transform, &mut Visibility),
        (With<Moon>, Without<Star>, Without<SunLight>),
    >,
) {
    let daylight = daylight_factor(game.world_time);
    // Мягкий контраст теней: амбиент глубже ночью, теплее на закате.
    ambient.brightness = 0.22 + daylight * 0.48;
    ambient.color = Color::srgb(
        0.50 + daylight * 0.45,
        0.54 + daylight * 0.40,
        0.64 + daylight * 0.30,
    );
    let dusk = (1.0 - (2.0 * daylight - 1.0).abs()).clamp(0.0, 1.0);
    let direction = sun_direction(game.world_time);
    let (light, sun_transform) = &mut *sun;
    light.illuminance = 240.0 + daylight * daylight * 11_000.0;
    light.color = Color::srgb(
        (0.62 + daylight * 0.34 + dusk * 0.30).min(1.0),
        (0.64 + daylight * 0.32 + dusk * 0.10).min(1.0),
        (0.76 + daylight * 0.18 - dusk * 0.24).clamp(0.28, 1.0),
    );
    **sun_transform =
        Transform::from_translation(direction * 120.0).looking_at(Vec3::ZERO, Vec3::Y);
    // Выразительная дымка: холодная и плотная ночью, тёплая на закате.
    fog.color = Color::srgb(
        0.018 + daylight * 0.022 + dusk * 0.06,
        0.030 + daylight * 0.036 + dusk * 0.03,
        0.060 + daylight * 0.048,
    );
    fog.directional_light_color = Color::srgba(
        0.28 + daylight * 0.12,
        0.42 + daylight * 0.16,
        0.72 + daylight * 0.10,
        0.18,
    );
    let visibility_range = 260.0 + (1.0 - daylight) * 420.0;
    fog.falloff = FogFalloff::from_visibility_colors(
        visibility_range,
        Color::srgb(0.04, 0.06, 0.10),
        Color::srgb(0.10, 0.15, 0.22),
    );
    let night = daylight < 0.45;
    for mut visibility in &mut stars {
        *visibility = if night {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (mut moon_transform, mut visibility) in &mut moons {
        *visibility = if night {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        moon_transform.translation = -direction * 720.0;
    }
}

fn update_world(
    mut game: ResMut<Game>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut players: Query<
        (&mut Transform, &mut Visibility, &mut PlayerVisual),
        (
            With<PlayerVisual>,
            Without<CarVisual>,
            Without<FollowCamera>,
            Without<MissionMarker>,
            Without<Limb>,
            Without<Star>,
        ),
    >,
    mut cars: Query<
        (&mut Transform, &mut Visibility),
        (
            With<CarVisual>,
            Without<PlayerVisual>,
            Without<FollowCamera>,
            Without<MissionMarker>,
            Without<Limb>,
        ),
    >,
    mut cameras: Query<
        (Entity, &mut Transform, &mut Projection, Option<&Bloom>),
        (
            With<FollowCamera>,
            Without<PlayerVisual>,
            Without<CarVisual>,
            Without<MissionMarker>,
        ),
    >,
    mut markers: Query<
        (&mut Transform, &mut Visibility, &mut PointLight),
        (
            With<MissionMarker>,
            Without<PlayerVisual>,
            Without<CarVisual>,
            Without<FollowCamera>,
        ),
    >,
    mut limbs: Query<
        (&mut Transform, &Limb),
        (
            With<Limb>,
            Without<PlayerVisual>,
            Without<CarVisual>,
            Without<FollowCamera>,
            Without<MissionMarker>,
        ),
    >,
    mut commands: Commands,
    mut camera_motion: Local<CameraMotionState>,
) {
    let elapsed_secs = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    game.world_time = advance_clock(game.world_time, dt);
    game.shake = (game.shake - dt * 2.4).max(0.0);
    game.explosion_wave = (game.explosion_wave - dt * 0.75).max(0.0);
    let walking = game.player_moving && !game.driving;
    let step_rate = if game.player_running { 12.0 } else { 7.0 };
    let step_phase = elapsed_secs * step_rate;
    let limb_amplitude = if game.player_running {
        RUN_LIMB_SWING
    } else {
        WALK_LIMB_SWING
    };
    for (mut transform, mut visibility, mut visual) in &mut players {
        transform.translation = game.player;
        let running = walking && game.player_running;
        if walking {
            let bob_amount = if running { 0.06 } else { 0.035 };
            transform.translation.y += (step_phase * 2.0).sin() * bob_amount;
        }

        let turn_delta = (game.player_facing_yaw - visual.facing_yaw + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        visual.facing_yaw += turn_delta * (1.0 - (-14.0 * dt).exp());

        let stride_sway = if walking {
            step_phase.sin() * if running { 0.10 } else { 0.055 }
        } else {
            0.0
        };
        let run_lean = if running { -0.18 } else { 0.0 };
        transform.rotation = Quat::from_rotation_y(visual.facing_yaw)
            * Quat::from_rotation_x(run_lean)
            * Quat::from_rotation_z(stride_sway);
        *visibility = if game.driving {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (mut transform, limb) in &mut limbs {
        let angle = limb_swing(step_phase, limb.phase_offset, limb_amplitude, walking);
        transform.rotation = Quat::from_rotation_x(angle);
    }
    for (mut transform, mut visibility) in &mut cars {
        transform.translation = game.car;
        transform.rotation = Quat::from_rotation_y(game.yaw);
        // Скрываем уничтоженную машину на время вспышки; после
        // респавна новая машина появляется на стандартном спавне.
        *visibility = if game.respawn_delay > 0.0 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (mut transform, mut visibility, mut light) in &mut markers {
        transform.translation = missions::current_target(game.stage);
        transform.scale = mission_marker_scale(elapsed_secs);
        light.intensity = mission_marker_light_intensity(elapsed_secs);
        *visibility = Visibility::Visible;
    }
    let menu_view = !game.started;
    // Меню: медленный кинематографичный облёт ночного даунтауна — неон,
    // башни и окна работают как живой фон интерфейса.
    let menu_t = real.elapsed_secs();
    let target = if menu_view {
        Vec3::new(0.0, 14.0, 0.0)
    } else if game.driving {
        game.car
    } else {
        game.player
    };
    let camera_yaw = if menu_view {
        (menu_t * 0.042).rem_euclid(std::f32::consts::TAU)
    } else if game.driving {
        game.yaw + game.camera_orbit
    } else {
        game.camera_yaw
    };
    let speed_ratio = (game.speed.abs() / ui::MAX_CAR_SPEED).clamp(0.0, 1.0);
    // Пешком камера ближе к герою; за рулём отъезжает назад с ростом скорости.
    let radius = if menu_view {
        96.0
    } else if game.driving {
        14.0 + speed_ratio * 3.5
    } else {
        11.0
    };
    let pitch = if menu_view {
        0.24 + (menu_t * 0.11).sin() * 0.06
    } else {
        game.camera_pitch
    };
    let look_height = if menu_view {
        0.0
    } else if game.driving {
        0.9
    } else {
        1.15
    };
    let rig = camera_rig(target, camera_yaw, pitch, radius, look_height);
    for (entity, mut camera, mut projection, bloom) in &mut cameras {
        let blend = (real.delta_secs() * 4.0).clamp(0.0, 1.0);
        let previous = camera_motion
            .by_entity
            .get(&entity)
            .copied()
            .unwrap_or(CameraMotion {
                position: camera.translation,
                rotation: camera.rotation,
            });
        // Сглаживаем stable position/rotation, а шейк добавляем только
        // к render transform. Иначе каждый кадр добавляет смещение к
        // уже смещённой позиции и looking_at начинает крутиться.
        let (stable, render_position, render_rotation) =
            previous.step(rig, blend, game.shake, real.elapsed_secs());
        camera.translation = render_position;
        camera.rotation = render_rotation;
        camera_motion.by_entity.insert(entity, stable);
        if let Projection::Perspective(perspective) = projection.as_mut() {
            let target_fov = if menu_view {
                0.82
            } else {
                camera_fov(game.speed)
            };
            perspective.fov += (target_fov - perspective.fov) * blend;
        }
        if game.bloom && bloom.is_none() {
            commands.entity(entity).insert(GAME_BLOOM);
        } else if !game.bloom && bloom.is_some() {
            commands.entity(entity).remove::<Bloom>();
        }
    }
}

fn update_player_weapon(
    game: Res<Game>,
    mut pistols: Query<
        &mut Visibility,
        (
            With<PlayerPistol>,
            Without<PlayerMuzzle>,
            Without<PlayerRifle>,
        ),
    >,
    mut rifles: Query<
        &mut Visibility,
        (
            With<PlayerRifle>,
            Without<PlayerMuzzle>,
            Without<PlayerPistol>,
        ),
    >,
    mut muzzles: Query<
        &mut Visibility,
        (
            With<PlayerMuzzle>,
            Without<PlayerPistol>,
            Without<PlayerRifle>,
        ),
    >,
) {
    let pistol = game.started && !game.driving && game.weapon == ui::Weapon::Pistol;
    let rifle = game.started && !game.driving && game.weapon == ui::Weapon::Rifle;
    for mut visibility in &mut pistols {
        write_visibility_local(&mut visibility, pistol);
    }
    for mut visibility in &mut rifles {
        write_visibility_local(&mut visibility, rifle);
    }
    let flashing = pistol && game.fire_cooldown > 0.30;
    for mut visibility in &mut muzzles {
        write_visibility_local(&mut visibility, flashing);
    }
}

fn write_visibility_local(visibility: &mut Visibility, visible: bool) {
    let target = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if *visibility != target {
        *visibility = target;
    }
}

/// Точки сервиса: автосервис чинит, красит и сбрасывает розыск за кредиты,
/// тайник пополняет патроны и лечит.
fn service_points(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut wanted: ResMut<city_life::WantedState>,
    palette: Option<Res<PaintPalette>>,
    player_roots: Query<&Children, With<CarVisual>>,
    mut shells: Query<&mut MeshMaterial3d<StandardMaterial>, With<CarShell>>,
    mut audio_cues: ResMut<audio::AudioCue>,
) {
    let dt = time.delta_secs().min(0.05);
    game.service_cooldown = (game.service_cooldown - dt).max(0.0);
    if !game.started || game.paused || game.service_cooldown > 0.0 {
        return;
    }
    let lang = game.settings.language;
    let position = Vec2::new(game.car.x, game.car.z);
    if game.driving
        && (position.distance(SERVICE_SPRAY) < 6.5
            || position.distance(SERVICE_VILLAGE_GARAGE) < 6.5)
        && game.credits >= SPRAY_PRICE
        && (game.car_health < 99.5 || wanted.level > 0)
    {
        game.credits -= SPRAY_PRICE;
        game.car_health = 100.0;
        wanted.level = 0;
        game.service_cooldown = 4.0;
        audio_cues.reward = true;
        if let (Some(palette), Some(player_children)) = (palette, player_roots.iter().next()) {
            for child in player_children.iter() {
                if let Ok(mut shell) = shells.get_mut(child) {
                    let index = ((game.credits / 7) as usize) % palette.0.len();
                    shell.0 = palette.0[index].clone();
                    break;
                }
            }
        }
        game.notice = i18n::t(lang, i18n::Message::ServiceSprayNotice)
            .replace("{}", &SPRAY_PRICE.to_string());
        game.notice_timer = 3.5;
        return;
    }
    let player_position = Vec2::new(
        if game.driving {
            game.car.x
        } else {
            game.player.x
        },
        if game.driving {
            game.car.z
        } else {
            game.player.z
        },
    );
    if player_position.distance(SERVICE_STASH) < 6.5 && game.credits >= STASH_PRICE {
        game.credits -= STASH_PRICE;
        game.mag = ui::WEAPON_MAG_SIZE;
        game.reload = 0.0;
        game.notice = i18n::t(lang, i18n::Message::ServiceStashNotice)
            .replace("{}", &STASH_PRICE.to_string());
        game.notice_timer = 3.5;
        audio_cues.reward = true;
    }
}

/// Consume collision-only FX request. Тряска камеры сюда не входит:
/// она также используется кулаками, оружием, трамплинами и миссиями.
fn take_impact_fx(game: &mut Game) -> Option<Vec3> {
    if !game.impact_fx {
        return None;
    }
    game.impact_fx = false;
    let at = game.impact_at;
    game.impact_at = Vec3::ZERO;
    at.is_finite().then_some(at)
}

/// Дым из капота при сильном уроне и вспышка взрыва.
fn vehicle_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Game>,
    effects: Option<Res<EffectsAssets>>,
    mut smoke: Query<
        (&mut Transform, &mut Visibility),
        (
            With<CarSmoke>,
            Without<ExplosionFlash>,
            Without<DriftSmoke>,
            Without<Debris>,
        ),
    >,
    mut drift_smoke: Query<
        (&mut Transform, &mut Visibility),
        (
            With<DriftSmoke>,
            Without<ExplosionFlash>,
            Without<CarSmoke>,
            Without<Debris>,
        ),
    >,
    mut flashes: Query<
        (&mut Transform, &mut ExplosionFlash, &mut Visibility),
        (Without<CarSmoke>, Without<DriftSmoke>, Without<Debris>),
    >,
    mut last_explosion: Local<f32>,
    mut debris: Query<
        (Entity, &mut Transform, &mut Debris),
        (
            Without<CarSmoke>,
            Without<DriftSmoke>,
            Without<ExplosionFlash>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let impact_fx = take_impact_fx(&mut game);
    // Дым заноса: включается на сносе и гаснет в спокойной езде.
    for (mut transform, mut visibility) in &mut drift_smoke {
        let drifting = game.started && game.driving && game.lateral_speed.abs() > 3.0;
        write_visibility_local(&mut visibility, drifting);
        transform.translation = game.car + Vec3::new(0.0, 0.55, 1.9);
    }
    for (mut transform, mut visibility) in &mut smoke {
        let damaged = game.car_health < 45.0 && game.started && game.car_health > 0.0;
        write_visibility_local(&mut visibility, damaged);
        transform.translation = game.car + Vec3::new(0.0, 1.35, -1.2);
        if damaged {
            let pulse = 0.55 + 0.25 * (time.elapsed_secs() * 4.0).sin();
            transform.scale = Vec3::splat(pulse);
        }
    }
    if game.explosion_t > *last_explosion
        && let Some(effects) = effects.as_ref()
    {
        let wreck = game.explosion_at;
        commands.spawn((
            Mesh3d(effects.flash.clone()),
            MeshMaterial3d(effects.flash_mat.clone()),
            Transform::from_translation(wreck + Vec3::new(0.0, 1.0, 0.0)),
            Visibility::default(),
            ExplosionFlash {
                timer: 0.9,
                duration: 0.9,
                max_scale: 8.0,
            },
        ));
        // Разлетающиеся обломки взорванной машины.
        let mut seed = 0x1234_5678_u32;
        for _ in 0..8 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let angle = (seed >> 8) as f32 / (1u32 << 24) as f32 * std::f32::consts::TAU;
            let speed = 3.0 + ((seed >> 3) % 100) as f32 * 0.06;
            commands.spawn((
                Mesh3d(effects.debris_mesh.clone()),
                MeshMaterial3d(effects.debris_mat.clone()),
                Transform::from_translation(wreck + Vec3::new(0.0, 0.8, 0.0)),
                Visibility::default(),
                Debris {
                    velocity: Vec3::new(angle.cos() * speed, speed * 0.9, angle.sin() * speed),
                    ttl: 1.6,
                },
            ));
        }
    }
    *last_explosion = game.explosion_t;
    // Искры удара — маленькая короткая вспышка только по impact_fx.
    // Она не связана с тряской камеры и не создаёт обломки.
    if let (Some(at), Some(effects)) = (impact_fx, effects.as_ref()) {
        commands.spawn((
            Mesh3d(effects.flash.clone()),
            MeshMaterial3d(effects.flash_mat.clone()),
            Transform::from_translation(at + Vec3::new(0.0, 0.6, 0.0)),
            Visibility::default(),
            ExplosionFlash {
                timer: 0.16,
                duration: 0.16,
                max_scale: 1.8,
            },
        ));
    }
    for (mut transform, mut flash, mut visibility) in &mut flashes {
        flash.timer = (flash.timer - dt).max(0.0);
        transform.scale = Vec3::splat(flash.scale());
        write_visibility_local(&mut visibility, flash.timer > 0.0);
    }
    // Полёт обломков с гравитацией и авто-деспавном.
    for (entity, mut transform, mut piece) in &mut debris {
        piece.ttl -= dt;
        if piece.ttl <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        piece.velocity.y -= 9.8 * dt;
        transform.translation += piece.velocity * dt;
        transform.rotate_x(dt * 3.0);
    }
}

/// Парящие маркеры сервиса мягко покачиваются в воздухе.
fn bob_service_markers(time: Res<Time>, mut markers: Query<(&mut Transform, &ServiceMarker)>) {
    let t = time.elapsed_secs();
    for (mut transform, marker) in &mut markers {
        transform.translation.y = 2.6 + (t * 1.1 + marker.phase).sin() * 0.28;
    }
}

fn update_vehicle_fx(
    mut game: ResMut<Game>,
    time: Res<Time>,
    lights: Option<Res<VehicleFxLights>>,
    mut wheels: Query<(&mut Transform, &mut WheelSpin)>,
    mut brake_lights: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<CarBrakeLight>,
            Without<WheelSpin>,
            Without<CarReverseLight>,
        ),
    >,
    mut headlight_flares: Query<
        &mut SpotLight,
        (
            With<HeadlightFlare>,
            Without<WheelSpin>,
            Without<CarBrakeLight>,
            Without<CarReverseLight>,
        ),
    >,
    mut reverse_lights: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<CarReverseLight>,
            Without<WheelSpin>,
            Without<CarBrakeLight>,
            Without<HeadlightFlare>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    game.wheel_spin = (game.wheel_spin + game.speed / 0.36 * dt).rem_euclid(std::f32::consts::TAU);
    let steering = game.steering;
    for (mut transform, mut wheel) in &mut wheels {
        if !wheel.player {
            continue;
        }
        wheel.angle = game.wheel_spin;
        let steer_yaw = if wheel.front { steering * 0.55 } else { 0.0 };
        transform.rotation = Quat::from_rotation_y(steer_yaw)
            * Quat::from_rotation_x(wheel.angle)
            * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    }
    if let Some(lights) = &lights {
        let target = if game.braking {
            lights.bright.clone()
        } else {
            lights.dim.clone()
        };
        for mut material in &mut brake_lights {
            if material.0 != target {
                material.0 = target.clone();
            }
        }
    }
    if let Some(lights) = &lights {
        let target = if game.speed < -0.2 {
            lights.reverse_on.clone()
        } else {
            lights.reverse_off.clone()
        };
        for mut material in &mut reverse_lights {
            if material.0 != target {
                material.0 = target.clone();
            }
        }
    }
    let night = 1.0 - daylight_factor(game.world_time);
    for mut flare in &mut headlight_flares {
        let target = if game.driving { night * 2_400.0 } else { 0.0 };
        if flare.intensity != target {
            flare.intensity = target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explosion_damage_peaks_at_the_center_and_fades_by_fourteen_meters() {
        assert!((explosion_damage(0.0) - 60.0).abs() < 1.0e-4);
        assert!((explosion_damage(7.0) - 30.0).abs() < 1.0e-4);
        assert_eq!(explosion_damage(14.0), 0.0);
        assert_eq!(explosion_damage(25.0), 0.0);
        assert_eq!(explosion_damage(f32::NAN), 0.0);
        assert!(explosion_damage(1.0) > explosion_damage(5.0));
    }

    #[test]
    fn respawn_after_death_restores_the_hero_and_the_car() {
        let mut game = Game::default();
        let mut probe = city_life::PlayerProbe::default();
        game.driving = true;
        game.speed = 30.0;
        game.car = Vec3::new(12.0, 0.0, -40.0);
        game.car_health = 5.0;
        game.player = Vec3::new(4.0, 0.0, 4.0);
        probe.health = 0.0;
        probe.in_vehicle = true;
        respawn_after_death(&mut game, &mut probe);
        assert_eq!(probe.health, 100.0);
        assert_eq!(game.car_health, 100.0);
        assert!(!game.driving && !probe.in_vehicle);
        assert_eq!(game.car, SPAWN_CAR);
        assert_eq!(game.player, SPAWN_PLAYER);
        assert_eq!(probe.position, SPAWN_PLAYER);
        assert_eq!(probe.vehicle_position, SPAWN_CAR);
        assert_eq!(game.speed, 0.0);
        assert_eq!(game.lateral_speed, 0.0);
    }

    #[test]
    fn explosion_respawn_waits_for_the_visual_hold() {
        let mut game = Game::default();
        let mut probe = city_life::PlayerProbe::default();
        let wreck = Vec3::new(12.0, SPAWN_CAR.y, -40.0);
        game.driving = true;
        game.car = wreck;
        game.player = wreck;
        game.respawn_delay = 0.05;
        probe.health = 0.0;
        probe.in_vehicle = true;

        advance_respawn(&mut game, &mut probe, 0.01);
        assert!((game.respawn_delay - 0.04).abs() < 1.0e-5);
        assert_eq!(game.car, wreck);
        assert!(game.driving);
        assert_eq!(probe.health, 0.0);

        advance_respawn(&mut game, &mut probe, 0.05);
        assert_eq!(game.respawn_delay, 0.0);
        assert_eq!(game.car, SPAWN_CAR);
        assert_eq!(game.player, SPAWN_PLAYER);
        assert!(!game.driving);
        assert_eq!(probe.health, 100.0);
    }

    #[test]
    fn camera_rig_keeps_the_character_in_frame_at_both_pitch_limits() {
        for (target, look_height, radius) in [
            (Vec3::new(2.0, PLAYER_GROUND_Y, 2.0), 1.15, 11.0),
            (Vec3::new(0.0, SPAWN_CAR.y, 6.0), 0.9, 14.0),
        ] {
            for pitch in [CAMERA_PITCH_MIN, CAMERA_PITCH_MAX] {
                let rig = camera_rig(target, 0.7, pitch, radius, look_height);
                assert!(rig.position.y >= CAMERA_GROUND_CLEARANCE);
                let pivot = target + Vec3::Y * look_height;
                let view = (rig.look_target - rig.position).normalize();
                let to_pivot = (pivot - rig.position).normalize();
                let angle = view.dot(to_pivot).clamp(-1.0, 1.0).acos();
                assert!(
                    angle < 0.35,
                    "character left the frame at pitch {pitch}: {angle}"
                );
            }
        }
        let neutral = camera_rig(Vec3::ZERO, 0.0, 0.38, 11.0, 1.15);
        assert!((neutral.look_target.y - 1.15).abs() < 1.0e-5);
        assert!(neutral.position.y > neutral.look_target.y);
        assert_eq!(
            camera_rig(Vec3::ZERO, 0.0, -2.0, 11.0, 1.15),
            camera_rig(Vec3::ZERO, 0.0, CAMERA_PITCH_MIN, 11.0, 1.15)
        );
    }

    #[test]
    fn road_crossing_layers_are_separated_and_intersection_dashes_are_skipped() {
        let road_ns_top = ROAD_NS_Y + ROAD_HEIGHT * 0.5;
        let road_ew_top = ROAD_EW_Y + ROAD_HEIGHT * 0.5;
        assert!(road_ew_top > road_ns_top + 0.02);
        assert!(LANE_NS_Y - LANE_HEIGHT * 0.5 > road_ns_top);
        assert!(LANE_EW_Y - LANE_HEIGHT * 0.5 > road_ew_top);
        const {
            assert!(CROSSWALK_Y - CROSSWALK_HEIGHT * 0.5 > CURB_NS_Y + CURB_HEIGHT * 0.5);
            assert!(CROSSWALK_Y - CROSSWALK_HEIGHT * 0.5 > CURB_EW_Y + CURB_HEIGHT * 0.5);
        }
        assert!(dash_is_at_intersection(0.0));
        assert!(dash_is_at_intersection(48.0));
        assert!(!dash_is_at_intersection(12.0));
        assert!(!dash_is_at_intersection(24.0));
        assert!(dash_is_at_intersection(f32::NAN));
    }

    #[test]
    fn camera_shake_is_bounded_and_never_accumulates_in_the_rig() {
        assert_eq!(camera_shake_offset(0.0, 1.0), Vec3::ZERO);
        assert_eq!(camera_shake_rotation(0.0, 1.0), Quat::IDENTITY);
        let desired = camera_rig(Vec3::ZERO, 0.0, 0.38, 11.0, 1.15);
        let rotation = Transform::from_translation(desired.position)
            .looking_at(desired.look_target, Vec3::Y)
            .rotation;
        let mut motion = CameraMotion {
            position: desired.position,
            rotation,
        };
        for step in 0..120 {
            let (next, render_position, render_rotation) =
                motion.step(desired, 0.2, 0.9, step as f32 * 0.016);
            assert!(render_position.distance(desired.position) < CAMERA_SHAKE_POSITION * 2.0);
            let angle = 2.0
                * render_rotation
                    .dot(next.rotation)
                    .abs()
                    .clamp(0.0, 1.0)
                    .acos();
            assert!(angle < 0.03);
            motion = next;
        }
        let (stable, render_position, render_rotation) = motion.step(desired, 0.2, 0.0, 2.0);
        assert_eq!(render_position, stable.position);
        let angle = 2.0
            * render_rotation
                .dot(stable.rotation)
                .abs()
                .clamp(0.0, 1.0)
                .acos();
        assert!(angle < 1.0e-5);
    }

    #[test]
    fn shake_alone_does_not_request_vehicle_impact_fx() {
        let mut shake_only = Game {
            shake: 0.9,
            ..Default::default()
        };
        assert_eq!(take_impact_fx(&mut shake_only), None);
        let mut collision = Game {
            impact_fx: true,
            impact_at: Vec3::new(4.0, 0.65, 8.0),
            ..Default::default()
        };
        let expected = collision.impact_at;
        assert_eq!(take_impact_fx(&mut collision), Some(expected));
        assert!(!collision.impact_fx);
        assert_eq!(collision.impact_at, Vec3::ZERO);
    }

    #[test]
    fn impact_spark_is_smaller_than_the_real_explosion_flash() {
        let spark = ExplosionFlash {
            timer: 0.0,
            duration: 0.16,
            max_scale: 1.8,
        };
        let explosion = ExplosionFlash {
            timer: 0.0,
            duration: 0.9,
            max_scale: 8.0,
        };
        assert!(spark.scale() < 2.0);
        assert_eq!(explosion.scale(), 8.0);
        let halfway = ExplosionFlash {
            timer: 0.08,
            ..spark
        };
        assert!((halfway.scale() - 1.4).abs() < 1.0e-5);
    }

    #[test]
    fn sun_arcs_from_horizon_to_horizon_over_the_day_cycle() {
        let noon = sun_direction(0.5);
        let midnight = sun_direction(0.0);
        let sunrise = sun_direction(0.25);
        let sunset = sun_direction(0.75);
        assert!(noon.y > 0.99);
        assert!(midnight.y < -0.99);
        assert!(sunrise.y.abs() < 1.0e-3);
        assert!(sunset.y.abs() < 1.0e-3);
        assert!(sunrise.x > 0.0 && sunset.x < 0.0);
    }

    #[test]
    fn every_game_system_initializes_without_ecs_conflicts() {
        use bevy::ecs::system::{IntoSystem, System};
        // Инициализация каждой системы проверяет доступы её параметров:
        // любой конфликт запросов (B0001) паникует здесь, в cargo test,
        // а не в CI-смоуке при запуске игры.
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
            setup,
            controls,
            update_sky,
            update_world,
            update_vehicle_fx,
            update_player_weapon,
            service_points,
            vehicle_effects,
            bob_service_markers,
            log_render_stats,
            dump_startup_textures,
            watch_new_textures,
            apply_game_update,
            menu::setup_interface,
            menu::build_interface,
            menu::menu_input,
            menu::style_menu,
            menu::update_hud_panels,
            menu::update_speed_readout,
            menu::fade_overlay,
            menu::update_banner,
            weapon_wheel::setup_wheel,
            weapon_wheel::update_weapon_wheel,
            audio::play_audio_cues,
            audio::update_audio_loops,
            updater::tick_update_flow,
        );
    }

    #[test]
    fn camera_fov_widens_with_speed() {
        assert!((camera_fov(0.0) - 0.88).abs() < 1.0e-5);
        assert!((camera_fov(ui::MAX_CAR_SPEED) - 1.04).abs() < 1.0e-5);
        assert!(camera_fov(22.0) > camera_fov(0.0));
    }

    #[test]
    fn walking_uses_camera_relative_directions() {
        let forward = walk_direction(0.0, 1.0, 0.0);
        let right = walk_direction(1.0, 0.0, 0.0);
        assert!(forward.distance(Vec3::NEG_Z) < 1.0e-5);
        assert!(right.distance(Vec3::X) < 1.0e-5);
        let turned_forward = walk_direction(0.0, 1.0, std::f32::consts::FRAC_PI_2);
        assert!(turned_forward.distance(Vec3::NEG_X) < 1.0e-5);
    }

    #[test]
    fn jump_rises_and_returns_to_ground() {
        let (mut y, mut speed, mut grounded) =
            integrate_jump(PLAYER_GROUND_Y, 0.0, true, true, 0.1);
        assert!(y > PLAYER_GROUND_Y && speed > 0.0 && !grounded);
        for _ in 0..40 {
            (y, speed, grounded) = integrate_jump(y, speed, grounded, false, 0.05);
        }
        assert_eq!(y, PLAYER_GROUND_Y);
        assert_eq!(speed, 0.0);
        assert!(grounded);
    }

    #[test]
    fn jump_clears_a_tall_step() {
        let mut y = PLAYER_GROUND_Y;
        let mut speed = PLAYER_JUMP_SPEED;
        let mut grounded = false;
        let mut peak = y;
        for _ in 0..200 {
            let (next_y, next_speed, next_grounded) =
                integrate_jump(y, speed, grounded, false, 0.016);
            y = next_y;
            speed = next_speed;
            grounded = next_grounded;
            peak = peak.max(y);
            if grounded {
                break;
            }
        }
        assert!(peak - PLAYER_GROUND_Y > 1.5);
        assert_eq!(y, PLAYER_GROUND_Y);
    }

    #[test]
    fn limbs_swing_in_opposite_phase_and_rest_when_standing() {
        let phase = 0.8;
        let left = limb_swing(phase, 0.0, WALK_LIMB_SWING, true);
        let right = limb_swing(phase, std::f32::consts::PI, WALK_LIMB_SWING, true);
        assert!((left + right).abs() < 1.0e-5);
        assert!(left.abs() > 0.0);
        assert_eq!(limb_swing(phase, 0.0, RUN_LIMB_SWING, false), 0.0);
        assert!(limb_swing(phase, 0.0, RUN_LIMB_SWING, true).abs() <= RUN_LIMB_SWING);
    }

    #[test]
    fn player_vehicle_and_walking_contacts_use_obb_not_circle_radius() {
        let parallel_car = physics::Body::vehicle(Vec2::new(2.0, 0.0), std::f32::consts::FRAC_PI_2);
        assert!(!vehicle_overlaps_any(Vec2::ZERO, 0.0, &[parallel_car]));
        assert!(vehicle_overlaps_any(
            Vec2::ZERO,
            0.0,
            &[physics::Body::vehicle(Vec2::new(0.0, 1.8), 0.0)],
        ));
        assert!(collides_vehicle_with_bodies(
            Vec2::ZERO,
            0.0,
            &[],
            &[physics::Body::person(Vec2::new(0.0, 1.5))],
        ));
        assert!(!collides_vehicle_with_bodies(
            Vec2::ZERO,
            0.0,
            &[],
            &[physics::Body::person(Vec2::new(1.5, 0.0))],
        ));

        let nearby_person = physics::Body::person(Vec2::new(0.75, 0.0));
        assert!(collides_walking_with_bodies(
            Vec2::ZERO,
            &[],
            &[nearby_person],
            PLAYER_BODY_RADIUS,
        ));
        // The center gap is 0.85 m, larger than the 0.80 m sum of half-extents.
        assert!(!collides_walking_with_bodies(
            Vec2::new(1.6, 0.0),
            &[],
            &[nearby_person],
            PLAYER_BODY_RADIUS,
        ));
    }

    #[test]
    fn driving_player_stops_before_vehicle_but_can_hit_pedestrians() {
        let traffic_car = physics::Body::vehicle(Vec2::ZERO, 0.0);
        let vehicle_blockers = vehicle_movement_obstacles(&[traffic_car]);
        assert_eq!(vehicle_blockers.len(), 1);
        let start = Vec2::new(-6.0, 0.0);
        let stopped = physics::move_with_slide(start, Vec2::new(12.0, 0.0), |point| {
            collides_vehicle_with_bodies(point, 0.0, &[], &vehicle_blockers)
        });
        assert!(stopped.x < -3.0);
        assert!(!collides_vehicle_with_bodies(
            stopped,
            0.0,
            &[],
            &vehicle_blockers,
        ));

        let pedestrian = physics::Body::person(Vec2::ZERO);
        let pedestrian_blockers = vehicle_movement_obstacles(&[pedestrian]);
        assert!(pedestrian_blockers.is_empty());
        let start = Vec2::new(-4.0, 0.0);
        let moved = physics::move_with_slide(start, Vec2::new(4.0, 0.0), |point| {
            collides_vehicle_with_bodies(point, 0.0, &[], &pedestrian_blockers)
        });
        assert!(moved.distance(Vec2::ZERO) < 1.0e-4);
        assert!(vehicle_overlaps_any(moved, 0.0, &[pedestrian]));
    }

    #[test]
    fn walking_player_slides_along_a_rotated_vehicle_obb() {
        let vehicle = physics::Body::vehicle(Vec2::ZERO, std::f32::consts::FRAC_PI_2);
        let start = Vec2::new(-3.0, 0.0);
        let moved = physics::move_with_slide(start, Vec2::new(6.0, 0.0), |point| {
            collides_walking_with_bodies(point, &[], &[vehicle], PLAYER_BODY_RADIUS)
        });
        assert!(moved.x < -1.3);
        assert!(moved.y.abs() < 1.0e-5);
        assert!(!collides_walking_with_bodies(
            moved,
            &[],
            &[vehicle],
            PLAYER_BODY_RADIUS,
        ));
    }

    #[test]
    fn mission_beacon_pulse_stays_within_visual_limits() {
        for time in [0.0, 0.7, 1.4, 2.1, 2.8] {
            let scale = mission_marker_scale(time);
            let intensity = mission_marker_light_intensity(time);
            assert!(scale.x >= 1.1 * (1.0 - MISSION_MARKER_PULSE));
            assert!(scale.y <= 2.6 * (1.0 + MISSION_MARKER_PULSE));
            assert!((340.0..=1_100.0).contains(&intensity));
        }
    }

    #[test]
    fn update_systems_never_grow_gpu_asset_counts() {
        // Регрессия утечки VRAM: ни одна система обновления не имеет права
        // добавлять текстуры, меши или материалы в цикле — именно это
        // забивало память GPU до чёрного экрана на 16×16.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<city_life::WantedState>();
        world.init_resource::<city_life::PlayerProbe>();
        world.init_resource::<audio::AudioCue>();
        world.init_resource::<bevy::ecs::message::Messages<AssetEvent<Image>>>();
        world.insert_resource(menu::InterfaceState::default());
        world.insert_resource(Game::default());
        let mut real = Time::<bevy::time::Real>::default();
        real.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(real);
        let mut frame = Time::<()>::default();
        frame.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(frame);

        // Анимация материалов — часть регрессии: дыхание неона и дрейф
        // воды обязаны обходиться без единого нового ассета.
        let animated_neon =
            world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    emissive: LinearRgba::rgb(1.0, 2.0, 3.0),
                    ..default()
                });
        let animated_water = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        world.init_resource::<city_life::CityGlowFx>();
        let mut glow = world.resource_mut::<city_life::CityGlowFx>();
        glow.neon
            .push((animated_neon.clone(), LinearRgba::rgb(1.0, 2.0, 3.0)));
        glow.water = Some(animated_water);
        let baseline = (
            world.resource::<Assets<Image>>().len(),
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<StandardMaterial>>().len(),
        );
        for _ in 0..48 {
            world
                .run_system_once(menu::fade_overlay)
                .expect("fade runs");
            world.run_system_once(menu::style_menu).expect("style runs");
            world
                .run_system_once(menu::update_hud_panels)
                .expect("hud runs");
            world.run_system_once(vehicle_effects).expect("fx runs");
            world.run_system_once(service_points).expect("services run");
            world.run_system_once(log_render_stats).expect("diag runs");
            world
                .resource_mut::<bevy::time::Time<bevy::time::Real>>()
                .advance_by(std::time::Duration::from_millis(100));
            world
                .run_system_once(city_life::animate_city_glow)
                .expect("glow runs");
            world
                .run_system_once(city_life::sway_foliage)
                .expect("sway runs");
            world
                .run_system_once(bob_service_markers)
                .expect("markers bob");
        }
        let neon_after = world
            .resource::<Assets<StandardMaterial>>()
            .get(&animated_neon)
            .expect("неон жив")
            .emissive;
        assert_ne!(
            neon_after,
            LinearRgba::rgb(1.0, 2.0, 3.0),
            "неон должен дышать, а не стоять колом"
        );
        let after = (
            world.resource::<Assets<Image>>().len(),
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<StandardMaterial>>().len(),
        );
        assert_eq!(
            baseline, after,
            "update-системы создали ассеты в цикле — это утечка VRAM"
        );
    }

    #[test]
    fn startup_textures_fit_a_small_vram_budget() {
        // Бюджет текстур доказан, а не предполагается: каждая стартовая
        // текстура — строго 512x512 с меткой для mem-diag, суммарно ≤ 6 МБ.
        let mut images = Assets::<Image>::default();
        let surfaces = procedural::add_surface_textures(&mut images);
        let (sand, water) = procedural::add_coast_textures(&mut images);
        let handles = [
            surfaces.asphalt.clone(),
            surfaces.pavement.clone(),
            surfaces.facade.clone(),
            surfaces.ground.clone(),
            sand,
            water,
            images.add(procedural::wanted_star_icon()),
        ];
        let mut total = 0_u64;
        for handle in &handles {
            let image = images.get(handle).expect("startup texture exists");
            let label = image.texture_descriptor.label.unwrap_or("?");
            assert!(
                image.width() <= 512 && image.height() <= 512,
                "текстура {label} больше 512x512"
            );
            assert!(!label.is_empty(), "у текстуры нет метки для mem-diag");
            total += u64::from(image.width()) * u64::from(image.height()) * 4;
        }
        assert_eq!(
            images.len(),
            7,
            "старт создаёт ровно семь процедурных текстур"
        );
        assert!(
            total <= 6 * 512 * 512 * 4 + 64 * 64 * 4,
            "стартовые текстуры весят больше 6 МБ вместе с иконкой звезды"
        );
        // Шрифты — строго два общих Handle<Font> на всю игру, а не по одному
        // на текстовый узел. Безымянные страницы атласов считает отдельный
        // тест all_ui_text_at_all_sizes_stays_within_the_texture_budget:
        // 6 процедурных + ≤ 12 страниц атласов = потолок 18 текстур, а не 61.
        let mut fonts = Assets::<Font>::default();
        let ui_fonts = ui::UiFonts::new(&mut fonts);
        assert_eq!(fonts.len(), 2, "должно быть ровно два шрифта-ассета");
        assert_ne!(ui_fonts.primary, ui_fonts.persian);
        assert!(
            images.len() + 12 <= 19,
            "потолок стартовых текстур превышен"
        );
    }

    #[test]
    fn texture_report_lists_every_image_with_dimensions_and_mb() {
        let mut images = Assets::<Image>::default();
        procedural::add_surface_textures(&mut images);
        let report = texture_report(&images);
        assert!(report.contains("mem-diag: tex neon-asphalt 512x512"));
        assert!(report.contains("MB"));
        assert!(report.contains("mem-diag: tex-total 4 images"));
    }

    #[test]
    fn shift_lock_makes_the_character_face_the_camera() {
        assert_eq!(facing_yaw_with_shift_lock(true, 1.2, Some(0.4), 0.1), 1.2);
        assert_eq!(facing_yaw_with_shift_lock(false, 1.2, Some(0.4), 0.1), 0.4);
        assert_eq!(facing_yaw_with_shift_lock(false, 1.2, None, 0.1), 0.1);
    }

    #[test]
    fn front_and_rear_player_lights_are_on_opposite_ends_with_distinct_materials() {
        const _: () = assert!(PLAYER_HEADLIGHT_LOCAL_Z < -1.0);
        const _: () = assert!(PLAYER_TAILLIGHT_LOCAL_Z > 1.0);
        assert_ne!(PLAYER_HEADLIGHT_LOCAL_Z, PLAYER_TAILLIGHT_LOCAL_Z);
        assert!(Vec3::new(0.0, 0.0, PLAYER_HEADLIGHT_LOCAL_Z).dot(vehicle_forward(0.0)) > 0.0);
        assert!(Vec3::new(0.0, 0.0, PLAYER_TAILLIGHT_LOCAL_Z).dot(vehicle_forward(0.0)) < 0.0);
    }

    #[test]
    fn player_facing_yaw_matches_forward_backward_and_rightward_motion() {
        let forward = facing_yaw(Vec3::NEG_Z).unwrap();
        let backward = facing_yaw(Vec3::Z).unwrap();
        let right = facing_yaw(Vec3::X).unwrap();
        assert!((forward - std::f32::consts::PI).abs() < 1.0e-5);
        assert!(backward.abs() < 1.0e-5);
        assert!((right - std::f32::consts::FRAC_PI_2).abs() < 1.0e-5);
        assert_eq!(facing_yaw(Vec3::ZERO), None);
    }

    #[test]
    fn new_game_keeps_the_building_list_and_starts_playing() {
        let mut game = Game::default();
        game.buildings.push(Vec2::new(24.0, 24.0));
        reset_run(&mut game);
        assert!(game.started);
        assert_eq!(game.buildings.len(), 1);
        assert_eq!(game.credits, 0);
        assert_eq!(game.stage, 0);
    }

    #[test]
    fn sun_peaks_at_noon_and_bottoms_out_at_midnight() {
        assert!((sun_height(0.5) - 1.0).abs() < 1.0e-5);
        assert!((sun_height(0.0) + 1.0).abs() < 1.0e-5);
        assert!(sun_height(0.25).abs() < 1.0e-4);
        assert!((sun_height(1.5) - sun_height(0.5)).abs() < 1.0e-5);
    }

    #[test]
    fn night_factor_runs_from_full_dark_to_full_day() {
        assert!((night_factor(0.0) - 1.0).abs() < 1.0e-5);
        assert_eq!(night_factor(0.5), 0.0);
        assert!(night_factor(0.25) > 0.0 && night_factor(0.25) < 0.2);
        assert!((daylight_factor(0.5) - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn clock_wraps_after_a_full_day_and_labels_hours() {
        let start = 0.92;
        let next = advance_clock(start, DAY_LENGTH_SECONDS * 0.1);
        assert!((next - 0.02).abs() < 1.0e-4);
        assert_eq!(clock_label(0.0), "00:00");
        assert_eq!(clock_label(0.5), "12:00");
        assert_eq!(clock_label(0.75), "18:00");
    }
}
