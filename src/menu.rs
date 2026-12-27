use bevy::picking::events::{PointerClick, PointerOver};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::city_life::{PlayerProbe, WantedState, WorldRestore, WorldState};
use crate::i18n::{Language, Message, t};
use crate::ui::{
    self, ACCENT_AMBER, ACCENT_CYAN, ACCENT_MAGENTA, BUTTON_BG, BUTTON_BG_DOWN, BUTTON_BG_HOVER,
    MenuAction, MenuCommand, MenuScreen, PANEL_BG, PANEL_BORDER, ScreenEntry, SettingsRow,
    TEXT_PRIMARY, TEXT_SECONDARY, back_target, entry_hint, entry_label, menu_subtitle, menu_title,
    minimap_point, minimap_rect_color, minimap_rects, move_selection,
};
use crate::{Game, load_game, reset_run, save_game};

const MENU_PANEL_WIDTH: f32 = 440.0;
const MENU_BUTTON_HEIGHT: f32 = 42.0;
const MENU_BUTTON_GAP: f32 = 8.0;

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub(crate) struct FadeRoot;

#[derive(Component)]
pub(crate) struct HurtRoot;

#[derive(Component)]
pub(crate) struct UpdateBannerNode;

#[derive(Component)]
struct UpdateBannerText;

#[derive(Component, Clone, Copy)]
struct MenuEntryTag {
    index: usize,
    action: MenuAction,
    setting: Option<SettingsRow>,
    direction: i32,
}

#[derive(Component, Clone, Copy)]
pub(crate) struct MenuRowVisual {
    index: usize,
}

#[derive(Component, Clone, Copy)]
pub(crate) struct MenuValueText {
    row: SettingsRow,
}

#[derive(Component)]
pub(crate) struct MenuHintText;

#[derive(Component)]
pub(crate) struct MenuNoticeText;

#[derive(Component, Clone, Copy)]
pub(crate) enum HudSlot {
    Objective,
    Distance,
    Credits,
    Clock,
    Mode,
    Speed,
    Prompt,
    Notice,
    Help,
    ShiftLock,
    Weapon,
    Region,
    Health,
}

#[derive(Component, Clone, Copy)]
pub(crate) enum HudFill {
    Health,
    Mission,
    Speed,
}

#[derive(Component)]
pub(crate) struct HudSpeedPanel;

/// Бейдж звезды розыска — настоящая пятиконечная звезда-картинка.
#[derive(Component, Clone, Copy)]
pub(crate) struct HudWantedBadge(usize);

/// Общие UI-иконки: одна процедурная текстура звезды на все слоты HUD.
#[derive(Resource, Clone)]
pub(crate) struct UiIcons {
    pub star: Handle<Image>,
}

#[derive(Component)]
pub(crate) struct HudNoticePanel;

#[derive(Component, Clone, Copy)]
pub(crate) struct MiniDot {
    objective: bool,
}

#[derive(Resource, Default)]
pub(crate) struct InterfaceState {
    built_screen: Option<MenuScreen>,
    built_language: Option<Language>,
    menu_root: Option<Entity>,
    hud_root: Option<Entity>,
    fade_root: Option<Entity>,
    hurt_root: Option<Entity>,
    update_root: Option<Entity>,
    fade: f32,
    hurt: f32,
    last_health: f32,
    hud_visible: bool,
    menu_visible: bool,
}

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InterfaceState>()
            .add_systems(Startup, setup_interface.after(crate::setup))
            .add_systems(
                Update,
                (
                    menu_input,
                    build_interface,
                    style_menu,
                    update_hud_panels,
                    update_speed_readout,
                    fade_overlay,
                    update_banner,
                )
                    .chain()
                    .after(crate::controls),
            )
            .add_observer(on_entry_pointer_click)
            .add_observer(on_entry_pointer_over);
    }
}

fn active_screen(game: &Game) -> Option<MenuScreen> {
    if game.started && !game.paused {
        None
    } else {
        Some(game.menu_screen)
    }
}

fn full_screen_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

fn card_node(width: f32) -> Node {
    Node {
        border_radius: BorderRadius::all(px(14.0)),
        width: px(width),
        padding: UiRect::all(px(14.0)),
        border: UiRect::all(px(1.0)),
        row_gap: px(6.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        ..default()
    }
}

fn text_row(label: &str, size: f32, color: Color) -> (Text, TextFont, TextColor, Node) {
    (
        Text::new(label.to_string()),
        ui::font(size),
        TextColor(color),
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
    )
}

/// Update a text node only when its content really changes.
/// Unconditional writes would mark every label dirty each frame, forcing
/// constant text re-layouts and font-atlas uploads.
fn write_text(text: &mut Text, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

fn write_width(node: &mut Node, width: Val) {
    if node.width != width {
        node.width = width;
    }
}

fn write_dot(node: &mut Node, point: Vec2) {
    let left = px(point.x - 5.0);
    let top = px(point.y - 5.0);
    if node.left != left {
        node.left = left;
    }
    if node.top != top {
        node.top = top;
    }
}

fn write_visibility(visibility: &mut Visibility, target: Visibility) {
    if *visibility != target {
        *visibility = target;
    }
}

fn bar_track() -> Node {
    Node {
        border_radius: BorderRadius::all(px(4.0)),
        width: Val::Percent(100.0),
        height: px(7.0),
        border: UiRect::all(px(1.0)),
        ..default()
    }
}

fn bar_fill(width_percent: f32, color: Color) -> (Node, BackgroundColor) {
    (
        Node {
            width: Val::Percent(width_percent),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(color),
    )
}

pub(crate) fn setup_interface(
    mut commands: Commands,
    mut state: ResMut<InterfaceState>,
    game: Res<Game>,
    icons: Res<UiIcons>,
) {
    let menu_root = commands
        .spawn((full_screen_node(), Visibility::Hidden, MenuRoot))
        .id();
    let hud_root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(px(18.0)),
                justify_content: JustifyContent::SpaceBetween,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Visibility::Hidden,
            HudRoot,
        ))
        .id();
    let fade_root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            Visibility::Hidden,
            FadeRoot,
        ))
        .id();
    let hurt_root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.6, 0.02, 0.02, 0.0)),
            Visibility::Hidden,
            HurtRoot,
        ))
        .id();
    let update_banner_root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                padding: UiRect::all(px(48.0)),
                ..default()
            },
            Visibility::Hidden,
            UpdateBannerNode,
        ))
        .with_children(|banner| {
            banner
                .spawn((
                    Node {
                        padding: UiRect::axes(px(32.0), px(20.0)),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(16.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.06, 0.12, 0.96)),
                    BorderColor::all(ACCENT_CYAN),
                ))
                .with_children(|card| {
                    card.spawn(text_row("", 26.0, ACCENT_CYAN))
                        .insert(UpdateBannerText);
                });
        })
        .id();
    state.menu_root = Some(menu_root);
    state.hud_root = Some(hud_root);
    state.fade_root = Some(fade_root);
    state.hurt_root = Some(hurt_root);
    state.update_root = Some(update_banner_root);
    build_hud_tree(&mut commands, hud_root, game.settings.language, &icons);
}

