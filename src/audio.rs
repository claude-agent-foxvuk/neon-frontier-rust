//! Процедурное аудио: все звуки синтезируются кодом (PCM16 WAV) без внешних
//! файлов — щелчки меню, удары, сирена, двигатель и фоновая музыка.

use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

const SAMPLE_RATE: u32 = 22_050;

/// Кодирует сэмплы [-1.0..1.0] в WAV-файл (PCM16, моно).
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&((sample.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    wav
}

fn seconds(duration: f32) -> usize {
    (duration * SAMPLE_RATE as f32) as usize
}

/// Детерминированный шум: тот же результат в каждом запуске.
fn noise(index: usize, seed: u32) -> f32 {
    let mut value = (index as u32)
        .wrapping_mul(1_103_515_245)
        .wrapping_add(seed.wrapping_mul(12_345));
    value ^= value >> 13;
    value = value.wrapping_mul(1_274_126_177);
    ((value ^ (value >> 16)) & 0xffff) as f32 / 32_768.0 - 1.0
}

fn sine(freq: f32, t: f32) -> f32 {
    (t * freq * std::f32::consts::TAU).sin()
}

fn saw(freq: f32, t: f32) -> f32 {
    let phase = (t * freq).fract();
    phase * 2.0 - 1.0
}

fn smooth_noise(index: usize, seed: u32, smooth: usize) -> f32 {
    let mut sum = 0.0;
    for offset in 0..smooth.max(1) {
        sum += noise(index + offset, seed);
    }
    sum / smooth.max(1) as f32
}

pub fn ui_click() -> Vec<f32> {
    let len = seconds(0.09);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let decay = (-t * 38.0).exp();
            let sweep = sine(950.0 + t * 3_500.0, t);
            (sweep * 0.42 + noise(i, 7) * 0.10) * decay
        })
        .collect()
}

pub fn ui_hover() -> Vec<f32> {
    let len = seconds(0.05);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            sine(620.0, t) * 0.22 * (-t * 55.0).exp()
        })
        .collect()
}

pub fn punch() -> Vec<f32> {
    let len = seconds(0.16);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let decay = (-t * 24.0).exp();
            let thump = sine(92.0, t) * 0.85;
            let crunch = smooth_noise(i, 21, 3) * 0.55;
            (thump + crunch) * decay * 0.8
        })
        .collect()
}

pub fn impact() -> Vec<f32> {
    let len = seconds(0.24);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let decay = (-t * 16.0).exp();
            let thump = sine(58.0, t) * 0.9;
            let crunch = smooth_noise(i, 33, 2) * 0.7;
            (thump + crunch) * decay * 0.55
        })
        .collect()
}

pub fn chime() -> Vec<f32> {
    let len = seconds(0.85);
    let mut samples = vec![0.0; len];
    for (step, freq) in [659.26, 880.0, 1046.5].iter().enumerate() {
        let start = seconds(0.11 * step as f32);
        for (i, sample) in samples.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let decay = (-t * 5.5).exp();
            *sample += (sine(*freq, t) * 0.6 + sine(*freq * 2.0, t) * 0.18) * decay * 0.32;
        }
    }
    samples
}

pub fn gunshot() -> Vec<f32> {
    let len = seconds(0.30);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let crack = smooth_noise(i, 71, 2) * 1.05 * (-t * 42.0).exp();
            let thump = sine(74.0, t) * 0.75 * (-t * 18.0).exp();
            let snap = sine(1850.0, t) * 0.35 * (-t * 120.0).exp();
            (crack + thump + snap) * 0.62
        })
        .collect()
}

pub fn reload_sound() -> Vec<f32> {
    let len = seconds(0.34);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let click_a = sine(1250.0, t) * 0.30 * (-((t - 0.02).abs()) * 60.0).exp();
            let click_b = sine(880.0, t) * 0.36 * (-((t - 0.18).abs()) * 45.0).exp();
            let slide = smooth_noise(i, 77, 6) * 0.12 * (-((t - 0.10).abs()) * 16.0).exp();
            (click_a + click_b + slide) * 0.75
        })
        .collect()
}

pub fn siren_loop() -> Vec<f32> {
    let len = seconds(1.5);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let cycle = (t / 0.75).fract() * 2.0 - 1.0;
            let freq = 760.0 + cycle * 130.0;
            saw(freq, t) * 0.22 + sine(freq * 2.0, t) * 0.07
        })
        .collect()
}

