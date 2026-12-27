//! Двуязычная локализация интерфейса: русский и фарси.
//! Все строки, которые видит игрок, собираются здесь; логика игры от языка не зависит.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Language {
    #[default]
    English,
    Russian,
    Persian,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::English, Language::Russian, Language::Persian];

    pub fn code(self) -> &'static str {
        match self {
            Language::Russian => "ru",
            Language::English => "en",
            Language::Persian => "fa",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "ru" | "rus" | "русский" | "рус" => Some(Language::Russian),
            "en" | "eng" | "english" | "английский" => Some(Language::English),
            "fa" | "fas" | "per" | "persian" | "فارسی" => Some(Language::Persian),
            _ => None,
        }
    }

    /// Родное название языка с английским пояснением в скобках —
    /// так игрок понимает каждый пункт списка на любом языке.
    pub fn native_name(self) -> &'static str {
        match self {
            Language::Russian => "Русский (Russian)",
            Language::English => "English",
            Language::Persian => "فارسی (Persian)",
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Language::Persian)
    }

    pub fn toggled(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|value| *value == self)
            .unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub fn t(self, key: Message) -> &'static str {
        match (self, key) {
            // ── Главное меню и пауза ─────────────────────────────────────
            (Language::Russian, Message::MenuNewGame) => "Новая игра",
            (Language::Persian, Message::MenuNewGame) => "بازی جدید",
            (Language::English, Message::MenuNewGame) => "New Game",
            (Language::Russian, Message::MenuLoadGame) => "Загрузить игру",
            (Language::Persian, Message::MenuLoadGame) => "بارگذاری بازی",
            (Language::English, Message::MenuLoadGame) => "Load Game",
            (Language::Russian, Message::MenuSettings) => "Настройки",
            (Language::Persian, Message::MenuSettings) => "تنظیمات",
            (Language::English, Message::MenuSettings) => "Settings",
            (Language::Russian, Message::MenuControls) => "Управление",
            (Language::Persian, Message::MenuControls) => "کنترل‌ها",
            (Language::English, Message::MenuControls) => "Controls",
            (Language::Russian, Message::MenuCredits) => "Титры",
            (Language::Persian, Message::MenuCredits) => "عوامل ساخت",
            (Language::English, Message::MenuCredits) => "Credits",
            (Language::Russian, Message::MenuQuit) => "Выход",
            (Language::Persian, Message::MenuQuit) => "خروج",
            (Language::English, Message::MenuQuit) => "Quit",
            (Language::Russian, Message::MenuContinue) => "Продолжить",
            (Language::Persian, Message::MenuContinue) => "ادامه",
            (Language::English, Message::MenuContinue) => "Continue",
            (Language::Russian, Message::MenuSaveGame) => "Сохранить игру",
            (Language::Persian, Message::MenuSaveGame) => "ذخیره بازی",
            (Language::English, Message::MenuSaveGame) => "Save Game",
            (Language::Russian, Message::MenuMainMenu) => "В главное меню",
            (Language::Persian, Message::MenuMainMenu) => "بازگشت به منوی اصلی",
            (Language::English, Message::MenuMainMenu) => "Main Menu",
            (Language::Russian, Message::MenuBack) => "Назад",
            (Language::Persian, Message::MenuBack) => "بازگشت",
            (Language::English, Message::MenuBack) => "Back",
            (Language::Russian, Message::HintNewGame) => "Начать заезд с самого начала",
            (Language::Persian, Message::HintNewGame) => "شروع یک سفر تازه از ابتدا",
            (Language::English, Message::HintNewGame) => "Start a fresh run from the beginning",
            (Language::Russian, Message::HintLoadGame) => "Продолжить с последнего сохранения",
            (Language::Persian, Message::HintLoadGame) => "ادامه از آخرین ذخیره",
            (Language::English, Message::HintLoadGame) => "Continue from the latest save",
            (Language::Russian, Message::HintSettings) => {
                "Качество графики, bloom, чувствительность"
            }
            (Language::Persian, Message::HintSettings) => "کیفیت گرافیک، درخشش، حساسیت",
            (Language::English, Message::HintSettings) => "Graphics quality, bloom, sensitivity",
            (Language::Russian, Message::HintControls) => "Список клавиш и действий",
            (Language::Persian, Message::HintControls) => "فهرست کلیدها و کارها",
            (Language::English, Message::HintControls) => "List of keys and actions",
            (Language::Russian, Message::HintCredits) => "Об игре и авторах",
            (Language::Persian, Message::HintCredits) => "درباره بازی و سازندگان",
            (Language::English, Message::HintCredits) => "About the game and its authors",
            (Language::Russian, Message::HintQuit) => "Закрыть игру",
            (Language::Persian, Message::HintQuit) => "بستن بازی",
            (Language::English, Message::HintQuit) => "Close the game",
            (Language::Russian, Message::HintContinue) => "Вернуться в игру",
            (Language::Persian, Message::HintContinue) => "بازگشت به بازی",
            (Language::English, Message::HintContinue) => "Return to the game",
            (Language::Russian, Message::HintSaveGame) => "Записать текущий прогресс в файл",
            (Language::Persian, Message::HintSaveGame) => "ذخیره پیشرفت فعلی در فایل",
            (Language::English, Message::HintSaveGame) => "Write current progress to a file",
            (Language::Russian, Message::HintMainMenu) => "Завершить заезд и вернуться в меню",
            (Language::Persian, Message::HintMainMenu) => "پایان سفر و بازگشت به منو",
            (Language::English, Message::HintMainMenu) => "End the run and return to the menu",
            (Language::Russian, Message::HintBack) => "Вернуться к предыдущему экрану",
            (Language::Persian, Message::HintBack) => "بازگشت به صفحه قبلی",
            (Language::English, Message::HintBack) => "Return to the previous screen",
            (Language::Russian, Message::TitlePause) => "ПАУЗА",
            (Language::Persian, Message::TitlePause) => "مکث",
            (Language::English, Message::TitlePause) => "PAUSE",
            (Language::Russian, Message::TitleSettings) => "НАСТРОЙКИ",
            (Language::Persian, Message::TitleSettings) => "تنظیمات",
            (Language::English, Message::TitleSettings) => "SETTINGS",
            (Language::Russian, Message::TitleControls) => "УПРАВЛЕНИЕ",
            (Language::Persian, Message::TitleControls) => "کنترل‌ها",
            (Language::English, Message::TitleControls) => "CONTROLS",
            (Language::Russian, Message::TitleCredits) => "ТИТРЫ",
            (Language::Persian, Message::TitleCredits) => "عوامل ساخت",
            (Language::English, Message::TitleCredits) => "CREDITS",
            (Language::Russian, Message::TitleLanguage) => "ВЫБОР ЯЗЫКА",
            (Language::Persian, Message::TitleLanguage) => "انتخاب زبان",
            (Language::English, Message::TitleLanguage) => "LANGUAGE",
            (Language::Russian, Message::SubtitleMain) => "ОТКРЫТЫЙ МИР • ДРАЙВИНГ • НОЧНОЙ ГОРОД",
            (Language::Persian, Message::SubtitleMain) => "جهان باز • رانندگی • شهر شبانه",
            (Language::English, Message::SubtitleMain) => "OPEN WORLD • DRIVING • NIGHT CITY",
            (Language::Russian, Message::SubtitlePause) => "Город ждёт — выбери действие",
            (Language::Persian, Message::SubtitlePause) => "شهر منتظر است — یک گزینه انتخاب کن",
            (Language::English, Message::SubtitlePause) => "The city waits — pick an action",
            (Language::Russian, Message::SubtitleSettings) => "Настройки применяются сразу",
            (Language::Persian, Message::SubtitleSettings) => "تنظیمات بلافاصله اعمال می‌شوند",
            (Language::English, Message::SubtitleSettings) => "Settings apply instantly",
            (Language::Russian, Message::SubtitleLanguage) => "Выберите язык игры",
            (Language::Persian, Message::SubtitleLanguage) => "زبان بازی را انتخاب کنید",
            (Language::English, Message::SubtitleLanguage) => "Choose the game language",
            (Language::Russian, Message::MenuNavHint) => {
                "Стрелки — выбор • Enter — подтвердить • Esc — назад"
            }
            (Language::Persian, Message::MenuNavHint) => {
                "کلیدهای جهت — انتخاب • Enter — تأیید • Esc — بازگشت"
            }
            (Language::English, Message::MenuNavHint) => {
                "Arrows — select • Enter — confirm • Esc — back"
            }
            (Language::Russian, Message::CreditsLine) => "Сделано FoxVuk и Claude Opus 5.6",
            (Language::Persian, Message::CreditsLine) => "ساخته‌شده توسط FoxVuk و Claude Opus 5.6",
            (Language::English, Message::CreditsLine) => "Made by FoxVuk and Claude Opus 5.6",

            // ── Настройки ────────────────────────────────────────────────
            (Language::Russian, Message::RowQuality) => "Качество графики",
            (Language::Persian, Message::RowQuality) => "کیفیت گرافیک",
            (Language::English, Message::RowQuality) => "Graphics quality",
            (Language::Russian, Message::RowBloom) => "Свечение (bloom)",
            (Language::Persian, Message::RowBloom) => "درخشش (بالم)",
            (Language::English, Message::RowBloom) => "Bloom",
            (Language::Russian, Message::RowSensitivity) => "Чувствительность мыши",
            (Language::Persian, Message::RowSensitivity) => "حساسیت ماوس",
            (Language::English, Message::RowSensitivity) => "Mouse sensitivity",
            (Language::Russian, Message::RowTimeOfDay) => "Время суток",
            (Language::Persian, Message::RowTimeOfDay) => "وقت روز",
            (Language::English, Message::RowTimeOfDay) => "Time of day",
            (Language::Russian, Message::RowShiftLock) => "Shift Lock",
            (Language::Persian, Message::RowShiftLock) => "قفل شیفت",
            (Language::English, Message::RowShiftLock) => "Shift Lock",
            (Language::Russian, Message::RowSound) => "Звук",
            (Language::English, Message::RowSound) => "Sound",
            (Language::Persian, Message::RowSound) => "صدا",
            (Language::Russian, Message::RowLanguage) => "Язык",
            (Language::Persian, Message::RowLanguage) => "زبان",
            (Language::English, Message::RowLanguage) => "Language",
            (Language::Russian, Message::HintRowQuality) => {
                "Тени, атмосфера и полноценное освещение"
            }
            (Language::Persian, Message::HintRowQuality) => "سایه‌ها، اتمسفر و نورپردازی کامل",
            (Language::English, Message::HintRowQuality) => "Shadows, atmosphere and full lighting",
            (Language::Russian, Message::HintRowPerformance) => {
                "Облегчённое освещение для слабых видеокарт"
            }
            (Language::Persian, Message::HintRowPerformance) => {
                "نورپردازی سبک برای کارت‌های گرافیک ضعیف"
            }
            (Language::English, Message::HintRowPerformance) => "Lighter lighting for weak GPUs",
            (Language::Russian, Message::HintRowBloom) => "Неоновое свечение фонарей и вывесок",
            (Language::Persian, Message::HintRowBloom) => "درخشش نئونی چراغ‌ها و تابلوها",
            (Language::English, Message::HintRowBloom) => "Neon glow of lamps and signs",
            (Language::Russian, Message::HintRowSensitivity) => "Скорость поворота камеры мышью",
            (Language::Persian, Message::HintRowSensitivity) => "سرعت چرخش دوربین با ماوس",
            (Language::English, Message::HintRowSensitivity) => "Camera turn speed with the mouse",
            (Language::Russian, Message::HintRowTimeOfDay) => "Сразу переключить время суток",
            (Language::Persian, Message::HintRowTimeOfDay) => "تغییر فوری وقت روز",
            (Language::English, Message::HintRowTimeOfDay) => "Instantly switch the time of day",
            (Language::Russian, Message::HintRowShiftLock) => {
                "Камера жёстко следует за направлением движения"
            }
            (Language::Persian, Message::HintRowShiftLock) => "دوربین دقیقاً در جهت حرکت می‌چرخد",
            (Language::English, Message::HintRowShiftLock) => {
                "The camera strictly follows the movement direction"
            }
            (Language::Russian, Message::HintRowSound) => "Музыка и звуковые эффекты",
            (Language::English, Message::HintRowSound) => "Music and sound effects",
            (Language::Persian, Message::HintRowSound) => "موسیقی و جلوه‌های صوتی",
            (Language::Russian, Message::HintRowLanguage) => "Русский или فارسی",
            (Language::Persian, Message::HintRowLanguage) => "فارسی یا Русский",
            (Language::English, Message::HintRowLanguage) => "English, русский или فارسی",
            (Language::Russian, Message::ValueOn) => "Вкл",
            (Language::Persian, Message::ValueOn) => "روشن",
            (Language::English, Message::ValueOn) => "On",
            (Language::Russian, Message::ValueOff) => "Выкл",
            (Language::Persian, Message::ValueOff) => "خاموش",
            (Language::English, Message::ValueOff) => "Off",
            (Language::Russian, Message::ValueQuality) => "Качество",
            (Language::Persian, Message::ValueQuality) => "کیفیت بالا",
            (Language::English, Message::ValueQuality) => "High quality",
            (Language::Russian, Message::ValuePerformance) => "Производительность",
            (Language::Persian, Message::ValuePerformance) => "عملکرد",
            (Language::English, Message::ValuePerformance) => "Performance",
            (Language::Russian, Message::ValueDawn) => "Рассвет",
            (Language::Persian, Message::ValueDawn) => "سحر",
            (Language::English, Message::ValueDawn) => "Dawn",
            (Language::Russian, Message::ValueDay) => "День",
            (Language::Persian, Message::ValueDay) => "روز",
            (Language::English, Message::ValueDay) => "Day",
            (Language::Russian, Message::ValueEvening) => "Закат",
            (Language::Persian, Message::ValueEvening) => "غروب",
            (Language::English, Message::ValueEvening) => "Sunset",
            (Language::Russian, Message::ValueNight) => "Ночь",
            (Language::Persian, Message::ValueNight) => "شب",
            (Language::English, Message::ValueNight) => "Night",

            // ── HUD ──────────────────────────────────────────────────────
            (Language::Russian, Message::WeaponFists) => "Кулаки",
            (Language::English, Message::WeaponFists) => "Fists",
            (Language::Persian, Message::WeaponFists) => "مشت",
            (Language::Russian, Message::WeaponPistol) => "Пистолет",
            (Language::English, Message::WeaponPistol) => "Pistol",
            (Language::Persian, Message::WeaponPistol) => "تپانچه",
            (Language::Russian, Message::WeaponReloading) => "перезарядка…",
            (Language::English, Message::WeaponReloading) => "reloading…",
            (Language::Persian, Message::WeaponReloading) => "در حال بارگذاری…",
            (Language::Russian, Message::WeaponFistsHint) => "ЛКМ — удар",
            (Language::English, Message::WeaponFistsHint) => "LMB — punch",
            (Language::Persian, Message::WeaponFistsHint) => "کلیک چپ — ضربه",
            (Language::Russian, Message::WeaponPistolHint) => "ЛКМ — выстрел • R — перезарядка",
            (Language::English, Message::WeaponPistolHint) => "LMB — fire • R — reload",
            (Language::Persian, Message::WeaponPistolHint) => "کلیک چپ — شلیک • R — بارگذاری",
            (Language::Russian, Message::WeaponRifle) => "Автомат",
            (Language::English, Message::WeaponRifle) => "Assault Rifle",
            (Language::Persian, Message::WeaponRifle) => "مسلسل",
            (Language::Russian, Message::WeaponRifleHint) => "ЛКМ — очередь • R — перезарядка",
            (Language::English, Message::WeaponRifleHint) => "LMB — auto fire • R — reload",
            (Language::Persian, Message::WeaponRifleHint) => "کلیک چپ — رگبار • R — بارگذاری",
            (Language::Russian, Message::RegionDowntown) => "Даунтаун",
            (Language::English, Message::RegionDowntown) => "Downtown",
            (Language::Persian, Message::RegionDowntown) => "داون تاون",
            (Language::Russian, Message::RegionIndustrial) => "Промзона",
            (Language::English, Message::RegionIndustrial) => "Industrial",
            (Language::Persian, Message::RegionIndustrial) => "منطقه صنعتی",
            (Language::Russian, Message::RegionResidential) => "Жилой район",
            (Language::English, Message::RegionResidential) => "Residential",
            (Language::Persian, Message::RegionResidential) => "منطقه مسکونی",
            (Language::Russian, Message::RegionWaterfront) => "Набережная",
            (Language::English, Message::RegionWaterfront) => "Waterfront",
            (Language::Persian, Message::RegionWaterfront) => "کنار آب",
            (Language::Russian, Message::RegionPark) => "Центральный парк",
            (Language::English, Message::RegionPark) => "Central Park",
            (Language::Persian, Message::RegionPark) => "پارک مرکزی",
            (Language::Russian, Message::RegionBeach) => "Пляж",
            (Language::English, Message::RegionBeach) => "Beach",
            (Language::Persian, Message::RegionBeach) => "ساحل",
            (Language::Russian, Message::RegionVillage) => "Деревня",
            (Language::English, Message::RegionVillage) => "Village",
            (Language::Persian, Message::RegionVillage) => "روستا",
            (Language::Russian, Message::PromptRepair) => "Починить и сбросить розыск",
            (Language::English, Message::PromptRepair) => "Repair and clear wanted",
            (Language::Persian, Message::PromptRepair) => "تعمیر و پاک کردن تعقیب",
            (Language::Russian, Message::PromptAmmo) => "Купить патроны и аптечку",
            (Language::English, Message::PromptAmmo) => "Buy ammo and medkit",
            (Language::Persian, Message::PromptAmmo) => "خرید مهمات و کمک‌های اولیه",
            (Language::Russian, Message::PromptWheel) => "Колесо оружия",
            (Language::English, Message::PromptWheel) => "Weapon wheel",
            (Language::Persian, Message::PromptWheel) => "چرخ سلاح",
            (Language::Russian, Message::PromptHijack) => "Угнать машину",
            (Language::English, Message::PromptHijack) => "Hijack the car",
            (Language::Persian, Message::PromptHijack) => "سرقت ماشین",
            (Language::Russian, Message::RowInvertMouseY) => "Инверсия мыши (Y)",
            (Language::English, Message::RowInvertMouseY) => "Invert Mouse (Y)",
            (Language::Persian, Message::RowInvertMouseY) => "وارونگی ماوس (Y)",
            (Language::Russian, Message::HintRowInvertMouseY) => {
                "Вкл — привычный вид, Выкл — мышь вверх поднимает камеру"
            }
            (Language::English, Message::HintRowInvertMouseY) => {
                "On — classic feel, Off — mouse up lifts the camera"
            }
            (Language::Persian, Message::HintRowInvertMouseY) => {
                "روشن — حالت قبلی، خاموش — ماوس بالا دوربین را بالا می‌برد"
            }
            (Language::Russian, Message::CreditsThanks) => "Особые благодарности",
            (Language::English, Message::CreditsThanks) => "Special Thanks",
            (Language::Persian, Message::CreditsThanks) => "با تشکر ویژه از",
            (Language::Russian, Message::ActLabel) => "Акт",
            (Language::English, Message::ActLabel) => "Act",
            (Language::Persian, Message::ActLabel) => "بخش",
            (Language::Russian, Message::MissionLabel) => "Миссия",
            (Language::English, Message::MissionLabel) => "Mission",
            (Language::Persian, Message::MissionLabel) => "مأموریت",
            (Language::Russian, Message::ContractShort) => "Контракт",
            (Language::English, Message::ContractShort) => "Contract",
            (Language::Persian, Message::ContractShort) => "قرارداد",
            (Language::Russian, Message::CountryIran) => "Иран",
            (Language::English, Message::CountryIran) => "Iran",
            (Language::Persian, Message::CountryIran) => "ایران",
            (Language::Russian, Message::CountryRussia) => "Россия",
            (Language::English, Message::CountryRussia) => "Russia",
            (Language::Persian, Message::CountryRussia) => "روسیه",
            (Language::Russian, Message::Campaign1Name) => "Первое поручение",
            (Language::English, Message::Campaign1Name) => "First Errand",
            (Language::Persian, Message::Campaign1Name) => "اولین مأموریت",
            (Language::Russian, Message::Campaign1Brief) => {
                "Связной ждёт: отвези посылку через центральные улицы."
            }
            (Language::English, Message::Campaign1Brief) => {
                "Your fixer is waiting: run a package through the downtown streets."
            }
            (Language::Persian, Message::Campaign1Brief) => {
                "رابط تو منتظر است: بسته‌ای را از خیابان‌های مرکز شهر ببر."
            }
            (Language::Russian, Message::Campaign1Outro) => {
                "Хорошо. Ты держишь слово — а это уже кое-что."
            }
            (Language::English, Message::Campaign1Outro) => {
                "Good. You keep your word — that already counts."
            }
            (Language::Persian, Message::Campaign1Outro) => {
                "خوب. تو به حرفت عمل می‌کنی — همین مهم است."
            }
            (Language::Russian, Message::Campaign2Name) => "Долговая тачка",
            (Language::English, Message::Campaign2Name) => "The Debtor's Car",
            (Language::Persian, Message::Campaign2Name) => "ماشین بدهکار",
            (Language::Russian, Message::Campaign2Brief) => {
                "Должник прячет тачку в промзоне. Угони её и пригони в городской гараж."
            }
            (Language::English, Message::Campaign2Brief) => {
                "The debtor hid his car in the industrial zone. Steal it and deliver it to the city garage."
            }
            (Language::Persian, Message::Campaign2Brief) => {
                "بدهکار ماشینش را در منطقه صنعتی پنهان کرده. آن را بدزد و به گاراژ شهر بیاور."
            }
            (Language::Russian, Message::Campaign2Outro) => {
                "Долг закрыт. Клиент доволен — будут и другие дела."
            }
            (Language::English, Message::Campaign2Outro) => {
                "Debt cleared. The client is happy — more jobs will follow."
            }
            (Language::Persian, Message::Campaign2Outro) => {
                "بدهی تمام شد. مشتری راضی است — کارهای بیشتری در راه است."
            }
            (Language::Russian, Message::Campaign3Name) => "Горячий след",
            (Language::English, Message::Campaign3Name) => "Hot Trail",
            (Language::Persian, Message::Campaign3Name) => "رد داغ",
            (Language::Russian, Message::Campaign3Brief) => {
                "Точка бандитов в городе. Зачисти её и уходи от копов к морю."
            }
            (Language::English, Message::Campaign3Brief) => {
                "A gang hideout in the city. Clear it and shake the cops toward the sea."
            }
            (Language::Persian, Message::Campaign3Brief) => {
                "پناهگاه گنگسترها در شهر. آن را پاک‌سازی کن و به سمت دریا فرار کن."
            }
            (Language::Russian, Message::Campaign3Outro) => {
                "Город стал тесным. На побережье свои правила и свои деньги."
            }
            (Language::English, Message::Campaign3Outro) => {
                "The city got too tight. The coast has its own rules — and its own money."
            }
            (Language::Persian, Message::Campaign3Outro) => {
                "شهر تنگ شده. ساحل قوانین و پول خودش را دارد."
            }
            (Language::Russian, Message::Campaign4Name) => "Береговой заезд",
            (Language::English, Message::Campaign4Name) => "Coastline Run",
            (Language::Persian, Message::Campaign4Name) => "مسابقه ساحلی",
            (Language::Russian, Message::Campaign4Brief) => {
                "Скоростной заезд вдоль набережной и дюн. Держи темп."
            }
            (Language::English, Message::Campaign4Brief) => {
                "A speed run along the waterfront and dunes. Keep the pace."
            }
            (Language::Persian, Message::Campaign4Brief) => {
                "مسابقه سرعت در امتداد ساحل و تپه‌ها. سرعتت را حفظ کن."
            }
            (Language::Russian, Message::Campaign4Outro) => {
                "Ты прошёл трассу как профессионал. Теперь тебя здесь знают."
            }
            (Language::English, Message::Campaign4Outro) => {
                "You ran the track like a pro. Now they know you here."
            }
            (Language::Persian, Message::Campaign4Outro) => {
                "مثل یک حرفه‌ای مسیر را رفتی. حالا اینجا می‌شناسنتت."
            }
            (Language::Russian, Message::Campaign5Name) => "Кейсы у пирса",
            (Language::English, Message::Campaign5Name) => "Pier Cases",
            (Language::Persian, Message::Campaign5Name) => "جعبه‌های اسکله",
            (Language::Russian, Message::Campaign5Brief) => {
                "У пирса разборка. Забери контрабандные кейсы под огнём."
            }
            (Language::English, Message::Campaign5Brief) => {
                "A firefight at the pier. Grab the smuggled cases under fire."
            }
            (Language::Persian, Message::Campaign5Brief) => {
                "در اسکله درگیری است. جعبه‌های قاچاق را زیر آتش بردار."
            }
            (Language::Russian, Message::Campaign5Outro) => {
                "Кейсы у тебя. Контрабандисты запомнят, кто их выручил."
            }
            (Language::English, Message::Campaign5Outro) => {
                "The cases are yours. The smugglers will remember who came through."
            }
            (Language::Persian, Message::Campaign5Outro) => {
                "جعبه‌ها مال تو. قاچاقچی‌ها یادشان می‌ماند چه کسی کمک کرد."
            }
            (Language::Russian, Message::Campaign6Name) => "Побег на юг",
            (Language::English, Message::Campaign6Name) => "Escape South",
            (Language::Persian, Message::Campaign6Name) => "فرار به جنوب",
            (Language::Russian, Message::Campaign6Brief) => {
                "Спорткар на набережной ждёт. Угоняй и рви в Деревню — копы уже разогнались."
            }
            (Language::English, Message::Campaign6Brief) => {
                "A sports car waits on the waterfront. Take it and race to the Village — the police are revving."
            }
            (Language::Persian, Message::Campaign6Brief) => {
                "یک ماشین اسپرت در ساحل منتظر است. بدزدش و به روستا برو — پلیس در حرکت است."
            }
            (Language::Russian, Message::Campaign6Outro) => {
                "Ты ушёл от погони в глушь. Там начинается след босса."
            }
            (Language::English, Message::Campaign6Outro) => {
                "You escaped into the backcountry. The boss's trail starts there."
            }
            (Language::Persian, Message::Campaign6Outro) => {
                "از تعقیب به حومه گریختی. رد رئیس اینجا شروع می‌شود."
            }
            (Language::Russian, Message::Campaign7Name) => "Башня и площадь",
            (Language::English, Message::Campaign7Name) => "Tower and Square",
            (Language::Persian, Message::Campaign7Name) => "برج و میدان",
            (Language::Russian, Message::Campaign7Brief) => {
                "Деревенская банда обосновалась у водонапорной башни и площади. Разберись."
            }
            (Language::English, Message::Campaign7Brief) => {
                "The village gang settled by the water tower and the square. Deal with them."
            }
            (Language::Persian, Message::Campaign7Brief) => {
                "باند روستا کنار برج آب و میدان سنگر گرفته. با آن‌ها کنار بیا."
            }
            (Language::Russian, Message::Campaign7Outro) => {
                "Банда разбита. Местные шепчутся: за ними кто-то стоит."
            }
            (Language::English, Message::Campaign7Outro) => {
                "The gang is broken. Locals whisper: someone stands behind them."
            }
            (Language::Persian, Message::Campaign7Outro) => {
                "باند از بین رفت. اهالی زمزمه می‌کنند: کسی پشت آن‌هاست."
            }
            (Language::Russian, Message::Campaign8Name) => "Ночной груз",
            (Language::English, Message::Campaign8Name) => "Night Cargo",
            (Language::Persian, Message::Campaign8Name) => "بار شبانه",
            (Language::Russian, Message::Campaign8Brief) => {
                "Ночной рейс с грузом по грунтовкам. На перекрёстке может ждать засада."
            }
            (Language::English, Message::Campaign8Brief) => {
                "A night cargo run on the dirt roads. An ambush may wait at the crossroads."
            }
            (Language::Persian, Message::Campaign8Brief) => {
                "بار شبانه در جاده‌های خاکی. کمین در تقاطع منتظر است."
            }
            (Language::Russian, Message::Campaign8Outro) => {
                "Груз доставлен. Предатель в деревне — осталось найти босса."
            }
            (Language::English, Message::Campaign8Outro) => {
                "Cargo delivered. The traitor is in the village — now to find the boss."
            }
            (Language::Persian, Message::Campaign8Outro) => {
                "بار تحویل شد. خائن در روستاست — حالا نوبت رئیس است."
            }
            (Language::Russian, Message::Campaign9Name) => "Развязка",
            (Language::English, Message::Campaign9Name) => "The Reckoning",
            (Language::Persian, Message::Campaign9Name) => "سرنوشت",
            (Language::Russian, Message::Campaign9Brief) => {
                "Финал: прорывайся из Деревни через Пляж к базе босса в Даунтауне."
            }
            (Language::English, Message::Campaign9Brief) => {
                "The finale: break out of the Village through the Beach to the boss's base downtown."
            }
            (Language::Persian, Message::Campaign9Brief) => {
                "پایان: از روستا از طریق ساحل به پایگاه رئیس در مرکز شهر برس."
            }
            (Language::Russian, Message::Campaign9Outro) => {
                "Neon Frontier принадлежит тебе: город, побережье и деревня."
            }
            (Language::English, Message::Campaign9Outro) => {
                "Neon Frontier is yours: the city, the coast and the village."
            }
            (Language::Persian, Message::Campaign9Outro) => {
                "نئون فرانتیر مال توست: شهر، ساحل و روستا."
            }
            (Language::Russian, Message::MissionDeliveryName) => "Доставка груза",
            (Language::English, Message::MissionDeliveryName) => "Cargo Delivery",
            (Language::Persian, Message::MissionDeliveryName) => "تحمیل بار",
            (Language::Russian, Message::MissionDeliveryBrief) => {
                "Развези груз по трём точкам города"
            }
            (Language::English, Message::MissionDeliveryBrief) => {
                "Deliver the cargo to three city drop points"
            }
            (Language::Persian, Message::MissionDeliveryBrief) => "بار را به سه نقطه شهر برسان",
            (Language::Russian, Message::MissionNightName) => "Ночной рейс",
            (Language::English, Message::MissionNightName) => "Night Run",
            (Language::Persian, Message::MissionNightName) => "سفر شبانه",
            (Language::Russian, Message::MissionNightBrief) => "Пройди ночной маршрут до конца",
            (Language::English, Message::MissionNightBrief) => "Complete the night route",
            (Language::Persian, Message::MissionNightBrief) => "مسیر شب را کامل کن",
            (Language::Russian, Message::MissionHeistName) => "Угон спорткара",
            (Language::English, Message::MissionHeistName) => "Sports Car Heist",
            (Language::Persian, Message::MissionHeistName) => "دزدی ماشین ورزشی",
            (Language::Russian, Message::MissionHeistBrief) => {
                "Угони спорткар и оторвись от полиции"
            }
            (Language::English, Message::MissionHeistBrief) => {
                "Steal the sports car and escape the police"
            }
            (Language::Persian, Message::MissionHeistBrief) => {
                "ماشین ورزشی را بدزد و از پلیس فرار کن"
            }
            (Language::Russian, Message::MissionRaidName) => "Зачистка промзоны",
            (Language::English, Message::MissionRaidName) => "Industrial Raid",
            (Language::Persian, Message::MissionRaidName) => "پاک‌سازی منطقه صنعتی",
            (Language::Russian, Message::MissionRaidBrief) => {
                "Зачисти точку в промзоне от бандитов"
            }
            (Language::English, Message::MissionRaidBrief) => {
                "Clear the industrial hideout of bandits"
            }
            (Language::Persian, Message::MissionRaidBrief) => "مخفیگاه صنعتی را از راهزنان پاک کن",
            (Language::Russian, Message::MissionFinaleName) => "Большой контракт",
            (Language::English, Message::MissionFinaleName) => "The Big Contract",
            (Language::Persian, Message::MissionFinaleName) => "قرارداد بزرگ",
            (Language::Russian, Message::MissionFinaleBrief) => {
                "Финальный заказ через весь город: погоня и перестрелка"
            }
            (Language::English, Message::MissionFinaleBrief) => {
                "The final run across the city: chase and shootout"
            }
            (Language::Persian, Message::MissionFinaleBrief) => {
                "آخرین مأموریت در سراسر شهر: تعقیب و تیراندازی"
            }
            (Language::Russian, Message::MissionContractName) => "Контракт #{}",
            (Language::English, Message::MissionContractName) => "Contract #{}",
            (Language::Persian, Message::MissionContractName) => "قرارداد #{}",
            (Language::Russian, Message::MissionContractBrief) => {
                "Бесконечные контракты: фарм кредитов"
            }
            (Language::English, Message::MissionContractBrief) => "Endless contracts: farm credits",
            (Language::Persian, Message::MissionContractBrief) => "قراردادهای بی‌پایان: کسب اعتبار",
            (Language::Russian, Message::MissionChainStatus) => "Цепочка миссий • {}/5",
            (Language::English, Message::MissionChainStatus) => "Mission chain • {}/5",
            (Language::Persian, Message::MissionChainStatus) => "زنجیره مأموریت • {}/5",
            (Language::Russian, Message::MissionEndlessStatus) => "РЕЖИМ ФАРМА",
            (Language::English, Message::MissionEndlessStatus) => "FREE FARM MODE",
            (Language::Persian, Message::MissionEndlessStatus) => "حالت کسب اعتبار",
            (Language::Russian, Message::MissionCompleteNotice) => "Миссия выполнена: +{} кредитов",
            (Language::English, Message::MissionCompleteNotice) => "Mission complete: +{} credits",
            (Language::Persian, Message::MissionCompleteNotice) => "مأموریت کامل شد: +{} اعتبار",
            (Language::Russian, Message::ContractCompleteNotice) => {
                "Контракт выполнен: +{} кредитов"
            }
            (Language::English, Message::ContractCompleteNotice) => {
                "Contract complete: +{} credits"
            }
            (Language::Persian, Message::ContractCompleteNotice) => "قرارداد کامل شد: +{} اعتبار",
            (Language::Russian, Message::EndlessStartedNotice) => {
                "Все миссии пройдены! Открыт режим фарма"
            }
            (Language::English, Message::EndlessStartedNotice) => {
                "All missions done! Free farm mode unlocked"
            }
            (Language::Persian, Message::EndlessStartedNotice) => {
                "همه مأموریت‌ها تمام شد! حالت کسب اعتبار باز شد"
            }
            (Language::Russian, Message::MissionExpiredNotice) => {
                "Время вышло: миссия начата заново"
            }
            (Language::English, Message::MissionExpiredNotice) => "Time is up: mission restarted",
            (Language::Persian, Message::MissionExpiredNotice) => {
                "وقت تمام شد: مأموریت از نو شروع شد"
            }
            (Language::Russian, Message::RampNotice) => "Прыжок! +{} кредитов",
            (Language::English, Message::RampNotice) => "Jump! +{} credits",
            (Language::Persian, Message::RampNotice) => "پرش! +{} اعتبار",
            (Language::Russian, Message::ExplosionNotice) => "Машина взорвалась!",
            (Language::English, Message::ExplosionNotice) => "Your car exploded!",
            (Language::Persian, Message::ExplosionNotice) => "ماشین منفجر شد!",
            (Language::Russian, Message::ServiceSprayNotice) => {
                "Автосервис: ремонт, покраска и сброс розыска — {} кредитов"
            }
            (Language::English, Message::ServiceSprayNotice) => {
                "Pay n Spray: repair, repaint and clear wanted — {} credits"
            }
            (Language::Persian, Message::ServiceSprayNotice) => {
                "سرویس ماشین: تعمیر، رنگ و پاک کردن تعقیب — {} اعتبار"
            }
            (Language::Russian, Message::ServiceStashNotice) => {
                "Тайник: патроны и аптечка — {} кредитов"
            }
            (Language::English, Message::ServiceStashNotice) => {
                "Stash: ammo and medkit — {} credits"
            }
            (Language::Persian, Message::ServiceStashNotice) => {
                "مخفیگاه: مهمات و جعبه کمک — {} اعتبار"
            }
            (Language::Russian, Message::UpdateBanner) => "Обновление игры — скачивание…",
            (Language::English, Message::UpdateBanner) => "Updating game — downloading…",
            (Language::Persian, Message::UpdateBanner) => "به‌روزرسانی بازی — در حال دانلود…",
            (Language::Russian, Message::UpdateRestarting) => {
                "Обновление установлено — перезапуск…"
            }
            (Language::English, Message::UpdateRestarting) => "Update installed — restarting…",
            (Language::Persian, Message::UpdateRestarting) => "به‌روزرسانی نصب شد — راه‌اندازی مجدد…",
            (Language::Russian, Message::HudHealth) => "Здоровье",
            (Language::Persian, Message::HudHealth) => "سلامتی",
            (Language::English, Message::HudHealth) => "Health",
            (Language::Russian, Message::HudCredits) => "кредитов",
            (Language::Persian, Message::HudCredits) => "اعتبار",
            (Language::English, Message::HudCredits) => "credits",
            (Language::Russian, Message::HudWounded) => " • тяжело ранен",
            (Language::Persian, Message::HudWounded) => " • به شدت زخمی",
            (Language::English, Message::HudWounded) => " • badly wounded",
            (Language::Russian, Message::HudDead) => " • нужен новый заезд",
            (Language::Persian, Message::HudDead) => " • شروع دوباره لازم است",
            (Language::English, Message::HudDead) => " • new run needed",
            (Language::Russian, Message::HudRouteProgress) => "до нового маршрута: {} кр.",
            (Language::Persian, Message::HudRouteProgress) => "تا مسیر جدید: {} واحد",
            (Language::English, Message::HudRouteProgress) => "{} credits to a new route",
            (Language::Russian, Message::HudMetersToGoal) => "{:.0} м до цели",
            (Language::Persian, Message::HudMetersToGoal) => "{:.0} متر تا هدف",
            (Language::English, Message::HudMetersToGoal) => "{:.0} m to the goal",
            (Language::Russian, Message::HudSpeedUnit) => "{:.0} км/ч",
            (Language::Persian, Message::HudSpeedUnit) => "{:.0} کیلومتر بر ساعت",
            (Language::English, Message::HudSpeedUnit) => "{:.0} km/h",
            (Language::Russian, Message::HudModeOnFoot) => "ПЕШКОМ",
            (Language::Persian, Message::HudModeOnFoot) => "پیاده",
            (Language::English, Message::HudModeOnFoot) => "ON FOOT",
            (Language::Russian, Message::HudModeDriving) => "ЗА РУЛЁМ",
            (Language::Persian, Message::HudModeDriving) => "پشت فرمان",
            (Language::English, Message::HudModeDriving) => "DRIVING",
            (Language::Russian, Message::HudPeriodDawn) => "РАССВЕТ",
            (Language::Persian, Message::HudPeriodDawn) => "سحر",
            (Language::English, Message::HudPeriodDawn) => "DAWN",
            (Language::Russian, Message::HudPeriodDay) => "ДЕНЬ",
            (Language::Persian, Message::HudPeriodDay) => "روز",
            (Language::English, Message::HudPeriodDay) => "DAY",
            (Language::Russian, Message::HudPeriodEvening) => "ЗАКАТ",
            (Language::Persian, Message::HudPeriodEvening) => "غروب",
            (Language::English, Message::HudPeriodEvening) => "SUNSET",
            (Language::Russian, Message::HudPeriodNight) => "НОЧЬ",
            (Language::Persian, Message::HudPeriodNight) => "شب",
            (Language::English, Message::HudPeriodNight) => "NIGHT",
            (Language::Russian, Message::PromptEnterCar) => "Сесть в машину",
            (Language::Persian, Message::PromptEnterCar) => "سوار شدن در ماشین",
            (Language::English, Message::PromptEnterCar) => "Get into the car",
            (Language::Russian, Message::PromptExitCar) => "Выйти из машины",
            (Language::Persian, Message::PromptExitCar) => "پیاده شدن از ماشین",
            (Language::English, Message::PromptExitCar) => "Get out of the car",
            (Language::Russian, Message::PromptSlowDown) => "Сбавь скорость, чтобы выйти",
            (Language::Persian, Message::PromptSlowDown) => "برای پیاده شدن سرعت را کم کن",
            (Language::English, Message::PromptSlowDown) => "Slow down to step out",
            (Language::Russian, Message::PromptWalkToCar) => {
                "Подойди к бирюзовой машине, чтобы сесть"
            }
            (Language::Persian, Message::PromptWalkToCar) => {
                "برای سوار شدن به ماشین فیروزه‌ای نزدیک شو"
            }
            (Language::English, Message::PromptWalkToCar) => {
                "Walk up to the turquoise car to get in"
            }
            (Language::Russian, Message::PromptPaused) => "Пауза — Esc или «Продолжить»",
            (Language::Persian, Message::PromptPaused) => "مکث — Esc یا «ادامه»",
            (Language::English, Message::PromptPaused) => "Paused — Esc or \"Continue\"",
            (Language::Russian, Message::HelpLine) => {
                "WASD — движение • Shift — бег • Space — прыжок\n\
                 ЛКМ — удар • E — машина • F5/F9 — сохранение • Esc — пауза"
            }
            (Language::Persian, Message::HelpLine) => {
                "WASD — حرکت • Shift — دویدن • Space — پرش\n\
                 کلیک چپ — ضربه • E — ماشین • F5/F9 — ذخیره • Esc — مکث"
            }
            (Language::English, Message::HelpLine) => {
                "WASD — move • Shift — run • Space — jump\n                 LMB — punch • E — car • F5/F9 — save/load • Esc — pause"
            }
            (Language::Russian, Message::ShiftLockHudOn) => "SHIFT LOCK",
            (Language::Persian, Message::ShiftLockHudOn) => "SHIFT LOCK",
            (Language::English, Message::ShiftLockHudOn) => "SHIFT LOCK",

            // ── Экран управления ─────────────────────────────────────────
            (Language::Russian, Message::ControlsBody) => {
                "ПЕШЕХОТ\n\
                 W A S D — движение относительно камеры\n\
                 Shift — бег • Space — прыжок • ЛКМ — удар\n\
                 E — сесть в машину рядом с собой\n\
                 \n\
                 АВТОМОБИЛЬ\n\
                 W — газ • S — тормоз и задний ход • A D — руль\n\
                 E — выйти из машины (на скорости меньше 2 м/с)\n\
                 Мышь — обзор камеры за рулём\n\
                 \n\
                 ОБЩЕЕ\n\
                 Esc — пауза и меню • ЛКМ — атака\n\
                 F2 — профиль графики • F5 — сохранить • F9 — загрузить"
            }
            (Language::Persian, Message::ControlsBody) => {
                "پیاده\n\
                 W A S D — حرکت نسبت به دوربین\n\
                 Shift — دویدن • Space — پرش • کلیک چپ — ضربه\n\
                 E — سوار شدن در ماشین نزدیک\n\
                 \n\
                 خودرو\n\
                 W — گاز • S — ترمز و دنده عقب • A D — فرمان\n\
                 E — پیاده شدن (زیر ۲ متر بر ثانیه)\n\
                 ماوس — گردش دوربین پشت فرمان\n\
                 \n\
                 عمومی\n\
                 Esc — مکث و منو • کلیک چپ — حمله\n\
                 F2 — پروفایل گرافیک • F5 — ذخیره • F9 — بارگذاری"
            }
            (Language::English, Message::ControlsBody) => {
                "ON FOOT\n                 W A S D — move relative to the camera\n                 Shift — run • Space — jump • LMB — punch\n                 E — get into a nearby car\n                 \n                 VEHICLE\n                 W — gas • S — brake and reverse • A D — steer\n                 E — get out (below 2 m/s)\n                 Mouse — look around while driving\n                 \n                 GENERAL\n                 Esc — pause and menu • LMB — attack\n                 F2 — graphics profile • F5 — save • F9 — load"
            }

            // ── Титры ────────────────────────────────────────────────────
            (Language::Russian, Message::CreditsBody) => {
                "Открытый мир на Rust и Bevy для Windows 11.\n\
                 Процедурный город, пешеходы, трафик и полиция.\n\
                 \n\
                 Идея, дизайн и код — FoxVuk и Claude Opus 5.6.\n\
                 \n\
                 Спасибо, что играешь в Neon Frontier!"
            }
            (Language::Persian, Message::CreditsBody) => {
                "جهان باز با Rust و Bevy برای Windows 11.\n\
                 شهر رویه‌ای، عابران، ترافیک و پلیس.\n\
                 \n\
                 ایده، طراحی و کدنویسی — FoxVuk و Claude Opus 5.6.\n\
                 \n\
                 ممنون که Neon Frontier بازی می‌کنید!"
            }
            (Language::English, Message::CreditsBody) => {
                "An open world built with Rust and Bevy for Windows 11.\n                 Procedural city, pedestrians, traffic and police.\n                 \n                 Idea, design and code — FoxVuk and Claude Opus 5.6.\n                 \n                 Thanks for playing Neon Frontier!"
            }

            // ── Уведомления ──────────────────────────────────────────────
            (Language::Russian, Message::NoticeSaved) => "Сохранение записано: {}",
            (Language::Persian, Message::NoticeSaved) => "ذخیره شد: {}",
            (Language::English, Message::NoticeSaved) => "Saved: {}",
            (Language::Russian, Message::NoticeSaveFailed) => "Не удалось записать сохранение",
            (Language::Persian, Message::NoticeSaveFailed) => "ذخیره‌سازی انجام نشد",
            (Language::English, Message::NoticeSaveFailed) => "Could not write the save",
            (Language::Russian, Message::NoticeLoadFailed) => "Не удалось загрузить {}",
            (Language::Persian, Message::NoticeLoadFailed) => "بارگذاری {} ممکن نشد",
            (Language::English, Message::NoticeLoadFailed) => "Could not load {}",
            (Language::Russian, Message::NoticeLoaded) => "Сохранение загружено",
            (Language::Persian, Message::NoticeLoaded) => "بازی بارگذاری شد",
            (Language::English, Message::NoticeLoaded) => "Save loaded",
            (Language::Russian, Message::NoticeRespawn) => {
                "Здоровье на нуле: игрок вернулся на старт"
            }
            (Language::Persian, Message::NoticeRespawn) => {
                "سلامتی صفر شد: بازیکن به نقطه شروع بازگشت"
            }
            (Language::English, Message::NoticeRespawn) => {
                "Health at zero: player returned to the start"
            }
            (Language::Russian, Message::NoticeGraphicsQuality) => {
                "Графика: качество, тени и атмосфера включены"
            }
            (Language::Persian, Message::NoticeGraphicsQuality) => {
                "گرافیک: کیفیت بالا — سایه‌ها و اتمسفر روشن"
            }
            (Language::English, Message::NoticeGraphicsQuality) => {
                "Graphics: quality — shadows and atmosphere on"
            }
            (Language::Russian, Message::NoticeGraphicsPerformance) => {
                "Графика: производительность, тени и атмосфера выключены"
            }
            (Language::Persian, Message::NoticeGraphicsPerformance) => {
                "گرافیک: عملکرد — سایه‌ها و اتمسفر خاموش"
            }
            (Language::English, Message::NoticeGraphicsPerformance) => {
                "Graphics: performance — shadows and atmosphere off"
            }
            (Language::Russian, Message::NoticeLanguageChanged) => "Язык интерфейса: русский",
            (Language::Persian, Message::NoticeLanguageChanged) => "زبان رابط: فارسی",
            (Language::English, Message::NoticeLanguageChanged) => "Interface language: English",
            (Language::Russian, Message::NoticeCarStolen) => "Машина угнана",
            (Language::Persian, Message::NoticeCarStolen) => "ماشین دزدیده شد",
            (Language::English, Message::NoticeCarStolen) => "Car stolen",

            // ── Розыск ───────────────────────────────────────────────────
            (Language::Russian, Message::Wanted0) => "патрули не разыскивают игрока",
            (Language::Persian, Message::Wanted0) => "گشت‌ها شما را تعقیب نمی‌کنند",
            (Language::English, Message::Wanted0) => "patrols are not looking for you",
            (Language::Russian, Message::Wanted1) => "автомобильный патруль начал погоню",
            (Language::Persian, Message::Wanted1) => "گشت خودرویی تعقیب را شروع کرد",
            (Language::English, Message::Wanted1) => "a car patrol started the chase",
            (Language::Russian, Message::Wanted2) => "к погоне подключился пеший офицер",
            (Language::Persian, Message::Wanted2) => "افسر پیاده به تعقیب پیوست",
            (Language::English, Message::Wanted2) => "a foot officer joined the chase",
            (Language::Russian, Message::Wanted3) => "офицер ускорился, патрули меняют тактику",
            (Language::Persian, Message::Wanted3) => "افسر سرعت گرفت؛ گشت‌ها تاکتیک را عوض کردند",
            (Language::English, Message::Wanted3) => "the officer sped up, patrols switch tactics",
            (Language::Russian, Message::Wanted4) => "два офицера и усиленный автомобильный ответ",
            (Language::Persian, Message::Wanted4) => "دو افسر و پاسخ خودرویی تقویت‌شده",
            (Language::English, Message::Wanted4) => "two officers and a stronger car response",
            (Language::Russian, Message::Wanted5) => {
                "офицеры ведут частую стрельбу по прямой видимости"
            }
            (Language::Persian, Message::Wanted5) => "افسران مکرراً در دید مستقیم شلیک می‌کنند",
            (Language::English, Message::Wanted5) => {
                "officers fire often with direct line of sight"
            }
            (Language::Russian, Message::Wanted6) => "максимальная скорость и огневая мощь полиции",
            (Language::Persian, Message::Wanted6) => "حداکثر سرعت و آتش پلیس",
            (Language::English, Message::Wanted6) => "maximum police speed and firepower",

            // ── Городские события ────────────────────────────────────────
            (Language::Russian, Message::EventEscape) => "Событие: скройся от полиции",
            (Language::Persian, Message::EventEscape) => "رویداد: از پلیس پنهان شو",
            (Language::English, Message::EventEscape) => "Event: escape the police",
            (Language::Russian, Message::EventClean) => "Событие: чистая езда",
            (Language::Persian, Message::EventClean) => "رویداد: رانندگی بدون حادثه",
            (Language::English, Message::EventClean) => "Event: clean driving",
            (Language::Russian, Message::EventSpeed) => "Событие: скоростная езда у трафика",
            (Language::Persian, Message::EventSpeed) => "رویداد: رانندگی سریع کنار ترافیک",
            (Language::English, Message::EventSpeed) => "Event: fast driving near traffic",
            (Language::Russian, Message::EventDoneCredits) => "Событие выполнено: +{} кредитов",
            (Language::Persian, Message::EventDoneCredits) => "رویداد کامل شد: +{} اعتبار",
            (Language::English, Message::EventDoneCredits) => "Event complete: +{} credits",
            (Language::Russian, Message::EventDoneHealth) => "Событие выполнено: здоровье +{:.1}",
            (Language::Persian, Message::EventDoneHealth) => "رویداد کامل شد: سلامتی +{:.1}",
            (Language::English, Message::EventDoneHealth) => "Event complete: health +{:.1}",
            (Language::Russian, Message::EventDoneHealthFull) => {
                "Событие выполнено: здоровье уже полное"
            }
            (Language::Persian, Message::EventDoneHealthFull) => {
                "رویداد کامل شد: سلامتی از قبل کامل است"
            }
            (Language::English, Message::EventDoneHealthFull) => {
                "Event complete: health already full"
            }
            (Language::Russian, Message::EventFailed) => "Событие не выполнено",
            (Language::Persian, Message::EventFailed) => "رویداد ناتمام ماند",
            (Language::English, Message::EventFailed) => "Event failed",
            (Language::Russian, Message::EventTimeLeft) => "осталось {} с",
            (Language::Persian, Message::EventTimeLeft) => "{} ثانیه مانده",
            (Language::English, Message::EventTimeLeft) => "{} s left",
        }
    }
}