fn build_hud_tree(commands: &mut Commands, root: Entity, _lang: Language, icons: &UiIcons) {
    commands.entity(root).with_children(|screen| {
        screen
            .spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    card_node(312.0),
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(PANEL_BORDER),
                ))
                .with_children(|left| {
                    left.spawn(text_row("", 18.0, ACCENT_CYAN))
                        .insert(HudSlot::Objective);
                    left.spawn(text_row("", 14.0, TEXT_SECONDARY))
                        .insert(HudSlot::Distance);
                    left.spawn((
                        bar_track(),
                        BackgroundColor(Color::srgba(0.05, 0.10, 0.17, 0.9)),
                        BorderColor::all(Color::srgba(0.30, 0.48, 0.62, 0.4)),
                    ))
                    .with_children(|track| {
                        track
                            .spawn(bar_fill(0.0, ACCENT_AMBER))
                            .insert(HudFill::Mission);
                    });
                    left.spawn(text_row("", 12.0, TEXT_SECONDARY))
                        .insert(HudSlot::Help);
                    left.spawn(text_row("", 14.0, TEXT_SECONDARY))
                        .insert(HudSlot::Distance);
                    left.spawn((
                        bar_track(),
                        BackgroundColor(Color::srgba(0.05, 0.10, 0.17, 0.9)),
                        BorderColor::all(Color::srgba(0.30, 0.48, 0.62, 0.4)),
                    ))
                    .with_children(|track| {
                        track
                            .spawn(bar_fill(0.0, ACCENT_AMBER))
                            .insert(HudFill::Mission);
                    });
                });

                top.spawn(Node {
                    width: px(360.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10.0),
                    ..default()
                })
                .with_children(|center| {
                    center
                        .spawn((
                            Node {
                                border_radius: BorderRadius::all(px(10.0)),
                                padding: UiRect::axes(px(18.0), px(10.0)),
                                border: UiRect::all(px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.78)),
                            BorderColor::all(Color::srgba(0.95, 0.62, 0.20, 0.35)),
                            Visibility::Hidden,
                            HudNoticePanel,
                        ))
                        .with_children(|notice_panel| {
                            notice_panel
                                .spawn(text_row("", 15.0, ACCENT_AMBER))
                                .insert(HudSlot::Notice);
                        });
                    center
                        .spawn((
                            Node {
                                border_radius: BorderRadius::all(px(10.0)),
                                padding: UiRect::axes(px(18.0), px(10.0)),
                                border: UiRect::all(px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.03, 0.08, 0.14, 0.82)),
                            BorderColor::all(Color::srgba(0.29, 0.86, 1.0, 0.35)),
                        ))
                        .with_children(|prompt_panel| {
                            prompt_panel
                                .spawn(text_row("", 15.0, ACCENT_CYAN))
                                .insert(HudSlot::Prompt);
                        });
                });

                top.spawn((
                    card_node(238.0),
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(PANEL_BORDER),
                ))
                .with_children(|right| {
                    right
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(4.0),
                            ..default()
                        })
                        .with_children(|stars| {
                            for index in 0..ui::WANTED_LEVELS {
                                // Настоящие пятиконечные звёзды: золото
                                // с пульсом на погоне, тёмный силуэт в покое.
                                stars.spawn((
                                    Node {
                                        width: px(15.0),
                                        height: px(15.0),
                                        ..default()
                                    },
                                    ImageNode {
                                        image: icons.star.clone(),
                                        ..default()
                                    },
                                    HudWantedBadge(index),
                                ));
                            }
                        });
                    right
                        .spawn(text_row("", 12.0, TEXT_SECONDARY))
                        .insert(HudSlot::Clock);
                    right
                        .spawn(text_row("", 22.0, ACCENT_AMBER))
                        .insert(HudSlot::Credits);
                });
            });

        screen
            .spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|bottom| {
                // Левый низ: числовое здоровье и тонкая полоска.
                bottom
                    .spawn(text_row("", 13.0, TEXT_PRIMARY))
                    .insert(HudSlot::Health);
                bottom
                    .spawn((
                        Node {
                            width: px(240.0),
                            height: px(12.0),
                            padding: UiRect::ZERO,
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(6.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.10, 0.05, 0.07, 0.75)),
                        BorderColor::all(Color::srgba(0.55, 0.30, 0.32, 0.45)),
                    ))
                    .with_children(|track| {
                        track
                            .spawn(bar_fill(100.0, Color::srgb(0.24, 0.82, 0.45)))
                            .insert(HudFill::Health);
                    });
                bottom
                    .spawn(Node {
                        width: px(300.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|center| {
                        center
                            .spawn((
                                Node {
                                    border_radius: BorderRadius::all(px(12.0)),
                                    width: px(300.0),
                                    padding: UiRect::axes(px(0.0), px(10.0)),
                                    border: UiRect::all(px(1.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: px(6.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.82)),
                                BorderColor::all(PANEL_BORDER),
                                Visibility::Hidden,
                                HudSpeedPanel,
                            ))
                            .with_children(|panel| {
                                panel
                                    .spawn(text_row("", 26.0, TEXT_PRIMARY))
                                    .insert(HudSlot::Speed);
                                panel
                                    .spawn((
                                        bar_track(),
                                        BackgroundColor(Color::srgba(0.05, 0.10, 0.17, 0.9)),
                                    ))
                                    .with_children(|track| {
                                        track
                                            .spawn(bar_fill(0.0, ACCENT_MAGENTA))
                                            .insert(HudFill::Speed);
                                    });
                            });
                        // Регион, оружие и режим — компактно у миникарты.
                        center
                            .spawn(text_row("", 13.0, ACCENT_CYAN))
                            .insert(HudSlot::Region);
                        center
                            .spawn(text_row("", 13.0, ACCENT_MAGENTA))
                            .insert(HudSlot::Weapon);
                        center
                            .spawn(text_row("", 12.0, TEXT_SECONDARY))
                            .insert(HudSlot::Mode);
                        center
                            .spawn(text_row("", 11.0, ACCENT_MAGENTA))
                            .insert(HudSlot::ShiftLock);
                    });

                bottom
                    .spawn((
                        Node {
                            border_radius: BorderRadius::all(px(12.0)),
                            width: px(ui::MINIMAP_SIZE + 16.0),
                            height: px(ui::MINIMAP_SIZE + 16.0),
                            padding: UiRect::all(px(8.0)),
                            border: UiRect::all(px(1.0)),
                            ..default()
                        },
                        BackgroundColor(PANEL_BG),
                        BorderColor::all(PANEL_BORDER),
                    ))
                    .with_children(|map| {
                        map.spawn(Node {
                            width: px(ui::MINIMAP_SIZE),
                            height: px(ui::MINIMAP_SIZE),
                            position_type: PositionType::Relative,
                            overflow: Overflow::clip(),
                            border: UiRect::all(px(1.0)),
                            ..default()
                        })
                        .with_children(|canvas| {
                            for rect in minimap_rects() {
                                canvas.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(rect.x),
                                        top: px(rect.y),
                                        width: px(rect.w),
                                        height: px(rect.h),
                                        ..default()
                                    },
                                    BackgroundColor(minimap_rect_color(rect.kind)),
                                ));
                            }
                            for objective in [false, true] {
                                canvas.spawn((
                                    Node {
                                        border_radius: BorderRadius::all(px(5.0)),
                                        position_type: PositionType::Absolute,
                                        left: px(0.0),
                                        top: px(0.0),
                                        width: px(10.0),
                                        height: px(10.0),
                                        ..default()
                                    },
                                    BackgroundColor(if objective {
                                        ACCENT_CYAN
                                    } else {
                                        ACCENT_MAGENTA
                                    }),
                                    MiniDot { objective },
                                ));
                            }
                        });
                    });
            });
        // Прицел в центре экрана (виден только в игре — HUD скрыт в меню).
        screen.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: px(2.0),
                height: px(14.0),
                margin: UiRect::axes(px(-1.0), px(-7.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.85, 0.95, 1.0, 0.75)),
        ));
        screen.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: px(14.0),
                height: px(2.0),
                margin: UiRect::axes(px(-7.0), px(-1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.85, 0.95, 1.0, 0.75)),
        ));
    });
}