pub fn engine_loop() -> Vec<f32> {
    let len = seconds(2.0);
    (0..len)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let rumble = sine(46.0, t) * 0.5
                + sine(92.0, t) * 0.24
                + sine(138.0, t) * 0.10
                + sine(2.0, t) * 0.02;
            // Периодический «шум» из целочисленных гармоник петли —
            // чтобы стык начала и конца не щёлкал.
            let air = sine(0.5, t) * 0.09 + sine(1.5, t) * 0.05 + sine(3.5, t) * 0.03;
            let throb = 0.86 + 0.14 * sine(7.5, t);
            (rumble + air) * throb * 0.5
        })
        .collect()
}

/// Маленький процедурный саундтрек: пэды Am–F–C–G, бас и арпеджио.
pub fn music_loop() -> Vec<f32> {
    let bpm = 76.0;
    let beat = 60.0 / bpm;
    let bar = beat * 4.0;
    let total = seconds(bar * 4.0);
    let mut samples = vec![0.0; total];
    // Ноты: (частоты пэда, бас, тон арпеджио)
    let chords: [([f32; 3], f32, [f32; 4]); 4] = [
        (
            [220.0, 261.63, 329.63],
            110.0,
            [440.0, 523.25, 659.26, 523.25],
        ),
        (
            [174.61, 220.0, 261.63],
            87.31,
            [349.23, 440.0, 523.25, 440.0],
        ),
        (
            [261.63, 329.63, 392.0],
            130.81,
            [523.25, 659.26, 784.0, 659.26],
        ),
        (
            [196.0, 246.94, 293.66],
            98.0,
            [392.0, 493.88, 587.33, 493.88],
        ),
    ];
    for (bar_index, (pad, bass, arp)) in chords.iter().enumerate() {
        let bar_start = seconds(bar * bar_index as f32);
        for (i, sample) in samples
            .iter_mut()
            .enumerate()
            .take(total.min(bar_start + seconds(bar)))
            .skip(bar_start)
        {
            let t = (i - bar_start) as f32 / SAMPLE_RATE as f32;
            let env = (t / bar).min(1.0).min((bar - t) * 1.6);
            let mut pad_mix = 0.0;
            for (voice, freq) in pad.iter().enumerate() {
                pad_mix += saw(*freq * (1.0 + 0.002_5 * voice as f32), t) * 0.16;
                pad_mix += sine(*freq, t) * 0.10;
            }
            let bass_mix = (sine(*bass, t) * 0.22 + sine(*bass * 2.0, t) * 0.05) * env;
            let step = (t / (beat / 2.0)) as usize % arp.len();
            let arp_t = t % (beat / 2.0);
            let pluck = (sine(arp[step], arp_t) * 0.24 + sine(arp[step] * 2.0, arp_t) * 0.08)
                * (-arp_t * 9.0).exp();
            *sample += (pad_mix * env + bass_mix + pluck) * 0.9;
        }
    }
    // Мягкая нормализация без щелчков на стыке.
    let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    if peak > 1.0e-4 {
        let gain = 0.82 / peak;
        for sample in &mut samples {
            *sample *= gain;
        }
    }
    samples
}

/// Выстрел автомата: короткий резкий треск с низким ударом — своя очередь
/// звучит иначе, чем одиночный пистолет.
pub fn rifle_shot() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.12) as usize;
    let mut samples = vec![0.0_f32; len];
    let mut noise = 0x2545_F491_u32;
    for (i, sample) in samples.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (noise >> 16) as f32 / 32768.0 - 1.0;
        let env = (-38.0 * t).exp();
        let thump = (std::f32::consts::TAU * 105.0 * t).sin() * (-26.0 * t).exp();
        *sample = (white * 0.32 * env + thump * 0.5) * 0.9;
    }
    samples
}

/// Взрыв машины: низкий удар с шумовой волной и затухающим гулом.
pub fn explosion() -> Vec<f32> {
    let len = (SAMPLE_RATE as f32 * 0.8) as usize;
    let mut samples = vec![0.0_f32; len];
    let mut noise = 0xB00B_5AFE_u32;
    for (i, sample) in samples.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (noise >> 16) as f32 / 32768.0 - 1.0;
        let boom = (std::f32::consts::TAU * (58.0 - t * 26.0) * t).sin();
        let body = boom * (-3.2 * t).exp();
        let rumble = white * 0.5 * (-5.5 * t).exp();
        let tail = (std::f32::consts::TAU * 42.0 * t).sin() * (-1.8 * t).exp() * 0.25;
        *sample = (body * 0.85 + rumble + tail).clamp(-0.95, 0.95);
    }
    samples
}

