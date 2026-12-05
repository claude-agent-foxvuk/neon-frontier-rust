use bevy::color::Color;
use bevy::math::Vec2;
use bevy::prelude::{FontSize, FontSource, TextFont};

pub const GAME_TITLE: &str = "NEON FRONTIER";
pub const GAME_SUBTITLE: &str = "ОТКРЫТЫЙ МИР • ДРАЙВИНГ • НОЧНЫЙ ГОРОД";
pub const SHORT_CREDITS: &str = "Сделано FoxVuk и Claude Opus 5.5";
pub const FONT_STACK: &str = "'Segoe UI', 'Segoe UI Emoji', Arial, sans-serif";

pub const CONTROLS_BODY: &str = "ПЕШЕХОТ\n\
    W A S D — движение относительно камеры\n\
    Shift — бег • Space — прыжок • F — удар\n\
    E — сесть в машину рядом с собой\n\
    \n\
    АВТОМОБИЛЬ\n\
    W — газ • S — тормоз и задний ход • A D — руль\n\
    E — выйти из машины (на скорости меньше 2 м/с)\n\
    Мышь — обзор камеры за рулём\n\
    \n\
    ОБЩЕЕ\n\
    Esc — пауза и меню • ЛКМ — захватить мышь\n\
    F2 — профиль графики • F5 — сохранить • F9 — загрузить";

pub const CREDITS_BODY: &str = "Открытый мир на Rust и Bevy для Windows 11.\n\
    Процедурный город, пешеходы, трафик и полиция.\n\
    \n\
    Идея, дизайн и код — FoxVuk и Claude Opus 5.5.\n\
    \n\
    Спасибо, что играешь в Neon Frontier!";

const WANTED_LEVELS: usize = 6;
const MISSION_CYCLE_CREDITS: u32 = 300;

pub const ACCENT_CYAN: Color = Color::srgb(0.29, 0.86, 1.0);
pub const ACCENT_MAGENTA: Color = Color::srgb(1.0, 0.32, 0.72);
pub const ACCENT_AMBER: Color = Color::srgb(1.0, 0.72, 0.28);
pub const TEXT_PRIMARY: Color = Color::srgb(0.86, 0.94, 1.0);
pub const TEXT_SECONDARY: Color = Color::srgb(0.55, 0.70, 0.85);
pub const PANEL_BG: Color = Color::srgba(0.017, 0.036, 0.075, 0.86);
pub const PANEL_BORDER: Color = Color::srgba(0.22, 0.62, 0.86, 0.45);
pub const BUTTON_BG: Color = Color::srgba(0.05, 0.11, 0.20, 0.92);
pub const BUTTON_BG_HOVER: Color = Color::srgba(0.10, 0.30, 0.46, 0.96);
pub const BUTTON_BG_DOWN: Color = Color::srgba(0.16, 0.42, 0.60, 1.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuScreen {
    Main,
    Paused,
    Settings,
    Controls,
    Credits,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuAction {
    NewGame,
    Continue,
    LoadGame,
    SaveGame,
    OpenSettings,
    OpenControls,
    OpenCredits,
    Back,
    Quit,
    ValuePrev,
    ValueNext,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuCommand {
    None,
    NewGame,
    Load,
    Save,
    Resume,
    Quit,
    Screen(MenuScreen),
    Back,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub hint: String,
    pub action: MenuAction,
}

impl MenuItem {
    fn new(label: &str, hint: &str, action: MenuAction) -> Self {
        Self {
            label: label.to_string(),
            hint: hint.to_string(),
            action,
        }
    }
}

pub fn main_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            "Новая игра",
            "Начать заезд с самого начала",
            MenuAction::NewGame,
        ),
        MenuItem::new(
            "Загрузить игру",
            "Продолжить с последнего сохранения",
            MenuAction::LoadGame,
        ),
        MenuItem::new(
            "Настройки",
            "Качество графики, bloom, чувствительность",
            MenuAction::OpenSettings,
        ),
        MenuItem::new(
            "Управление",
            "Список клавиш и действий",
            MenuAction::OpenControls,
        ),
        MenuItem::new("Титры", "Об игре и авторах", MenuAction::OpenCredits),
        MenuItem::new("Выход", "Закрыть игру", MenuAction::Quit),
    ]
}

