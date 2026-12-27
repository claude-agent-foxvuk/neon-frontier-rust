use bevy::color::Color;
use bevy::math::Vec2;
use bevy::prelude::{Assets, Font, FontSize, FontSource, Handle, Resource, TextFont};
use std::sync::OnceLock;

use crate::i18n::{Language, Message, t};

pub const GAME_TITLE: &str = "NEON FRONTIER";

pub const WANTED_LEVELS: usize = 6;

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
    Language,
    Main,
    Paused,
    Settings,
    Controls,
    Credits,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuAction {
    PickLanguage,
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
    fn new(label: &'static str, hint: &'static str, action: MenuAction) -> Self {
        Self {
            label: label.to_string(),
            hint: hint.to_string(),
            action,
        }
    }
}

pub fn main_menu_items(lang: Language) -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            t(lang, Message::MenuNewGame),
            t(lang, Message::HintNewGame),
            MenuAction::NewGame,
        ),
        MenuItem::new(
            t(lang, Message::MenuLoadGame),
            t(lang, Message::HintLoadGame),
            MenuAction::LoadGame,
        ),
        MenuItem::new(
            t(lang, Message::MenuSettings),
            t(lang, Message::HintSettings),
            MenuAction::OpenSettings,
        ),
        MenuItem::new(
            t(lang, Message::MenuControls),
            t(lang, Message::HintControls),
            MenuAction::OpenControls,
        ),
        MenuItem::new(
            t(lang, Message::MenuCredits),
            t(lang, Message::HintCredits),
            MenuAction::OpenCredits,
        ),
        MenuItem::new(
            t(lang, Message::MenuQuit),
            t(lang, Message::HintQuit),
            MenuAction::Quit,
        ),
    ]
}

pub fn pause_menu_items(lang: Language) -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            t(lang, Message::MenuContinue),
            t(lang, Message::HintContinue),
            MenuAction::Continue,
        ),
        MenuItem::new(
            t(lang, Message::MenuSettings),
            t(lang, Message::HintSettings),
            MenuAction::OpenSettings,
        ),
        MenuItem::new(
            t(lang, Message::MenuControls),
            t(lang, Message::HintControls),
            MenuAction::OpenControls,
        ),
        MenuItem::new(
            t(lang, Message::MenuSaveGame),
            t(lang, Message::HintSaveGame),
            MenuAction::SaveGame,
        ),
        MenuItem::new(
            t(lang, Message::MenuLoadGame),
            t(lang, Message::HintLoadGame),
            MenuAction::LoadGame,
        ),
        MenuItem::new(
            t(lang, Message::MenuCredits),
            t(lang, Message::HintCredits),
            MenuAction::OpenCredits,
        ),
        MenuItem::new(
            t(lang, Message::MenuMainMenu),
            t(lang, Message::HintMainMenu),
            MenuAction::Back,
        ),
        MenuItem::new(
            t(lang, Message::MenuQuit),
            t(lang, Message::HintQuit),
            MenuAction::Quit,
        ),
    ]
}

pub fn back_item(lang: Language) -> MenuItem {
    MenuItem::new(
        t(lang, Message::MenuBack),
        t(lang, Message::HintBack),
        MenuAction::Back,
    )
}

