use bevy::prelude::*;
use std::fmt::Write as _;
use std::io;

use crate::city_life::{CitizenSave, OfficerSave, PatrolSave, TrafficSave, WorldSnapshot};

pub const SAVE_FILE_NAME: &str = "neon_frontier_save.txt";
pub const SETTINGS_FILE_NAME: &str = "neon_frontier_settings.txt";
const SETTINGS_HEADER: &str = "NEON_FRONTIER_SETTINGS_V1";
const SETTINGS_SCHEMA: &str = "schema = 1";
const DEFAULT_WORLD_TIME: f32 = 0.32;

/// Все настройки хранятся в одном независимом от мирового сейва файле.
/// Это позволяет сохранить выбор языка ещё до первого запуска игры.
pub fn encode_settings(settings: &crate::ui::GameSettings) -> String {
    let mut text = String::from("NEON_FRONTIER_SETTINGS_V1\nschema = 1\n");
    text.push_str(&format!("quality = {}\n", settings.quality.code()));
    text.push_str(&format!("bloom = {}\n", settings.bloom as u8));
    text.push_str(&format!("sensitivity = {:.9}\n", settings.sensitivity));
    text.push_str(&format!("time_of_day = {}\n", settings.time_of_day.code()));
    text.push_str(&format!("shift_lock = {}\n", settings.shift_lock as u8));
    text.push_str(&format!("sound = {}\n", settings.sound as u8));
    text.push_str(&format!(
        "invert_mouse_y = {}\n",
        settings.invert_mouse_y as u8
    ));
    text.push_str(&format!("language = {}\n", settings.language.code()));
    text
}

fn settings_flag(value: &str) -> Option<bool> {
    match value {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

/// Читает только текущую схему настроек V1. Старые файлы и отдельный
/// языковый файл намеренно не мигрируются и не читаются.
pub fn decode_settings(text: &str) -> Option<crate::ui::GameSettings> {
    use crate::ui::{GameSettings, Quality, SENSITIVITY_LEVELS, TimeOfDay};
    use std::collections::HashMap;

    let mut lines = text.lines();
    if lines.next()? != SETTINGS_HEADER || lines.next()? != SETTINGS_SCHEMA {
        return None;
    }
    let mut fields = HashMap::new();
    for line in lines {
        let (key, value) = line.split_once('=')?;
        if fields.insert(key.trim(), value.trim()).is_some() {
            return None;
        }
    }
    if fields.len() != 8 {
        return None;
    }
    let value = |key: &str| fields.get(key).copied();
    let sensitivity = value("sensitivity")?.parse::<f32>().ok()?;
    if !SENSITIVITY_LEVELS.contains(&sensitivity) {
        return None;
    }
    Some(GameSettings {
        quality: Quality::from_code(value("quality")?)?,
        bloom: settings_flag(value("bloom")?)?,
        sensitivity,
        time_of_day: TimeOfDay::from_code(value("time_of_day")?)?,
        shift_lock: settings_flag(value("shift_lock")?)?,
        sound: settings_flag(value("sound")?)?,
        invert_mouse_y: settings_flag(value("invert_mouse_y")?)?,
        language: crate::i18n::Language::from_code(value("language")?)?,
    })
}

pub fn save_settings_at(
    path: impl AsRef<std::path::Path>,
    settings: &crate::ui::GameSettings,
) -> io::Result<()> {
    std::fs::write(path, encode_settings(settings))
}

pub fn load_settings_at(path: impl AsRef<std::path::Path>) -> Option<crate::ui::GameSettings> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| decode_settings(&text))
}

pub fn save_settings(settings: &crate::ui::GameSettings) -> io::Result<()> {
    save_settings_at(SETTINGS_FILE_NAME, settings)
}

pub fn load_settings() -> Option<crate::ui::GameSettings> {
    load_settings_at(SETTINGS_FILE_NAME)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub player: Vec3,
    pub car: Vec3,
    pub yaw: f32,
    pub speed: f32,
    pub steering: f32,
    pub lateral_speed: f32,
    pub player_facing_yaw: f32,
    pub player_moving: bool,
    pub player_running: bool,
    pub player_vertical_speed: f32,
    pub player_grounded: bool,
    pub punch_cooldown: f32,
    pub camera_yaw: f32,
    pub camera_orbit: f32,
    pub camera_pitch: f32,
    pub stage: usize,
    pub credits: u32,
    pub driving: bool,
    pub car_health: f32,
    pub mag: u32,
    pub world_time: f32,
    pub world: WorldSnapshot,
}