pub fn pause_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Продолжить", "Вернуться в игру", MenuAction::Continue),
        MenuItem::new(
            "Настройки",
            "Качество графики, bloom, чувствительность",
            MenuAction::OpenSettings,
        ),
        MenuItem::new(
            "Управление",
            "Список клавиш и действий",
            MenuAction::OpenControls,
        ),
        MenuItem::new(
            "Сохранить игру",
            "Записать текущий прогресс в файл",
            MenuAction::SaveGame,
        ),
        MenuItem::new(
            "Загрузить игру",
            "Восстановить последнее сохранение",
            MenuAction::LoadGame,
        ),
        MenuItem::new("Титры", "Об игре и авторах", MenuAction::OpenCredits),
        MenuItem::new(
            "В главное меню",
            "Завершить заезд и вернуться в меню",
            MenuAction::Back,
        ),
        MenuItem::new("Выход", "Закрыть игру", MenuAction::Quit),
    ]
}

pub fn back_item() -> MenuItem {
    MenuItem::new("Назад", "Вернуться к предыдущему экрану", MenuAction::Back)
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScreenEntry {
    Action(MenuItem),
    Setting(SettingsRow),
}

pub fn screen_entries(screen: MenuScreen) -> Vec<ScreenEntry> {
    match screen {
        MenuScreen::Settings => {
            let mut entries: Vec<_> = settings_rows()
                .into_iter()
                .map(ScreenEntry::Setting)
                .collect();
            entries.push(ScreenEntry::Action(back_item()));
            entries
        }
        _ => menu_items(screen)
            .into_iter()
            .map(ScreenEntry::Action)
            .collect(),
    }
}

pub fn entry_label(entry: &ScreenEntry) -> String {
    match entry {
        ScreenEntry::Action(item) => item.label.clone(),
        ScreenEntry::Setting(row) => settings_row_label(*row).to_string(),
    }
}

pub fn entry_value(entry: &ScreenEntry, settings: &GameSettings) -> String {
    match entry {
        ScreenEntry::Action(_) => String::new(),
        ScreenEntry::Setting(row) => settings_row_value(*row, settings),
    }
}

pub fn entry_hint(entry: &ScreenEntry, settings: &GameSettings) -> String {
    match entry {
        ScreenEntry::Action(item) => item.hint.clone(),
        ScreenEntry::Setting(row) => settings_row_hint(*row, settings),
    }
}

pub fn menu_items(screen: MenuScreen) -> Vec<MenuItem> {
    match screen {
        MenuScreen::Main => main_menu_items(),
        MenuScreen::Paused => pause_menu_items(),
        MenuScreen::Settings | MenuScreen::Controls | MenuScreen::Credits => vec![back_item()],
    }
}

pub fn menu_title(screen: MenuScreen) -> &'static str {
    match screen {
        MenuScreen::Main => GAME_TITLE,
        MenuScreen::Paused => "ПАУЗА",
        MenuScreen::Settings => "НАСТРОЙКИ",
        MenuScreen::Controls => "УПРАВЛЕНИЕ",
        MenuScreen::Credits => "ТИТРЫ",
    }
}

pub fn menu_subtitle(screen: MenuScreen) -> &'static str {
    match screen {
        MenuScreen::Main => GAME_SUBTITLE,
        MenuScreen::Paused => "Город ждёт — выбери действие",
        MenuScreen::Settings => "Настройки применяются сразу",
        MenuScreen::Controls => CONTROLS_BODY,
        MenuScreen::Credits => CREDITS_BODY,
    }
}