fn build_menu_tree(commands: &mut Commands, root: Entity, game: &Game) {
    let screen = game.menu_screen;
    let lang = game.settings.language;
    let entries = ui::screen_entries(screen, lang);
    commands.entity(root).with_children(|menu| {
        menu.spawn((
            card_node(MENU_PANEL_WIDTH),
            BackgroundColor(PANEL_BG),
            BorderColor::all(PANEL_BORDER),
        ))
        .with_children(|panel| {
            panel
                .spawn(text_row(menu_title(screen, lang), 34.0, ACCENT_CYAN))
                .insert(MenuTitleGlow(0.29, 0.86, 1.0));
            if !matches!(screen, MenuScreen::Controls | MenuScreen::Credits) {
                panel.spawn(text_row(menu_subtitle(screen, lang), 13.0, TEXT_SECONDARY));
            }
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    row_gap: px(MENU_BUTTON_GAP),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|list| {
                    for (index, entry) in entries.iter().enumerate() {
                        spawn_menu_entry(list, index, entry, lang);
                    }
                });
            panel
                .spawn(text_row("", 13.0, TEXT_SECONDARY))
                .insert(MenuHintText);
            panel
                .spawn(text_row("", 13.0, ACCENT_AMBER))
                .insert(MenuNoticeText);
            panel.spawn(text_row(
                t(lang, Message::MenuNavHint),
                12.0,
                TEXT_SECONDARY,
            ));
            panel.spawn(text_row(
                t(lang, Message::CreditsLine),
                11.0,
                TEXT_SECONDARY,
            ));
        });

        if matches!(screen, MenuScreen::Controls | MenuScreen::Credits) {
            menu.spawn((
                card_node(MENU_PANEL_WIDTH + 240.0),
                BackgroundColor(PANEL_BG),
                BorderColor::all(PANEL_BORDER),
            ))
            .with_children(|body| {
                body.spawn(text_row(menu_subtitle(screen, lang), 14.0, TEXT_PRIMARY));
                if matches!(screen, MenuScreen::Credits) {
                    body.spawn(text_row(
                        t(lang, Message::CreditsThanks),
                        16.0,
                        ACCENT_AMBER,
                    ));
                    // Ник и страна текстом (без emoji-флагов): строки
                    // проходят регрессию глифов UiFonts без квадратиков.
                    for (nick, country) in [
                        ("INVIZ", Message::CountryIran),
                        ("_ysardm", Message::CountryRussia),
                        ("darksaide", Message::CountryRussia),
                        ("noisynekitos", Message::CountryRussia),
                    ] {
                        body.spawn(text_row(
                            &format!("{nick} ({})", t(lang, country)),
                            15.0,
                            TEXT_PRIMARY,
                        ));
                    }
                }
            });
        }
    });
}

