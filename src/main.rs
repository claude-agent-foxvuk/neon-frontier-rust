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
const NORTH_BEACH_WIDTH: f32 = 340.0 / 3.0;
const NORTH_WATER_START: f32 = NORTH_BEACH_START + NORTH_BEACH_WIDTH;
const CITY_GROUND_SIZE: f32 = 830.0;
const NORTH_WATER_DEPTH: f32 = 120.0;
const NORTH_WATER_FAR_EDGE: f32 = NORTH_WATER_START + NORTH_WATER_DEPTH;
const PLAYER_HEADLIGHT_LOCAL_Z: f32 = -2.02;
const PLAYER_TAILLIGHT_LOCAL_Z: f32 = 2.02;
const ROAD_SPACING: f32 = 48.0;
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
const WALK_LIMB_SWING: f32 = 0.55;
const RUN_LIMB_SWING: f32 = 0.95;
const DAY_LENGTH_SECONDS: f32 = 240.0;
const STAR_COUNT: usize = 150;
const SPAWN_PLAYER: Vec3 = Vec3::new(2.0, PLAYER_GROUND_Y, 2.0);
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
struct PlayerMuzzle;

#[derive(Component)]
struct ServiceMarker {
    spray: bool,
}

#[derive(Component)]
struct CarSmoke;

#[derive(Component)]
struct ExplosionFlash {
    timer: f32,
}

#[derive(Resource)]
struct PaintPalette(Vec<Handle<StandardMaterial>>);

#[derive(Resource)]
struct EffectsAssets {
    flash: Handle<Mesh>,
    flash_mat: Handle<StandardMaterial>,
}

/// Точки сервиса: (автосервис, оружейный тайник).
const SERVICE_SPRAY: Vec2 = Vec2::new(120.0, -72.0);
const SERVICE_STASH: Vec2 = Vec2::new(-72.0, 120.0);
const SPRAY_PRICE: u32 = 250;
const STASH_PRICE: u32 = 200;