fn record(values: &[f32], flag: Option<bool>) -> String {
    let mut line = String::new();
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            line.push(' ');
        }
        let _ = write!(line, "{:.9}", value);
    }
    if let Some(flag) = flag {
        line.push(' ');
        line.push_str(if flag { "true" } else { "false" });
    }
    line.push('\n');
    line
}

fn record_with_two_flags(values: &[f32], first: bool, second: bool) -> String {
    let mut line = record(values, Some(first));
    line.pop();
    line.push(' ');
    line.push_str(if second { "true" } else { "false" });
    line.push('\n');
    line
}

pub fn encode_snapshot(snapshot: &Snapshot) -> String {
    // Мировой формат сброшен на схему 1. Настройки живут отдельно,
    // поэтому в сейве нет дублирующих bloom/invert_mouse_y полей.
    let mut text = String::from("NEON_FRONTIER_SAVE_V1\nschema = 1\n");
    text.push_str(&format!(
        "player = {} {} {}\n",
        snapshot.player.x, snapshot.player.y, snapshot.player.z
    ));
    text.push_str(&format!(
        "car = {} {} {}\n",
        snapshot.car.x, snapshot.car.y, snapshot.car.z
    ));
    text.push_str(&format!(
        "motion = {} {} {} {}\n",
        snapshot.yaw, snapshot.speed, snapshot.steering, snapshot.lateral_speed
    ));
    text.push_str(&format!(
        "pose = {} {} {}\n",
        snapshot.player_facing_yaw, snapshot.player_vertical_speed, snapshot.punch_cooldown
    ));
    text.push_str(&format!(
        "flags = {} {} {}\n",
        snapshot.player_moving as u8, snapshot.player_running as u8, snapshot.driving as u8
    ));
    text.push_str(&format!("grounded = {}\n", snapshot.player_grounded as u8));
    text.push_str(&format!(
        "camera = {} {} {}\n",
        snapshot.camera_yaw, snapshot.camera_orbit, snapshot.camera_pitch
    ));
    text.push_str(&format!(
        "progress = {} {} {}\n",
        snapshot.stage, snapshot.credits, snapshot.world_time
    ));
    text.push_str(&format!(
        "vehicle = {} {}\n",
        snapshot.car_health, snapshot.mag
    ));
    let world = &snapshot.world;
    let status = [world.health, world.wanted_level as f32, world.wanted_timer];
    text.push_str(&record(&status, None));
    text.push_str(&format!("{}\n", world.traffic.len()));
    for car in &world.traffic {
        let values = [
            car.position.x,
            car.position.y,
            car.position.z,
            car.speed,
            car.direction,
            car.lane_offset,
            car.avoid_offset,
            car.stop_timer,
        ];
        text.push_str(&record(&values, Some(car.along_x)));
    }
    text.push_str(&format!("{}\n", world.citizens.len()));
    for citizen in &world.citizens {
        let values = [
            citizen.origin.x,
            citizen.origin.y,
            citizen.origin.z,
            citizen.phase,
            citizen.speed,
            citizen.range,
            citizen.displacement.x,
            citizen.displacement.y,
            citizen.displacement.z,
            citizen.knock_velocity.x,
            citizen.knock_velocity.y,
            citizen.knock_velocity.z,
            citizen.knocked,
            citizen.health,
        ];
        text.push_str(&record_with_two_flags(
            &values,
            citizen.along_x,
            citizen.dead,
        ));
    }
    text.push_str(&format!("{}\n", world.patrols.len()));
    for patrol in &world.patrols {
        let values = [
            patrol.position.x,
            patrol.position.y,
            patrol.position.z,
            patrol.phase,
        ];
        text.push_str(&record(&values, None));
    }
    text.push_str(&format!("{}\n", world.officers.len()));
    for officer in &world.officers {
        let values = [
            officer.position.x,
            officer.position.y,
            officer.position.z,
            officer.shot_timer,
        ];
        text.push_str(&record(&values, Some(officer.active)));
    }
    text
}