fn spawn_menu_entry(
    list: &mut ChildSpawnerCommands,
    index: usize,
    entry: &ScreenEntry,
    lang: Language,
) {
    let is_setting = matches!(entry, ScreenEntry::Setting(_));
    let action = match entry {
        ScreenEntry::Action(item) => item.action,
        ScreenEntry::Setting(_) => MenuAction::ValueNext,
    };
    let setting = match entry {
        ScreenEntry::Action(_) => None,
        ScreenEntry::Setting(row) => Some(*row),
    };
    list.spawn((
        Node {
            border_radius: BorderRadius::all(px(10.0)),
            width: Val::Percent(100.0),
            height: px(MENU_BUTTON_HEIGHT),
            padding: UiRect::axes(px(16.0), px(0.0)),
            border: UiRect::all(px(1.0)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Row,
            column_gap: px(10.0),
            ..default()
        },
        BackgroundColor(BUTTON_BG),
        BorderColor::all(PANEL_BORDER),
        Hovered(false),
        MenuRowVisual { index },
        MenuEntryTag {
            index,
            action,
            setting,
            direction: 0,
        },
    ))
    .with_children(|row| {
        if is_setting {
            spawn_value_arrow(row, index, setting, -1);
            row.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|labels| {
                if let ScreenEntry::Action(item) = entry {
                    labels.spawn(text_row(&item.label, 18.0, TEXT_PRIMARY));
                    labels.spawn(text_row(&item.hint, 13.0, TEXT_SECONDARY));
                } else {
                    labels.spawn(text_row(&entry_label(entry, lang), 18.0, TEXT_PRIMARY));
                    labels
                        .spawn(text_row("", 15.0, ACCENT_AMBER))
                        .insert(MenuValueText {
                            row: setting.expect("setting entry"),
                        });
                }
            });
            spawn_value_arrow(row, index, setting, 1);
        } else if let ScreenEntry::Action(item) = entry {
            row.spawn(text_row(&item.label, 18.0, TEXT_PRIMARY));
            row.spawn(text_row(&item.hint, 13.0, TEXT_SECONDARY));
        }
    });
}

fn spawn_value_arrow(
    row: &mut ChildSpawnerCommands,
    index: usize,
    setting: Option<SettingsRow>,
    direction: i32,
) {
    row.spawn((
        Node {
            border_radius: BorderRadius::all(px(6.0)),
            width: px(30.0),
            height: px(30.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.10, 0.22, 0.34, 0.9)),
        Hovered(false),
        MenuEntryTag {
            index,
            action: if direction < 0 {
                MenuAction::ValuePrev
            } else {
                MenuAction::ValueNext
            },
            setting,
            direction,
        },
    ))
    .with_children(|arrow| {
        // Символ строго по центру квадратной кнопки: без растянутого
        // текстового узла на всю ширину, который прижимал глиф к краю.
        arrow.spawn((
            Text::new(if direction < 0 { "<" } else { ">" }),
            ui::font(16.0),
            TextColor(TEXT_PRIMARY),
            Node {
                width: Val::Auto,
                ..default()
            },
        ));
    });
}

pub(crate) fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    real: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
    mut game: ResMut<Game>,
    mut probe: ResMut<PlayerProbe>,
    mut restore: ResMut<WorldRestore>,
    mut cues: ResMut<crate::audio::AudioCue>,
    update_flow: Res<crate::updater::UpdateFlow>,
    world: Res<WorldState>,
) {
    tick_notice(&mut game, real.delta_secs());
    if update_flow.blocks_input() {
        // На время обновления меню и горячие клавиши полностью заблокированы.
        return;
    }
    let Some(screen) = active_screen(&game) else {
        game.pending_action = None;
        game.pending_adjust = None;
        if keys.just_pressed(KeyCode::Escape) {
            game.paused = true;
            game.mouse_captured = false;
            game.menu_screen = MenuScreen::Paused;
            game.menu_index = 0;
        }
        return;
    };

    let entries = ui::screen_entries(screen, game.settings.language);
    let len = entries.len();
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        game.menu_index = move_selection(game.menu_index, len, -1);
    }
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        game.menu_index = move_selection(game.menu_index, len, 1);
    }
    let selected = entries
        .get(game.menu_index.min(len.saturating_sub(1)))
        .cloned();
    let mut adjust = game.pending_adjust.take();
    if let Some(ScreenEntry::Setting(row)) = &selected {
        if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
            adjust = Some((*row, -1));
        }
        if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
            adjust = Some((*row, 1));
        }
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
            adjust = Some((*row, 1));
        }
    } else if (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space))
        && let Some(ScreenEntry::Action(item)) = &selected
    {
        game.pending_action = Some(item.action);
    }

    if keys.just_pressed(KeyCode::Escape) {
        game.pending_action = Some(match screen {
            MenuScreen::Paused => MenuAction::Continue,
            MenuScreen::Main => MenuAction::Continue,
            _ => MenuAction::Back,
        });
    }

    if let Some((row, direction)) = adjust {
        apply_settings_change(&mut game, row, direction);
        game.pending_action = None;
        return;
    }
    if let Some(action) = game.pending_action.take() {
        cues.click = true;
        if screen == MenuScreen::Language && action == MenuAction::PickLanguage {
            let language = Language::ALL[game.menu_index.min(Language::ALL.len() - 1)];
            pick_language(&mut game, language);
            return;
        }
        apply_menu_action(
            action,
            screen,
            &mut game,
            &mut probe,
            &mut restore,
            &world,
            &mut exit,
        );
    }
}