pub fn activate_action(action: MenuAction) -> MenuCommand {
    match action {
        MenuAction::NewGame => MenuCommand::NewGame,
        MenuAction::Continue => MenuCommand::Resume,
        MenuAction::LoadGame => MenuCommand::Load,
        MenuAction::SaveGame => MenuCommand::Save,
        MenuAction::OpenSettings => MenuCommand::Screen(MenuScreen::Settings),
        MenuAction::OpenControls => MenuCommand::Screen(MenuScreen::Controls),
        MenuAction::OpenCredits => MenuCommand::Screen(MenuScreen::Credits),
        MenuAction::Back => MenuCommand::Back,
        MenuAction::Quit => MenuCommand::Quit,
        MenuAction::ValuePrev | MenuAction::ValueNext => MenuCommand::None,
    }
}

pub fn back_target(screen: MenuScreen, in_game: bool) -> MenuScreen {
    match screen {
        MenuScreen::Settings | MenuScreen::Controls | MenuScreen::Credits => {
            if in_game {
                MenuScreen::Paused
            } else {
                MenuScreen::Main
            }
        }
        MenuScreen::Paused => MenuScreen::Main,
        MenuScreen::Main => MenuScreen::Main,
    }
}

pub fn move_selection(index: usize, len: usize, direction: i32) -> usize {
    if len == 0 {
        return 0;
    }
    let len = len as i32;
    let current = (index as i32).rem_euclid(len);
    (current + direction).rem_euclid(len) as usize
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Quality,
    Performance,
}