fn parse_numbers(line: &str, count: usize) -> Option<Vec<f32>> {
    let values = line
        .split_whitespace()
        .map(str::parse::<f32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if values.len() == count {
        Some(values)
    } else {
        None
    }
}

fn parse_flag(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_numbers_and_flag(line: &str, count: usize) -> Option<(Vec<f32>, bool)> {
    let mut parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != count + 1 {
        return None;
    }
    let flag = parse_flag(parts.pop()?)?;
    let values = parts
        .iter()
        .map(|value| value.parse::<f32>().ok())
        .collect::<Option<Vec<_>>>()?;
    Some((values, flag))
}

fn parse_numbers_and_two_flags(line: &str, count: usize) -> Option<(Vec<f32>, bool, bool)> {
    let mut parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != count + 2 {
        return None;
    }
    let second = parse_flag(parts.pop()?)?;
    let first = parse_flag(parts.pop()?)?;
    let values = parts
        .iter()
        .map(|value| value.parse::<f32>().ok())
        .collect::<Option<Vec<_>>>()?;
    Some((values, first, second))
}

fn parse_count(line: &str, limit: usize) -> Option<usize> {
    let count = line.parse::<usize>().ok()?;
    if count <= limit { Some(count) } else { None }
}

const MAX_RECORDS: usize = 4_096;
const MAX_WORLD_COORDINATE: f32 = 430.0;
const PLAYER_GROUND_Y: f32 = 0.9;

fn valid_position(position: Vec3) -> bool {
    position.is_finite()
        && position.x.abs() <= MAX_WORLD_COORDINATE
        && position.z.abs() <= MAX_WORLD_COORDINATE
}

fn valid_snapshot(snapshot: &Snapshot) -> bool {
    valid_position(snapshot.player)
        && (PLAYER_GROUND_Y..=25.0).contains(&snapshot.player.y)
        && valid_position(snapshot.car)
        && (-2.0..=4.0).contains(&snapshot.car.y)
        && snapshot.yaw.is_finite()
        && snapshot.yaw.abs() <= 1_000_000.0
        && (-8.0..=24.0).contains(&snapshot.speed)
        && snapshot.steering.is_finite()
        && (-1.0..=1.0).contains(&snapshot.steering)
        && snapshot.lateral_speed.is_finite()
        && (-4.0..=4.0).contains(&snapshot.lateral_speed)
        && snapshot.player_facing_yaw.is_finite()
        && snapshot.player_facing_yaw.abs() <= 1_000_000.0
        && snapshot.player_vertical_speed.is_finite()
        && (-30.0..=30.0).contains(&snapshot.player_vertical_speed)
        && snapshot.punch_cooldown.is_finite()
        && (0.0..=0.45).contains(&snapshot.punch_cooldown)
        && snapshot.camera_yaw.is_finite()
        && snapshot.camera_yaw.abs() <= 1_000_000.0
        && snapshot.camera_orbit.is_finite()
        && snapshot.camera_orbit.abs() <= 1_000_000.0
        && (-0.55..=1.2).contains(&snapshot.camera_pitch)
        && snapshot.world_time.is_finite()
        && (0.0..=1.0).contains(&snapshot.world_time)
        && snapshot.car_health.is_finite()
        && (0.0..=100.0).contains(&snapshot.car_health)
        && snapshot.mag <= 12
        && (!snapshot.player_grounded
            || ((snapshot.player.y - PLAYER_GROUND_Y).abs() < 0.001
                && snapshot.player_vertical_speed.abs() < 0.001))
        && snapshot.world.health.is_finite()
        && (0.0..=100.0).contains(&snapshot.world.health)
        && snapshot.world.wanted_level <= 6
        && snapshot.world.wanted_timer.is_finite()
        && (0.0..=18.0).contains(&snapshot.world.wanted_timer)
        && snapshot.world.traffic.iter().all(|car| {
            valid_position(car.position)
                && car.speed.is_finite()
                && (0.0..=24.0).contains(&car.speed)
                && car.direction.is_finite()
                && (car.direction.abs() - 1.0).abs() < 0.001
                && car.lane_offset.is_finite()
                && car.lane_offset.abs() <= 12.0
                && car.avoid_offset.is_finite()
                && car.avoid_offset.abs() <= 12.0
                && car.stop_timer.is_finite()
                && (0.0..=10.0).contains(&car.stop_timer)
        })
        && snapshot.world.citizens.iter().all(|citizen| {
            valid_position(citizen.origin)
                && citizen.phase.is_finite()
                && citizen.phase.abs() <= 1_000.0
                && citizen.speed.is_finite()
                && (0.0..=5.0).contains(&citizen.speed)
                && citizen.range.is_finite()
                && (0.0..=20.0).contains(&citizen.range)
                && citizen.displacement.is_finite()
                && citizen.knock_velocity.is_finite()
                && citizen.knocked.is_finite()
                && (0.0..=2.0).contains(&citizen.knocked)
                && citizen.health.is_finite()
                && (0.0..=3.0).contains(&citizen.health)
        })
        && snapshot.world.patrols.iter().all(|patrol| {
            valid_position(patrol.position)
                && patrol.phase.is_finite()
                && patrol.phase.abs() <= 1_000.0
        })
        && snapshot.world.officers.iter().all(|officer| {
            valid_position(officer.position)
                && officer.shot_timer.is_finite()
                && (0.0..=5.0).contains(&officer.shot_timer)
        })
}

pub fn restore_counts_match(
    world: &WorldSnapshot,
    traffic: usize,
    citizens: usize,
    patrols: usize,
    officers: usize,
) -> bool {
    world.traffic.len() == traffic
        && world.citizens.len() == citizens
        && world.patrols.len() == patrols
        && world.officers.len() == officers
}

fn decode_world(lines: &mut std::str::Lines<'_>) -> Option<WorldSnapshot> {
    let status = parse_numbers(lines.next()?, 3)?;
    if !status[1].is_finite() || !(0.0..=6.0).contains(&status[1]) || status[1].fract() != 0.0 {
        return None;
    }
    let traffic_count = parse_count(lines.next()?, MAX_RECORDS)?;
    let mut traffic = Vec::with_capacity(traffic_count);
    for _ in 0..traffic_count {
        let (values, along_x) = parse_numbers_and_flag(lines.next()?, 8)?;
        traffic.push(TrafficSave {
            position: Vec3::new(values[0], values[1], values[2]),
            speed: values[3],
            direction: values[4],
            lane_offset: values[5],
            avoid_offset: values[6],
            stop_timer: values[7],
            along_x,
        });
    }
    let citizen_count = parse_count(lines.next()?, MAX_RECORDS)?;
    let mut citizens = Vec::with_capacity(citizen_count);
    for _ in 0..citizen_count {
        let (values, along_x, dead) = parse_numbers_and_two_flags(lines.next()?, 14)?;
        citizens.push(CitizenSave {
            origin: Vec3::new(values[0], values[1], values[2]),
            phase: values[3],
            speed: values[4],
            range: values[5],
            displacement: Vec3::new(values[6], values[7], values[8]),
            knock_velocity: Vec3::new(values[9], values[10], values[11]),
            knocked: values[12],
            health: values[13],
            along_x,
            dead,
        });
    }
    let patrol_count = parse_count(lines.next()?, MAX_RECORDS)?;
    let mut patrols = Vec::with_capacity(patrol_count);
    for _ in 0..patrol_count {
        let values = parse_numbers(lines.next()?, 4)?;
        patrols.push(PatrolSave {
            position: Vec3::new(values[0], values[1], values[2]),
            phase: values[3],
        });
    }
    let officer_count = parse_count(lines.next()?, MAX_RECORDS)?;
    let mut officers = Vec::with_capacity(officer_count);
    for _ in 0..officer_count {
        let (values, active) = parse_numbers_and_flag(lines.next()?, 4)?;
        officers.push(OfficerSave {
            position: Vec3::new(values[0], values[1], values[2]),
            shot_timer: values[3],
            active,
        });
    }
    let world = WorldSnapshot {
        health: status[0],
        wanted_level: status[1] as u8,
        wanted_timer: status[2],
        traffic,
        citizens,
        patrols,
        officers,
    };
    let sample = Snapshot {
        player: Vec3::new(0.0, PLAYER_GROUND_Y, 0.0),
        car: Vec3::new(0.0, 0.65, 0.0),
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
        camera_yaw: 0.0,
        camera_orbit: 0.0,
        camera_pitch: 0.38,
        stage: 0,
        credits: 0,
        driving: false,
        car_health: 100.0,
        mag: 12,
        world_time: DEFAULT_WORLD_TIME,
        world,
    };
    if valid_snapshot(&sample) {
        Some(sample.world)
    } else {
        None
    }
}

pub fn decode_snapshot(text: &str) -> Option<Snapshot> {
    let mut lines = text.lines();
    if lines.next()? != "NEON_FRONTIER_SAVE_V1" {
        return None;
    }
    // Только сброшенная схема 1: старые форматы мира не поддерживаются.
    if lines.next()? != "schema = 1" {
        return None;
    }
    let mut fields: Vec<(&str, Vec<f32>)> = Vec::with_capacity(9);
    for _ in 0..9 {
        let line = lines.next()?;
        let (key, values) = parse_key_values(line)?;
        fields.push((key, values));
    }
    let values = |key: &str| -> Option<Vec<f32>> {
        fields
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, values)| values.clone())
    };
    let player = values("player")?;
    let car = values("car")?;
    let motion = values("motion")?;
    let pose = values("pose")?;
    let flags = values("flags")?;
    let grounded = values("grounded")?;
    let camera = values("camera")?;
    let progress = values("progress")?;
    let vehicle = values("vehicle")?;
    if player.len() != 3
        || car.len() != 3
        || motion.len() != 4
        || pose.len() != 3
        || flags.len() != 3
        || grounded.len() != 1
        || camera.len() != 3
        || progress.len() != 3
        || vehicle.len() != 2
    {
        return None;
    }
    let stage = progress[0];
    if stage < 0.0 || stage > 1_000_000.0 {
        return None;
    }
    let credits = progress[1];
    if credits < 0.0 || credits > 4_000_000_000.0 {
        return None;
    }
    let mag = vehicle[1];
    if mag < 0.0 || mag > 30.0 {
        return None;
    }
    let world = decode_world(&mut lines)?;
    if lines.next().is_some() {
        return None;
    }
    let snapshot = Snapshot {
        player: Vec3::new(player[0], player[1], player[2]),
        car: Vec3::new(car[0], car[1], car[2]),
        yaw: motion[0],
        speed: motion[1],
        steering: motion[2],
        lateral_speed: motion[3],
        player_facing_yaw: pose[0],
        player_vertical_speed: pose[1],
        punch_cooldown: pose[2],
        player_moving: flags[0] > 0.5,
        player_running: flags[1] > 0.5,
        driving: flags[2] > 0.5,
        player_grounded: grounded[0] > 0.5,
        camera_yaw: camera[0],
        camera_orbit: camera[1],
        camera_pitch: camera[2],
        stage: stage as usize,
        credits: credits as u32,
        world_time: progress[2],
        car_health: vehicle[0],
        mag: mag as u32,
        world,
    };
    valid_snapshot(&snapshot).then_some(snapshot)
}

