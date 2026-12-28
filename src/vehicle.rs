//! Чистая математика вождения: шаги скорости, руления и рыскания,
//! сцепление шин, модель удара и дрифт-усиление. Без ECS — только
//! функции и их тесты, поэтому логику легко проверять и менять.

use bevy::prelude::*;

/// Ниже этой скорости даже резкая остановка не считается аварийным ударом.
pub const MIN_DAMAGE_SPEED: f32 = 10.0;
const MIN_DAMAGE_IMPACT: f32 = 14.0;
/// Один контакт не может снимать больше трети прочности: даже очень
/// резкий удар не превращает полную машину в wreck за один кадр.
const MAX_IMPACT_DAMAGE: f32 = 35.0;

/// Урон только от достаточно сильного столкновения. `moved` — фактическое
/// смещение после slide, `intended` — запланированный шаг; по их отношению
/// отделяем лёгкое касание/скольжение от лобового удара.
pub fn impact_damage(speed: f32, moved: Vec2, intended: Vec2) -> f32 {
    let speed = speed.abs();
    let intended_len = intended.length();
    if !speed.is_finite()
        || !moved.is_finite()
        || !intended.is_finite()
        || speed < MIN_DAMAGE_SPEED
        || intended_len <= 0.05
    {
        return 0.0;
    }
    let moved_len = moved.length();
    let progress = (moved_len / intended_len).clamp(0.0, 1.0);
    let alignment = if moved_len > 1.0e-6 {
        moved.normalize().dot(intended / intended_len)
    } else {
        // Полная остановка без скольжения — самый опасный вариант.
        -1.0
    };
    let head_on = ((1.0 - alignment) * 0.5).clamp(0.0, 1.0);
    let blocked = 1.0 - progress;
    let impact = speed * blocked * (0.25 + 0.75 * head_on);
    if !impact.is_finite() || impact <= MIN_DAMAGE_IMPACT {
        0.0
    } else {
        ((impact - MIN_DAMAGE_IMPACT) * 1.5).min(MAX_IMPACT_DAMAGE)
    }
}