/// Выбор языка сохраняется вместе со всеми настройками и сразу применяется.
fn pick_language(game: &mut Game, language: Language) {
    game.settings.language = language;
    game.bloom = game.settings.bloom;
    game.world_time = game.settings.time_of_day.world_time();
    if game.persist_settings().is_err() {
        game.notice = t(language, Message::NoticeSaveFailed).to_string();
        game.notice_timer = 3.5;
    }
    game.menu_screen = MenuScreen::Main;
    game.menu_index = 0;
}

fn apply_settings_change(game: &mut Game, row: SettingsRow, direction: i32) {
    ui::adjust_settings(&mut game.settings, row, direction);
    game.bloom = game.settings.bloom;
    if row == SettingsRow::TimeOfDay {
        game.world_time = game.settings.time_of_day.world_time();
    }
    let save_failed = game.persist_settings().is_err();
    if row == SettingsRow::Language || save_failed {
        let message = if save_failed {
            Message::NoticeSaveFailed
        } else {
            Message::NoticeLanguageChanged
        };
        game.notice = t(game.settings.language, message).to_string();
        game.notice_timer = 3.0;
    }
}

fn apply_menu_action(
    action: MenuAction,
    screen: MenuScreen,
    game: &mut Game,
    probe: &mut PlayerProbe,
    restore: &mut WorldRestore,
    world: &WorldState,
    exit: &mut MessageWriter<AppExit>,
) {
    match ui::activate_action(action) {
        MenuCommand::NewGame => {
            reset_run(game);
            game.menu_index = 0;
        }
        MenuCommand::Resume => {
            game.paused = false;
            game.menu_index = 0;
            if game.started {
                game.mouse_captured = true;
            }
        }
        MenuCommand::Load => {
            if load_game(game, probe, restore).is_ok() {
                game.started = true;
                game.paused = false;
                game.menu_screen = MenuScreen::Paused;
                game.menu_index = 0;
                game.mouse_captured = false;
            } else {
                game.notice =
                    ui::notice_load_failed(game.settings.language, crate::save::SAVE_FILE_NAME);
                game.notice_timer = 3.5;
            }
        }
        MenuCommand::Save => {
            let saved = save_game(game, &world.snapshot).is_ok();
            game.notice = if saved {
                ui::notice_saved(game.settings.language, crate::save::SAVE_FILE_NAME)
            } else {
                t(game.settings.language, Message::NoticeSaveFailed).to_string()
            };
            game.notice_timer = 3.5;
        }
        MenuCommand::Quit => {
            exit.write(AppExit::Success);
        }
        MenuCommand::Screen(next) => {
            game.menu_screen = next;
            game.menu_index = 0;
        }
        MenuCommand::Back => {
            if screen == MenuScreen::Paused {
                game.started = false;
                game.paused = false;
                game.mouse_captured = false;
                game.menu_screen = MenuScreen::Main;
            } else {
                game.menu_screen = back_target(screen, game.started);
            }
            game.menu_index = 0;
        }
        MenuCommand::None => {}
    }
}