/// Записывает сохранение в основной файл игры.
pub fn save_snapshot(snapshot: &Snapshot) -> io::Result<()> {
    std::fs::write(SAVE_FILE_NAME, encode_snapshot(snapshot))
}

/// Читает сохранение; несовместимые файлы отвергаются целиком.
pub fn load_snapshot() -> io::Result<Snapshot> {
    let text = std::fs::read_to_string(SAVE_FILE_NAME)?;
    decode_snapshot(&text).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "incompatible or damaged save schema",
        )
    })
}

fn parse_key_values(line: &str) -> Option<(&str, Vec<f32>)> {
    let (key, rest) = line.split_once('=')?;
    let values = rest
        .split_whitespace()
        .map(|value| value.parse::<f32>().ok())
        .collect::<Option<Vec<f32>>>()?;
    Some((key.trim(), values))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Snapshot {
        Snapshot {
            player: Vec3::new(12.5, 1.1, -18.25),
            car: Vec3::new(14.0, 0.65, -20.0),
            yaw: 1.25,
            speed: 8.5,
            steering: 0.35,
            lateral_speed: -1.2,
            player_facing_yaw: 0.75,
            player_moving: true,
            player_running: true,
            player_vertical_speed: -2.4,
            player_grounded: false,
            punch_cooldown: 0.2,
            camera_yaw: 1.4,
            camera_orbit: -0.2,
            camera_pitch: 0.55,
            stage: 2,
            credits: 200,
            driving: true,
            car_health: 100.0,
            mag: 12,
            world_time: 0.73,
            world: WorldSnapshot {
                health: 64.0,
                wanted_level: 3,
                wanted_timer: 12.5,
                traffic: vec![TrafficSave {
                    position: Vec3::new(4.0, 0.48, 2.1),
                    speed: 7.2,
                    direction: -1.0,
                    along_x: true,
                    lane_offset: 0.6,
                    avoid_offset: -4.6,
                    stop_timer: 0.4,
                }],
                citizens: vec![CitizenSave {
                    origin: Vec3::new(-8.0, 0.82, 7.0),
                    phase: 1.25,
                    speed: 0.43,
                    range: 7.0,
                    along_x: false,
                    displacement: Vec3::new(0.5, 0.0, 0.25),
                    knock_velocity: Vec3::ZERO,
                    knocked: 0.0,
                    health: 2.0,
                    dead: false,
                }],
                patrols: vec![PatrolSave {
                    position: Vec3::new(-48.0, 0.48, -2.0),
                    phase: 2.7,
                }],
                officers: vec![OfficerSave {
                    position: Vec3::new(-45.2, 0.82, -2.0),
                    active: true,
                    shot_timer: 0.35,
                }],
            },
        }
    }

    /// Заголовок сброшенной схемы 1: метка формата, версия и именованные строки.
    const SCHEMA_HEADER: &str = concat!(
        "NEON_FRONTIER_SAVE_V1\n",
        "schema = 1\n",
        "player = 0 0.9 0\n",
        "car = 0 0.65 6\n",
        "motion = 0 0 0 0\n",
        "pose = 0 0 0\n",
        "flags = 0 0 0\n",
        "grounded = 1\n",
        "camera = 0 0 0.38\n",
        "progress = 0 0 0.32\n",
        "vehicle = 100 12\n",
        "100 0 0\n"
    );

    /// Полностью пустой мир: четыре нулевых счётчика после статуса.
    fn empty_world_text() -> String {
        let mut text = String::from(SCHEMA_HEADER);
        text.push_str("0\n0\n0\n0\n");
        text
    }

    fn crowded_world() -> Snapshot {
        let mut snapshot = sample();
        snapshot.world.traffic = (0..14)
            .map(|index| {
                let step = index as f32;
                TrafficSave {
                    position: Vec3::new(step * 4.0 - 26.0, 0.48, 4.5),
                    speed: 5.0 + step * 0.4,
                    direction: if index % 2 == 0 { 1.0 } else { -1.0 },
                    along_x: index % 3 == 0,
                    lane_offset: 0.0,
                    avoid_offset: if index % 2 == 0 { 4.6 } else { -4.6 },
                    stop_timer: 0.0,
                }
            })
            .collect();
        snapshot.world.citizens = (0..14)
            .map(|index| {
                let step = index as f32;
                CitizenSave {
                    origin: Vec3::new(step * 5.0 - 30.0, 0.82, -12.0),
                    phase: step * 0.71,
                    speed: 0.35 + (index % 4) as f32 * 0.08,
                    range: 7.0,
                    along_x: index % 2 == 0,
                    displacement: Vec3::ZERO,
                    knock_velocity: Vec3::ZERO,
                    knocked: 0.0,
                    health: 2.0,
                    dead: index % 7 == 0,
                }
            })
            .collect();
        snapshot.world.patrols = vec![
            PatrolSave {
                position: Vec3::new(-48.0, 0.48, -2.0),
                phase: 0.0,
            },
            PatrolSave {
                position: Vec3::new(48.0, 0.48, 2.0),
                phase: 2.7,
            },
        ];
        snapshot.world.officers = vec![
            OfficerSave {
                position: Vec3::new(-45.2, 0.82, -2.0),
                active: true,
                shot_timer: 0.35,
            },
            OfficerSave {
                position: Vec3::new(50.2, 0.82, 2.0),
                active: false,
                shot_timer: 0.0,
            },
        ];
        snapshot
    }

    #[test]
    fn settings_round_trip_every_field() {
        use crate::i18n::Language;
        use crate::ui::{GameSettings, Quality, TimeOfDay};

        let settings = GameSettings {
            quality: Quality::Performance,
            bloom: false,
            sensitivity: 1.5,
            time_of_day: TimeOfDay::Night,
            shift_lock: true,
            sound: false,
            invert_mouse_y: false,
            language: Language::Persian,
        };
        let encoded = encode_settings(&settings);
        assert!(encoded.starts_with("NEON_FRONTIER_SETTINGS_V1\nschema = 1\n"));
        assert_eq!(decode_settings(&encoded), Some(settings));
    }

    #[test]
    fn settings_file_round_trips_on_disk_separately_from_the_save() {
        use crate::ui::GameSettings;

        let path = std::env::temp_dir().join(format!(
            "neon_frontier_settings_test_{}.txt",
            std::process::id()
        ));
        let path = path.to_str().expect("temp path is utf-8");
        let settings = GameSettings {
            language: crate::i18n::Language::Russian,
            ..GameSettings::default()
        };
        save_settings_at(path, &settings).expect("settings save");
        assert_eq!(load_settings_at(path), Some(settings));
        let _ = std::fs::remove_file(path);
        assert_eq!(load_settings_at(path), None);
        assert_ne!(SETTINGS_FILE_NAME, SAVE_FILE_NAME);
    }

    #[test]
    fn settings_decoder_rejects_old_or_incomplete_data() {
        use crate::ui::GameSettings;

        let encoded = encode_settings(&GameSettings::default());
        assert_eq!(decode_settings(""), None);
        // Старый файл автообновления не мигрируем в новый формат.
        assert_eq!(decode_settings("auto_update = off\n"), None);
        assert_eq!(
            decode_settings(&encoded.replace("schema = 1", "schema = 2")),
            None
        );
        assert_eq!(decode_settings(&encoded.replace("sound = 1\n", "")), None);
        assert_eq!(
            decode_settings(&encoded.replace("bloom = 1", "bloom = yes")),
            None
        );
    }

    #[test]
    fn save_format_round_trips_game_state() {
        let snapshot = sample();
        assert_eq!(decode_snapshot(&encode_snapshot(&snapshot)), Some(snapshot));
    }

    #[test]
    fn save_format_round_trips_a_crowded_world() {
        let crowded = crowded_world();
        let decoded = decode_snapshot(&encode_snapshot(&crowded)).expect("save decodes");
        assert_eq!(decoded, crowded);
        assert_eq!(decoded.world.traffic.len(), 14);
        assert_eq!(decoded.world.citizens.len(), 14);
        assert_eq!(decoded.world.patrols.len(), 2);
        assert_eq!(decoded.world.officers.len(), 2);
    }

    #[test]
    fn save_v1_keeps_traffic_lanes_and_pedestrian_paths() {
        let decoded = decode_snapshot(&encode_snapshot(&crowded_world())).expect("save decodes");
        let car = decoded.world.traffic[1];
        assert_eq!(car.avoid_offset, -4.6);
        assert_eq!(car.lane_offset, 0.0);
        let walker = decoded.world.citizens[3];
        assert!((walker.phase - 2.13).abs() < 0.001);
        assert!((walker.speed - 0.59).abs() < 0.001);
        assert_eq!(walker.range, 7.0);
        assert!(!walker.along_x);
        assert_eq!(decoded.world.patrols[1].phase, 2.7);
    }

    #[test]
    fn save_v1_keeps_wanted_levels_health_and_officers() {
        let decoded = decode_snapshot(&encode_snapshot(&sample())).expect("save decodes");
        assert_eq!(decoded.world.health, 64.0);
        assert_eq!(decoded.world.wanted_level, 3);
        assert_eq!(decoded.world.wanted_timer, 12.5);
        assert!(decoded.world.officers[0].active);
        assert_eq!(decoded.world.officers[0].shot_timer, 0.35);
    }

    #[test]
    fn restore_counts_must_match_the_saved_world() {
        let world = crowded_world().world;
        assert!(restore_counts_match(&world, 14, 14, 2, 2));
        assert!(!restore_counts_match(&world, 13, 14, 2, 2));
        assert!(!restore_counts_match(&world, 14, 15, 2, 2));
        assert!(!restore_counts_match(&world, 14, 14, 1, 2));
        assert!(!restore_counts_match(&world, 14, 14, 2, 0));
    }

    #[test]
    fn save_decoder_accepts_an_empty_world() {
        let decoded = decode_snapshot(&empty_world_text()).expect("an empty world decodes");
        assert!(decoded.world.traffic.is_empty());
        assert!(decoded.world.citizens.is_empty());
        assert!(decoded.world.patrols.is_empty());
        assert!(decoded.world.officers.is_empty());
        assert_eq!(decoded.world.health, 100.0);
        assert_eq!(decoded.stage, 0);
        assert_eq!(decoded.car_health, 100.0);
        assert_eq!(decoded.mag, 12);
        assert_eq!(decoded.world_time, DEFAULT_WORLD_TIME);
    }

    #[test]
    fn old_saves_from_previous_versions_are_rejected_outright() {
        // Файлы старых схем должны намертво отвергаться: чужой прогресс
        // не должен ломать новую игру.
        let old_file = concat!(
            "NEON_FRONTIER_SAVE_V1\n",
            "12.5 0.9 -18.25\n",
            "14 0.65 -20\n",
            "1.25 8.5\n",
            "2\n",
            "200\n",
            "true\n",
            "false\n"
        );
        assert_eq!(decode_snapshot(old_file), None);
        assert_eq!(decode_snapshot(""), None);
        assert_eq!(decode_snapshot("NEON_FRONTIER_SAVE_V1\nschema = 2\n"), None);
        assert_eq!(decode_snapshot("NEON_FRONTIER_SAVE_V1\nschema = 3\n"), None);
        let old_flags = empty_world_text().replace("flags = 0 0 0\n", "flags = 0 0 0 1 1\n");
        assert_eq!(decode_snapshot(&old_flags), None);
    }

    #[test]
    fn new_saves_carry_vehicle_damage_and_magazine() {
        let mut snapshot = sample();
        snapshot.car_health = 42.5;
        snapshot.mag = 7;
        let decoded = decode_snapshot(&encode_snapshot(&snapshot)).expect("save decodes");
        assert_eq!(decoded.car_health, 42.5);
        assert_eq!(decoded.mag, 7);
    }

    #[test]
    fn save_decoder_rejects_truncated_padded_and_countless_files() {
        let encoded = encode_snapshot(&crowded_world());
        let half = encoded.len() / 2;
        assert!(decode_snapshot(&encoded[..half]).is_none());

        let mut padded = encoded.clone();
        padded.push_str("0\n");
        assert!(decode_snapshot(&padded).is_none());

        let mut missing_records = String::from(SCHEMA_HEADER);
        missing_records.push_str("2\n");
        assert!(decode_snapshot(&missing_records).is_none());

        let mut absurd_count = String::from(SCHEMA_HEADER);
        absurd_count.push_str("5000\n");
        assert!(decode_snapshot(&absurd_count).is_none());
    }

    #[test]
    fn save_format_round_trips_player_motion_and_camera() {
        let decoded = decode_snapshot(&encode_snapshot(&sample())).expect("save decodes");
        assert_eq!(decoded.player.y, 1.1);
        assert_eq!(decoded.player_vertical_speed, -2.4);
        assert!(!decoded.player_grounded);
        assert!(decoded.player_moving && decoded.player_running);
        assert_eq!(decoded.steering, 0.35);
        assert_eq!(decoded.lateral_speed, -1.2);
        assert_eq!(decoded.camera_yaw, 1.4);
        assert_eq!(decoded.camera_pitch, 0.55);
        assert_eq!(decoded.punch_cooldown, 0.2);
        assert_eq!(decoded.world_time, 0.73);
    }

    #[test]
    fn save_accepts_and_round_trips_a_camera_that_looks_up() {
        // Обзор вверх — обычное положение камеры, сейв обязан его принимать.
        let mut snapshot = sample();
        snapshot.camera_pitch = -0.5;
        let decoded = decode_snapshot(&encode_snapshot(&snapshot)).expect("save decodes");
        assert_eq!(decoded.camera_pitch, -0.5);
    }

    #[test]
    fn save_format_round_trips_the_whole_world() {
        let snapshot = sample();
        let decoded = decode_snapshot(&encode_snapshot(&snapshot)).expect("save decodes");
        assert_eq!(decoded.world.health, 64.0);
        assert_eq!(decoded.world.wanted_level, 3);
        assert_eq!(decoded.world.traffic.len(), 1);
        assert_eq!(decoded.world.citizens.len(), 1);
        assert_eq!(decoded.world.patrols.len(), 1);
        assert_eq!(decoded.world.officers.len(), 1);
        assert!(decoded.world.officers[0].active);
    }

    #[test]
    fn save_v1_round_trips_f32_precision() {
        let mut snapshot = sample();
        snapshot.player.x = 12.123_456;
        snapshot.yaw = 0.123_456_78;
        snapshot.world.traffic[0].lane_offset = 0.123_456_78;
        snapshot.world_time = 0.123_456_78;

        let encoded = encode_snapshot(&snapshot);

        assert!(encoded.starts_with("NEON_FRONTIER_SAVE_V1\n"));
        assert_eq!(decode_snapshot(&encoded), Some(snapshot));
    }

    #[test]
    fn save_decoder_rejects_invalid_or_non_finite_data() {
        let invalid_version = "NEON_FRONTIER_SAVE_V9\n";
        let non_finite = "NEON_FRONTIER_SAVE_V1\nNaN 0 0\n0 0 0\n0 0\n0\n0\nfalse\ntrue\n";
        assert!(decode_snapshot(invalid_version).is_none());
        assert!(decode_snapshot(non_finite).is_none());
    }

    #[test]
    fn save_decoder_rejects_non_finite_world_state() {
        let encoded = encode_snapshot(&sample()).replace("64.000000000", "NaN");
        assert!(decode_snapshot(&encoded).is_none());
    }

    #[test]
    fn save_decoder_rejects_impossible_wanted_and_vehicle_state() {
        let mut snapshot = sample();
        snapshot.world.wanted_level = 7;
        assert!(decode_snapshot(&encode_snapshot(&snapshot)).is_none());
        let mut snapshot = sample();
        snapshot.world.traffic[0].direction = 0.0;
        assert!(decode_snapshot(&encode_snapshot(&snapshot)).is_none());
    }

    #[test]
    fn save_decoder_rejects_broken_world_detail_columns() {
        let encoded = encode_snapshot(&crowded_world());
        let without_flag = encoded.replacen("true true", "true", 1);
        assert!(decode_snapshot(&without_flag).is_none());

        let mut snapshot = sample();
        snapshot.world.citizens[0].range = 40.0;
        assert!(decode_snapshot(&encode_snapshot(&snapshot)).is_none());

        let mut snapshot = sample();
        snapshot.world.traffic[0].avoid_offset = 40.0;
        assert!(decode_snapshot(&encode_snapshot(&snapshot)).is_none());
    }
}