pub fn language_menu_items(lang: Language) -> Vec<MenuItem> {
    Language::ALL
        .into_iter()
        .map(|language| MenuItem {
            label: language.native_name().to_string(),
            hint: t(lang, Message::SubtitleLanguage).to_string(),
            action: MenuAction::PickLanguage,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScreenEntry {
    Action(MenuItem),
    Setting(SettingsRow),
}

pub fn screen_entries(screen: MenuScreen, lang: Language) -> Vec<ScreenEntry> {
    match screen {
        MenuScreen::Settings => {
            let mut entries: Vec<_> = settings_rows()
                .into_iter()
                .map(ScreenEntry::Setting)
                .collect();
            entries.push(ScreenEntry::Action(back_item(lang)));
            entries
        }
        MenuScreen::Language => language_menu_items(lang)
            .into_iter()
            .map(ScreenEntry::Action)
            .collect(),
        _ => menu_items(screen, lang)
            .into_iter()
            .map(ScreenEntry::Action)
            .collect(),
    }
}

pub fn menu_items(screen: MenuScreen, lang: Language) -> Vec<MenuItem> {
    match screen {
        MenuScreen::Main => main_menu_items(lang),
        MenuScreen::Paused => pause_menu_items(lang),
        MenuScreen::Language
        | MenuScreen::Settings
        | MenuScreen::Controls
        | MenuScreen::Credits => {
            vec![back_item(lang)]
        }
    }
}

/// Текущее значение пункта настроек в человекочитаемом виде.
#[cfg(test)]
pub fn entry_value(entry: &ScreenEntry, settings: &GameSettings, lang: Language) -> String {
    match entry {
        ScreenEntry::Action(item) => item.label.clone(),
        ScreenEntry::Setting(row) => match row {
            SettingsRow::Quality => settings.quality.label(lang).to_string(),
            SettingsRow::Bloom => t(
                lang,
                if settings.bloom {
                    Message::ValueOn
                } else {
                    Message::ValueOff
                },
            )
            .to_string(),
            SettingsRow::ShiftLock => t(
                lang,
                if settings.shift_lock {
                    Message::ValueOn
                } else {
                    Message::ValueOff
                },
            )
            .to_string(),
            SettingsRow::Sound => t(
                lang,
                if settings.sound {
                    Message::ValueOn
                } else {
                    Message::ValueOff
                },
            )
            .to_string(),
            SettingsRow::Sensitivity => format!("{:.2}", settings.sensitivity),
            SettingsRow::TimeOfDay => format!("{:?}", settings.time_of_day),
            SettingsRow::Language => settings.language.native_name().to_string(),
            SettingsRow::InvertMouseY => on_off(settings.invert_mouse_y, lang).to_string(),
        },
    }
}

pub fn entry_label(entry: &ScreenEntry, lang: Language) -> String {
    match entry {
        ScreenEntry::Action(item) => item.label.clone(),
        ScreenEntry::Setting(row) => settings_row_label(*row, lang).to_string(),
    }
}

pub fn entry_hint(entry: &ScreenEntry, settings: &GameSettings, lang: Language) -> String {
    match entry {
        ScreenEntry::Action(item) => item.hint.clone(),
        ScreenEntry::Setting(row) => settings_row_hint(*row, settings, lang),
    }
}

pub fn menu_title(screen: MenuScreen, lang: Language) -> &'static str {
    match screen {
        MenuScreen::Language => t(lang, Message::TitleLanguage),
        MenuScreen::Main => GAME_TITLE,
        MenuScreen::Paused => t(lang, Message::TitlePause),
        MenuScreen::Settings => t(lang, Message::TitleSettings),
        MenuScreen::Controls => t(lang, Message::TitleControls),
        MenuScreen::Credits => t(lang, Message::TitleCredits),
    }
}

pub fn menu_subtitle(screen: MenuScreen, lang: Language) -> &'static str {
    match screen {
        MenuScreen::Language => t(lang, Message::SubtitleLanguage),
        MenuScreen::Main => t(lang, Message::SubtitleMain),
        MenuScreen::Paused => t(lang, Message::SubtitlePause),
        MenuScreen::Settings => t(lang, Message::SubtitleSettings),
        MenuScreen::Controls => t(lang, Message::ControlsBody),
        MenuScreen::Credits => t(lang, Message::CreditsBody),
    }
}

pub fn activate_action(action: MenuAction) -> MenuCommand {
    match action {
        MenuAction::PickLanguage | MenuAction::ValuePrev | MenuAction::ValueNext => {
            MenuCommand::None
        }
        MenuAction::NewGame => MenuCommand::NewGame,
        MenuAction::Continue => MenuCommand::Resume,
        MenuAction::LoadGame => MenuCommand::Load,
        MenuAction::SaveGame => MenuCommand::Save,
        MenuAction::OpenSettings => MenuCommand::Screen(MenuScreen::Settings),
        MenuAction::OpenControls => MenuCommand::Screen(MenuScreen::Controls),
        MenuAction::OpenCredits => MenuCommand::Screen(MenuScreen::Credits),
        MenuAction::Back => MenuCommand::Back,
        MenuAction::Quit => MenuCommand::Quit,
    }
}

/// Первый запуск без файла настроек открывает экран выбора языка.
/// Настройки читаются до создания игрового мира, поэтому язык не нужен
/// в отдельном файле.
pub fn initial_menu_screen(saved_settings: Option<GameSettings>) -> MenuScreen {
    if saved_settings.is_some() {
        MenuScreen::Main
    } else {
        MenuScreen::Language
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
        MenuScreen::Language | MenuScreen::Main => MenuScreen::Main,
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
    pub fn code(self) -> &'static str {
        match self {
            Quality::Quality => "quality",
            Quality::Performance => "performance",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "quality" => Some(Quality::Quality),
            "performance" => Some(Quality::Performance),
            _ => None,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match self {
            Quality::Quality => t(lang, Message::ValueQuality),
            Quality::Performance => t(lang, Message::ValuePerformance),
        }
    }

    pub fn description(self, lang: Language) -> &'static str {
        match self {
            Quality::Quality => t(lang, Message::HintRowQuality),
            Quality::Performance => t(lang, Message::HintRowPerformance),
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
    pub fn code(self) -> &'static str {
        match self {
            TimeOfDay::Dawn => "dawn",
            TimeOfDay::Day => "day",
            TimeOfDay::Evening => "evening",
            TimeOfDay::Night => "night",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "dawn" => Some(TimeOfDay::Dawn),
            "day" => Some(TimeOfDay::Day),
            "evening" => Some(TimeOfDay::Evening),
            "night" => Some(TimeOfDay::Night),
            _ => None,
        }
    }

    pub const ALL: [TimeOfDay; 4] = [
        TimeOfDay::Dawn,
        TimeOfDay::Day,
        TimeOfDay::Evening,
        TimeOfDay::Night,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match self {
            TimeOfDay::Dawn => t(lang, Message::ValueDawn),
            TimeOfDay::Day => t(lang, Message::ValueDay),
            TimeOfDay::Evening => t(lang, Message::ValueEvening),
            TimeOfDay::Night => t(lang, Message::ValueNight),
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
    pub shift_lock: bool,
    pub sound: bool,
    /// Инверсия вертикали мыши: Вкл — привычное поведение камеры.
    pub invert_mouse_y: bool,
    pub language: Language,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            quality: Quality::Quality,
            bloom: true,
            sensitivity: 1.0,
            time_of_day: TimeOfDay::Day,
            shift_lock: false,
            sound: true,
            invert_mouse_y: true,
            language: Language::default(),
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
        format!("{:.2}× ({level}/5)", self.sensitivity)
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
    ShiftLock,
    Sound,
    Language,
    InvertMouseY,
}

pub fn settings_rows() -> [SettingsRow; 8] {
    [
        SettingsRow::Quality,
        SettingsRow::Bloom,
        SettingsRow::Sensitivity,
        SettingsRow::TimeOfDay,
        SettingsRow::ShiftLock,
        SettingsRow::Sound,
        SettingsRow::Language,
        SettingsRow::InvertMouseY,
    ]
}

pub fn settings_row_label(row: SettingsRow, lang: Language) -> &'static str {
    match row {
        SettingsRow::Quality => t(lang, Message::RowQuality),
        SettingsRow::Bloom => t(lang, Message::RowBloom),
        SettingsRow::Sensitivity => t(lang, Message::RowSensitivity),
        SettingsRow::TimeOfDay => t(lang, Message::RowTimeOfDay),
        SettingsRow::ShiftLock => t(lang, Message::RowShiftLock),
        SettingsRow::Sound => t(lang, Message::RowSound),
        SettingsRow::Language => t(lang, Message::RowLanguage),
        SettingsRow::InvertMouseY => t(lang, Message::RowInvertMouseY),
    }
}

fn on_off(value: bool, lang: Language) -> &'static str {
    if value {
        t(lang, Message::ValueOn)
    } else {
        t(lang, Message::ValueOff)
    }
}

pub fn settings_row_value(row: SettingsRow, settings: &GameSettings, lang: Language) -> String {
    match row {
        SettingsRow::Quality => settings.quality.label(lang).to_string(),
        SettingsRow::Bloom => on_off(settings.bloom, lang).to_string(),
        SettingsRow::Sensitivity => settings.sensitivity_label(),
        SettingsRow::TimeOfDay => settings.time_of_day.label(lang).to_string(),
        SettingsRow::ShiftLock => on_off(settings.shift_lock, lang).to_string(),
        SettingsRow::Sound => on_off(settings.sound, lang).to_string(),
        SettingsRow::Language => settings.language.native_name().to_string(),
        SettingsRow::InvertMouseY => on_off(settings.invert_mouse_y, lang).to_string(),
    }
}

pub fn settings_row_hint(row: SettingsRow, settings: &GameSettings, lang: Language) -> String {
    match row {
        SettingsRow::Quality => settings.quality.description(lang).to_string(),
        SettingsRow::Bloom => t(lang, Message::HintRowBloom).to_string(),
        SettingsRow::Sensitivity => t(lang, Message::HintRowSensitivity).to_string(),
        SettingsRow::TimeOfDay => t(lang, Message::HintRowTimeOfDay).to_string(),
        SettingsRow::ShiftLock => t(lang, Message::HintRowShiftLock).to_string(),
        SettingsRow::Sound => t(lang, Message::HintRowSound).to_string(),
        SettingsRow::Language => t(lang, Message::HintRowLanguage).to_string(),
        SettingsRow::InvertMouseY => t(lang, Message::HintRowInvertMouseY).to_string(),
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
        SettingsRow::ShiftLock => settings.shift_lock = !settings.shift_lock,
        SettingsRow::Sound => settings.sound = !settings.sound,
        SettingsRow::Language => settings.language = settings.language.toggled(),
        SettingsRow::InvertMouseY => settings.invert_mouse_y = !settings.invert_mouse_y,
    }
}

/// Разрешённые размеры шрифтов: строго 12–28 px, ровно шесть значений.
/// Каждый размер — отдельный шрифтовой атлас на GPU, поэтому набор обязан
/// быть минимальным: даже при масштабировании Windows 150% растеризация
/// глифов не превышает 42 px и атласы не раздуваются.
const FONT_STEPS: [f32; 6] = [12.0, 14.0, 16.0, 20.0, 24.0, 28.0];

fn snap_font_size(size: f32) -> f32 {
    FONT_STEPS
        .iter()
        .copied()
        .min_by(|a, b| {
            (a - size)
                .abs()
                .partial_cmp(&(b - size).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(14.0)
}

pub fn font(size: f32) -> TextFont {
    match UI_FONTS.get() {
        Some(ui_fonts) => ui_fonts.text_font(size),
        // До установки набора (самые ранние системы, тесты) — дефолтный шрифт bevy.
        None => TextFont {
            font: FontSource::default(),
            font_size: FontSize::Px(snap_font_size(size)),
            ..Default::default()
        },
    }
}

/// Два общих шрифта на всю игру: Noto Sans (латиница + кириллица) и
/// Noto Sans Arabic (персидский). `FontAtlasSet` плодит отдельную страницу
/// 512×512 на каждую пару (данные шрифта × размер), поэтому вся типографика
/// обязана жить на одном-двух `Handle<Font>`, а не на системных семействах,
/// дающих новые идентичности при каждом разрешении шрифта.
#[derive(Clone, Resource)]
pub struct UiFonts {
    pub primary: Handle<Font>,
    pub persian: Handle<Font>,
}

static UI_FONTS: OnceLock<UiFonts> = OnceLock::new();

impl UiFonts {
    /// Создаёт общий набор из встроенных шрифтов и делает его единственным
    /// источником текста для `ui::font`. Повторный вызов возвращает уже
    /// установленный набор — идентичности шрифтов стабильны для всех текстов.
    pub fn install(fonts: &mut Assets<Font>) -> Self {
        if let Some(existing) = UI_FONTS.get() {
            return existing.clone();
        }
        let ui_fonts = Self::new(fonts);
        let _ = UI_FONTS.set(ui_fonts.clone());
        ui_fonts
    }

    /// Шрифт для языка: единый набор с fallback (Latin + кириллица →
    /// персидский арабский). Язык не меняет набор — квадратов не бывает.
    pub fn font_for(&self, _lang: Language) -> FontSource {
        self.source()
    }

    pub fn new(fonts: &mut Assets<Font>) -> Self {
        let primary = fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/NotoSans-Regular.ttf").to_vec(),
        ));
        let persian = fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/NotoSansArabic-Regular.ttf").to_vec(),
        ));
        // Handle-резолвинг идёт через alias (по конвенции bevy_text) —
        // выставляем его сразу, чтобы шрифты находились с первого кадра.
        for handle in [&primary, &persian] {
            if let Some(mut font) = fonts.get_mut(handle) {
                font.alias = format!("asset_id:{:?}", handle.id());
            }
        }
        Self { primary, persian }
    }

    /// Строго два шрифта-ассета с fallback: персидские глифы берутся из
    /// второго шрифта, все остальные — из первого.
    pub fn source(&self) -> FontSource {
        FontSource::list([
            FontSource::Handle(self.primary.clone()),
            FontSource::Handle(self.persian.clone()),
        ])
    }

    pub fn text_font(&self, size: f32) -> TextFont {
        TextFont {
            font: self.font_for(crate::i18n::Language::default()),
            font_size: FontSize::Px(snap_font_size(size)),
            ..Default::default()
        }
    }
}

pub fn objective_distance(lang: Language, meters: f32) -> String {
    t(lang, Message::HudMetersToGoal).replace("{:.0}", &format!("{:.0}", meters.max(0.0)))
}

pub fn credits_value(lang: Language, credits: u32) -> String {
    match lang {
        Language::Russian => format!("{credits} кредитов"),
        Language::English => format!("{credits} credits"),
        Language::Persian => format!("{credits} اعتبار"),
    }
}

/// Цвет полоски здоровья: зелёный → жёлтый → красный.
#[cfg(test)]
pub fn health_color(health: f32) -> Color {
    if health > 55.0 {
        Color::srgb(0.24, 0.82, 0.45)
    } else if health > 25.0 {
        Color::srgb(0.92, 0.72, 0.22)
    } else {
        Color::srgb(0.92, 0.24, 0.24)
    }
}

pub fn health_fill(health: f32) -> f32 {
    if health.is_finite() {
        (health / 100.0).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
pub fn health_caption(lang: Language, health: f32) -> String {
    let value = (health_fill(health) * 100.0).round() as i32;
    let status = if health_fill(health) <= 0.0 {
        t(lang, Message::HudDead)
    } else if health_fill(health) <= 0.25 {
        t(lang, Message::HudWounded)
    } else {
        ""
    };
    format!("{} {value}%{status}", t(lang, Message::HudHealth))
}

/// Потолок скорости игрока, м/с (158 км/ч) — спортивная стартовая тачка.
pub const MAX_CAR_SPEED: f32 = 44.0;

/// Текущий регион игрока: парк, пляж, деревня или район мегаполиса.
pub fn region_label(lang: Language, position: Vec2) -> String {
    if position.y > crate::NORTH_BEACH_START {
        return t(lang, Message::RegionBeach).to_string();
    }
    if position.y < -crate::WORLD_EDGE {
        return t(lang, Message::RegionVillage).to_string();
    }
    for park in crate::district_layout::PARK_GRIDS {
        let center = Vec2::new(
            (park.0 as f32 + 0.5) * crate::district_layout::ROAD_SPACING,
            (park.1 as f32 + 0.5) * crate::district_layout::ROAD_SPACING,
        );
        if position.distance(center) < 32.0 {
            return t(lang, Message::RegionPark).to_string();
        }
    }
    let grid_x = (position.x / crate::district_layout::ROAD_SPACING - 0.5).round() as i32;
    let grid_z = (position.y / crate::district_layout::ROAD_SPACING - 0.5).round() as i32;
    match crate::district_layout::district_at(grid_x, grid_z) {
        crate::district_layout::District::Downtown => t(lang, Message::RegionDowntown).to_string(),
        crate::district_layout::District::Industrial => {
            t(lang, Message::RegionIndustrial).to_string()
        }
        crate::district_layout::District::Residential => {
            t(lang, Message::RegionResidential).to_string()
        }
        crate::district_layout::District::Waterfront => {
            t(lang, Message::RegionWaterfront).to_string()
        }
    }
}

/// Числовое здоровье для HUD: «100 HP» рядом с полоской.
pub fn health_value(health: f32) -> String {
    format!("{} HP", health.round().max(0.0) as i32)
}

pub fn speed_fill(speed: f32) -> f32 {
    if speed.is_finite() {
        (speed.abs() / MAX_CAR_SPEED).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn speed_text(lang: Language, speed: f32) -> String {
    if !speed.is_finite() {
        return t(lang, Message::HudSpeedUnit).replace("{:.0}", "0");
    }
    t(lang, Message::HudSpeedUnit).replace("{:.0}", &format!("{:.0}", (speed.abs() * 3.6).round()))
}

pub fn speed_hint(lang: Language, driving: bool, speed: f32) -> &'static str {
    if !driving {
        t(lang, Message::PromptEnterCar)
    } else if speed.abs() < 2.0 {
        t(lang, Message::PromptExitCar)
    } else {
        t(lang, Message::PromptSlowDown)
    }
}

/// Звёзды розыска рисуются UI-бейджами (без глифов ★/☆, которых нет во
/// встроенных шрифтах): true — залитая звезда, false — пустая.
pub fn wanted_star_flags(level: u8) -> [bool; WANTED_LEVELS] {
    let level = (level as usize).min(WANTED_LEVELS);
    std::array::from_fn(|index| index < level)
}

#[cfg(test)]
pub fn wanted_caption(lang: Language, level: u8) -> &'static str {
    match level {
        0 => t(lang, Message::Wanted0),
        1 => t(lang, Message::Wanted1),
        2 => t(lang, Message::Wanted2),
        3 => t(lang, Message::Wanted3),
        4 => t(lang, Message::Wanted4),
        5 => t(lang, Message::Wanted5),
        _ => t(lang, Message::Wanted6),
    }
}

pub fn time_period_label(lang: Language, world_time: f32) -> &'static str {
    let phase = world_time.rem_euclid(1.0);
    if (0.22..0.32).contains(&phase) {
        t(lang, Message::HudPeriodDawn)
    } else if (0.32..0.68).contains(&phase) {
        t(lang, Message::HudPeriodDay)
    } else if (0.68..0.78).contains(&phase) {
        t(lang, Message::HudPeriodEvening)
    } else {
        t(lang, Message::HudPeriodNight)
    }
}

pub fn driver_mode_label(lang: Language, driving: bool) -> &'static str {
    if driving {
        t(lang, Message::HudModeDriving)
    } else {
        t(lang, Message::HudModeOnFoot)
    }
}

pub fn prompt_walk_to_car(lang: Language) -> &'static str {
    t(lang, Message::PromptWalkToCar)
}

