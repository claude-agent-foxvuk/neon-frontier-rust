# Neon Frontier — рабочие заметки

## Источник правды
- **GitHub — бэкап и источник истины:** <https://github.com/claude-agent-foxvuk/neon-frontier-rust>. Перед крупными волнами делать `git fetch` и сравнивать историю (`git log`, `git show <sha>`): в ней видно, что добавлялось и что убиралось.
- Локальный HEAD часто отстаёт: коммитить поверх `origin/main` (`git reset --soft origin/main` + точечный `git add`), **никогда** не добавлять `target/`.
- Имена коммитов — старый стиль: `feat:`/`fix:`/`polish:` + английский список изменений через запятую (`..., ..., and ...`). Коммиты создаёт и называет агент; пушит владелец.

## Урок про VRAM (важно)
- Причина OOM с чёрным экраном — **страницы `FontAtlasSet`** от системного стека шрифтов (45 безымянных 512×512), а НЕ анимации графики. Лечение: два общих `Res<UiFonts>` (Noto Sans + Noto Sans Arabic в `assets/fonts`), `FONT_STEPS 12–28`, без `system_font_discovery`. **Не откатывать.**
- Анимация общих `StandardMaterial` (эмиссия, uv_transform, альфа) с троттлингом ≤10 Гц безопасна: она не создаёт текстур. Регрессию охраняет `update_systems_never_grow_gpu_asset_counts`.
- Бюджет текстур ≤ 19 закреплён тестами — новые текстуры только после пересчёта бюджета.

## Мир и коллизии
- Твёрдые объекты окружения — только через `StaticProp { body, kind }`; публикатор `publish_static_collision_bodies` раздаёт их и в `TrafficBodies` (движение игрока), и в потоковый реестр `set_prop_collision_bodies` — оттуда их видят LOS полиции, коллизии симуляций и спавн жителей. Новый проп автоматически становится укрытием и препятствием для всех систем.

## Качество (гейты каждой волны)
- `cargo fmt --all -- --check` — чисто.
- `cargo clippy --release --features bevy/debug --all-targets` — 0 замечаний (идиомы bevy закрыты crate-level allow в `src/main.rs` с комментарием; новые линты не добавлять).
- `cargo test --release --features bevy/debug` — 0 предупреждений компилятора и тестов, все тесты зелёные (итог — в `CHECKS.md`).
- Обновлять `CHECKS.md` (запись с датой и цифрами), `FEATURES.md`, `TODO.md`.

## Восстановление окружения песочницы
- `/home/user/workspace/setup-env.sh` — rustup (тулчейн **1.101.0**, компоненты rustfmt + clippy + rust-analyzer) + заготовки pkg-config + `cargo fetch`. Песочница сбрасывается на каждом новом ходе пользователя.
- Версии на 2026-12-24: rustc/cargo 1.101.0, clippy 0.1.101, rustdoc 1.101.0, rustfmt 1.101.0-stable, rustup 1.29.2; **bevy 0.20.1 — уже последняя** (проверено по crates.io: max_version = 0.20.1), миграций не требуется.

## Коммуникация
- ТЗ больше не приходят извне: если задача неоднозначна — уточнять у владельца сразу, не гадать.
