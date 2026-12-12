# Документация проекта и карта файлов: motorhead_rust (ru-fork v0.11.0)

> **Памятка для продолжения разработки:** при следующих доработках сразу опираться на эту карту файлов, индексы тем и правила сборки без повторного поиска по репозиторию.

## 1. Окружение и репозитории
- **GitHub форк:** `https://github.com` (ветка `main`)
- **Корень проекта:** `/run/media/dolphin/SeaGate/motorhead_rust`
- **Рабочая сборка с игрой:** `/run/media/dolphin/SeaGate/motorhead_rust/dist/motorhead-v0.11.0-linux-x64`
- **Готовые релизные пакеты:** `/run/media/dolphin/SeaGate/motorhead_rust/dist/releases`
- **Образ диска (оригинал):** `/home/dolphin/Загрузки/scan_0001_PNG/motorhead.cue`
- **Оболочка:** `fish` (CachyOS / Arch Linux) — правки вносить короткими атомарными Python-скриптами без многострочных разрывов.

## 2. Точная карта всех рабочих файлов (где что лежит)

### Графический лаунчер (`egui` / `eframe`)
- `launcher/src/main.rs` — точка входа лаунчера, установка иконки окна `look::icon()`.
- `launcher/src/skins.rs` — 12 фирменных тем «Cinema 3D Pro / Hi-Fi Console» (`SKINS: [Skin; 12]`) с гоночными подзаголовками.
- `launcher/src/flag.rs` — 3D-анимация развевающегося финишного флага в правом нижнем углу панели (`flag::draw`).
- `launcher/src/look.rs` — рендер UI лаунчера, посимвольный перелив текста, масштабирование кнопок, иконка `64x64` (`pub fn icon()`), сохранение `theme_idx.txt` в `~/.config/motorhead-rust/`.
- `crates/launcher/src/i18n.rs` — модульный словарь локализации **RU / EN** (`Lang`, `TABS`, `UI`, `OPTIONS`).
- `crates/launcher/src/lib.rs` — логика вкладок, переключатель языка `ЯЗЫК: RU / LANG: EN` (сохраняет `lang.txt`), привязка Wayland `app_id("motorhead-rust")`.

### Движок и внутриигровой интерфейс (`crates/win32` + `src`)
- `crates/win32/src/platform/opt_theme.rs` — единый провайдер палитр (`0..11`, 1:1 с `skins.rs`) и словаря **RU / EN** (`tr()`, `is_en()`, `current()`) из `~/.config/motorhead-rust/`.
- `crates/win32/src/platform/options.rs` — внутриигровое меню **F10** в стиле «Cinema 3D Pro» с динамическим масштабированием **1x..4x HiDPI** (`set_screen_height`), TrueType-шрифтом `NotoSans`, финишной шашечкой и синхронизацией темы/языка.
- `crates/win32/src/platform/window.rs` — передача высоты окна в `options::set_screen_height` и автоопределение размера буфера оверлея (`640*sc x 480*sc`).
- `crates/win32/src/splash.rs` + `crates/win32/src/run.rs` + `crates/win32/src/setup.rs` — стартовый экран запуска на TrueType (`NotoSans`) с финишной шашечкой, синхронизацией темы и языка (`RU` / `EN`).
- `src/frames.rs`, `src/wide.rs`, `src/pad.rs` — русские названия настроек и подсказок самого порта Motorhead.

### Системный трей, иконки и ярлыки
- `motorhead-tray.py` — системный трей на `PySide6` (Single Instance Lock на порту `47831`, иконка-флаг через `QPainter`, проверка обновлений через GitHub Releases API).
- `snap/gui/motorhead-rust.svg` & `compat/motorhead-rust.png` — векторная и `256x256` PNG иконки (гоночный флаг на карбоновом щите).
- `~/.local/bin/motorhead-rust` — системный пусковой скрипт (запускает `motorhead-tray.py` из `dist/motorhead-v0.11.0-linux-x64`).
- `~/.local/share/applications/motorhead-rust.desktop` (+ `motorhead-launcher.desktop`) — ярлык меню приложений с `StartupWMClass=motorhead-launcher`.
- `~/.config/motorhead-rust/theme_idx.txt` и `lang.txt` — общий конфиг активной темы (`0..11`) и языка (`RU` / `EN`).

### Сборка и упаковка релизов (`compat/` и `snap/`)
- `compat/build_releases.sh` — локальная сборка всех 5 пакетов в `dist/releases/` (`.tar.gz`, `.deb`, `.pkg.tar.zst`, `.run`, `-gui-installer.tar.gz`).
- `compat/launcher.sh` — универсальная обёртка для дистрибутивов (с автосозданием `venv` для `PySide6`).
- `compat/install_universal.sh` — локальный GUI/CLI установщик (`zenity` / `kdialog` / терминал).
- `compat/motorhead-rust.desktop` & `compat/motorhead-rust.appdata.xml` — метаданные для пакетов.
- `snap/snapcraft.yaml` — манифест Snap (`base: core24`, `confinement: strict`).

## 3. Таблица индексов 12 тем (`theme_idx.txt` 1:1 в лаунчере, сплэше и F10)
`0`: ЯНТАРЬ | `1`: ОРЕХ | `2`: СЕРЕБРО | `3`: ТИТАН | `4`: ГРАФИТ | `5`: НОЧЬ | `6`: КАРБОН | `7`: ЗОЛОТО | `8`: РУБИН | `9`: ИЗУМРУД | `10`: САПФИР | `11`: АМЕТИСТ

## 4. Быстрые команды пересборки
- **Пересборка игры (`motorhead`):**
  `cargo build --release && cp target/release/motorhead dist/motorhead-v0.11.0-linux-x64/motorhead`
- **Пересборка лаунчера (`motorhead-launcher`):**
  `cargo build --release --manifest-path launcher/Cargo.toml && cp launcher/target/release/motorhead-launcher dist/motorhead-v0.11.0-linux-x64/motorhead-launcher`
- **Пересборка всех релизных пакетов:**
  `bash compat/build_releases.sh`
