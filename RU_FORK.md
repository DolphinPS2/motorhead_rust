# Полная техническая документация и карта проекта: motorhead_rust (ru-fork v0.11.0)

> **Статус проекта:** Релиз `v0.11.0` собран, проверен и опубликован (Windows + Linux).
> **Назначение файла:** Исчерпывающая карта архитектуры, путей, конфигов и команд сборки для мгновенного продолжения работы без повторного анализа репозитория.

---

## 1. Окружение и ключевые директории
- **GitHub репозиторий:** `https://github.com` (ветка `main`, тег `v0.11.0`)
- **Корень проекта:** `/run/media/dolphin/SeaGate/motorhead_rust`
- **Рабочая сборка с игрой:** `/run/media/dolphin/SeaGate/motorhead_rust/dist/motorhead-v0.11.0-linux-x64`
- **Все собранные релизы (8 пакетов):** `/run/media/dolphin/SeaGate/motorhead_rust/dist/releases`
- **Пользовательский конфиг (Linux):** `~/.config/motorhead-rust/` (`theme_idx.txt`, `lang.txt`)
- **Пользовательский конфиг (Windows):** `%APPDATA%\motorhead-rust\` (`theme_idx.txt`, `lang.txt`)
- **Системная интеграция (Linux):**
  - Пусковой скрипт: `~/.local/bin/motorhead-rust`
  - Ярлыки меню: `~/.local/share/applications/motorhead-rust.desktop` (и `motorhead-launcher.desktop` с `StartupWMClass=motorhead-launcher`)
  - Иконки: `~/.local/share/icons/hicolor/scalable/apps/motorhead-rust.svg` и `256x256/apps/motorhead-rust.png`

---

## 2. Полная карта исходного кода (где что находится)

### А. Графический лаунчер (`egui` / `eframe`)
- `launcher/src/main.rs` — точка входа лаунчера, передача иконки окна `look::icon()`.
- `launcher/src/skins.rs` — **12 фирменных тем** «Cinema 3D Pro / Hi-Fi Console» (`SKINS: [Skin; 12]`) с гоночными подзаголовками.
- `launcher/src/flag.rs` — анимация **3D-флага в шашечку** (`flag::draw`) с расчётом нормалей, светотени и бликов.
- `launcher/src/look.rs` — рендер интерфейса лаунчера, перелив заголовков, масштабирование кнопок, генерация иконки `64x64` (`pub fn icon()`), сохранение `theme_idx.txt`.
- `crates/launcher/src/i18n.rs` — словарь двуязычной локализации **RU / EN** (`Lang`, `TABS`, `UI`, `OPTIONS`).
- `crates/launcher/src/lib.rs` — логика вкладок (`ИГРА`, `НАСТРОЙКИ`, `О ПРОЕКТЕ`), кнопка переключения языка `ЯЗЫК: RU / LANG: EN` (пишет `lang.txt`), привязка Wayland `with_app_id("motorhead-rust")`.

### Б. Движок игры и внутриигровой интерфейс (`crates/win32` + `src`)
- `crates/win32/src/platform/opt_theme.rs` — единый провайдер палитр (`0..11`, 1:1 с `skins.rs`) и словаря **RU / EN** (`tr()`, `is_en()`, `current()`), поддерживающий `APPDATA` (Windows) и `XDG_CONFIG_HOME` / `~/.config` (Linux).
- `crates/win32/src/platform/options.rs` — внутриигровое меню **F10** в стиле «Cinema 3D Pro» с динамическим масштабированием **1x..4x HiDPI** (`set_screen_height`), TrueType-шрифтами (`Segoe UI` на Windows, `NotoSans` на Linux), финишной шашечкой и синхронизацией темы и языка.
- `crates/win32/src/platform/window.rs` — передача высоты окна в `options::set_screen_height` и динамический расчёт размера буфера оверлея (`640*sc x 480*sc`).
- `crates/win32/src/splash.rs` + `crates/win32/src/run.rs` + `crates/win32/src/setup.rs` — стартовый экран запуска с TrueType-текстом, шашечкой и синхронизацией активного скина и языка.
- `src/frames.rs`, `src/wide.rs`, `src/pad.rs` — русские описания настроек и подсказок порта Motorhead.

### В. Системный трей, графика и упаковка (`compat/` и `snap/`)
- `motorhead-tray.py` — системный трей на `PySide6` (Single Instance Lock на порту `47831`, отрисовка иконки-флага через `QPainter`, проверка обновлений через GitHub API).
- `snap/gui/motorhead-rust.svg` & `compat/motorhead-rust.png` — векторная и `256x256` PNG иконки (гоночный флаг на карбоновом щите).
- `snap/snapcraft.yaml` & `snap/gui/motorhead-rust.desktop` — конфигурация Snap (`base: core24`, `confinement: strict`, `unity7`, `opengl`, `wayland`, `x11`).
- `compat/windows_installer.iss` — скрипт Windows-установщика **Inno Setup 6** (`motorhead-rust-0.11.0-windows-setup.exe`).
- `compat/build_releases.sh` — скрипт локальной сборки Linux-пакетов в `dist/releases/`.
- `compat/launcher.sh` — универсальный скрипт запуска для дистрибутивов (с автосозданием `venv` для `PySide6`).
- `.github/workflows/build.yml` — облачный CI/CD для сборки **Windows `.exe` установщика и `.zip`** и их автоматической загрузки в релиз по тегу `v*`.

---

## 3. Таблица индексов 12 тем (`theme_idx.txt` 1:1 по всему проекту)

| Индекс | Название (RU) | Название (EN) | Основной акцент |
| :--- | :--- | :--- | :--- |
| `0` | **ЯНТАРЬ** | AMBER | Тёплый янтарно-золотой (`#FFA000`) |
| `1` | **ОРЕХ** | WALNUT | Тёмное дерево и кремовый (`#FFCC80`) |
| `2` | **СЕРЕБРО** | SILVER | Светлый металлик и графит (`#1C2530` / `#FFB300`) |
| `3` | **ТИТАН** | TITANIUM | Холодный титановый серый (`#90A4AE`) |
| `4` | **ГРАФИТ** | GRAPHITE | Тёмный графит и коралл (`#FF7043`) |
| `5` | **НОЧЬ** | MIDNIGHT | Глубокий ночной и голубой (`#40C4FF`) |
| `6` | **КАРБОН** | CARBON | Карбон и неон-бирюза (`#00E5FF`) |
| `7` | **ЗОЛОТО** | GOLD | Чёрный и классическое золото (`#D4AF37`) |
| `8` | **РУБИН** | RUBY | Бордовый и рубиновый (`#E57373`) |
| `9` | **ИЗУМРУД** | EMERALD | Тёмно-зелёный и неон (`#00E676`) |
| `10` | **САПФИР** | SAPPHIRE | Глубокий синий и лазурь (`#40C4FF`) |
| `11` | **АМЕТИСТ** | AMETHYST | Тёмно-фиолетовый и неон (`#E040FB`) |

---

## 4. Локальная проверка целостности файлов