impl Quality {
    pub fn label(self) -> &'static str {
        match self {
            Quality::Quality => "Качество",
            Quality::Performance => "Производительность",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Quality::Quality => "Тени, атмосфера и полноценное освещение",
            Quality::Performance => "Облегчённое освещение для слабых видеокарт",
        }
    }

    pub fn shadows_enabled(self) -> bool {
        matches!(self, Quality::Quality)
    }

    pub fn atmosphere_enabled(self) -> bool {
        matches!(self, Quality::Quality)
    }

    pub fn toggled(self) -> Self {
        match self {
            Quality::Quality => Quality::Performance,
            Quality::Performance => Quality::Quality,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeOfDay {
    Dawn,
    Day,
    Evening,
    Night,
}

impl TimeOfDay {
    pub const ALL: [TimeOfDay; 4] = [
        TimeOfDay::Dawn,
        TimeOfDay::Day,
        TimeOfDay::Evening,
        TimeOfDay::Night,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TimeOfDay::Dawn => "Рассвет",
            TimeOfDay::Day => "День",
            TimeOfDay::Evening => "Закат",
            TimeOfDay::Night => "Ночь",
        }
    }

    pub fn world_time(self) -> f32 {
        match self {
            TimeOfDay::Dawn => 0.27,
            TimeOfDay::Day => 0.5,
            TimeOfDay::Evening => 0.73,
            TimeOfDay::Night => 0.98,
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        let index = Self::ALL
            .iter()
            .position(|value| *value == self)
            .unwrap_or(0);
        let next = move_selection(index, Self::ALL.len(), direction);
        Self::ALL[next]
    }
}

pub const SENSITIVITY_LEVELS: [f32; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GameSettings {
    pub quality: Quality,
    pub bloom: bool,
    pub sensitivity: f32,
    pub time_of_day: TimeOfDay,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            quality: Quality::Quality,
            bloom: true,
            sensitivity: 1.0,
            time_of_day: TimeOfDay::Day,
        }
    }
}

impl GameSettings {
    pub fn sensitivity_label(self) -> String {
        let level = SENSITIVITY_LEVELS
            .iter()
            .position(|value| (*value - self.sensitivity).abs() < 1.0e-4)
            .map(|index| index + 1)
            .unwrap_or(3);
        format!("{:.2}× (уровень {level}/5)", self.sensitivity)
    }

    pub fn sensitivity_step(self, direction: i32) -> Self {
        let index = SENSITIVITY_LEVELS
            .iter()
            .position(|value| (*value - self.sensitivity).abs() < 1.0e-4)
            .unwrap_or(2);
        let next = move_selection(index, SENSITIVITY_LEVELS.len(), direction);
        Self {
            sensitivity: SENSITIVITY_LEVELS[next],
            ..self
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsRow {
    Quality,
    Bloom,
    Sensitivity,
    TimeOfDay,
}

pub fn settings_rows() -> [SettingsRow; 4] {
    [
        SettingsRow::Quality,
        SettingsRow::Bloom,
        SettingsRow::Sensitivity,
        SettingsRow::TimeOfDay,
    ]
}

pub fn settings_row_label(row: SettingsRow) -> &'static str {
    match row {
        SettingsRow::Quality => "Качество графики",
        SettingsRow::Bloom => "Свечение (bloom)",
        SettingsRow::Sensitivity => "Чувствительность мыши",
        SettingsRow::TimeOfDay => "Время суток",
    }
}

pub fn settings_row_value(row: SettingsRow, settings: &GameSettings) -> String {
    match row {
        SettingsRow::Quality => settings.quality.label().to_string(),
        SettingsRow::Bloom => {
            if settings.bloom {
                "Вкл".to_string()
            } else {
                "Выкл".to_string()
            }
        }
        SettingsRow::Sensitivity => settings.sensitivity_label(),
        SettingsRow::TimeOfDay => settings.time_of_day.label().to_string(),
    }
}

pub fn settings_row_hint(row: SettingsRow, settings: &GameSettings) -> String {
    match row {
        SettingsRow::Quality => settings.quality.description().to_string(),
        SettingsRow::Bloom => "Неоновое свечение фонарей и вывесок".to_string(),
        SettingsRow::Sensitivity => "Скорость поворота камеры мышью".to_string(),
        SettingsRow::TimeOfDay => format!(
            "Сразу переключить город на время: {}",
            settings.time_of_day.label().to_lowercase()
        ),
    }
}

pub fn adjust_settings(settings: &mut GameSettings, row: SettingsRow, direction: i32) {
    match row {
        SettingsRow::Quality => settings.quality = settings.quality.toggled(),
        SettingsRow::Bloom => settings.bloom = !settings.bloom,
        SettingsRow::Sensitivity => *settings = settings.sensitivity_step(direction),
        SettingsRow::TimeOfDay => {
            settings.time_of_day = settings.time_of_day.stepped(direction);
        }
    }
}

pub fn font(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families(FONT_STACK),
        font_size: FontSize::Px(size),
        ..Default::default()
    }
}

pub fn objective_title(mission: &str, stage: usize, total: usize) -> String {
    format!("Маршрут «{mission}» • точка {}/{}", stage + 1, total)
}

pub fn objective_distance(meters: f32) -> String {
    format!("{:.0} м до цели", meters.max(0.0))
}

pub fn credits_value(credits: u32) -> String {
    format!("{credits} кредитов")
}

pub fn mission_progress_fill(credits: u32) -> f32 {
    let progress = credits % MISSION_CYCLE_CREDITS;
    progress as f32 / MISSION_CYCLE_CREDITS as f32
}

pub fn mission_progress_text(credits: u32) -> String {
    let remaining = MISSION_CYCLE_CREDITS - credits % MISSION_CYCLE_CREDITS;
    format!("до нового маршрута: {remaining} кр.")
}

pub fn health_fill(health: f32) -> f32 {
    if health.is_finite() {
        (health / 100.0).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn health_color(health: f32) -> Color {
    let fill = health_fill(health);
    if fill > 0.55 {
        Color::srgb(0.24, 0.82, 0.45)
    } else if fill > 0.25 {
        Color::srgb(0.92, 0.72, 0.22)
    } else {
        Color::srgb(0.92, 0.24, 0.24)
    }
}

pub fn health_caption(health: f32) -> String {
    let value = (health_fill(health) * 100.0).round() as i32;
    let status = if health_fill(health) <= 0.0 {
        " • нужен новый заезд"
    } else if health_fill(health) <= 0.25 {
        " • тяжело ранен"
    } else {
        ""
    };
    format!("Здоровье {value}%{status}")
}

pub fn speed_fill(speed: f32) -> f32 {
    if speed.is_finite() {
        (speed.abs() / 24.0).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn speed_text(speed: f32) -> String {
    if !speed.is_finite() {
        return "0 км/ч".to_string();
    }
    format!("{:.0} км/ч", (speed.abs() * 3.6).round())
}

pub fn speed_hint(driving: bool, speed: f32) -> &'static str {
    if !driving {
        "E — сесть в машину"
    } else if speed.abs() < 2.0 {
        "E — выйти из машины"
    } else {
        "Сбавь скорость, чтобы выйти"
    }
}

pub fn wanted_stars(level: u8) -> String {
    let level = (level as usize).min(WANTED_LEVELS);
    let filled = "★".repeat(level);
    let empty = "☆".repeat(WANTED_LEVELS - level);
    format!("{filled}{empty}")
}

pub fn wanted_caption(level: u8) -> &'static str {
    match level {
        0 => "патрули не разыскивают игрока",
        1 => "автомобильный патруль начал погоню",
        2 => "к погоне подключился пеший офицер",
        3 => "офицер ускорился, патрули меняют тактику",
        4 => "два офицера и усиленный автомобильный ответ",
        5 => "офицеры ведут частую стрельбу по прямой видимости",
        _ => "максимальная скорость и огневая мощь полиции",
    }
}

pub fn time_period_label(world_time: f32) -> &'static str {
    let phase = world_time.rem_euclid(1.0);
    if (0.22..0.32).contains(&phase) {
        "РАССВЕТ"
    } else if (0.32..0.68).contains(&phase) {
        "ДЕНЬ"
    } else if (0.68..0.78).contains(&phase) {
        "ЗАКАТ"
    } else {
        "НОЧЬ"
    }
}

pub fn driver_mode_label(driving: bool) -> &'static str {
    if driving {
        "ЗА РУЛЁМ"
    } else {
        "ПЕШКОМ"
    }
}

pub const MINIMAP_SIZE: f32 = 176.0;
const MINIMAP_X_MIN: f32 = -185.0;
const MINIMAP_X_MAX: f32 = 185.0;
const MINIMAP_Z_MIN: f32 = -185.0;
const MINIMAP_Z_MAX: f32 = 295.0;
const MINIMAP_ROAD_WIDTH: f32 = 11.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MiniKind {
    Ground,
    Road,
    Park,
    Sand,
    Water,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MiniRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: MiniKind,
}

fn minimap_scale_x() -> f32 {
    MINIMAP_SIZE / (MINIMAP_X_MAX - MINIMAP_X_MIN)
}

fn minimap_scale_z() -> f32 {
    MINIMAP_SIZE / (MINIMAP_Z_MAX - MINIMAP_Z_MIN)
}

pub fn minimap_point(world: Vec2, size: f32) -> Vec2 {
    let scale_x = size / (MINIMAP_X_MAX - MINIMAP_X_MIN);
    let scale_z = size / (MINIMAP_Z_MAX - MINIMAP_Z_MIN);
    Vec2::new(
        (world.x - MINIMAP_X_MIN) * scale_x,
        (MINIMAP_Z_MAX - world.y) * scale_z,
    )
}

fn mini_rect(x0: f32, z0: f32, x1: f32, z1: f32, kind: MiniKind) -> MiniRect {
    let top_left = minimap_point(Vec2::new(x0, z1), MINIMAP_SIZE);
    let bottom_right = minimap_point(Vec2::new(x1, z0), MINIMAP_SIZE);
    MiniRect {
        x: top_left.x,
        y: top_left.y,
        w: (bottom_right.x - top_left.x).max(1.0),
        h: (bottom_right.y - top_left.y).max(1.0),
        kind,
    }
}

pub fn minimap_rects() -> Vec<MiniRect> {
    let mut rects = Vec::with_capacity(20);
    rects.push(mini_rect(
        MINIMAP_X_MIN,
        MINIMAP_Z_MIN,
        MINIMAP_X_MAX,
        MINIMAP_Z_MAX,
        MiniKind::Ground,
    ));
    for road in -3_i32..=3 {
        let center = road as f32 * 48.0;
        let half = MINIMAP_ROAD_WIDTH * 0.5;
        rects.push(mini_rect(
            center - half,
            -165.0,
            center + half,
            165.0,
            MiniKind::Road,
        ));
        rects.push(mini_rect(
            -165.0,
            center - half,
            165.0,
            center + half,
            MiniKind::Road,
        ));
    }
    rects.push(mini_rect(10.0, 10.0, 38.0, 38.0, MiniKind::Park));
    rects.push(mini_rect(
        MINIMAP_X_MIN,
        crate::NORTH_BEACH_START,
        MINIMAP_X_MAX,
        crate::NORTH_WATER_START,
        MiniKind::Sand,
    ));
    rects.push(mini_rect(
        MINIMAP_X_MIN,
        crate::NORTH_WATER_START,
        MINIMAP_X_MAX,
        MINIMAP_Z_MAX,
        MiniKind::Water,
    ));
    rects
}

pub fn minimap_rect_color(kind: MiniKind) -> Color {
    match kind {
        MiniKind::Ground => Color::srgba(0.05, 0.10, 0.16, 0.92),
        MiniKind::Road => Color::srgba(0.32, 0.42, 0.52, 0.95),
        MiniKind::Park => Color::srgba(0.16, 0.42, 0.26, 0.95),
        MiniKind::Sand => Color::srgba(0.72, 0.58, 0.34, 0.95),
        MiniKind::Water => Color::srgba(0.06, 0.24, 0.42, 0.95),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_menu_offers_the_full_set_of_entries() {
        let menu = main_menu_items();
        let labels: Vec<_> = menu.iter().map(|item| item.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Новая игра",
                "Загрузить игру",
                "Настройки",
                "Управление",
                "Титры",
                "Выход",
            ]
        );
        assert!(menu.iter().all(|item| !item.hint.is_empty()));
    }

    #[test]
    fn pause_menu_can_resume_save_load_and_return_to_main_menu() {
        let menu = pause_menu_items();
        let actions: Vec<_> = menu.iter().map(|item| item.action).collect();
        assert_eq!(actions.first(), Some(&MenuAction::Continue));
        assert!(actions.contains(&MenuAction::SaveGame));
        assert!(actions.contains(&MenuAction::LoadGame));
        assert!(actions.contains(&MenuAction::OpenSettings));
        assert!(menu.iter().any(|item| item.action == MenuAction::Back));
    }

    #[test]
    fn secondary_screens_only_offer_a_back_button() {
        for screen in [
            MenuScreen::Settings,
            MenuScreen::Controls,
            MenuScreen::Credits,
        ] {
            let items = menu_items(screen);
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].action, MenuAction::Back);
        }
    }

    #[test]
    fn activating_items_maps_to_commands() {
        assert_eq!(activate_action(MenuAction::NewGame), MenuCommand::NewGame);
        assert_eq!(activate_action(MenuAction::Continue), MenuCommand::Resume);
        assert_eq!(activate_action(MenuAction::LoadGame), MenuCommand::Load);
        assert_eq!(activate_action(MenuAction::SaveGame), MenuCommand::Save);
        assert_eq!(activate_action(MenuAction::Quit), MenuCommand::Quit);
        assert_eq!(
            activate_action(MenuAction::OpenSettings),
            MenuCommand::Screen(MenuScreen::Settings)
        );
        assert_eq!(activate_action(MenuAction::Back), MenuCommand::Back);
        assert_eq!(activate_action(MenuAction::ValuePrev), MenuCommand::None);
    }

    #[test]
    fn back_returns_to_pause_in_game_and_to_main_menu_at_startup() {
        assert_eq!(back_target(MenuScreen::Settings, true), MenuScreen::Paused);
        assert_eq!(back_target(MenuScreen::Settings, false), MenuScreen::Main);
        assert_eq!(back_target(MenuScreen::Credits, false), MenuScreen::Main);
    }

    #[test]
    fn selection_wraps_in_both_directions() {
        assert_eq!(move_selection(0, 3, -1), 2);
        assert_eq!(move_selection(2, 3, 1), 0);
        assert_eq!(move_selection(0, 3, 1), 1);
        assert_eq!(move_selection(0, 0, 1), 0);
        assert_eq!(move_selection(9, 3, 1), 1);
    }

    #[test]
    fn settings_rows_expose_labels_values_and_hints() {
        let settings = GameSettings::default();
        for row in settings_rows() {
            assert!(!settings_row_label(row).is_empty());
            assert!(!settings_row_value(row, &settings).is_empty());
            assert!(!settings_row_hint(row, &settings).is_empty());
        }
        assert_eq!(
            settings_row_value(SettingsRow::Quality, &settings),
            "Качество"
        );
        assert_eq!(settings_row_value(SettingsRow::Bloom, &settings), "Вкл");
    }

    #[test]
    fn quality_profile_toggles_and_reports_what_it_controls() {
        let quality = Quality::Quality;
        assert!(quality.shadows_enabled());
        assert!(quality.atmosphere_enabled());
        let performance = quality.toggled();
        assert_eq!(performance, Quality::Performance);
        assert!(!performance.shadows_enabled());
        assert!(!performance.atmosphere_enabled());
        assert_eq!(performance.toggled(), Quality::Quality);
    }

    #[test]
    fn sensitivity_steps_through_the_fixed_levels() {
        let mut settings = GameSettings::default();
        assert_eq!(settings.sensitivity, 1.0);
        adjust_settings(&mut settings, SettingsRow::Sensitivity, 1);
        assert_eq!(settings.sensitivity, 1.5);
        adjust_settings(&mut settings, SettingsRow::Sensitivity, -1);
        adjust_settings(&mut settings, SettingsRow::Sensitivity, -1);
        assert_eq!(settings.sensitivity, 0.75);
        assert!(settings.sensitivity_label().contains("уровень 2/5"));
    }

    #[test]
    fn time_of_day_cycles_through_four_named_moments() {
        let mut settings = GameSettings::default();
        adjust_settings(&mut settings, SettingsRow::TimeOfDay, -1);
        assert_eq!(settings.time_of_day, TimeOfDay::Dawn);
        adjust_settings(&mut settings, SettingsRow::TimeOfDay, -1);
        assert_eq!(settings.time_of_day, TimeOfDay::Night);
        adjust_settings(&mut settings, SettingsRow::TimeOfDay, 1);
        assert_eq!(settings.time_of_day, TimeOfDay::Dawn);
        assert!((settings.time_of_day.world_time() - 0.27).abs() < 1.0e-5);
    }

    #[test]
    fn adjusting_toggles_binary_rows() {
        let mut settings = GameSettings::default();
        adjust_settings(&mut settings, SettingsRow::Bloom, 1);
        assert!(!settings.bloom);
        adjust_settings(&mut settings, SettingsRow::Quality, 1);
        assert_eq!(settings.quality, Quality::Performance);
    }

    #[test]
    fn health_fill_color_and_caption_track_damage_states() {
        assert_eq!(health_fill(100.0), 1.0);
        assert_eq!(health_fill(-5.0), 0.0);
        assert_eq!(health_fill(f32::NAN), 0.0);
        assert_eq!(health_color(90.0), Color::srgb(0.24, 0.82, 0.45));
        assert_eq!(health_color(40.0), Color::srgb(0.92, 0.72, 0.22));
        assert_eq!(health_color(10.0), Color::srgb(0.92, 0.24, 0.24));
        assert_eq!(health_caption(64.4), "Здоровье 64%");
        assert!(health_caption(20.0).contains("тяжело ранен"));
        assert!(health_caption(0.0).contains("нужен новый заезд"));
    }

    #[test]
    fn mission_progress_cycles_every_three_hundred_credits() {
        assert_eq!(mission_progress_fill(0), 0.0);
        assert!((mission_progress_fill(150) - 0.5).abs() < 1.0e-5);
        assert_eq!(mission_progress_fill(300), 0.0);
        assert_eq!(mission_progress_text(100), "до нового маршрута: 200 кр.");
    }

    #[test]
    fn speed_readout_converts_to_kilometers_per_hour() {
        assert_eq!(speed_text(24.0), "86 км/ч");
        assert_eq!(speed_text(-10.0), "36 км/ч");
        assert_eq!(speed_text(0.0), "0 км/ч");
        assert!((speed_fill(12.0) - 0.5).abs() < 1.0e-5);
        assert_eq!(speed_fill(90.0), 1.0);
    }

    #[test]
    fn wanted_meter_shows_six_stars_and_level_responses() {
        assert_eq!(wanted_stars(0), "☆☆☆☆☆☆");
        assert_eq!(wanted_stars(3), "★★★☆☆☆");
        assert_eq!(wanted_stars(9), "★★★★★★");
        assert_eq!(wanted_caption(0), "патрули не разыскивают игрока");
        assert_eq!(wanted_caption(6).len() > 10, true);
    }

    #[test]
    fn time_period_labels_follow_the_day_cycle() {
        assert_eq!(time_period_label(0.5), "ДЕНЬ");
        assert_eq!(time_period_label(0.27), "РАССВЕТ");
        assert_eq!(time_period_label(0.73), "ЗАКАТ");
        assert_eq!(time_period_label(0.02), "НОЧЬ");
        assert_eq!(time_period_label(1.02), "НОЧЬ");
    }

    #[test]
    fn minimap_centers_the_city_and_scales_points_monotonically() {
        let center = minimap_point(Vec2::new(0.0, 0.0), MINIMAP_SIZE);
        assert!(center.x > MINIMAP_SIZE * 0.4 && center.x < MINIMAP_SIZE * 0.6);
        let north = minimap_point(Vec2::new(0.0, 100.0), MINIMAP_SIZE);
        let south = minimap_point(Vec2::new(0.0, -100.0), MINIMAP_SIZE);
        assert!(north.y < center.y && center.y < south.y);
        let west = minimap_point(Vec2::new(-100.0, 0.0), MINIMAP_SIZE);
        let east = minimap_point(Vec2::new(100.0, 0.0), MINIMAP_SIZE);
        assert!(west.x < center.x && center.x < east.x);
        for point in [center, north, south, west, east] {
            assert!(point.x >= 0.0 && point.x <= MINIMAP_SIZE);
            assert!(point.y >= 0.0 && point.y <= MINIMAP_SIZE);
        }
    }

    #[test]
    fn minimap_draws_roads_park_beach_and_water() {
        let rects = minimap_rects();
        assert_eq!(
            rects
                .iter()
                .filter(|rect| rect.kind == MiniKind::Road)
                .count(),
            14
        );
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Park));
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Sand));
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Water));
        assert_eq!(rects[0].kind, MiniKind::Ground);
        let scale_x = minimap_scale_x();
        let scale_z = minimap_scale_z();
        let road = rects
            .iter()
            .find(|rect| rect.kind == MiniKind::Road)
            .unwrap();
        assert!((road.w - MINIMAP_ROAD_WIDTH * scale_x).abs() < 1.0e-3);
        assert!((road.h - 330.0 * scale_z).abs() < 1.0e-3);
    }

    #[test]
    fn settings_entries_expose_labels_values_and_hints() {
        let settings = GameSettings::default();
        let entries = screen_entries(MenuScreen::Settings);
        assert_eq!(entries.len(), 5);
        let first = &entries[0];
        assert_eq!(entry_label(first), settings_row_label(SettingsRow::Quality));
        assert_eq!(entry_value(first, &settings), "Качество");
        assert!(!entry_hint(first, &settings).is_empty());
        assert_eq!(entries.last().unwrap(), &ScreenEntry::Action(back_item()));
    }

    #[test]
    fn menu_titles_and_bodies_are_localized() {
        assert_eq!(menu_title(MenuScreen::Main), GAME_TITLE);
        assert_eq!(menu_title(MenuScreen::Settings), "НАСТРОЙКИ");
        assert!(menu_subtitle(MenuScreen::Controls).contains("W A S D"));
        assert!(menu_subtitle(MenuScreen::Credits).contains("FoxVuk"));
    }
}