/// Крупная плашка «Обновление игры…» поверх всего интерфейса.
pub(crate) fn update_banner(
    flow: Res<crate::updater::UpdateFlow>,
    game: Res<Game>,
    mut banners: Query<(&mut Visibility, &mut Text), With<UpdateBannerNode>>,
) {
    let lang = game.settings.language;
    let active = flow.blocks_input();
    for (mut visibility, mut text) in &mut banners {
        write_visibility(
            &mut visibility,
            if active {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        );
        if active {
            let mut line = if flow.stage == crate::updater::UpdateStage::Ready {
                t(lang, Message::UpdateRestarting).to_string()
            } else {
                t(lang, Message::UpdateBanner).to_string()
            };
            if let Some(progress) = flow.progress() {
                line.push_str(&format!(" {}%", (progress * 100.0).round() as i32));
            }
            write_text(&mut text, line);
        }
    }
}

fn tick_notice(game: &mut Game, dt: f32) {
    if game.notice_timer > 0.0 {
        game.notice_timer -= dt.max(0.0);
        if game.notice_timer <= 0.0 {
            game.notice.clear();
        }
    }
}

fn on_entry_pointer_click(
    click: On<PointerClick>,
    entries: Query<&MenuEntryTag>,
    mut game: ResMut<Game>,
    mut cues: ResMut<crate::audio::AudioCue>,
) {
    if let Ok(tag) = entries.get(click.entity) {
        cues.click = true;
        game.menu_index = tag.index;
        if tag.direction == 0 {
            game.pending_action = Some(tag.action);
        } else if let Some(row) = tag.setting {
            game.pending_adjust = Some((row, tag.direction));
        }
    }
}

fn on_entry_pointer_over(
    over: On<PointerOver>,
    entries: Query<&MenuEntryTag>,
    mut game: ResMut<Game>,
    mut cues: ResMut<crate::audio::AudioCue>,
) {
    if let Ok(tag) = entries.get(over.entity) {
        if game.menu_index != tag.index {
            cues.hover = true;
        }
        game.menu_index = tag.index;
    }
}

pub(crate) fn build_interface(
    mut commands: Commands,
    mut state: ResMut<InterfaceState>,
    game: Res<Game>,
) {
    let desired = active_screen(&game);
    // Смена языка обязана сразу переводить видимое меню, а не ждать
    // перехода на другой экран.
    let language_changed = state.built_language != Some(game.settings.language);
    if state.built_screen != desired || language_changed {
        if language_changed && state.built_screen == desired {
            state.fade = state.fade.max(0.35);
        } else {
            state.fade = 1.0;
        }
        state.built_language = Some(game.settings.language);
        if let Some(root) = state.menu_root {
            commands.entity(root).despawn_children();
            if let Some(screen) = desired {
                build_menu_tree(&mut commands, root, &game);
                state.built_screen = Some(screen);
            } else {
                state.built_screen = None;
            }
        }
    }
    let menu_visible = desired.is_some();
    // Игровой HUD не виден под меню: подсказки иначе просвечивают сквозь
    // паузу и выглядят дублями пунктов меню.
    if let Some(hud) = state.hud_root {
        commands.entity(hud).insert(if menu_visible {
            Visibility::Hidden
        } else {
            Visibility::Visible
        });
    }
    if state.menu_visible != menu_visible {
        if let Some(root) = state.menu_root {
            commands.entity(root).insert(if menu_visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            });
        }
        state.menu_visible = menu_visible;
    }
    let hud_visible = game.started;
    if state.hud_visible != hud_visible {
        if let Some(root) = state.hud_root {
            commands.entity(root).insert(if hud_visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            });
        }
        state.hud_visible = hud_visible;
    }
}

pub(crate) fn style_menu(
    game: Res<Game>,
    real: Res<Time<Real>>,
    mut style_tick: Local<f32>,
    mut rows: Query<
        (
            &MenuRowVisual,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
            &Hovered,
        ),
        Without<MenuValueText>,
    >,
    mut value_texts: Query<(&MenuValueText, &mut Text), Without<MenuRowVisual>>,
    mut hints: Query<
        &mut Text,
        (
            With<MenuHintText>,
            Without<MenuValueText>,
            Without<MenuRowVisual>,
        ),
    >,
    mut notices: Query<
        &mut Text,
        (
            With<MenuNoticeText>,
            Without<MenuValueText>,
            Without<MenuRowVisual>,
            Without<MenuHintText>,
        ),
    >,
    mut glows: Query<
        (&MenuTitleGlow, &mut TextColor),
        (
            Without<MenuValueText>,
            Without<MenuHintText>,
            Without<MenuNoticeText>,
        ),
    >,
) {
    let lang = game.settings.language;
    *style_tick += real.delta_secs();
    if *style_tick < 1.0 / 30.0 {
        return;
    }
    *style_tick = 0.0;
    let entries = ui::screen_entries(game.menu_screen, lang);
    let settings = game.settings;
    for (row, _node, mut background, mut border, hovered) in &mut rows {
        let selected = row.index == game.menu_index;
        let hot = hovered.get() || selected;
        let target = BackgroundColor(if selected {
            BUTTON_BG_DOWN
        } else if hot {
            BUTTON_BG_HOVER
        } else {
            BUTTON_BG
        });
        if background.0 != target.0 {
            *background = target;
        }
        let target_border = BorderColor::all(if selected { ACCENT_CYAN } else { PANEL_BORDER });
        if border.top != target_border.top {
            *border = target_border;
        }
    }
    for (value_text, mut text) in &mut value_texts {
        write_text(
            &mut text,
            ui::settings_row_value(value_text.row, &settings, lang),
        );
    }
    for mut hint in &mut hints {
        let value = entries
            .get(game.menu_index.min(entries.len().saturating_sub(1)))
            .map(|entry| entry_hint(entry, &settings, lang))
            .unwrap_or_default();
        write_text(&mut hint, value);
    }
    for mut notice in &mut notices {
        write_text(&mut notice, game.notice.clone());
    }
    // Пульсация заголовка квантована до 10 Гц: меньше изменений — меньше
    // работы для UI-конвейера.
    if *style_tick == 0.0 {
        let pulse = 0.72 + 0.28 * (real.elapsed_secs() * 1.7).sin();
        let step = (pulse * 10.0).round() / 10.0;
        for (glow, mut color) in &mut glows {
            let target = TextColor(Color::srgb(glow.0 * step, glow.1 * step, glow.2 * step));
            if color.0 != target.0 {
                *color = target;
            }
        }
    }
}

#[derive(Component, Clone, Copy)]
pub(crate) struct MenuTitleGlow(f32, f32, f32);