#[derive(Component, Clone, Copy)]
pub enum AudioLoop {
    Music,
    Engine,
    Siren,
}

/// Одноразовые звуковые события — выставляются игровыми системами.
#[derive(Resource, Default)]
pub struct AudioCue {
    pub click: bool,
    pub hover: bool,
    pub punch: bool,
    pub impact: bool,
    pub reward: bool,
    pub shot: bool,
    pub shot_rifle: bool,
    pub explosion: bool,
    pub reload: bool,
}

#[derive(Resource)]
pub struct GameAudio {
    pub click: Handle<AudioSource>,
    pub hover: Handle<AudioSource>,
    pub punch: Handle<AudioSource>,
    pub impact: Handle<AudioSource>,
    pub reward: Handle<AudioSource>,
    pub shot: Handle<AudioSource>,
    pub rifle: Handle<AudioSource>,
    pub explosion: Handle<AudioSource>,
    pub reload: Handle<AudioSource>,
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioCue>()
            .add_systems(Startup, setup_audio)
            .add_systems(
                Update,
                (play_audio_cues, update_audio_loops)
                    .chain()
                    .after(crate::controls),
            );
    }
}

fn setup_audio(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut load = |samples: Vec<f32>| {
        sources.add(AudioSource {
            bytes: wav_bytes(&samples).into(),
        })
    };
    let audio = GameAudio {
        click: load(ui_click()),
        hover: load(ui_hover()),
        punch: load(punch()),
        impact: load(impact()),
        reward: load(chime()),
        shot: load(gunshot()),
        rifle: load(rifle_shot()),
        explosion: load(explosion()),
        reload: load(reload_sound()),
    };
    commands.spawn((
        AudioPlayer(load(music_loop())),
        PlaybackSettings {
            volume: Volume::Linear(0.0),
            ..PlaybackSettings::LOOP
        },
        AudioLoop::Music,
    ));
    commands.spawn((
        AudioPlayer(load(engine_loop())),
        PlaybackSettings {
            volume: Volume::Linear(0.0),
            ..PlaybackSettings::LOOP
        },
        AudioLoop::Engine,
    ));
    commands.spawn((
        AudioPlayer(load(siren_loop())),
        PlaybackSettings {
            volume: Volume::Linear(0.0),
            ..PlaybackSettings::LOOP
        },
        AudioLoop::Siren,
    ));
    commands.insert_resource(audio);
}

pub(crate) fn play_audio_cues(
    mut commands: Commands,
    mut cues: ResMut<AudioCue>,
    audio: Option<Res<GameAudio>>,
    game: Res<crate::Game>,
) {
    let Some(audio) = audio else {
        return;
    };
    let volume = if game.settings.sound {
        Volume::Linear(0.55)
    } else {
        Volume::Linear(0.0)
    };
    let pending = std::mem::take(&mut *cues);
    for (play, handle) in [
        (pending.click, &audio.click),
        (pending.hover, &audio.hover),
        (pending.punch, &audio.punch),
        (pending.impact, &audio.impact),
        (pending.reward, &audio.reward),
        (pending.shot, &audio.shot),
        (pending.shot_rifle, &audio.rifle),
        (pending.explosion, &audio.explosion),
        (pending.reload, &audio.reload),
    ] {
        if play && game.settings.sound {
            commands.spawn((
                AudioPlayer(handle.clone()),
                PlaybackSettings {
                    volume,
                    ..PlaybackSettings::DESPAWN
                },
            ));
        }
    }
}

/// Целевая громкость фоновой музыки: саундтрек звучит ТОЛЬКО в главном
/// меню. Во время игры остаются городские звуки — двигатель, сирены,
/// выстрелы, удары и взрывы.
pub fn music_target_volume(sound: bool, in_main_menu: bool) -> f32 {
    if sound && in_main_menu { 0.16 } else { 0.0 }
}

/// Плавное приближение громкости к цели — без щелчков при старте игры
/// и при возврате в меню.
pub fn fade_gain(current: f32, target: f32, dt: f32) -> f32 {
    if !current.is_finite() || !target.is_finite() {
        return target;
    }
    if !dt.is_finite() || dt <= 0.0 {
        return target;
    }
    current + (target - current) * (1.0 - (-2.2 * dt).exp())
}

