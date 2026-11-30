# Neon Frontier
Компактная оригинальная 3D action-driving игра с открытым городом для Windows 11, на Rust 1.100+ и Bevy 0.20.1.
## Windows-проверки
Windows-проверка #276 прошла на SHA `bf9f5450b267809a0c3984050d29d9ebed8c93b7` (30 ноября 2026): форматирование, тесты с ECS diagnostics, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 980 214 байт, SHA-256 `b64a4d7cc655569338090ec7886be6f9e9606e013d1f8d4c3ec0f8afe5903748`.
Windows-проверка #277 прошла на актуальном `main`, SHA `ab26252a28b403102fc4082ee6f7a00203db2824` (30 ноября 2026): форматирование, тесты с ECS diagnostics, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 980 214 байта, digest артефакта SHA-256 `c4e0ac47aea3885e8ad1646db3a936cfc0929ff0e170a473c7f322b17873047e`.
Windows #278 прошёл на `main`, SHA `13a42c5bdd9fe3f87badb7a3ce8e889fecca8936` (30 ноября 2026): форматирование, тесты с ECS diagnostics, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 980 214 байта, SHA-256 `3710fe68d6e0bd36e632cbdbd12b7c2c02a2f7fdba1d3f83187c325625a8fffa`.
Windows-проверка #281 успешно прошла на `main`, SHA `a720b97e507ac51f7e208441d4a710a7874974f1` (30 ноября 2026): форматирование, ECS-тесты, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 980 214 байт, SHA-256 `79933dfb250323f8fd2e7b659734cfe037b5adabe93c9047df6100a41dcfbc54`.
Windows #282 успешно прошёл на текущем `main`, SHA `0d3b1ca8998962c77b2cbc316a17c94051a30075` (30 ноября 2026): форматирование, ECS-тесты, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 976 687 байт, digest артефакта SHA-256 `8c2850d931b774b575adac755a905573b01d1d58a479fde1239ed26f8bb71ae2`.
Windows #283 успешно прошёл на `main`, SHA `1d627f6d4a4c41dd4c457dcfad310729c933f70d` (30 ноября 2026): форматирование, ECS-тесты, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 976 687 байт, SHA-256 `3a7677be85486ec1dc19e0209ceee8b276fe0ebce14dace0edbd212d06b03c42`.
Windows #284 успешно прошёл на актуальном `main`, SHA `f84604b51b7443daecd669e272894dff76cb1cc1` (30 ноября 2026): форматирование, ECS-тесты, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 976 688 байт, SHA-256 `0097a39d1dcb49189cf6c53319d0069a49b570e7bcff38cb0dbde410acd0b37d`.
Windows #285 успешно прошёл на `main`, SHA `11f67098201903885534a6874e6f67d14552be9b` (30 ноября 2026): форматирование, ECS-тесты, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 976 687 байт, SHA-256 `8eaab8dbcac24a46d72805e8ebb7ae3b03af3b16fade3f748cbceae1d291946e`.
Windows #287 прошёл на `main`, SHA `fb47fd8855466a95f878cc912025df7d7ee34e4d` (30 ноября 2026): форматирование, ECS-тесты, release-сборка, десятисекундный startup smoke и загрузка EXE. Артефакт `neon-frontier-windows-x64`: 29 976 684 байта, digest SHA-256 `3d2b91968885d7baf2508189bd8e73ec8947b1d544dbdfbdc9685012155b8455`. В этом коммите добавлена регрессионная проверка соответствия A/D направлению движения и виду с камеры.
Windows #288 успешно прошёл форматирование, ECS-тесты, release-сборку, десятисекундный startup smoke и загрузку EXE на `main`, SHA `67055da797bd32c22504e3e1ad8febb06c5b2b47`. Артефакт `neon-frontier-windows-x64`: 29 976 682 байта, digest SHA-256 `8b82e1b5f2e6eba340786ae793335c57b00c8bd8963c5c393314df9baf00467e`.
Windows #289 успешно прошёл те же проверки на актуальном `main`, SHA `aa633f2782c26ba7293bc3d5e70ec6651d53d2c2`. Артефакт `neon-frontier-windows-x64`: 29 976 237 байт, digest SHA-256 `a53fe38a55c841e12808b19bb96f7b6f8163118d03b1b08fd353ce9c3e199d36`. В текущем коде направление модели совпадает с движением, а регрессионные тесты проверяют руление A/D и передние/задние огни.
Windows #290 успешно прошёл форматирование, ECS-тесты, release-сборку, десятисекундный startup smoke и загрузку EXE на точном актуальном `main`, SHA `e411d1c1157dff166bd53caa12e81389c6db8548`. Артефакт `neon-frontier-windows-x64`: 29 976 236 байт, SHA-256 `2e08dbff982a6070a2a7fce70afdf8f3c313003d865126875bce8fd796030dae`.
Windows-проверки #271 на `dec6ad5a4f3a83e1d1ef62aaab5403047dc5e578`, #272 на `f583557a9c307e7607a4293cb438a680270828ab` и #273 на `0b4f27f6183d6a00f764dd6c17dbb0c982ae1634` завершились ошибкой. В #273 GitHub указал две annotations. Исправленный код проверен успешным #274 на `e223d53cddbc81f66470b22ec684cf58ec442ae2`; #275 прошёл на тогдашнем актуальном `main` после документирования, а #276 и #277 подтвердили последующие версии `main`.
Автоматический startup smoke подтверждает запуск процесса, но не ручной игровой прогон на Windows 11, качество изображения или FPS на RTX 3050.
## Состояние игры
Согласно `TODO.md`, закрыты все 25 игровых требований. В игре есть пешее управление и автомобиль, русский HUD, процедурный город, трафик и жители, полиция с шестью уровнями розыска, городские события, сохранения `NEON_FRONTIER_SAVE_V1`, северный пляж с береговыми ограничениями, центральный парк и разнообразные размеры кварталов.
За рулём W — газ, S — тормоз, A — влево, D — вправо; передние фары и задние фонари находятся на противоположных концах автомобиля. F2 переключает режим качества и производительности, F5/F9 сохраняют и загружают игру.
Ручная проверка текущей сборки не подтверждена. В отчёте о #260 владелец отмечал движение игрока, машин и людей по воде, слишком маленький пляж, инверсию A/D и расположение огней; на актуальном EXE из #290 эти сценарии ещё нужно проверить вручную.
## Структура симуляции города
`src/city_life/sim.rs` (7 170 байт) оркестрирует тик; traffic-specific helpers перенесены в `src/city_life/sim_traffic.rs` (10 078 байт). 12 регрессионных тестов вынесены в `src/city_life/sim_tests.rs` (14 413 байт). Вызовы идут в порядке трафик → пешеходы → полиция, после чего формируется снимок мира. Логика выделена в `sim_traffic.rs`, `sim_pedestrians.rs` и `sim_police.rs`. Совместимый мост `src/city_life/base/sim.rs` включает исходный модуль и реэкспортирует используемый родительским модулем ресурс поиска полиции.
Вынос тестов выполнен после #278 и проверен #281; перенос traffic helpers выполнен отдельным коммитом и прошёл форматирование, ECS-тесты, release-сборку, startup smoke и загрузку EXE в Windows #282. Windows #284 подтвердил тогдашнюю версию `main` после выноса traffic helpers. Windows #285 также прошёл на точном `main` `11f67098201903885534a6874e6f67d14552be9b`; #288 и #289 подтвердили последующие сборки `main`.
## Сборка и тесты
На Windows 11 нужны Rust 1.100+, Cargo, MSVC C++ Build Tools и Windows SDK.
```powershell
cargo fmt --all -- --check
cargo test --release --features bevy/debug
cargo build --release --features bevy/debug
cargo run --release
```
## Документы проекта
- [FEATURES.md](FEATURES.md) — реализованные функции.
- [TODO.md](TODO.md) — игровые функции и их статус.
- [CHECKS.md](CHECKS.md) — автоматические и ручные проверки.
- [ENGINEERING.md](ENGINEERING.md) — структура кода и инженерные задачи.
- [PROJECT_STATE.md](PROJECT_STATE.md) — текущие решения и открытая работа.