/// Короткий доступ к переводу: `t(lang, Message::...)`.
pub fn t(lang: Language, key: Message) -> &'static str {
    lang.t(key)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Message {
    MenuNewGame,
    MenuLoadGame,
    MenuSettings,
    MenuControls,
    MenuCredits,
    MenuQuit,
    MenuContinue,
    MenuSaveGame,
    MenuMainMenu,
    MenuBack,
    HintNewGame,
    HintLoadGame,
    HintSettings,
    HintControls,
    HintCredits,
    HintQuit,
    HintContinue,
    HintSaveGame,
    HintMainMenu,
    HintBack,
    TitlePause,
    TitleSettings,
    TitleControls,
    TitleCredits,
    TitleLanguage,
    SubtitleMain,
    SubtitlePause,
    SubtitleSettings,
    SubtitleLanguage,
    MenuNavHint,
    CreditsLine,
    RowQuality,
    RowBloom,
    RowSensitivity,
    RowTimeOfDay,
    RowShiftLock,
    RowSound,
    RowLanguage,
    HintRowQuality,
    HintRowPerformance,
    HintRowBloom,
    HintRowSensitivity,
    HintRowTimeOfDay,
    HintRowShiftLock,
    HintRowSound,
    HintRowLanguage,
    ValueOn,
    ValueOff,
    ValueQuality,
    ValuePerformance,
    ValueDawn,
    ValueDay,
    ValueEvening,
    ValueNight,
    UpdateBanner,
    UpdateRestarting,
    HudHealth,
    HudCredits,
    HudWounded,
    HudDead,
    HudRouteProgress,
    HudMetersToGoal,
    HudSpeedUnit,
    HudModeOnFoot,
    HudModeDriving,
    HudPeriodDawn,
    HudPeriodDay,
    HudPeriodEvening,
    HudPeriodNight,
    PromptEnterCar,
    PromptExitCar,
    PromptSlowDown,
    PromptWalkToCar,
    PromptPaused,
    HelpLine,
    ShiftLockHudOn,
    MissionDeliveryName,
    MissionDeliveryBrief,
    MissionHeistName,
    MissionHeistBrief,
    MissionRaidName,
    MissionRaidBrief,
    MissionFinaleName,
    MissionFinaleBrief,
    MissionNightName,
    MissionNightBrief,
    MissionContractName,
    MissionContractBrief,
    MissionChainStatus,
    MissionEndlessStatus,
    MissionCompleteNotice,
    ContractCompleteNotice,
    EndlessStartedNotice,
    MissionExpiredNotice,
    RampNotice,
    ExplosionNotice,
    ServiceSprayNotice,
    ServiceStashNotice,
    WeaponFists,
    WeaponPistol,
    WeaponReloading,
    WeaponFistsHint,
    WeaponPistolHint,
    WeaponRifle,
    WeaponRifleHint,
    RegionDowntown,
    RegionIndustrial,
    RegionResidential,
    RegionWaterfront,
    RegionPark,
    RegionBeach,
    RegionVillage,
    PromptRepair,
    PromptAmmo,
    PromptWheel,
    PromptHijack,
    RowInvertMouseY,
    HintRowInvertMouseY,
    CreditsThanks,
    ActLabel,
    MissionLabel,
    ContractShort,
    CountryIran,
    CountryRussia,
    Campaign1Name,
    Campaign1Brief,
    Campaign1Outro,
    Campaign2Name,
    Campaign2Brief,
    Campaign2Outro,
    Campaign3Name,
    Campaign3Brief,
    Campaign3Outro,
    Campaign4Name,
    Campaign4Brief,
    Campaign4Outro,
    Campaign5Name,
    Campaign5Brief,
    Campaign5Outro,
    Campaign6Name,
    Campaign6Brief,
    Campaign6Outro,
    Campaign7Name,
    Campaign7Brief,
    Campaign7Outro,
    Campaign8Name,
    Campaign8Brief,
    Campaign8Outro,
    Campaign9Name,
    Campaign9Brief,
    Campaign9Outro,
    ControlsBody,
    CreditsBody,
    NoticeSaved,
    NoticeSaveFailed,
    NoticeLoadFailed,
    NoticeLoaded,
    NoticeRespawn,
    NoticeGraphicsQuality,
    NoticeGraphicsPerformance,
    NoticeLanguageChanged,
    NoticeCarStolen,
    Wanted0,
    Wanted1,
    Wanted2,
    Wanted3,
    Wanted4,
    Wanted5,
    Wanted6,
    EventEscape,
    EventClean,
    EventSpeed,
    EventDoneCredits,
    EventDoneHealth,
    EventDoneHealthFull,
    EventFailed,
    EventTimeLeft,
}

