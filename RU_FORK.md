# Документация проекта: motorhead_rust (ru-fork v0.11.0)

## 1. Общая информация и архитектура
- **Репозиторий форка:** DolphinPS2/motorhead_rust
- **Локальный путь:** /run/media/dolphin/SeaGate/motorhead_rust
- **Оболочка разработчика:** fish (CachyOS / Arch-based)

### Карта исходников проекта
- `src/` — нативный движок и настройки Motorhead (`frames.rs`, `wide.rs`, `pad.rs`).
- `crates/win32/` — слой совместимости Win32/OpenGL:
  - `crates/win32/src/platform/options.rs` + `window.rs` — внутриигровое меню **F10** в стиле «Cinema 3D Pro» с динамическим масштабированием **1x..4x HiDPI** (до 1920×1440 / 2560×1920), TrueType-шрифтом `NotoSans` с полной кириллицей и финишной шашечкой.
  - `crates/win32/src/splash.rs` + `run.rs` + `setup.rs` — стартовый экран запуска на TrueType (без пиксельных вопросиков) в едином карбоново-неоновом стиле.
- `launcher/` и `crates/launcher/` — графический лаунчер на `egui`:
  - `crates/launcher/src/i18n.rs` — модульный двуязычный словарь (**RU / EN**) по блокам (`TABS`, `UI`, `OPTIONS`).
  - `launcher/src/skins.rs` — 12 фирменных тем «Cinema 3D Pro / Hi-Fi Console» с гоночными подзаголовками.
  - `launcher/src/flag.rs` — 3D-анимация развевающегося финишного флага со светотенью и перспективой.
  - `launcher/src/look.rs` — отрисовка интерфейса, посимвольный перелив текста, плавное масштабирование кнопок и XDG-конфиги (`~/.config/motorhead-rust/lang.txt`, `theme_idx.txt`).
- `motorhead-tray.py` — системный трей на PySide6 (Single Instance Lock, QPainter-иконка, автообновление через GitHub Releases API).
- `compat/` и `snap/` — кросс-дистрибутивная упаковка:
  - `compat/launcher.sh` — обёртка с автосозданием `venv` для `PySide6`.
  - `compat/install_universal.sh` — локальный GUI/CLI установщик.
  - `compat/build_releases.sh` — локальная сборка релизов в `dist/releases/` (`.tar.gz`, `.deb`, `.pkg.tar.zst`, `.AppImage`, `.run`, `-gui-installer.tar.gz`).
  - `snap/snapcraft.yaml` — манифест Snap (`base: core24`, `confinement: strict`).

## 2. Команды сборки и упаковки
- **Игра:** `cargo build --release` -> `target/release/motorhead`
- **Лаунчер:** `cargo build --release --manifest-path launcher/Cargo.toml` -> `launcher/target/release/motorhead-launcher`
- **Локальная сборка всех релизных пакетов:** `bash compat/build_releases.sh` -> `dist/releases/`