/// Спидометр живёт на каждом кадре: скорость пишется сразу, без рывков
/// 4-герцового троттлинга. Строка пишется только при изменении (write_text),
/// глифы цифр уже в атласе — GPU-чёрновик не растёт.
pub(crate) fn update_speed_readout(
    game: Res<Game>,
    mut slots: Query<(&HudSlot, &mut Text), (Without<MenuHintText>, Without<MenuNoticeText>)>,
    mut fills: Query<(&HudFill, &mut Node), Without<MiniDot>>,
) {
    if !game.started {
        return;
    }
    let lang = game.settings.language;
    for (slot, mut text) in &mut slots {
        if matches!(slot, HudSlot::Speed) {
            write_text(&mut text, ui::speed_text(lang, game.speed));
        }
    }
    for (fill, mut node) in &mut fills {
        if matches!(fill, HudFill::Speed) {
            write_width(&mut node, Val::Percent(ui::speed_fill(game.speed) * 100.0));
        }
    }
}

/// Ровно одно актуальное действие прямо сейчас: подсказка не должна
/// предлагать клавишу там, где сервис срабатывает сам, и не должна прятать
/// ремонт за приглашением выйти из машины.
pub(crate) fn context_prompt(
    game: &Game,
    wanted_level: u8,
    lang: Language,
    hijack_nearby: bool,
) -> String {
    let car = Vec2::new(game.car.x, game.car.z);
    let player = Vec2::new(game.player.x, game.player.z);
    let car_distance = game.player.distance(game.car);
    let near_repair = car.distance(crate::SERVICE_SPRAY) < 6.5
        || car.distance(crate::SERVICE_VILLAGE_GARAGE) < 6.5;
    let needs_repair = game.car_health < 99.5 || wanted_level > 0;
    let near_stash = player.distance(crate::SERVICE_STASH) < 6.5;
    if game.paused {
        ui::prompt_paused(lang).to_string()
    } else if !game.driving && car_distance < 4.5 {
        format!("[E] {}", t(lang, Message::PromptEnterCar))
    } else if game.driving && near_repair && needs_repair {
        // Ремонт и сброс розыска срабатывают сами при подъезде — без клавиши.
        format!(
            "{} — ${}",
            t(lang, Message::PromptRepair),
            crate::SPRAY_PRICE
        )
    } else if near_stash {
        // Тайник с патронами и аптечкой тоже срабатывает сам.
        format!("{} — ${}", t(lang, Message::PromptAmmo), crate::STASH_PRICE)
    } else if game.driving && game.speed.abs() < 2.0 {
        format!("[E] {}", t(lang, Message::PromptExitCar))
    } else if !game.driving && hijack_nearby {
        format!("[E] {}", t(lang, Message::PromptHijack))
    } else if !game.driving && car_distance < 12.0 {
        format!("[E] {}", ui::prompt_walk_to_car(lang))
    } else if !game.driving {
        format!("[Q] {}", t(lang, Message::PromptWheel))
    } else {
        ui::speed_hint(lang, game.driving, game.speed).to_string()
    }
}

pub(crate) fn update_hud_panels(
    game: Res<Game>,
    wanted: Res<WantedState>,
    probe: Res<PlayerProbe>,
    traffic: Query<&Transform, With<crate::city_life::TrafficCar>>,
    mut state: ResMut<InterfaceState>,
    mut slots: Query<(&HudSlot, &mut Text), (Without<MenuHintText>, Without<MenuNoticeText>)>,
    mut fills: Query<(&HudFill, &mut Node), Without<MiniDot>>,
    mut speed_panel: Query<
        (&mut Visibility, &HudSpeedPanel),
        (Without<MiniDot>, Without<HudNoticePanel>),
    >,
    mut notice_panel: Query<
        &mut Visibility,
        (
            With<HudNoticePanel>,
            Without<HudSpeedPanel>,
            Without<MiniDot>,
        ),
    >,
    mut dots: Query<
        (&MiniDot, &mut Node),
        (
            Without<HudFill>,
            Without<HudSpeedPanel>,
            Without<HudNoticePanel>,
        ),
    >,
    mut badges: Query<(&HudWantedBadge, &mut ImageNode)>,
    mut dynamic_tick: Local<f32>,
    mut panel_tick: Local<f32>,
    real: Res<Time<Real>>,
) {
    if !game.started {
        state.last_health = probe.health;
        return;
    }
    // HUD обновляется 12 раз в секунду, быстро меняющиеся значения
    // (дистанция, скорость) — 4 раза в секунду. Любая запись текста
    // перекладывает его и трогает шрифтовой атлас, поэтому частота
    // ограничена жёстко: это прямая защита от утечки GPU.
    let dt = real.delta_secs();
    *dynamic_tick += dt;
    let refresh_dynamic = *dynamic_tick >= 0.25;
    if refresh_dynamic {
        *dynamic_tick = 0.0;
    }
    *panel_tick += dt;
    if *panel_tick < 1.0 / 12.0 {
        return;
    }
    *panel_tick = 0.0;
    if probe.health < state.last_health - 0.01 {
        state.hurt = 1.0;
    }
    state.last_health = probe.health;
    let lang = game.settings.language;
    let position = if game.driving { game.car } else { game.player };
    let target = crate::missions::current_target(game.stage);
    let distance = Vec2::new(position.x - target.x, position.z - target.z).length();
    for (slot, mut text) in &mut slots {
        if !refresh_dynamic && matches!(slot, HudSlot::Distance | HudSlot::Speed) {
            continue;
        }
        let value = match slot {
            HudSlot::Objective => crate::missions::mission_title(lang, game.stage),
            HudSlot::Distance => ui::objective_distance(lang, distance),
            HudSlot::Credits => ui::credits_value(lang, game.credits),
            HudSlot::Clock => {
                format!(
                    "{} • {}",
                    crate::clock_label(game.world_time),
                    ui::time_period_label(lang, game.world_time)
                )
            }
            HudSlot::Mode => ui::driver_mode_label(lang, game.driving).to_string(),
            HudSlot::Speed => ui::speed_text(lang, game.speed),
            HudSlot::Prompt => {
                // Живая контекстная подсказка: только то, что доступно прямо сейчас.
                let hijack_nearby = !game.driving
                    && game.player.distance(game.car) >= 4.5
                    && traffic.iter().any(|car| {
                        Vec2::new(car.translation.x, car.translation.z)
                            .distance(Vec2::new(game.player.x, game.player.z))
                            < 4.5
                    });
                context_prompt(&game, wanted.level, lang, hijack_nearby)
            }
            HudSlot::Notice => game.notice.clone(),
            HudSlot::Help => {
                let plan = crate::missions::stage_plan(game.stage);
                let def = crate::missions::mission_def(plan.mission_index);
                // Компактная цель миссии с таймером — без простыни статусов.
                format!(
                    "{} · {} · {}",
                    crate::missions::mission_badge(lang, game.stage),
                    t(lang, def.brief),
                    t(lang, Message::EventTimeLeft)
                        .replace("{}", &format!("{:.0}", game.mission_timer.max(0.0)))
                )
            }
            HudSlot::ShiftLock => {
                if game.settings.shift_lock {
                    t(lang, Message::ShiftLockHudOn).to_string()
                } else {
                    String::new()
                }
            }
            HudSlot::Weapon => ui::weapon_tag(lang, game.weapon, game.mag),
            HudSlot::Region => ui::region_label(lang, Vec2::new(position.x, position.z)),
            HudSlot::Health => ui::health_value(probe.health),
        };
        write_text(&mut text, value);
    }
    for (fill, mut node) in &mut fills {
        let percent = match fill {
            HudFill::Health => ui::health_fill(probe.health) * 100.0,
            HudFill::Mission => crate::missions::waypoint_progress(game.stage) * 100.0,
            HudFill::Speed => ui::speed_fill(game.speed) * 100.0,
        };
        write_width(&mut node, Val::Percent(percent));
    }
    // Настоящие звёзды розыска: активные сияют золотом и пульсируют
    // на погоне, неактивные — тёмные силуэты.
    let star_flags = ui::wanted_star_flags(wanted.level);
    let pulse = 0.86 + 0.14 * (real.elapsed_secs() * 3.2).sin();
    for (badge, mut image) in &mut badges {
        let target = if star_flags[badge.0] {
            Color::srgb(1.0, 0.84 * pulse, 0.30 * pulse)
        } else {
            Color::srgba(0.24, 0.26, 0.32, 0.65)
        };
        if image.color != target {
            image.color = target;
        }
    }
    for (mut visibility, _) in &mut speed_panel {
        write_visibility(
            &mut visibility,
            if game.driving {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        );
    }
    for mut visibility in &mut notice_panel {
        write_visibility(
            &mut visibility,
            if game.notice.is_empty() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            },
        );
    }
    for (dot, mut node) in &mut dots {
        let world = if dot.objective {
            target
        } else if game.driving {
            game.car
        } else {
            game.player
        };
        let point = minimap_point(Vec2::new(world.x, world.z), ui::MINIMAP_SIZE);
        write_dot(&mut node, point);
    }
}

