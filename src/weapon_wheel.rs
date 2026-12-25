//! Колесо снаряжения (как в GTA 6): удержание Q/Tab открывает радиальное
//! меню с замедлением времени, сектор выбирается мышью, при отпускании
//! ствол сразу экипируется. Короткий тап — быстрая смена последнего оружия
//! или уборка в кобуру.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::Game;
use crate::audio::AudioCue;
use crate::i18n::{Language, Message, t};
use crate::ui::{self, Weapon};

pub struct WeaponWheelPlugin;

/// Три сектора колеса: кулаки, пистолет, автомат.
pub const WHEEL_WEAPONS: [Weapon; 3] = [Weapon::Fists, Weapon::Pistol, Weapon::Rifle];

#[derive(Resource)]
pub struct WheelState {
    pub open: bool,
    pub held_secs: f32,
    pub selection: usize,
    pub last_weapon: Weapon,
}

impl Default for WheelState {
    fn default() -> Self {
        Self {
            open: false,
            held_secs: 0.0,
            selection: 0,
            last_weapon: Weapon::Pistol,
        }
    }
}

/// Сектор по углу курсора от центра экрана (0° — вверх, по часовой):
/// низ — кулаки, левый верх — пистолет, правый верх — автомат.
pub fn wheel_selection(angle: f32) -> usize {
    let degrees = angle.to_degrees().rem_euclid(360.0);
    if degrees < 120.0 {
        2
    } else if degrees < 240.0 {
        0
    } else {
        1
    }
}

/// Тап или удержание: короткое нажатие — быстрая смена, длинное — колесо.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WheelAction {
    QuickToggle,
    OpenWheel,
}

pub fn wheel_action(held_secs: f32) -> WheelAction {
    if held_secs >= 0.22 {
        WheelAction::OpenWheel
    } else {
        WheelAction::QuickToggle
    }
}

/// Быстрая смена по тапу: с оружия — убрать в кобуру (кулаки),
/// с кулаков — достать последнее активное оружие.
pub fn quick_toggle(current: Weapon, last: Weapon) -> Weapon {
    match current {
        Weapon::Fists => {
            if last == Weapon::Fists {
                Weapon::Pistol
            } else {
                last
            }
        }
        _ => Weapon::Fists,
    }
}

/// Экипировка ствола: полный магазин, сброс таймеров, запоминание оружия.
pub fn equip_weapon(game: &mut Game, wheel: &mut WheelState, weapon: Weapon, cues: &mut AudioCue) {
    game.weapon = weapon;
    game.mag = weapon.mag_size();
    game.reload = 0.0;
    game.fire_cooldown = 0.0;
    if weapon != Weapon::Fists {
        wheel.last_weapon = weapon;
    }
    cues.click = true;
}

#[derive(Component)]
pub(crate) struct WheelOverlay;

#[derive(Component)]
pub(crate) struct WheelSector(usize);

#[derive(Component)]
pub(crate) struct WheelName;

#[derive(Component)]
pub(crate) struct WheelAmmo;

#[derive(Component)]
pub(crate) struct WheelHint;

impl Plugin for WeaponWheelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WheelState>()
            .add_systems(Startup, setup_wheel.after(crate::setup))
            .add_systems(Update, update_weapon_wheel);
    }
}

fn set_text(text: &mut Text, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

fn sector_card(index: usize) -> impl Bundle {
    let position = match index {
        1 => (20.0, 40.0),
        2 => (220.0, 40.0),
        _ => (120.0, 230.0),
    };
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(position.0),
            top: px(position.1),
            width: px(120.0),
            height: px(58.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(10.0)),
            border: UiRect::all(px(2.0)),
            ..default()
        },
        BorderColor::all(ui::ACCENT_CYAN),
        BackgroundColor(ui::PANEL_BG),
        WheelSector(index),
    )
}

pub(crate) fn setup_wheel(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            WheelOverlay,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: px(360.0),
                    height: px(320.0),
                    position_type: PositionType::Relative,
                    border_radius: BorderRadius::all(px(18.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.05, 0.09, 0.82)),
            ))
            .with_children(|wheel| {
                for (index, weapon) in WHEEL_WEAPONS.iter().enumerate() {
                    wheel.spawn(sector_card(index)).with_children(|card| {
                        card.spawn((
                            Text::new(weapon.name(Language::English)),
                            ui::font(15.0),
                            TextColor(ui::TEXT_PRIMARY),
                            WheelSector(index),
                        ));
                    });
                }
                wheel.spawn((
                    Text::new(""),
                    ui::font(22.0),
                    TextColor(ui::ACCENT_AMBER),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(40.0),
                        top: px(118.0),
                        ..default()
                    },
                    WheelName,
                ));
                wheel.spawn((
                    Text::new(""),
                    ui::font(16.0),
                    TextColor(ui::ACCENT_CYAN),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(40.0),
                        top: px(156.0),
                        ..default()
                    },
                    WheelAmmo,
                ));
                wheel.spawn((
                    Text::new(""),
                    ui::font(12.0),
                    TextColor(ui::TEXT_SECONDARY),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(40.0),
                        top: px(188.0),
                        ..default()
                    },
                    WheelHint,
                ));
            });
        });
}