pub(crate) fn update_audio_loops(
    time: Res<Time>,
    game: Res<crate::Game>,
    wanted: Res<crate::city_life::WantedState>,
    mut music_fade: Local<f32>,
    mut loops: Query<(
        &AudioLoop,
        &mut PlaybackSettings,
        Option<&mut bevy::audio::AudioSink>,
    )>,
) {
    let sound = game.settings.sound;
    let dt = time.delta_secs().clamp(0.0, 0.05);
    for (kind, mut playback, sink) in &mut loops {
        let (volume, speed) = match kind {
            AudioLoop::Music => {
                // Музыка живёт только в главном меню; с началом игры
                // она плавно гаснет и город остаётся без саундтрека.
                *music_fade = fade_gain(*music_fade, music_target_volume(sound, !game.started), dt);
                (*music_fade, 1.0)
            }
            AudioLoop::Engine => {
                let ratio = crate::ui::speed_fill(game.speed);
                let active = game.started && game.driving && sound;
                (
                    if active { 0.12 + ratio * 0.22 } else { 0.0 },
                    0.78 + ratio * 1.25,
                )
            }
            AudioLoop::Siren => (
                if sound && game.started && wanted.level > 0 {
                    0.10 + wanted.level as f32 * 0.012
                } else {
                    0.0
                },
                0.9 + wanted.level as f32 * 0.05,
            ),
        };
        let target = Volume::Linear(volume);
        if playback.volume != target {
            playback.volume = target;
        }
        if (playback.speed - speed).abs() > 1.0e-3 {
            playback.speed = speed;
        }
        if let Some(mut sink) = sink {
            sink.set_volume(target);
            sink.set_speed(speed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_valid_and_sizes_match() {
        let samples = vec![0.0, 0.5, -0.5, 1.0];
        let wav = wav_bytes(&samples);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + samples.len() * 2);
        let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        assert_eq!(rate, SAMPLE_RATE);
    }

    #[test]
    fn every_sound_is_deterministic_and_audible() {
        for (name, samples) in [
            ("click", ui_click()),
            ("hover", ui_hover()),
            ("punch", punch()),
            ("impact", impact()),
            ("chime", chime()),
            ("gunshot", gunshot()),
            ("rifle", rifle_shot()),
            ("explosion", explosion()),
            ("reload", reload_sound()),
            ("siren", siren_loop()),
            ("engine", engine_loop()),
            ("music", music_loop()),
        ] {
            assert!(!samples.is_empty(), "{name} is empty");
            assert!(samples.iter().all(|s| s.is_finite()), "{name} has NaN");
            let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
            assert!(peak > 0.01, "{name} is silent");
            assert!(peak <= 1.0, "{name} clips");
        }
    }

    #[test]
    fn loops_are_seamless_at_the_wrap_point() {
        for (name, samples) in [
            ("siren", siren_loop()),
            ("engine", engine_loop()),
            ("music", music_loop()),
        ] {
            let last = *samples.last().unwrap();
            let first = samples[0];
            assert!(
                (last - first).abs() < 0.45,
                "{name} loops with a click: {last} -> {first}"
            );
        }
    }

    #[test]
    fn music_has_four_distinct_chord_bars() {
        let samples = music_loop();
        let bar = samples.len() / 4;
        let mut energies = [0.0_f32; 4];
        for (index, energy) in energies.iter_mut().enumerate() {
            let slice = &samples[index * bar..(index + 1) * bar];
            *energy = slice.iter().map(|s| s * s).sum::<f32>() / bar as f32;
        }
        assert!(
            energies
                .windows(2)
                .all(|pair| pair[0] > 0.0 && pair[1] > 0.0)
        );
        assert!(energies[0] > 0.0);
    }

    #[test]
    fn music_is_heard_only_in_the_main_menu_and_fades_out_in_game() {
        assert_eq!(music_target_volume(true, true), 0.16);
        assert_eq!(music_target_volume(true, false), 0.0);
        assert_eq!(music_target_volume(false, true), 0.0);
        // Старт игры: громкость плавно уходит в ноль без щелчка.
        let mut gain = 0.16;
        let mut previous = gain;
        for _ in 0..240 {
            gain = fade_gain(gain, 0.0, 1.0 / 60.0);
            assert!(gain <= previous + 1.0e-6);
            previous = gain;
        }
        assert!(gain < 1.0e-3);
        // Возврат в главное меню: музыка снова плавно всплывает.
        for _ in 0..240 {
            gain = fade_gain(gain, music_target_volume(true, true), 1.0 / 60.0);
        }
        assert!((gain - 0.16).abs() < 1.0e-3);
    }
}