impl Message {
    /// Полный список ключей — для тестов покрытия перевода.
    pub const ALL: [Message; 177] = [
        Message::MenuNewGame,
        Message::MenuLoadGame,
        Message::MenuSettings,
        Message::MenuControls,
        Message::MenuCredits,
        Message::MenuQuit,
        Message::MenuContinue,
        Message::MenuSaveGame,
        Message::MenuMainMenu,
        Message::MenuBack,
        Message::HintNewGame,
        Message::HintLoadGame,
        Message::HintSettings,
        Message::HintControls,
        Message::HintCredits,
        Message::HintQuit,
        Message::HintContinue,
        Message::HintSaveGame,
        Message::HintMainMenu,
        Message::HintBack,
        Message::TitlePause,
        Message::TitleSettings,
        Message::TitleControls,
        Message::TitleCredits,
        Message::TitleLanguage,
        Message::SubtitleMain,
        Message::SubtitlePause,
        Message::SubtitleSettings,
        Message::SubtitleLanguage,
        Message::MenuNavHint,
        Message::CreditsLine,
        Message::RowQuality,
        Message::RowBloom,
        Message::RowSensitivity,
        Message::RowTimeOfDay,
        Message::RowShiftLock,
        Message::RowSound,
        Message::RowLanguage,
        Message::HintRowQuality,
        Message::HintRowPerformance,
        Message::HintRowBloom,
        Message::HintRowSensitivity,
        Message::HintRowTimeOfDay,
        Message::HintRowShiftLock,
        Message::HintRowSound,
        Message::HintRowLanguage,
        Message::ValueOn,
        Message::ValueOff,
        Message::ValueQuality,
        Message::ValuePerformance,
        Message::ValueDawn,
        Message::ValueDay,
        Message::ValueEvening,
        Message::ValueNight,
        Message::UpdateBanner,
        Message::UpdateRestarting,
        Message::HudHealth,
        Message::HudCredits,
        Message::HudWounded,
        Message::HudDead,
        Message::HudRouteProgress,
        Message::HudMetersToGoal,
        Message::HudSpeedUnit,
        Message::HudModeOnFoot,
        Message::HudModeDriving,
        Message::HudPeriodDawn,
        Message::HudPeriodDay,
        Message::HudPeriodEvening,
        Message::HudPeriodNight,
        Message::PromptEnterCar,
        Message::PromptExitCar,
        Message::PromptSlowDown,
        Message::PromptWalkToCar,
        Message::PromptPaused,
        Message::HelpLine,
        Message::ShiftLockHudOn,
        Message::MissionDeliveryName,
        Message::MissionDeliveryBrief,
        Message::MissionHeistName,
        Message::MissionHeistBrief,
        Message::MissionRaidName,
        Message::MissionRaidBrief,
        Message::MissionFinaleName,
        Message::MissionFinaleBrief,
        Message::MissionNightName,
        Message::MissionNightBrief,
        Message::MissionContractName,
        Message::MissionContractBrief,
        Message::MissionChainStatus,
        Message::MissionEndlessStatus,
        Message::MissionCompleteNotice,
        Message::ContractCompleteNotice,
        Message::EndlessStartedNotice,
        Message::MissionExpiredNotice,
        Message::RampNotice,
        Message::ExplosionNotice,
        Message::ServiceSprayNotice,
        Message::ServiceStashNotice,
        Message::WeaponFists,
        Message::WeaponPistol,
        Message::WeaponReloading,
        Message::WeaponFistsHint,
        Message::WeaponPistolHint,
        Message::WeaponRifle,
        Message::WeaponRifleHint,
        Message::RegionDowntown,
        Message::RegionIndustrial,
        Message::RegionResidential,
        Message::RegionWaterfront,
        Message::RegionPark,
        Message::RegionBeach,
        Message::RegionVillage,
        Message::PromptRepair,
        Message::PromptAmmo,
        Message::PromptWheel,
        Message::PromptHijack,
        Message::RowInvertMouseY,
        Message::HintRowInvertMouseY,
        Message::CreditsThanks,
        Message::ActLabel,
        Message::MissionLabel,
        Message::ContractShort,
        Message::CountryIran,
        Message::CountryRussia,
        Message::Campaign1Name,
        Message::Campaign1Brief,
        Message::Campaign1Outro,
        Message::Campaign2Name,
        Message::Campaign2Brief,
        Message::Campaign2Outro,
        Message::Campaign3Name,
        Message::Campaign3Brief,
        Message::Campaign3Outro,
        Message::Campaign4Name,
        Message::Campaign4Brief,
        Message::Campaign4Outro,
        Message::Campaign5Name,
        Message::Campaign5Brief,
        Message::Campaign5Outro,
        Message::Campaign6Name,
        Message::Campaign6Brief,
        Message::Campaign6Outro,
        Message::Campaign7Name,
        Message::Campaign7Brief,
        Message::Campaign7Outro,
        Message::Campaign8Name,
        Message::Campaign8Brief,
        Message::Campaign8Outro,
        Message::Campaign9Name,
        Message::Campaign9Brief,
        Message::Campaign9Outro,
        Message::ControlsBody,
        Message::CreditsBody,
        Message::NoticeSaved,
        Message::NoticeSaveFailed,
        Message::NoticeLoadFailed,
        Message::NoticeLoaded,
        Message::NoticeRespawn,
        Message::NoticeGraphicsQuality,
        Message::NoticeGraphicsPerformance,
        Message::NoticeLanguageChanged,
        Message::NoticeCarStolen,
        Message::Wanted0,
        Message::Wanted1,
        Message::Wanted2,
        Message::Wanted3,
        Message::Wanted4,
        Message::Wanted5,
        Message::Wanted6,
        Message::EventEscape,
        Message::EventClean,
        Message::EventSpeed,
        Message::EventDoneCredits,
        Message::EventDoneHealth,
        Message::EventDoneHealthFull,
        Message::EventFailed,
        Message::EventTimeLeft,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_has_translation_in_both_languages() {
        for key in Message::ALL {
            for language in Language::ALL {
                let text = language.t(key);
                assert!(!text.is_empty(), "{language:?} {key:?} is empty");
            }
        }
    }

    #[test]
    fn inviz_country_is_iran_in_every_language() {
        assert_eq!(Language::Russian.t(Message::CountryIran), "Иран");
        assert_eq!(Language::English.t(Message::CountryIran), "Iran");
        assert_eq!(Language::Persian.t(Message::CountryIran), "ایران");
    }

    #[test]
    fn persian_and_russian_texts_differ_for_content_messages() {
        let mut same = 0;
        for key in Message::ALL {
            if Language::Russian.t(key) == Language::Persian.t(key) {
                same += 1;
            }
        }
        assert!(same <= 3, "too many untranslated messages: {same}");
    }

    #[test]
    fn language_codes_round_trip() {
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), Some(language));
        }
        assert_eq!(Language::from_code("FA"), Some(Language::Persian));
        assert_eq!(Language::from_code("فارسی"), Some(Language::Persian));
        assert_eq!(Language::from_code("de"), None);
        assert_eq!(Language::default(), Language::English);
    }

    #[test]
    fn native_names_are_stable() {
        assert_eq!(Language::Russian.native_name(), "Русский (Russian)");
        assert_eq!(Language::English.native_name(), "English");
        assert_eq!(Language::Persian.native_name(), "فارسی (Persian)");
        assert!(Language::Persian.is_rtl());
        assert!(!Language::Russian.is_rtl());
    }

    #[test]
    fn default_language_is_english() {
        // При первом запуске (без файла выбора языка) игра общается по-английски.
        assert_eq!(Language::default(), Language::English);
        assert_eq!(Language::ALL[0], Language::English);
    }
}