pub fn prompt_paused(lang: Language) -> &'static str {
    t(lang, Message::PromptPaused)
}

pub fn notice_saved(lang: Language, file: &str) -> String {
    t(lang, Message::NoticeSaved).replace("{}", file)
}

pub fn notice_load_failed(lang: Language, file: &str) -> String {
    t(lang, Message::NoticeLoadFailed).replace("{}", file)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Weapon {
    #[default]
    Fists,
    Pistol,
    Rifle,
}

pub const WEAPON_MAG_SIZE: u32 = 12;
pub const RIFLE_MAG_SIZE: u32 = 30;

impl Weapon {
    pub fn name(self, lang: Language) -> &'static str {
        match self {
            Weapon::Fists => t(lang, Message::WeaponFists),
            Weapon::Pistol => t(lang, Message::WeaponPistol),
            Weapon::Rifle => t(lang, Message::WeaponRifle),
        }
    }

    pub fn mag_size(self) -> u32 {
        match self {
            Weapon::Fists => 0,
            Weapon::Pistol => WEAPON_MAG_SIZE,
            Weapon::Rifle => RIFLE_MAG_SIZE,
        }
    }

    /// Скорострельность, сек/выстрел: автомат бьёт очередью.
    pub fn fire_cooldown(self) -> f32 {
        match self {
            Weapon::Fists => 0.35,
            Weapon::Pistol => 0.42,
            Weapon::Rifle => 0.12,
        }
    }

    pub fn reload_time(self) -> f32 {
        match self {
            Weapon::Fists => 0.0,
            Weapon::Pistol => 1.25,
            Weapon::Rifle => 1.8,
        }
    }

    #[cfg(test)]
    pub fn next(self) -> Self {
        match self {
            Weapon::Fists => Weapon::Pistol,
            Weapon::Pistol => Weapon::Rifle,
            Weapon::Rifle => Weapon::Fists,
        }
    }
}