pub(crate) fn fade_overlay(
    real: Res<Time<Real>>,
    mut state: ResMut<InterfaceState>,
    mut fades: Query<(&mut Visibility, &mut BackgroundColor), (With<FadeRoot>, Without<HurtRoot>)>,
    mut hurts: Query<(&mut Visibility, &mut BackgroundColor), (With<HurtRoot>, Without<FadeRoot>)>,
) {
    let dt = real.delta_secs().max(0.0);
    if state.fade > 0.0 {
        state.fade = (state.fade - dt * 2.6).max(0.0);
    }
    let fade_alpha = state.fade * 0.85;
    for (mut visibility, mut background) in &mut fades {
        write_visibility(
            &mut visibility,
            if fade_alpha > 0.001 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        );
        let quantized = (fade_alpha * 20.0).round() / 20.0;
        let target = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, quantized));
        if background.0 != target.0 {
            *background = target;
        }
    }
    if state.hurt > 0.0 {
        state.hurt = (state.hurt - dt * 1.7).max(0.0);
    }
    let hurt_alpha = state.hurt * state.hurt * 0.42;
    for (mut visibility, mut background) in &mut hurts {
        write_visibility(
            &mut visibility,
            if hurt_alpha > 0.002 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        );
        let quantized = (hurt_alpha * 20.0).round() / 20.0;
        let target = BackgroundColor(Color::srgba(0.62, 0.03, 0.03, quantized));
        if background.0 != target.0 {
            *background = target;
        }
    }
}

#[cfg(test)]
mod settings_persistence_tests {
    use super::*;
    use crate::ui::{GameSettings, TimeOfDay, settings_rows};

    #[test]
    fn menu_changes_and_first_language_choice_persist_every_setting() {
        let path = std::env::temp_dir().join(format!(
            "neon_frontier_menu_settings_test_{}.txt",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let mut game = crate::Game {
            settings_path: path.clone(),
            ..Default::default()
        };

        for row in settings_rows() {
            apply_settings_change(&mut game, row, 1);
            assert_eq!(
                crate::save::load_settings_at(&path),
                Some(game.settings),
                "setting {row:?} was not persisted"
            );
        }

        game.settings = GameSettings::default();
        game.bloom = false;
        game.world_time = 0.0;
        pick_language(&mut game, Language::Persian);
        assert!(game.bloom);
        assert_eq!(game.world_time, TimeOfDay::Day.world_time());
        assert_eq!(game.settings.language, Language::Persian);
        assert_eq!(crate::save::load_settings_at(&path), Some(game.settings));
        let _ = std::fs::remove_file(path);
    }
}