/// Трамплины на магистралях.
const RAMP_SPOTS: [Vec2; 4] = [
    Vec2::new(192.0, -96.0),
    Vec2::new(-192.0, 96.0),
    Vec2::new(96.0, 192.0),
    Vec2::new(-96.0, -192.0),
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
    pending_action: Option<ui::MenuAction>,
    pending_adjust: Option<(ui::SettingsRow, i32)>,
    wheel_spin: f32,
    braking: bool,
    shake: f32,
    mission_timer: f32,
    car_health: f32,
    jump_t: f32,
    jump_duration: f32,
    jump_speed: f32,
    service_cooldown: f32,
    explosion_t: f32,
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
            pending_action: None,
            pending_adjust: None,
            wheel_spin: 0.0,
            braking: false,
            shake: 0.0,
            mission_timer: 180.0,
            car_health: 100.0,
            jump_t: 0.0,
            jump_duration: 0.0,
            jump_speed: 0.0,
            service_cooldown: 0.0,
            explosion_t: 0.0,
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
    *game = Game::default();
    game.buildings = buildings;
    game.settings = settings;
    game.bloom = settings.bloom;
    game.world_time = settings.time_of_day.world_time();
    game.mission_timer = missions::mission_timer(0);
    game.started = true;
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

/// Ошибки рендера (включая нехватку VRAM) не должны убивать игру:
/// логируем проблему и продолжаем работу вместо мгновенного выхода.
fn survive_render_errors(
    error: &bevy::render::error_handler::RenderError,
    _main_world: &mut World,
    _render_world: &mut World,
) -> bevy::render::error_handler::RenderErrorPolicy {
    error!("mem-diag: rendering error survived instead of quitting: {error:?}");
    bevy::render::error_handler::RenderErrorPolicy::Ignore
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
    info!(
        "mem-diag: images={} materials={} meshes={} entities={} image_events=+{added}/~{modified}",
        images.len(),
        materials.len(),
        meshes.len(),
        entities.iter().count()
    );
}

fn main() {
    let saved_language = save::load_language();
    // Тихое самообновление — всегда, до создания окна и загрузки ресурсов.
    updater::startup_update();
    let mut game = Game::default();
    game.settings.language = saved_language.unwrap_or_default();
    game.menu_screen = ui::initial_menu_screen(saved_language);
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
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (controls, update_sky, update_world, update_vehicle_fx).chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut scattering_media: ResMut<Assets<ScatteringMedium>>,
    mut game: ResMut<Game>,
) {
    let cube = meshes.add(Cuboid::default());
    let wheel_mesh = meshes.add(Cylinder::new(0.34, 0.24));
    let surfaces = procedural::add_surface_textures(&mut images);
    let ground = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.86, 0.82),
        base_color_texture: Some(surfaces.ground.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(240.0)),
        perceptual_roughness: 0.98,
        ..default()
    });
    let asphalt = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.88, 0.96),
        base_color_texture: Some(surfaces.asphalt.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(15.0, 300.0)),
        perceptual_roughness: 0.96,
        ..default()
    });
    let stripe = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.65, 0.18),
        emissive: LinearRgba::rgb(0.18, 0.09, 0.02),
        perceptual_roughness: 0.72,
        ..default()
    });
    let sidewalk = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.92, 0.94),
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
        ("downtown-a", Color::srgb(0.30, 0.38, 0.52), 0.55, 0.32),
        ("downtown-b", Color::srgb(0.22, 0.30, 0.46), 0.60, 0.28),
        ("industrial-a", Color::srgb(0.44, 0.46, 0.48), 0.12, 0.86),
        ("industrial-b", Color::srgb(0.36, 0.40, 0.42), 0.12, 0.88),
        ("residential-a", Color::srgb(0.72, 0.52, 0.40), 0.05, 0.82),
        ("residential-b", Color::srgb(0.64, 0.46, 0.38), 0.05, 0.84),
        ("waterfront-a", Color::srgb(0.82, 0.88, 0.90), 0.18, 0.62),
        ("waterfront-b", Color::srgb(0.68, 0.82, 0.86), 0.18, 0.60),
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
        base_color: Color::srgb(0.03, 0.48, 0.67),
        metallic: 0.65,
        perceptual_roughness: 0.28,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.12, 0.18),
        metallic: 0.85,
        perceptual_roughness: 0.08,
        ..default()
    });
    let rubber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.07, 0.08),
        perceptual_roughness: 0.95,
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
            Transform::from_xyz(c, 0.01, 0.0).with_scale(Vec3::new(11.0, 0.04, CITY_GROUND_SIZE)),
        ));
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(asphalt.clone()),
            Transform::from_xyz(0.0, 0.02, c).with_scale(Vec3::new(CITY_GROUND_SIZE, 0.04, 11.0)),
        ));
        // Разметка — только на магистральных улицах, чтобы город оставался лёгким.
        if n % 4 == 0 {
            for dash in -33..=33 {
                let d = dash as f32 * 12.0;
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stripe.clone()),
                    Transform::from_xyz(c, 0.05, d).with_scale(Vec3::new(0.18, 0.03, 5.0)),
                ));
                commands.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(stripe.clone()),
                    Transform::from_xyz(d, 0.06, c).with_scale(Vec3::new(5.0, 0.03, 0.18)),
                ));
            }
        }
    }

    let sidewalk_mesh = meshes.add(Cuboid::new(CITY_GROUND_SIZE, 0.12, 1.8));
    let side_curb_mesh = meshes.add(Cuboid::new(CITY_GROUND_SIZE, 0.18, 0.18));
    let crosswalk_x_mesh = meshes.add(Cuboid::new(0.42, 0.035, 6.2));
    let crosswalk_z_mesh = meshes.add(Cuboid::new(6.2, 0.035, 0.42));
    for road in -8..=8 {
        let c = road as f32 * ROAD_SPACING;
        for side in [-1.0, 1.0] {
            commands.spawn((
                Mesh3d(sidewalk_mesh.clone()),
                MeshMaterial3d(sidewalk.clone()),
                Transform::from_xyz(c + side * 7.2, 0.045, 0.0),
            ));
            commands.spawn((
                Mesh3d(sidewalk_mesh.clone()),
                MeshMaterial3d(sidewalk.clone()),
                Transform::from_xyz(0.0, 0.045, c + side * 7.2)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
            commands.spawn((
                Mesh3d(side_curb_mesh.clone()),
                MeshMaterial3d(curb.clone()),
                Transform::from_xyz(c + side * 5.9, 0.08, 0.0),
            ));
            commands.spawn((
                Mesh3d(side_curb_mesh.clone()),
                MeshMaterial3d(curb.clone()),
                Transform::from_xyz(0.0, 0.08, c + side * 5.9)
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
                            0.105,
                            intersection_z + side * 8.0,
                        ),
                    ));
                    commands.spawn((
                        Mesh3d(crosswalk_z_mesh.clone()),
                        MeshMaterial3d(crosswalk.clone()),
                        Transform::from_xyz(
                            intersection_x + side * 8.0,
                            0.105,
                            intersection_z + offset,
                        ),
                    ));
                }
            }
        }
    }

    for x in district_layout::GRID_MIN..=district_layout::GRID_MAX {
        for z in district_layout::GRID_MIN..=district_layout::GRID_MAX {
            let px = x as f32 * ROAD_SPACING + ROAD_SPACING * 0.5;
            let pz = z as f32 * ROAD_SPACING + ROAD_SPACING * 0.5;
            let lot = district_layout::lot_at_grid(x, z).expect("bounded city grid");
            let (half_x, half_z) = match lot.kind {
                district_layout::LotKind::Park => continue,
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
        Mesh3d(smoke_mesh),
        MeshMaterial3d(smoke_material),
        Transform::from_translation(game.car + Vec3::new(0.0, 1.35, -1.2)),
        Visibility::Hidden,
        CarSmoke,
    ));
    commands.insert_resource(EffectsAssets {
        flash: flash_mesh,
        flash_mat: flash_material,
    });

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
    for (index, spot) in [SERVICE_SPRAY, SERVICE_STASH].into_iter().enumerate() {
        commands.spawn((
            Mesh3d(service_mesh.clone()),
            MeshMaterial3d(service_glow[index].clone()),
            Transform::from_xyz(spot.x, 2.6, spot.y),
            ServiceMarker { spray: index == 0 },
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

    spawn_world_boundaries(&mut commands, &mut meshes, &mut materials);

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
                crate::models::CarStyle::Muscle,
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
        Mesh3d(smoke_mesh),
        MeshMaterial3d(smoke_material),
        Transform::from_translation(game.car + Vec3::new(0.0, 1.35, -1.2)),
        Visibility::Hidden,
        CarSmoke,
    ));
    commands.insert_resource(EffectsAssets {
        flash: flash_mesh,
        flash_mat: flash_material,
    });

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
    for (index, spot) in [SERVICE_SPRAY, SERVICE_STASH].into_iter().enumerate() {
        commands.spawn((
            Mesh3d(service_mesh.clone()),
            MeshMaterial3d(service_glow[index].clone()),
            Transform::from_xyz(spot.x, 2.6, spot.y),
            ServiceMarker { spray: index == 0 },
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

    spawn_world_boundaries(&mut commands, &mut meshes, &mut materials);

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
                Mesh3d(cube.clone()),
                MeshMaterial3d(player_mat.clone()),
                Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(0.60, 0.80, 0.36)),
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, 0.74, 0.0).with_scale(Vec3::splat(0.34)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent
                    .spawn((
                        Transform::from_xyz(side * 0.40, 0.42, 0.0),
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
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(player_mat.clone()),
                            Transform::from_xyz(0.0, -0.28, 0.0)
                                .with_scale(Vec3::new(0.16, 0.62, 0.20)),
                        ));
                    });
            }
            for side in [-1.0_f32, 1.0] {
                parent
                    .spawn((
                        Transform::from_xyz(side * 0.17, -0.15, 0.0),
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
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(glass.clone()),
                            Transform::from_xyz(0.0, -0.37, 0.0)
                                .with_scale(Vec3::new(0.22, 0.74, 0.24)),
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

    commands
        .spawn((
            Transform::from_translation(game.car),
            Visibility::default(),
            CarVisual,
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, -0.08, 0.0).with_scale(Vec3::new(1.94, 0.56, 4.1)),
                CarShell,
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, 0.30, -1.28).with_scale(Vec3::new(1.86, 0.30, 1.35)),
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, 0.30, 1.48).with_scale(Vec3::new(1.86, 0.30, 1.05)),
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, 0.62, 0.12).with_scale(Vec3::new(1.68, 0.52, 1.85)),
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(glass.clone()),
                Transform::from_xyz(0.0, 0.72, -0.86)
                    .with_rotation(Quat::from_rotation_x(-0.42))
                    .with_scale(Vec3::new(1.56, 0.62, 0.12)),
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(glass.clone()),
                Transform::from_xyz(0.0, 0.72, 1.02)
                    .with_rotation(Quat::from_rotation_x(0.32))
                    .with_scale(Vec3::new(1.50, 0.56, 0.12)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(glass.clone()),
                    Transform::from_xyz(side * 0.85, 0.72, 0.16)
                        .with_scale(Vec3::new(0.10, 0.40, 1.35)),
                ));
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(body.clone()),
                    Transform::from_xyz(side * 0.99, -0.12, 0.0)
                        .with_scale(Vec3::new(0.12, 0.20, 2.8)),
                ));
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(rubber.clone()),
                    Transform::from_xyz(side * 0.72, 0.02, PLAYER_HEADLIGHT_LOCAL_Z + 0.10)
                        .with_scale(Vec3::new(0.42, 0.22, 0.10)),
                ));
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(headlight.clone()),
                    Transform::from_xyz(side * 0.62, 0.10, PLAYER_HEADLIGHT_LOCAL_Z)
                        .with_scale(Vec3::new(0.34, 0.20, 0.10)),
                ));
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
                for (front, z) in [(true, -1.32_f32), (false, 1.42_f32)] {
                    parent
                        .spawn((
                            Transform::from_xyz(side * 0.96, -0.22, z)
                                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                            Visibility::default(),
                            WheelSpin {
                                front,
                                player: true,
                                angle: 0.0,
                            },
                        ))
                        .with_children(|wheel| {
                            wheel.spawn((
                                Mesh3d(wheel_mesh.clone()),
                                MeshMaterial3d(rubber.clone()),
                                Transform::default(),
                            ));
                            wheel.spawn((
                                Mesh3d(wheel_mesh.clone()),
                                MeshMaterial3d(roof_prop_material.clone()),
                                Transform::from_xyz(0.0, side * 0.06, 0.0)
                                    .with_scale(Vec3::new(0.92, 0.42, 0.92)),
                            ));
                        });
                }
            }
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(rubber.clone()),
                Transform::from_xyz(0.0, -0.16, PLAYER_HEADLIGHT_LOCAL_Z - 0.14)
                    .with_scale(Vec3::new(1.98, 0.24, 0.24)),
            ));
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(rubber.clone()),
                Transform::from_xyz(0.0, -0.16, PLAYER_TAILLIGHT_LOCAL_Z + 0.14)
                    .with_scale(Vec3::new(1.98, 0.24, 0.24)),
            ));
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
            illuminance: 14_000.0,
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
    commands.insert_resource(bevy::light::DirectionalLightShadowMap { size: 1024 });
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
        Tonemapping::TonyMcMapface,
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