/// Компактная строка оружия для HUD: название и боезапас, без подсказок.
pub fn weapon_tag(lang: Language, weapon: Weapon, mag: u32) -> String {
    match weapon {
        Weapon::Fists => weapon.name(lang).to_string(),
        weapon => format!("{} {}/{}", weapon.name(lang), mag, weapon.mag_size()),
    }
}

/// Стартовая самопроверка локализации: все ключи переведены на всех
/// языках, RTL-языки помечены. Возвращает число проверенных строк.
pub fn validate_localization() -> usize {
    let mut checked = 0;
    for language in Language::ALL {
        for message in Message::ALL {
            let text = t(language, message);
            if text.trim().is_empty() {
                bevy::log::error!("mem-diag: пустой перевод {language:?}/{message:?}");
            }
            if language.is_rtl() && text.is_empty() {
                bevy::log::error!("mem-diag: RTL-строка пуста");
            }
            checked += 1;
        }
    }
    checked
}

#[cfg(test)]
#[cfg(test)]
pub fn weapon_line(lang: Language, weapon: Weapon, mag: u32, reloading: bool) -> String {
    match weapon {
        Weapon::Fists => format!(
            "{} • {}",
            weapon.name(lang),
            t(lang, Message::WeaponFistsHint)
        ),
        Weapon::Pistol | Weapon::Rifle if reloading => format!(
            "{} • {}",
            weapon.name(lang),
            t(lang, Message::WeaponReloading)
        ),
        Weapon::Pistol => format!(
            "{} {mag}/{WEAPON_MAG_SIZE} • {}",
            weapon.name(lang),
            t(lang, Message::WeaponPistolHint)
        ),
        Weapon::Rifle => format!(
            "{} {mag}/{RIFLE_MAG_SIZE} • {}",
            weapon.name(lang),
            t(lang, Message::WeaponRifleHint)
        ),
    }
}