pub(crate) fn update_weapon_wheel(
    mut virtual_time: ResMut<Time<Virtual>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut game: ResMut<Game>,
    mut cues: ResMut<AudioCue>,
    mut wheel: ResMut<WheelState>,
    mut overlays: Query<&mut Visibility, With<WheelOverlay>>,
    mut sectors: Query<(&WheelSector, &mut BorderColor, &mut BackgroundColor), Without<WheelName>>,
    mut sector_labels: Query<
        (&WheelSector, &mut Text),
        (Without<WheelName>, Without<WheelAmmo>, Without<WheelHint>),
    >,
    mut names: Query<
        &mut Text,
        (
            With<WheelName>,
            Without<WheelSector>,
            Without<WheelAmmo>,
            Without<WheelHint>,
        ),
    >,
    mut ammo: Query<
        &mut Text,
        (
            With<WheelAmmo>,
            Without<WheelSector>,
            Without<WheelName>,
            Without<WheelHint>,
        ),
    >,
    mut hints: Query<
        &mut Text,
        (
            With<WheelHint>,
            Without<WheelSector>,
            Without<WheelName>,
            Without<WheelAmmo>,
        ),
    >,
) {
    // За рулём колесо снаряжения не открывается — как в GTA: оружие
    // доступно только пешком, замедление времени в машине ни к чему.
    if !game.started || game.paused || game.driving {
        if wheel.open {
            wheel.open = false;
            virtual_time.set_relative_speed(1.0);
        }
        wheel.held_secs = 0.0;
        return;
    }
    let holding = keys.pressed(KeyCode::KeyQ) || keys.pressed(KeyCode::Tab);
    let released = keys.just_released(KeyCode::KeyQ) || keys.just_released(KeyCode::Tab);
    if holding {
        wheel.held_secs += virtual_time.delta_secs();
        if wheel_action(wheel.held_secs) == WheelAction::OpenWheel && !wheel.open {
            wheel.open = true;
            virtual_time.set_relative_speed(0.22);
        }
    }
    if wheel.open
        && let Some(window) = windows.iter().next()
        && let Some(cursor) = window.cursor_position()
    {
        let offset = cursor - window.size() * 0.5;
        if offset.length() > 24.0 {
            wheel.selection = wheel_selection(offset.x.atan2(-offset.y));
        }
    }
    if released {
        let action = wheel_action(wheel.held_secs);
        if wheel.open {
            let weapon = WHEEL_WEAPONS[wheel.selection];
            equip_weapon(&mut game, &mut wheel, weapon, &mut cues);
            wheel.open = false;
            virtual_time.set_relative_speed(1.0);
        } else if action == WheelAction::QuickToggle {
            let next = quick_toggle(game.weapon, wheel.last_weapon);
            equip_weapon(&mut game, &mut wheel, next, &mut cues);
        }
        wheel.held_secs = 0.0;
    }
    for mut visibility in &mut overlays {
        let target = if wheel.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibility != target {
            *visibility = target;
        }
    }
    if !wheel.open {
        return;
    }
    let lang = game.settings.language;
    let selected = WHEEL_WEAPONS[wheel.selection];
    for (sector, mut border, mut background) in &mut sectors {
        let active = sector.0 == wheel.selection;
        let target_border = if active {
            BorderColor::all(ui::ACCENT_AMBER)
        } else {
            BorderColor::all(ui::ACCENT_CYAN)
        };
        let target_background = if active {
            BackgroundColor(ui::PANEL_BORDER)
        } else {
            BackgroundColor(ui::PANEL_BG)
        };
        if *border != target_border {
            *border = target_border;
        }
        if *background != target_background {
            *background = target_background;
        }
    }
    for (sector, mut text) in &mut sector_labels {
        set_text(&mut text, WHEEL_WEAPONS[sector.0].name(lang).to_string());
    }
    for mut text in &mut names {
        set_text(&mut text, selected.name(lang).to_string());
    }
    for mut text in &mut ammo {
        let value = match selected {
            Weapon::Fists => String::new(),
            weapon => format!("{}/{}", game.mag, weapon.mag_size()),
        };
        set_text(&mut text, value);
    }
    for mut text in &mut hints {
        let hint = match selected {
            Weapon::Fists => t(lang, Message::WeaponFistsHint),
            Weapon::Pistol => t(lang, Message::WeaponPistolHint),
            Weapon::Rifle => t(lang, Message::WeaponRifleHint),
        };
        set_text(&mut text, hint.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_covers_three_sectors_around_the_circle() {
        // Вверх — граница пистолета/автомата, вниз — кулаки, влево/вправо — стволы.
        assert_eq!(wheel_selection(0.0), 2);
        assert_eq!(wheel_selection(std::f32::consts::FRAC_PI_2), 2);
        assert_eq!(wheel_selection(std::f32::consts::PI), 0);
        assert_eq!(wheel_selection(-std::f32::consts::FRAC_PI_2), 1);
    }

    #[test]
    fn tap_toggles_and_hold_opens_the_wheel() {
        assert_eq!(wheel_action(0.1), WheelAction::QuickToggle);
        assert_eq!(wheel_action(0.21), WheelAction::QuickToggle);
        assert_eq!(wheel_action(0.22), WheelAction::OpenWheel);
        assert_eq!(wheel_action(1.5), WheelAction::OpenWheel);
    }

    #[test]
    fn quick_toggle_draws_last_weapon_and_holsters_back() {
        assert_eq!(quick_toggle(Weapon::Fists, Weapon::Rifle), Weapon::Rifle);
        assert_eq!(quick_toggle(Weapon::Rifle, Weapon::Rifle), Weapon::Fists);
        assert_eq!(quick_toggle(Weapon::Pistol, Weapon::Rifle), Weapon::Fists);
        assert_eq!(quick_toggle(Weapon::Fists, Weapon::Fists), Weapon::Pistol);
    }

    #[test]
    fn rifle_has_bigger_mag_and_faster_cadence() {
        assert_eq!(Weapon::Rifle.mag_size(), ui::RIFLE_MAG_SIZE);
        assert!(Weapon::Rifle.fire_cooldown() < Weapon::Pistol.fire_cooldown());
        assert!(Weapon::Rifle.reload_time() > Weapon::Pistol.reload_time());
    }
}