/// Visible world boundaries: a wooden bulkhead along the sand line and metal
/// guardrails on the land edges, so the invisible collision limits read clearly.
fn spawn_world_boundaries(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let post_mesh = meshes.add(Cuboid::new(0.22, 1.0, 0.22));
    let rail_mesh = meshes.add(Cuboid::new(1.0, 0.12, 0.12));
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.31, 0.16),
        perceptual_roughness: 0.88,
        ..default()
    });
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.57, 0.62),
        metallic: 0.85,
        perceptual_roughness: 0.38,
        ..default()
    });

    // Sand-line bulkhead (the car limit at the beach).
    commands.spawn((
        Mesh3d(rail_mesh.clone()),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(0.0, 0.38, NORTH_BEACH_START).with_scale(Vec3::new(
            CITY_GROUND_SIZE,
            2.4,
            1.4,
        )),
    ));
    let mut x = -CITY_GROUND_SIZE * 0.5 + 4.0;
    while x < CITY_GROUND_SIZE * 0.5 {
        commands.spawn((
            Mesh3d(post_mesh.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 0.45, NORTH_BEACH_START).with_scale(Vec3::splat(1.15)),
        ));
        x += 24.0;
    }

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
            Transform::from_xyz(0.0, height, -WORLD_EDGE).with_scale(Vec3::new(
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
            Transform::from_xyz(x, 0.55, -WORLD_EDGE),
        ));
        x += 16.0;
    }
}