pub const MINIMAP_SIZE: f32 = 176.0;
const MINIMAP_X_MIN: f32 = -425.0;
const MINIMAP_X_MAX: f32 = 425.0;
const MINIMAP_Z_MIN: f32 = -690.0;
const MINIMAP_Z_MAX: f32 = crate::NORTH_WATER_FAR_EDGE + 31.0;
const MINIMAP_ROAD_WIDTH: f32 = 11.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MiniKind {
    Ground,
    Road,
    Park,
    Sand,
    Water,
    Downtown,
    Industrial,
    Service,
    Village,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MiniRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: MiniKind,
}

#[cfg(test)]
fn minimap_scale_x() -> f32 {
    MINIMAP_SIZE / (MINIMAP_X_MAX - MINIMAP_X_MIN)
}

#[cfg(test)]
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
    let mut rects = Vec::with_capacity(24);
    rects.push(mini_rect(
        MINIMAP_X_MIN,
        MINIMAP_Z_MIN,
        MINIMAP_X_MAX,
        MINIMAP_Z_MAX,
        MiniKind::Ground,
    ));
    // Районы под дорогами: даунтаун и промзона читаются с одного взгляда.
    rects.push(mini_rect(-96.0, -96.0, 96.0, 96.0, MiniKind::Downtown));
    rects.push(mini_rect(
        -384.0,
        -144.0,
        -96.0,
        216.0,
        MiniKind::Industrial,
    ));
    for road in -8_i32..=8 {
        let center = road as f32 * 48.0;
        let half = MINIMAP_ROAD_WIDTH * 0.5;
        rects.push(mini_rect(
            center - half,
            -384.0,
            center + half,
            384.0,
            MiniKind::Road,
        ));
        rects.push(mini_rect(
            -384.0,
            center - half,
            384.0,
            center + half,
            MiniKind::Road,
        ));
    }
    rects.push(mini_rect(10.0, 10.0, 38.0, 38.0, MiniKind::Park));
    rects.push(mini_rect(-278.0, 298.0, -250.0, 326.0, MiniKind::Park));
    // Точки сервиса: автосервис и оружейный тайник.
    rects.push(mini_rect(112.0, -80.0, 128.0, -64.0, MiniKind::Service));
    rects.push(mini_rect(-80.0, 112.0, -64.0, 128.0, MiniKind::Service));
    // Деревня / пригород южнее города.
    rects.push(mini_rect(-220.0, -640.0, 220.0, -460.0, MiniKind::Village));
    rects.push(mini_rect(78.0, -524.0, 92.0, -510.0, MiniKind::Service));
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
        MiniKind::Village => Color::srgb(0.62, 0.52, 0.32),
        MiniKind::Road => Color::srgba(0.32, 0.42, 0.52, 0.95),
        MiniKind::Park => Color::srgba(0.16, 0.42, 0.26, 0.95),
        MiniKind::Sand => Color::srgba(0.72, 0.58, 0.34, 0.95),
        MiniKind::Water => Color::srgba(0.06, 0.24, 0.42, 0.95),
        MiniKind::Downtown => Color::srgba(0.16, 0.10, 0.30, 0.85),
        MiniKind::Industrial => Color::srgba(0.22, 0.22, 0.24, 0.85),
        MiniKind::Service => Color::srgba(0.20, 0.75, 0.45, 0.95),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ru() -> Language {
        Language::Russian
    }

    #[test]
    fn main_menu_offers_the_full_set_of_entries() {
        let menu = main_menu_items(ru());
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
    fn persian_menu_is_fully_translated() {
        let menu = main_menu_items(Language::Persian);
        assert_eq!(menu[0].label, "بازی جدید");
        assert_eq!(menu[4].label, "عوامل ساخت");
        assert!(menu.iter().all(|item| !item.hint.is_empty()));
    }

    #[test]
    fn english_menu_is_fully_translated() {
        let menu = main_menu_items(Language::English);
        assert_eq!(menu[0].label, "New Game");
        assert_eq!(menu[4].label, "Credits");
        assert!(menu.iter().all(|item| !item.hint.is_empty()));
    }

    #[test]
    fn pause_menu_can_resume_save_load_and_return_to_main_menu() {
        let menu = pause_menu_items(ru());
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
            let items = menu_items(screen, ru());
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].action, MenuAction::Back);
        }
    }

    #[test]
    fn language_screen_lists_all_native_names() {
        let items = language_menu_items(ru());
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].label, "English");
        assert_eq!(items[1].label, "Русский (Russian)");
        assert_eq!(items[2].label, "فارسی (Persian)");
        assert!(
            items
                .iter()
                .all(|item| item.action == MenuAction::PickLanguage)
        );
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
        assert_eq!(activate_action(MenuAction::PickLanguage), MenuCommand::None);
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
            assert!(!settings_row_label(row, ru()).is_empty());
            assert!(!settings_row_value(row, &settings, ru()).is_empty());
            assert!(!settings_row_hint(row, &settings, ru()).is_empty());
        }
        assert_eq!(
            settings_row_value(SettingsRow::Quality, &settings, ru()),
            "Качество"
        );
        assert_eq!(
            settings_row_value(SettingsRow::Bloom, &settings, ru()),
            "Вкл"
        );
        assert_eq!(
            settings_row_value(SettingsRow::ShiftLock, &settings, ru()),
            "Выкл"
        );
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
    fn settings_enum_codes_round_trip() {
        for quality in [Quality::Quality, Quality::Performance] {
            assert_eq!(Quality::from_code(quality.code()), Some(quality));
        }
        for time_of_day in TimeOfDay::ALL {
            assert_eq!(TimeOfDay::from_code(time_of_day.code()), Some(time_of_day));
        }
        assert_eq!(Quality::from_code("unknown"), None);
        assert_eq!(TimeOfDay::from_code("unknown"), None);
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
        assert!(settings.sensitivity_label().contains("(2/5)"));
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
        adjust_settings(&mut settings, SettingsRow::ShiftLock, 1);
        assert!(settings.shift_lock);
        adjust_settings(&mut settings, SettingsRow::ShiftLock, 1);
        assert!(!settings.shift_lock);
        adjust_settings(&mut settings, SettingsRow::Language, 1);
        assert_eq!(settings.language, Language::Russian);
        adjust_settings(&mut settings, SettingsRow::Language, 1);
        assert_eq!(settings.language, Language::Persian);
        adjust_settings(&mut settings, SettingsRow::Language, 1);
        assert_eq!(settings.language, Language::English);
    }

    #[test]
    fn health_fill_color_and_caption_track_damage_states() {
        assert_eq!(health_fill(100.0), 1.0);
        assert_eq!(health_fill(-5.0), 0.0);
        assert_eq!(health_fill(f32::NAN), 0.0);
        assert_eq!(health_color(90.0), Color::srgb(0.24, 0.82, 0.45));
        assert_eq!(health_color(40.0), Color::srgb(0.92, 0.72, 0.22));
        assert_eq!(health_color(10.0), Color::srgb(0.92, 0.24, 0.24));
        assert_eq!(health_caption(ru(), 64.4), "Здоровье 64%");
        assert!(health_caption(ru(), 20.0).contains("тяжело ранен"));
        assert!(health_caption(ru(), 0.0).contains("нужен новый заезд"));
        assert!(health_caption(Language::Persian, 20.0).contains("زخمی"));
    }

    #[test]
    fn speed_readout_converts_to_kilometers_per_hour() {
        assert_eq!(speed_text(ru(), 24.0), "86 км/ч");
        assert_eq!(speed_text(ru(), -10.0), "36 км/ч");
        assert_eq!(speed_text(ru(), 0.0), "0 км/ч");
        assert!((speed_fill(22.0) - 0.5).abs() < 1.0e-5);
        assert_eq!(speed_fill(90.0), 1.0);
    }

    #[test]
    fn wanted_meter_shows_six_stars_and_level_responses() {
        assert_eq!(wanted_star_flags(0), [false; 6]);
        assert_eq!(
            wanted_star_flags(3),
            [true, true, true, false, false, false]
        );
        assert_eq!(wanted_star_flags(9), [true; 6]);
        assert_eq!(wanted_caption(ru(), 0), "патрули не разыскивают игрока");
        assert!(wanted_caption(Language::Persian, 6).len() > 10);
    }

    #[test]
    fn time_period_labels_follow_the_day_cycle() {
        assert_eq!(time_period_label(ru(), 0.5), "ДЕНЬ");
        assert_eq!(time_period_label(ru(), 0.27), "РАССВЕТ");
        assert_eq!(time_period_label(ru(), 0.73), "ЗАКАТ");
        assert_eq!(time_period_label(ru(), 0.02), "НОЧЬ");
        assert_eq!(time_period_label(ru(), 1.02), "НОЧЬ");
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
            34
        );
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Park));
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Sand));
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Downtown));
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Industrial));
        assert_eq!(
            rects
                .iter()
                .filter(|rect| rect.kind == MiniKind::Service)
                .count(),
            3
        );
        assert!(rects.iter().any(|rect| rect.kind == MiniKind::Water));
        assert_eq!(rects[0].kind, MiniKind::Ground);
        let scale_x = minimap_scale_x();
        let scale_z = minimap_scale_z();
        let road = rects
            .iter()
            .find(|rect| rect.kind == MiniKind::Road)
            .unwrap();
        assert!((road.w - MINIMAP_ROAD_WIDTH * scale_x).abs() < 1.0e-3);
        assert!((road.h - 768.0 * scale_z).abs() < 1.0e-3);
    }

    #[test]
    fn settings_entries_expose_labels_values_and_hints() {
        let settings = GameSettings::default();
        let entries = screen_entries(MenuScreen::Settings, ru());
        assert_eq!(entries.len(), settings_rows().len() + 1);
        let first = &entries[0];
        assert_eq!(
            entry_label(first, ru()),
            settings_row_label(SettingsRow::Quality, ru())
        );
        assert_eq!(entry_value(first, &settings, ru()), "Качество");
        assert!(!entry_hint(first, &settings, ru()).is_empty());
    }

    #[test]
    fn fonts_snap_to_a_bounded_set_of_sizes() {
        // Каждый размер = отдельный GPU-атлас глифов; их число обязано быть
        // ограниченным — иначе растёт видеопамять.
        for raw in [
            11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 22.0, 26.0, 34.0, 48.0,
        ] {
            let snapped = snap_font_size(raw);
            assert!(FONT_STEPS.contains(&snapped));
        }
        // Бюджет атласов: ровно шесть компактных размеров в диапазоне 12–28 px.
        assert_eq!(FONT_STEPS.len(), 6);
        assert!(FONT_STEPS.iter().all(|size| (12.0..=28.0).contains(size)));
        assert_eq!(snap_font_size(18.0), 16.0);
        assert_eq!(snap_font_size(34.0), 28.0);
    }

    #[test]
    fn all_ui_text_at_all_sizes_stays_within_the_texture_budget() {
        use bevy::ecs::entity::Entity;
        use bevy::ecs::system::RunSystemOnce;
        use bevy::image::Image;
        use bevy::text::{
            ComputedTextBlock, FontAtlasSet, FontCx, FontHinting, Justify, LayoutCx, LineBreak,
            RemSize, ScaleCx, TextBounds, TextElement, TextLayoutInfo, TextPipeline,
        };

        // Реальный прогон интерфейса через текстовый конвейер bevy: каждая
        // строка каждого языка в каждом разрешённом размере. Именно здесь
        // раньше плодились страницы атласов 512×512 (61 текстура = 51 МБ):
        // FontAtlasSet держит отдельную страницу на каждую пару
        // (данные шрифта × размер), а системный стек шрифтов давал новые
        // идентичности. Общий набор UiFonts из двух Handle<Font> жёстко
        // замыкает число ключей атласов.
        let mut fonts = Assets::<Font>::default();
        let ui_fonts = UiFonts::new(&mut fonts);
        // Аутентичная регистрация шрифтов: прогоняем настоящую систему bevy,
        // которая выставляет alias и регистрирует семейства в parley — ровно
        // то же происходит в игре. Без неё текст молча не растеризуется и
        // тест доказывал бы ноль страниц вместо бюджета.
        let mut world = bevy::ecs::world::World::new();
        world.insert_resource(fonts);
        world.init_resource::<FontCx>();
        world
            .run_system_once(bevy::text::load_font_assets_into_font_collection)
            .expect("fonts register in parley");
        let mut font_cx = world.remove_resource::<FontCx>().expect("font context");
        let fonts = world
            .remove_resource::<Assets<Font>>()
            .expect("font assets");
        let mut layout_cx = LayoutCx::default();
        let mut scale_cx = ScaleCx::default();
        let mut pipeline = TextPipeline::default();
        let mut atlas_set = FontAtlasSet::default();
        let mut images = Assets::<Image>::default();
        let mut total_glyphs = 0usize;

        for language in Language::ALL {
            for message in Message::ALL {
                let text = language.t(message);
                for size in FONT_STEPS {
                    let text_font = ui_fonts.text_font(size);
                    let mut computed = ComputedTextBlock::default();
                    pipeline
                        .update_buffer(
                            &fonts,
                            std::iter::once((
                                Entity::PLACEHOLDER,
                                0,
                                TextElement::Text {
                                    text,
                                    font: &text_font,
                                    color: Color::WHITE,
                                    line_height: Default::default(),
                                    letter_spacing: Default::default(),
                                },
                            )),
                            LineBreak::default(),
                            Justify::default(),
                            TextBounds::UNBOUNDED,
                            1.0,
                            &mut computed,
                            &mut font_cx,
                            &mut layout_cx,
                            Vec2::new(1280.0, 720.0),
                            RemSize::default(),
                        )
                        .expect("text lays out");
                    let mut layout_info = TextLayoutInfo::default();
                    pipeline
                        .update_text_layout_info(
                            &mut layout_info,
                            &mut atlas_set,
                            &mut images,
                            &mut computed,
                            &mut scale_cx,
                            TextBounds::UNBOUNDED,
                            Justify::default(),
                            FontHinting::default(),
                        )
                        .expect("glyph atlas builds");
                    if !text.is_empty() {
                        assert!(
                            !layout_info.glyphs.is_empty(),
                            "строка не растеризовалась: {text:?}"
                        );
                    }
                    total_glyphs += layout_info.glyphs.len();
                }
            }
        }

        // Два шрифта × шесть размеров — потолок страниц атласов; вместе с
        // шестью процедурными текстурами старт укладывается в 18 текстур.
        let atlas_pages = images.len();
        eprintln!("mem-diag: measured font atlas pages = {atlas_pages}, glyphs = {total_glyphs}");
        assert!(total_glyphs > 1000, "конвейер не растеризовал текст");
        assert!(
            atlas_pages <= 12,
            "шрифтовые атласы раздулись: {atlas_pages} страниц"
        );
        assert!(7 + atlas_pages <= 19, "стартовый бюджет текстур превышен");
        for (_, image) in images.iter() {
            assert!(image.width() <= 512 && image.height() <= 512);
        }
    }

    #[test]
    fn weapon_line_shows_fists_and_pistol_magazine_states() {
        let fists = weapon_line(ru(), Weapon::Fists, 12, false);
        assert!(fists.contains("Кулаки") && fists.contains("удар"));
        let pistol = weapon_line(ru(), Weapon::Pistol, 7, false);
        assert!(pistol.contains("Пистолет 7/12") && pistol.contains("перезарядка"));
        let reloading = weapon_line(ru(), Weapon::Pistol, 0, true);
        assert!(reloading.contains("перезарядка…"));
        let rifle = weapon_line(ru(), Weapon::Rifle, 30, false);
        assert!(rifle.contains("Автомат 30/30") && rifle.contains("очередь"));
        assert_eq!(Weapon::Fists.next(), Weapon::Pistol);
        assert_eq!(Weapon::Pistol.next(), Weapon::Rifle);
        assert_eq!(Weapon::Rifle.next(), Weapon::Fists);
    }

    #[test]
    fn first_launch_asks_for_language_and_later_launches_go_straight_to_menu() {
        assert_eq!(initial_menu_screen(None), MenuScreen::Language);
        assert_eq!(
            initial_menu_screen(Some(GameSettings {
                language: Language::Persian,
                ..GameSettings::default()
            })),
            MenuScreen::Main
        );
    }

    #[test]
    fn menu_titles_and_bodies_are_localized() {
        assert_eq!(menu_title(MenuScreen::Main, ru()), GAME_TITLE);
        assert_eq!(menu_title(MenuScreen::Settings, ru()), "НАСТРОЙКИ");
        assert!(menu_subtitle(MenuScreen::Controls, ru()).contains("W A S D"));
        assert!(menu_subtitle(MenuScreen::Credits, ru()).contains("FoxVuk"));
        assert_eq!(
            menu_title(MenuScreen::Settings, Language::Persian),
            "تنظیمات"
        );
    }

    /// Покрытие кодовых точек из cmap-таблиц TTF (форматы 4 и 12).
    fn ttf_chars(data: &[u8]) -> std::collections::HashSet<u32> {
        let u16_at = |o: usize| u16::from_be_bytes([data[o], data[o + 1]]) as usize;
        let u32_at = |o: usize| {
            u32::from_be_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]) as usize
        };
        let num_tables = u16_at(4);
        let mut cmap_offset = 0usize;
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            if &data[rec..rec + 4] == b"cmap" {
                cmap_offset = u32_at(rec + 8);
            }
        }
        let mut chars = std::collections::HashSet::new();
        let num_sub = u16_at(cmap_offset + 2);
        for i in 0..num_sub {
            let rec = cmap_offset + 4 + i * 8;
            let sub = cmap_offset + u32_at(rec + 4);
            match u16_at(sub) {
                4 => {
                    let seg_x2 = u16_at(sub + 6);
                    let seg = seg_x2 / 2;
                    let end = sub + 14;
                    let start = end + seg_x2 + 2;
                    let delta = start + seg_x2;
                    let range_off = delta + seg_x2;
                    for s in 0..seg {
                        let end_c = u16_at(end + s * 2) as u32;
                        let start_c = u16_at(start + s * 2) as u32;
                        let id_delta = (u16_at(delta + s * 2) as u16 as i16) as i32;
                        let id_ro = u16_at(range_off + s * 2);
                        for c in start_c..=end_c.min(0xFFFE) {
                            let glyph = if id_ro == 0 {
                                ((c as i32 + id_delta) & 0xFFFF) as u32
                            } else {
                                let idx = range_off + s * 2 + id_ro + ((c - start_c) as usize) * 2;
                                if idx + 1 >= data.len() {
                                    continue;
                                }
                                let g = u16_at(idx) as u32;
                                if g == 0 {
                                    continue;
                                }
                                ((g as i32 + id_delta) & 0xFFFF) as u32
                            };
                            if glyph != 0 {
                                chars.insert(c);
                            }
                        }
                    }
                }
                12 => {
                    let n_groups = u32_at(sub + 12);
                    for g in 0..n_groups {
                        let rec = sub + 16 + g * 12;
                        let start_c = u32_at(rec) as u64;
                        let end_c = (u32_at(rec + 4) as u64).min(0x10FFFF);
                        for c in start_c..=end_c {
                            chars.insert(c as u32);
                        }
                    }
                }
                _ => {}
            }
        }
        chars
    }

    #[test]
    fn every_ui_string_uses_only_glyphs_from_the_bundled_fonts() {
        // Ни одного пустого квадрата в интерфейсе: каждый символ каждой
        // строки на всех трёх языках обязан быть в одном из двух шрифтов.
        let primary = ttf_chars(include_bytes!("../assets/fonts/NotoSans-Regular.ttf"));
        let persian = ttf_chars(include_bytes!("../assets/fonts/NotoSansArabic-Regular.ttf"));
        assert!(primary.len() > 1000, "cmap основного шрифта не прочитан");
        assert!(persian.len() > 100, "cmap персидского шрифта не прочитан");
        let mut missing = Vec::new();
        let mut check = |source: &str, text: &str| {
            for ch in text.chars() {
                if ch == '\n' || ch == '\r' {
                    continue;
                }
                let c = ch as u32;
                if !(primary.contains(&c) || persian.contains(&c)) {
                    missing.push(format!("{source} '{ch}' U+{c:04X}"));
                }
            }
        };
        for language in Language::ALL {
            for message in Message::ALL {
                check(&format!("{language:?}/{message:?}"), language.t(message));
            }
            check(&format!("{language:?}/native"), language.native_name());
            check(
                &format!("{language:?}/credits"),
                &credits_value(language, 7),
            );
        }
        check("title", GAME_TITLE);
        assert!(
            missing.is_empty(),
            "нет глифов в шрифтах: {}",
            missing.join(", ")
        );
    }

    fn collect_font_ids(source: &FontSource, out: &mut Vec<bevy::asset::AssetId<Font>>) {
        match source {
            FontSource::Handle(handle) => out.push(handle.id()),
            FontSource::List(list) => {
                for source in list {
                    collect_font_ids(source, out);
                }
            }
            other => panic!("неожиданный источник шрифта в UI: {other:?}"),
        }
    }

    #[test]
    fn every_text_node_uses_the_shared_ui_fonts() {
        use bevy::ecs::system::RunSystemOnce;
        // Весь интерфейс строится после установки шрифтов — как в игре:
        // ни один Text/TextSpan не может получить дефолтный шрифт Bevy
        // без кириллицы и персидского (квадратики ▯▯▯ в HUD).
        let mut world = bevy::ecs::world::World::new();
        world.init_resource::<Assets<Font>>();
        world.init_resource::<crate::menu::InterfaceState>();
        world.insert_resource(crate::Game::default());
        world.insert_resource(crate::menu::UiIcons {
            star: bevy::asset::Handle::default(),
        });
        let ui_fonts = {
            let mut fonts = world.resource_mut::<Assets<Font>>();
            UiFonts::install(&mut fonts)
        };
        world
            .run_system_once(crate::menu::setup_interface)
            .expect("корни интерфейса спавнятся");
        world
            .run_system_once(crate::menu::build_interface)
            .expect("HUD строится");
        world
            .run_system_once(crate::weapon_wheel::setup_wheel)
            .expect("колесо оружия строится");
        let allowed = [ui_fonts.primary.id(), ui_fonts.persian.id()];
        let mut checked = 0usize;
        let mut query = world.query::<&TextFont>();
        for text_font in query.iter(&world) {
            let mut ids = Vec::new();
            collect_font_ids(&text_font.font, &mut ids);
            assert!(!ids.is_empty(), "текст без шрифта из UiFonts");
            for id in ids {
                assert!(
                    allowed.contains(&id),
                    "текст использует шрифт вне UiFonts: {id:?}"
                );
            }
            checked += 1;
        }
        assert!(checked > 20, "интерфейс не построился: {checked} текстов");
        let mut spans = world.query::<&bevy::text::TextSpan>();
        assert_eq!(
            spans.iter(&world).count(),
            0,
            "TextSpan обязан наследовать шрифт UiFonts"
        );
    }

    #[test]
    fn context_prompt_shows_only_relevant_actions_without_duplicate_keys() {
        use crate::i18n::Language;
        let lang = Language::English;
        let mut game = crate::Game::default();
        let garage = Vec2::new(
            crate::SERVICE_VILLAGE_GARAGE.x,
            crate::SERVICE_VILLAGE_GARAGE.y,
        );

        // Пауза важнее любого действия.
        game.paused = true;
        assert_eq!(
            crate::menu::context_prompt(&game, 0, lang, false),
            prompt_paused(lang).to_string()
        );
        game.paused = false;

        // Пешком рядом со своей машиной — сесть, без задвоения клавиши.
        game.player = game.car;
        let enter = crate::menu::context_prompt(&game, 0, lang, false);
        assert!(enter.contains("[E]"));
        assert!(!enter.contains("E —"), "клавиша не дублируется: {enter}");

        // Ремонт в гараже виден и на месте, а не только на скорости.
        game.driving = true;
        game.car = bevy::math::Vec3::new(garage.x, 0.65, garage.y);
        game.car_health = 50.0;
        game.speed = 0.0;
        let repair = crate::menu::context_prompt(&game, 0, lang, false);
        assert!(repair.contains("Repair and clear wanted"));
        assert!(!repair.contains("[E]"), "сервис срабатывает сам: {repair}");
        assert!(!repair.contains("get out"));

        // Целая машина без розыска — приглашение выйти, а не ремонт.
        game.car_health = 100.0;
        let exit = crate::menu::context_prompt(&game, 0, lang, false);
        assert!(exit.contains("Get out of the car"));

        // Тайник виден и пешком, и без клавиши.
        game.driving = false;
        game.player = bevy::math::Vec3::new(crate::SERVICE_STASH.x, 0.0, crate::SERVICE_STASH.y);
        let stash = crate::menu::context_prompt(&game, 0, lang, false);
        assert!(stash.contains("Buy ammo and medkit"));
        assert!(!stash.contains("[E]"));

        // Рядом чужая машина — подсказка угона.
        game.player = bevy::math::Vec3::new(200.0, 0.0, 200.0);
        let hijack = crate::menu::context_prompt(&game, 0, lang, true);
        assert!(hijack.contains("Hijack the car"));
        assert!(hijack.contains("[E]"));
    }

    #[test]
    fn changing_language_retranslates_the_open_menu_immediately() {
        use bevy::ecs::system::RunSystemOnce;
        // Смена языка в «Настройках» обязана сразу переводить видимое меню,
        // а не ждать перехода на другой экран.
        let mut world = bevy::ecs::world::World::new();
        world.init_resource::<Assets<Font>>();
        world.init_resource::<crate::menu::InterfaceState>();
        let mut game = crate::Game {
            menu_screen: crate::ui::MenuScreen::Settings,
            ..Default::default()
        };
        game.settings.language = crate::i18n::Language::English;
        world.insert_resource(game);
        world.insert_resource(crate::menu::UiIcons {
            star: bevy::asset::Handle::default(),
        });
        {
            let mut fonts = world.resource_mut::<Assets<Font>>();
            UiFonts::install(&mut fonts);
        }
        world
            .run_system_once(crate::menu::setup_interface)
            .expect("корни интерфейса спавнятся");
        world
            .run_system_once(crate::menu::build_interface)
            .expect("меню строится");
        let title = |world: &mut bevy::ecs::world::World| -> String {
            let mut query = world.query::<(&bevy::prelude::Text, &crate::menu::MenuTitleGlow)>();
            query
                .iter(world)
                .next()
                .map(|(text, _)| text.0.clone())
                .expect("заголовок меню построен")
        };
        assert_eq!(
            title(&mut world),
            menu_title(
                crate::ui::MenuScreen::Settings,
                crate::i18n::Language::English
            )
        );
        world.resource_mut::<crate::Game>().settings.language = crate::i18n::Language::Russian;
        world
            .run_system_once(crate::menu::build_interface)
            .expect("меню перестраивается");
        assert_eq!(
            title(&mut world),
            menu_title(
                crate::ui::MenuScreen::Settings,
                crate::i18n::Language::Russian
            )
        );
    }
}
