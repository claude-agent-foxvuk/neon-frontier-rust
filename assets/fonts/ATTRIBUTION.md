# Шрифты интерфейса

Оба шрифта — из проекта Noto Fonts, лицензия SIL Open Font License 1.1
(https://openfontlicense.org). Шрифты встроены в игру через `include_bytes!`
и регистрируются как два общих `Handle<Font>` (`Res<UiFonts>`), чтобы
шрифтовые атласы GPU оставались строго ограниченными.

- `NotoSans-Regular.ttf` — Noto Sans (Latin + Cyrillic), источник:
  https://github.com/notofonts/noto-fonts/tree/main/hinted/ttf/NotoSans
- `NotoSansArabic-Regular.ttf` — Noto Sans Arabic (Persian/Arabic), источник:
  https://github.com/notofonts/noto-fonts/tree/main/hinted/ttf/NotoSansArabic