fn building_body(center: Vec2) -> physics::Body {
    let (half_x, half_z) = match district_layout::lot_at_center(center.x, center.y) {
        Some(district_layout::Lot {
            kind: district_layout::LotKind::Building { half_x, half_z },
            ..
        }) => (half_x, half_z),
        _ => (BUILDING_HALF, BUILDING_HALF),
    };
    physics::Body::new(center, half_x, half_z, 0.0)
}

fn walking_player_body(position: Vec2, clearance: f32) -> physics::Body {
    physics::Body::new(position, clearance, clearance, 0.0)
}

fn collides(pos: Vec2, radius: f32, buildings: &[Vec2]) -> bool {
    if !pos.is_finite()
        || !radius.is_finite()
        || pos.x.abs() + radius > WORLD_EDGE
        || pos.y - radius < -WORLD_EDGE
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

fn player_vehicle_body(position: Vec2, yaw: f32) -> physics::Body {
    physics::Body::vehicle(position, std::f32::consts::FRAC_PI_2 - yaw)
}

fn collides_vehicle(pos: Vec2, yaw: f32, buildings: &[Vec2]) -> bool {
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
        || pos.y - extent_z < -WORLD_EDGE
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

fn blocked_by_traffic(bodies: &[physics::Body], next: Vec3, clearance: f32) -> bool {
    let player = walking_player_body(Vec2::new(next.x, next.z), clearance);
    bodies
        .iter()
        .any(|body| physics::bodies_overlap(&player, body))
}

fn blocked_by_parked_car(next: Vec3, car: Vec3, yaw: f32, clearance: f32) -> bool {
    let player = walking_player_body(Vec2::new(next.x, next.z), clearance);
    let parked = player_vehicle_body(Vec2::new(car.x, car.z), yaw);
    physics::bodies_overlap(&player, &parked)
}

fn vehicle_movement_obstacles(bodies: &[physics::Body]) -> Vec<physics::Body> {
    bodies
        .iter()
        .copied()
        .filter(|body| {
            body.half_x > physics::PERSON_HALF_EXTENT || body.half_y > physics::PERSON_HALF_EXTENT
        })
        .collect()
}

fn vehicle_overlaps_any(position: Vec2, yaw: f32, obstacles: &[physics::Body]) -> bool {
    let vehicle = player_vehicle_body(position, yaw);
    obstacles
        .iter()
        .any(|obstacle| physics::bodies_overlap(&vehicle, obstacle))
}

/// Bodies that can hold the car inside them: nearby buildings, park objects
/// and traffic. Used to push the car out when a bad frame leaves it embedded.
fn vehicle_solid_obstacles(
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
fn vehicle_rotation_allowed(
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

/// Slide-friendly impact model: grazing and wall slides keep momentum, only
/// head-on impacts shed speed, and a stuck car settles at zero instead of
/// jittering between accelerate and impact frames.
fn impact_response(speed: f32, lateral_speed: f32, moved: Vec2, intended: Vec2) -> (f32, f32) {
    let intended_len = intended.length();
    if !speed.is_finite() || !lateral_speed.is_finite() || intended_len <= 0.05 {
        return (speed, lateral_speed);
    }
    let progress = moved.length() / intended_len;
    let alignment = if moved.length_squared() > 1.0e-6 {
        moved.normalize().dot(intended.normalize_or_zero())
    } else {
        0.0
    };
    if progress < 0.4 && alignment < 0.55 {
        let mut speed = speed * 0.22;
        if speed.abs() < 0.8 {
            speed = 0.0;
        }
        (speed, lateral_speed * 0.25)
    } else if progress < 0.8 {
        (speed * 0.94, lateral_speed * 0.9)
    } else {
        (speed, lateral_speed)
    }
}

/// Сцепление шин: меньше на высокой скорости, заметно меньше на песке
/// и почти пропадает при зажатом ручном тормозе — так машина уходит
/// в контролируемый занос.
pub fn tire_grip(handbrake: bool, speed_ratio: f32, on_sand: bool) -> f32 {
    let mut grip = 2.5 + 4.0 * (1.0 - speed_ratio.clamp(0.0, 1.0));
    if on_sand {
        grip *= 0.55;
    }
    if handbrake {
        grip *= 0.18;
    }
    grip
}

/// В заносе машина поворотчива: скорость набора угла рыскания растёт.
pub fn drift_yaw_boost(handbrake: bool) -> f32 {
    if handbrake { 1.45 } else { 1.0 }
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

fn collides_walking_with_bodies(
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

fn collides_vehicle_with_bodies(
    position: Vec2,
    yaw: f32,
    buildings: &[Vec2],
    obstacles: &[physics::Body],
) -> bool {
    collides_vehicle(position, yaw, buildings) || vehicle_overlaps_any(position, yaw, obstacles)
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

fn vehicle_speed_step(speed: f32, accelerating: bool, braking: bool, dt: f32) -> f32 {
    let dt = dt.max(0.0);
    if dt == 0.0 {
        return speed;
    }

    if braking {
        if speed > 0.0 {
            (speed - 15.0 * dt).max(0.0)
        } else {
            (speed - 5.5 * dt).max(-8.0)
        }
    } else if accelerating {
        if speed < 0.0 {
            (speed + 15.0 * dt).min(0.0)
        } else {
            (speed + 9.0 * dt).min(24.0)
        }
    } else {
        let rolling_and_aero_drag = (0.35 + speed.abs() * 0.025) * dt;
        if speed.abs() <= rolling_and_aero_drag {
            0.0
        } else {
            speed - speed.signum() * rolling_and_aero_drag
        }
    }
}

fn vehicle_forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

fn vehicle_right(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, -yaw.sin())
}

fn vehicle_steering_input(steer_left: bool, steer_right: bool) -> f32 {
    (steer_left as i32 - steer_right as i32) as f32
}

fn vehicle_steering_step(steering: f32, input: f32, dt: f32) -> f32 {
    let input = input.clamp(-1.0, 1.0);
    let dt = dt.max(0.0);
    let steering_rate = if input.abs() > 0.01 { 3.2 } else { 2.0 };
    let max_change = steering_rate * dt;
    let change = (input - steering).clamp(-max_change, max_change);
    (steering + change).clamp(-1.0, 1.0)
}

fn vehicle_yaw_step(yaw: f32, steering: f32, speed: f32, dt: f32) -> f32 {
    let yaw_rate = (speed / 3.2 * 0.50).clamp(-1.8, 1.8);
    yaw + steering * yaw_rate * dt.max(0.0)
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
        bloom: game.bloom,
        car_health: game.car_health,
        mag: game.mag,
        world_time: game.world_time,
        world: city_life::WorldSnapshot::default(),
    }
}

fn save_game(game: &Game, world: &city_life::WorldSnapshot) -> io::Result<()> {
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
    game.bloom = snapshot.bloom;
    game.settings.bloom = snapshot.bloom;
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
    if game.paused {
        game.mouse_captured = false;
    }
    cursor_options.visible = !game.mouse_captured;
    cursor_options.grab_mode = if game.mouse_captured {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };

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
            }
        } else {
            game.camera_yaw -= mouse_delta.x * sensitivity;
        }
        game.camera_pitch = (game.camera_pitch - mouse_delta.y * sensitivity).clamp(0.12, 1.05);
    }

    if keys.just_pressed(KeyCode::KeyB) {
        game.settings.bloom = !game.settings.bloom;
        game.bloom = game.settings.bloom;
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
    if !game.driving && keys.just_pressed(KeyCode::Digit1) && game.weapon != ui::Weapon::Fists {
        game.weapon = ui::Weapon::Fists;
        audio_cues.click = true;
    }
    if !game.driving && keys.just_pressed(KeyCode::Digit2) && game.weapon != ui::Weapon::Pistol {
        game.weapon = ui::Weapon::Pistol;
        audio_cues.click = true;
    }
    if !game.driving
        && game.weapon == ui::Weapon::Pistol
        && game.reload <= 0.0
        && game.mag < ui::WEAPON_MAG_SIZE
        && keys.just_pressed(KeyCode::KeyR)
    {
        game.reload = 1.25;
        audio_cues.reload = true;
    }
    if !game.driving && game.fire_cooldown <= 0.0 && attack_pressed {
        match game.weapon {
            ui::Weapon::Fists => {
                game.punch_cooldown = PUNCH_COOLDOWN;
                game.fire_cooldown = 0.35;
                game.shake = 0.9;
                audio_cues.punch = true;
                probe.punch = true;
            }
            ui::Weapon::Pistol => {
                if game.reload <= 0.0 && game.mag > 0 {
                    game.mag -= 1;
                    game.fire_cooldown = 0.42;
                    game.shake = 0.55;
                    audio_cues.shot = true;
                    probe.shoot = true;
                    if game.mag == 0 {
                        game.reload = 1.25;
                    }
                } else if game.mag == 0 && game.reload <= 0.0 {
                    game.reload = 1.25;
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
    if game.driving {
        game.player_moving = false;
        let accelerating = keys.pressed(KeyCode::KeyW);
        let braking = keys.pressed(KeyCode::KeyS);
        let steer_input =
            vehicle_steering_input(keys.pressed(KeyCode::KeyA), keys.pressed(KeyCode::KeyD));
        game.braking = braking && game.speed > 0.2;
        game.speed = vehicle_speed_step(game.speed, accelerating, braking, dt);
        game.steering = vehicle_steering_step(game.steering, steer_input, dt);
        let speed_ratio = (game.speed.abs() / 24.0).clamp(0.0, 1.0);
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
        let separated =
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
        let (speed, lateral) = impact_response(
            game.speed,
            game.lateral_speed,
            Vec2::new(moved.x - separated.x, moved.y - separated.y),
            intended,
        );
        if game.speed.abs() > 1.0 && speed.abs() < game.speed.abs() * 0.5 {
            audio_cues.impact = true;
            game.car_health -= (game.speed.abs() - speed.abs()) * 1.1;
            game.shake = (game.shake + 0.35).min(1.3);
            if game.car_health <= 0.0 {
                // Машину разнесло: вспышка, ремонт на спавне.
                game.car_health = 100.0;
                game.car = SPAWN_CAR;
                game.speed = 0.0;
                game.lateral_speed = 0.0;
                game.explosion_t = 0.9;
                game.shake = 1.3;
                game.notice =
                    i18n::t(game.settings.language, i18n::Message::ExplosionNotice).to_string();
                game.notice_timer = 3.5;
            }
        }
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
                    i18n::t(lang, i18n::Message::MissionCompleteNotice)
                        .replace("{}", &reward.to_string())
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

    if probe.health <= 0.0 {
        probe.health = 100.0;
        game.driving = false;
        game.speed = 0.0;
        game.steering = 0.0;
        game.lateral_speed = 0.0;
        game.player = SPAWN_PLAYER;
        game.car = SPAWN_CAR;
        game.player_vertical_speed = 0.0;
        game.player_grounded = true;
        game.player_moving = false;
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
}

fn update_sky(
    game: Res<Game>,
    mut sun: Single<(&mut DirectionalLight, &mut Transform), (With<SunLight>, Without<Moon>)>,
    mut fog: Single<&mut DistanceFog, With<FollowCamera>>,
    mut stars: Query<&mut Visibility, (With<Star>, Without<Moon>)>,
    mut moons: Query<
        (&mut Transform, &mut Visibility),
        (With<Moon>, Without<Star>, Without<SunLight>),
    >,
) {
    let daylight = daylight_factor(game.world_time);
    let dusk = (1.0 - (2.0 * daylight - 1.0).abs()).clamp(0.0, 1.0);
    let direction = sun_direction(game.world_time);
    let (light, sun_transform) = &mut *sun;
    light.illuminance = 240.0 + daylight * daylight * 14_000.0;
    light.color = Color::srgb(
        (0.55 + daylight * 0.30 + dusk * 0.34).min(1.0),
        (0.58 + daylight * 0.33 + dusk * 0.12).min(1.0),
        (0.74 + daylight * 0.22 - dusk * 0.28).clamp(0.28, 1.0),
    );
    **sun_transform =
        Transform::from_translation(direction * 120.0).looking_at(Vec3::ZERO, Vec3::Y);
    fog.color = Color::srgb(
        0.018 + daylight * 0.022,
        0.030 + daylight * 0.036,
        0.060 + daylight * 0.048,
    );
    fog.directional_light_color = Color::srgba(
        0.28 + daylight * 0.12,
        0.42 + daylight * 0.16,
        0.72 + daylight * 0.10,
        0.18,
    );
    let visibility_range = 190.0 + (1.0 - daylight) * 620.0;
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
        &mut Transform,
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
) {
    let elapsed_secs = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    game.world_time = advance_clock(game.world_time, dt);
    game.shake = (game.shake - dt * 2.4).max(0.0);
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
    for mut transform in &mut cars {
        transform.translation = game.car;
        transform.rotation = Quat::from_rotation_y(game.yaw);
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
    let radius = if menu_view {
        96.0
    } else if game.driving {
        14.0
    } else {
        12.0
    };
    let pitch = if menu_view {
        0.24 + (menu_t * 0.11).sin() * 0.06
    } else {
        game.camera_pitch
    };
    let offset = Vec3::new(
        camera_yaw.sin() * pitch.cos(),
        pitch.sin(),
        camera_yaw.cos() * pitch.cos(),
    ) * radius;
    let desired = target + offset;
    for (entity, mut camera, mut projection, bloom) in &mut cameras {
        let blend = (real.delta_secs() * 4.0).clamp(0.0, 1.0);
        camera.translation = camera.translation.lerp(desired, blend);
        if game.shake > 0.0 {
            let shake = game.shake * 0.34;
            camera.translation += Vec3::new(
                (real.elapsed_secs() * 47.0).sin() * shake,
                (real.elapsed_secs() * 39.0).sin() * shake * 0.7,
                (real.elapsed_secs() * 53.0).sin() * shake,
            );
        }
        // GTA-прицеливание: герой смещён влево, центр экрана — точка прицела.
        let aim_offset = if menu_view || game.driving {
            Vec3::ZERO
        } else {
            Vec3::new(camera_yaw.cos(), 0.0, -camera_yaw.sin()) * 1.15
        };
        camera.look_at(target + aim_offset, Vec3::Y);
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
    mut pistols: Query<&mut Visibility, (With<PlayerPistol>, Without<PlayerMuzzle>)>,
    mut muzzles: Query<&mut Visibility, (With<PlayerMuzzle>, Without<PlayerPistol>)>,
) {
    let armed = game.started && !game.driving && game.weapon == ui::Weapon::Pistol;
    for mut visibility in &mut pistols {
        write_visibility_local(&mut visibility, armed);
    }
    let flashing = armed && game.fire_cooldown > 0.30;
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
        && position.distance(SERVICE_SPRAY) < 6.5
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

/// Дым из капота при сильном уроне и вспышка взрыва.
fn vehicle_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Game>,
    effects: Option<Res<EffectsAssets>>,
    mut smoke: Query<(&mut Transform, &mut Visibility), (With<CarSmoke>, Without<ExplosionFlash>)>,
    mut flashes: Query<(&mut Transform, &mut ExplosionFlash, &mut Visibility), Without<CarSmoke>>,
    mut last_explosion: Local<f32>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut transform, mut visibility) in &mut smoke {
        let damaged = game.car_health < 45.0 && game.started && game.car_health > 0.0;
        write_visibility_local(&mut visibility, damaged);
        transform.translation = game.car + Vec3::new(0.0, 1.35, -1.2);
        if damaged {
            let pulse = 0.55 + 0.25 * (time.elapsed_secs() * 4.0).sin();
            transform.scale = Vec3::splat(pulse);
        }
    }
    if game.explosion_t > *last_explosion && effects.is_some() {
        let effects = effects.unwrap();
        commands.spawn((
            Mesh3d(effects.flash.clone()),
            MeshMaterial3d(effects.flash_mat.clone()),
            Transform::from_translation(game.car + Vec3::new(0.0, 1.0, 0.0)),
            Visibility::default(),
            ExplosionFlash { timer: 0.9 },
        ));
    }
    *last_explosion = game.explosion_t;
    for (mut transform, mut flash, mut visibility) in &mut flashes {
        flash.timer = (flash.timer - dt).max(0.0);
        let t = 1.0 - flash.timer / 0.9;
        transform.translation = game.car + Vec3::new(0.0, 1.0, 0.0);
        transform.scale = Vec3::splat(1.0 + t * 7.0);
        write_visibility_local(&mut visibility, flash.timer > 0.0);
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
    fn building_collision_and_clear_road() {
        let buildings = vec![Vec2::new(24.0, 24.0)];
        assert!(collides(Vec2::new(24.0, 24.0), 0.5, &buildings));
        assert!(!collides(Vec2::new(0.0, 0.0), 0.5, &buildings));
    }

    #[test]
    fn world_boundary_blocks_escape_except_through_the_north_coast() {
        assert!(collides(Vec2::new(WORLD_EDGE, 0.0), 1.0, &[]));
        assert!(collides(Vec2::new(0.0, -WORLD_EDGE), 1.0, &[]));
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
    fn beach_is_one_third_of_its_previous_width() {
        assert!((NORTH_BEACH_WIDTH - 340.0 / 3.0).abs() < 1.0e-3);
        assert!((NORTH_WATER_START - NORTH_BEACH_START - NORTH_BEACH_WIDTH).abs() < 1.0e-3);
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
    fn camera_fov_widens_with_speed() {
        assert!((camera_fov(0.0) - 0.88).abs() < 1.0e-5);
        assert!((camera_fov(24.0) - 1.04).abs() < 1.0e-5);
        assert!(camera_fov(12.0) > camera_fov(0.0));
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
    fn walking_uses_camera_relative_directions() {
        let forward = walk_direction(0.0, 1.0, 0.0);
        let right = walk_direction(1.0, 0.0, 0.0);
        assert!(forward.distance(Vec3::NEG_Z) < 1.0e-5);
        assert!(right.distance(Vec3::X) < 1.0e-5);
        let turned_forward = walk_direction(0.0, 1.0, std::f32::consts::FRAC_PI_2);
        assert!(turned_forward.distance(Vec3::NEG_X) < 1.0e-5);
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
        }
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
    fn head_on_impact_stops_cleanly_without_speed_jitter() {
        let (speed, lateral) = impact_response(12.0, 1.0, Vec2::ZERO, Vec2::new(0.0, 1.0));
        assert!((speed - 12.0 * 0.22).abs() < 1.0e-4);
        assert!((lateral - 0.25).abs() < 1.0e-4);
        let (settled, _) = impact_response(speed, 0.0, Vec2::ZERO, Vec2::new(0.0, 1.0));
        assert_eq!(settled, 0.0);
    }

    #[test]
    fn wall_slides_keep_momentum_and_grazes_only_damp_softly() {
        let (slide, _) = impact_response(
            12.0,
            0.0,
            Vec2::new(0.6, 1.0).normalize() * 0.8,
            Vec2::new(0.0, 1.0),
        );
        assert!((slide - 12.0).abs() < 1.0e-4);
        let (graze, _) = impact_response(12.0, 0.0, Vec2::new(0.0, 0.5), Vec2::new(0.0, 1.0));
        assert!(graze < 12.0 && graze > 10.0);
    }

    #[test]
    fn impact_response_tolerates_zero_and_invalid_inputs() {
        let (speed, lateral) = impact_response(5.0, 2.0, Vec2::ZERO, Vec2::ZERO);
        assert_eq!((speed, lateral), (5.0, 2.0));
        let (speed, _) = impact_response(f32::NAN, 0.0, Vec2::new(1.0, 0.0), Vec2::new(1.0, 0.0));
        assert!(speed.is_nan());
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

    #[test]
    fn handbrake_and_sand_reduce_grip_for_controlled_drift() {
        let grip = tire_grip(false, 0.5, false);
        let handbrake = tire_grip(true, 0.5, false);
        let sand = tire_grip(false, 0.5, true);
        assert!(handbrake < grip);
        assert!(sand < grip);
        assert!(tire_grip(true, 0.5, true) < handbrake);
        // На малой скорости сцепление выше — машина не скользит сама по себе.
        assert!(tire_grip(false, 0.0, false) > tire_grip(false, 1.0, false));
        assert_eq!(drift_yaw_boost(true) > 1.0, true);
        assert_eq!(drift_yaw_boost(false), 1.0);
    }

    #[test]
    fn shift_lock_makes_the_character_face_the_camera() {
        assert_eq!(facing_yaw_with_shift_lock(true, 1.2, Some(0.4), 0.1), 1.2);
        assert_eq!(facing_yaw_with_shift_lock(false, 1.2, Some(0.4), 0.1), 0.4);
        assert_eq!(facing_yaw_with_shift_lock(false, 1.2, None, 0.1), 0.1);
    }

    #[test]
    fn braking_reaches_zero_before_reverse() {
        let moving = vehicle_speed_step(12.0, false, true, 0.25);
        assert!(moving < 12.0 && moving > 0.0);
        let stopped = vehicle_speed_step(moving, false, true, 1.0);
        assert_eq!(stopped, 0.0);
        let reversing = vehicle_speed_step(stopped, false, true, 0.1);
        assert!(reversing < 0.0);
    }

    #[test]
    fn throttle_change_from_reverse_brakes_before_accelerating_forward() {
        let first = vehicle_speed_step(-8.0, true, false, 0.25);
        assert!(first < 0.0);
        let at_rest = vehicle_speed_step(first, true, false, 1.0);
        assert_eq!(at_rest, 0.0);
        let forward = vehicle_speed_step(at_rest, true, false, 0.1);
        assert!(forward > 0.0);
    }

    #[test]
    fn coasting_keeps_momentum_then_settles_without_reversing() {
        let first = vehicle_speed_step(20.0, false, false, 0.1);
        assert!(first < 20.0 && first > 0.0);
        let mut speed = 1.0;
        for _ in 0..300 {
            speed = vehicle_speed_step(speed, false, false, 0.05);
            assert!(speed >= 0.0);
        }
        assert_eq!(speed, 0.0);
    }

    #[test]
    fn steering_changes_smoothly_toward_input_and_self_centers() {
        let first = vehicle_steering_step(0.0, 1.0, 0.05);
        let second = vehicle_steering_step(first, 1.0, 0.05);
        assert!(first > 0.0 && first < 1.0);
        assert!(second > first && second < 1.0);
        let centered = vehicle_steering_step(second, 0.0, 0.05);
        assert!(centered < second && centered > 0.0);
    }

    #[test]
    fn a_and_d_bindings_turn_left_and_right_in_forward_motion() {
        let a = vehicle_steering_input(true, false);
        let d = vehicle_steering_input(false, true);
        assert_eq!(a, 1.0);
        assert_eq!(d, -1.0);
        let left = vehicle_yaw_step(0.0, vehicle_steering_step(0.0, a, 0.1), 12.0, 0.1);
        let right = vehicle_yaw_step(0.0, vehicle_steering_step(0.0, d, 0.1), 12.0, 0.1);
        assert!(left > 0.0);
        assert!(right < 0.0);
        assert_eq!(vehicle_forward(0.0), Vec3::NEG_Z);
        assert_eq!(vehicle_right(0.0), Vec3::X);
        assert!(vehicle_forward(left).x < 0.0);
        assert!(vehicle_forward(right).x > 0.0);
        let start_forward = Vec3::NEG_Z;
        let camera_right = Vec3::X;
        let left_forward = vehicle_forward(left);
        let right_forward = vehicle_forward(right);
        assert!((left_forward - start_forward).dot(camera_right) < 0.0);
        assert!((right_forward - start_forward).dot(camera_right) > 0.0);
    }

    #[test]
    fn front_and_rear_player_lights_are_on_opposite_ends_with_distinct_materials() {
        assert!(PLAYER_HEADLIGHT_LOCAL_Z < -1.0);
        assert!(PLAYER_TAILLIGHT_LOCAL_Z > 1.0);
        assert_ne!(PLAYER_HEADLIGHT_LOCAL_Z, PLAYER_TAILLIGHT_LOCAL_Z);
        assert!(Vec3::new(0.0, 0.0, PLAYER_HEADLIGHT_LOCAL_Z).dot(vehicle_forward(0.0)) > 0.0);
        assert!(Vec3::new(0.0, 0.0, PLAYER_TAILLIGHT_LOCAL_Z).dot(vehicle_forward(0.0)) < 0.0);
    }

    #[test]
    fn steering_turns_left_in_forward_motion_and_reverses_in_reverse() {
        let forward = vehicle_yaw_step(0.0, 1.0, 12.0, 0.1);
        let reverse = vehicle_yaw_step(0.0, 1.0, -12.0, 0.1);
        assert!(forward > 0.0);
        assert!(reverse < 0.0);
        assert!(vehicle_forward(forward).x < 0.0);
        assert!(vehicle_forward(reverse).x > 0.0);
        assert_eq!(vehicle_yaw_step(0.7, 1.0, 12.0, 0.0), 0.7);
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