/// Slide-friendly impact model: grazing and wall slides keep momentum, only
/// head-on impacts shed speed, and a stuck car settles at zero instead of
/// jittering between accelerate and impact frames.
pub fn impact_response(speed: f32, lateral_speed: f32, moved: Vec2, intended: Vec2) -> (f32, f32) {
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

pub fn vehicle_speed_step(
    speed: f32,
    accelerating: bool,
    braking: bool,
    dt: f32,
    max_speed: f32,
) -> f32 {
    let dt = dt.max(0.0);
    if dt == 0.0 {
        return speed;
    }
    let max_speed = if max_speed.is_finite() && max_speed > 0.0 {
        max_speed
    } else {
        crate::ui::MAX_CAR_SPEED
    };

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
            // Реалистичная тяга: уверенный разгон с места, затухающий
            // к своему потолку скорости — как у настоящей машины.
            let ratio = (speed / max_speed).clamp(0.0, 1.0);
            let accel = 8.4 - 5.2 * ratio;
            (speed + accel * dt).min(max_speed)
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

pub fn vehicle_forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

pub fn vehicle_right(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, -yaw.sin())
}

pub fn vehicle_steering_input(steer_left: bool, steer_right: bool) -> f32 {
    (steer_left as i32 - steer_right as i32) as f32
}

pub fn vehicle_steering_step(steering: f32, input: f32, dt: f32) -> f32 {
    let input = input.clamp(-1.0, 1.0);
    let dt = dt.max(0.0);
    let steering_rate = if input.abs() > 0.01 { 3.2 } else { 2.0 };
    let max_change = steering_rate * dt;
    let change = (input - steering).clamp(-max_change, max_change);
    (steering + change).clamp(-1.0, 1.0)
}

pub fn vehicle_yaw_step(yaw: f32, steering: f32, speed: f32, dt: f32) -> f32 {
    let yaw_rate = (speed / 3.2 * 0.50).clamp(-1.8, 1.8);
    yaw + steering * yaw_rate * dt.max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn light_contacts_and_low_speed_stops_do_not_damage_the_car() {
        for speed in [0.0, 4.0, MIN_DAMAGE_SPEED - 0.1] {
            assert_eq!(impact_damage(speed, Vec2::ZERO, Vec2::Y), 0.0);
        }
        // Даже на высокой скорости скольжение по поверхности — не удар.
        assert_eq!(impact_damage(20.0, Vec2::new(0.0, 0.8), Vec2::Y), 0.0);
        assert_eq!(impact_damage(20.0, Vec2::new(0.6, 0.8), Vec2::Y), 0.0);
    }

    #[test]
    fn strong_head_on_impacts_damage_but_grazes_do_not() {
        let damage = impact_damage(20.0, Vec2::ZERO, Vec2::Y);
        assert!(damage > 0.0);
        assert!(impact_damage(44.0, Vec2::ZERO, Vec2::Y) > damage);
        // При том же заблокированном шаге боковое касание мягче лобового.
        assert_eq!(impact_damage(30.0, Vec2::new(0.5, 0.0), Vec2::Y), 0.0);
        assert_eq!(impact_damage(f32::NAN, Vec2::ZERO, Vec2::Y), 0.0);
        assert_eq!(impact_damage(20.0, Vec2::ZERO, Vec2::ZERO), 0.0);
    }

    #[test]
    fn minor_impacts_cannot_destroy_a_full_health_car_in_one_hit() {
        assert_eq!(impact_damage(12.0, Vec2::ZERO, Vec2::Y), 0.0);
        let moderate = impact_damage(20.0, Vec2::ZERO, Vec2::Y);
        assert!(moderate > 0.0 && moderate < 10.0);
        assert!(100.0 - moderate > 0.0);
        assert!(impact_damage(1_000.0, Vec2::ZERO, Vec2::Y) <= MAX_IMPACT_DAMAGE);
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
        assert!(drift_yaw_boost(true) > 1.0);
        assert_eq!(drift_yaw_boost(false), 1.0);
    }

    #[test]
    fn braking_reaches_zero_before_reverse() {
        let moving = vehicle_speed_step(12.0, false, true, 0.25, crate::ui::MAX_CAR_SPEED);
        assert!(moving < 12.0 && moving > 0.0);
        let stopped = vehicle_speed_step(moving, false, true, 1.0, crate::ui::MAX_CAR_SPEED);
        assert_eq!(stopped, 0.0);
        let reversing = vehicle_speed_step(stopped, false, true, 0.1, crate::ui::MAX_CAR_SPEED);
        assert!(reversing < 0.0);
    }

    #[test]
    fn throttle_change_from_reverse_brakes_before_accelerating_forward() {
        let first = vehicle_speed_step(-8.0, true, false, 0.25, crate::ui::MAX_CAR_SPEED);
        assert!(first < 0.0);
        let at_rest = vehicle_speed_step(first, true, false, 1.0, crate::ui::MAX_CAR_SPEED);
        assert_eq!(at_rest, 0.0);
        let forward = vehicle_speed_step(at_rest, true, false, 0.1, crate::ui::MAX_CAR_SPEED);
        assert!(forward > 0.0);
    }

    #[test]
    fn coasting_keeps_momentum_then_settles_without_reversing() {
        let first = vehicle_speed_step(20.0, false, false, 0.1, crate::ui::MAX_CAR_SPEED);
        assert!(first < 20.0 && first > 0.0);
        let mut speed = 1.0;
        for _ in 0..300 {
            speed = vehicle_speed_step(speed, false, false, 0.05, crate::ui::MAX_CAR_SPEED);
            assert!(speed >= 0.0);
        }
        assert_eq!(speed, 0.0);
    }

    #[test]
    fn speed_reaches_its_ceiling_and_never_exceeds_it() {
        let mut speed = 0.0;
        for _ in 0..2000 {
            speed = vehicle_speed_step(speed, true, false, 0.05, 44.0);
        }
        assert!((speed - 44.0).abs() < 1.0e-3);
        let mut turbo = 0.0;
        for _ in 0..400 {
            turbo = vehicle_speed_step(turbo, true, false, 0.05, 44.0);
            assert!(turbo <= 44.0 + 1.0e-4);
        }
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
    fn steering_turns_left_in_forward_motion_and_reverses_in_reverse() {
        let forward = vehicle_yaw_step(0.0, 1.0, 12.0, 0.1);
        let reverse = vehicle_yaw_step(0.0, 1.0, -12.0, 0.1);
        assert!(forward > 0.0);
        assert!(reverse < 0.0);
        assert!(vehicle_forward(forward).x < 0.0);
        assert!(vehicle_forward(reverse).x > 0.0);
        assert_eq!(vehicle_yaw_step(0.7, 1.0, 12.0, 0.0), 0.7);
    }
}
