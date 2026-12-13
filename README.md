# Motorhead (1998) — Нативный порт на Rust (RU / EN)

<p align="center">
  <a href="https://github.com/DolphinPS2/motorhead_rust/releases/download/v0.11.0/motorhead-rust-0.11.0-windows-setup.exe"><img src="https://img.shields.io/badge/Download-Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Download Windows"/></a>
  <a href="https://github.com/DolphinPS2/motorhead_rust/releases/download/v0.11.0/motorhead-rust-0.11.0-linux.run"><img src="https://img.shields.io/badge/Download-Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Download Linux"/></a>
  <a href="https://github.com/DolphinPS2/motorhead_rust/releases/tag/v0.11.0#user-content-assets-list"><img src="https://img.shields.io/badge/All-Releases-2ea44f?style=for-the-badge&logo=github&logoColor=white" alt="Releases"/></a>
</p>

![Motorhead Launcher](docs/screenshots/bridge.png)


Нативный порт культовой аркадной гонки **Motorhead** (1998, Digital Illusions CE / Gremlin) на Rust (`recomp_kit`) для современных **Linux** и **Windows** с полным русским и английским интерфейсом.

## Что нового в русской сборке (`v0.11.0`)
- **Графический лаунчер (RU / EN):**
  - **12 фирменных тем оформления** («Cinema 3D Pro / Hi-Fi Console») с живым переключением и сохранением выбора.
  - **Объёмный 3D-флаг** со светотенью, посимвольный перелив текста и единые иконки гоночного флага для окна, трея и меню приложений.
  - **Двуязычность (RU / EN):** мгновенное переключение языка всего интерфейса одной кнопкой (`ЯЗЫК: RU` / `LANG: EN`).
- **Единый стиль и HiDPI внутри игры:**
  - **Внутриигровое меню F10** с динамическим масштабированием **1x..4x HiDPI** под разрешение экрана, чётким TrueType-шрифтом `NotoSans` (полная кириллица) и автосинхронизацией выбранной темы и языка лаунчера.
  - **Стартовый экран запуска** в едином карбоново-неоновом стиле.
- **Системный трей (`PySide6`):** сворачивание в трей и проверка новых релизов в 1 клик.
- **Технические улучшения порта:** нативное 2K/4K разрешение, широкий экран (Widescreen), до 240 FPS, современная поддержка геймпадов (аналоговые стики и курки), исправление бликов и бездисковый запуск после первой установки.

## Скачать и установить

Все готовые установщики доступны на странице **[Releases](https://github.com)**:

### Linux
- **Ubuntu / Debian / Linux Mint:**
  ```bash
  sudo apt install ./motorhead-rust_0.11.0_amd64.deb
  ```
- **Arch Linux / CachyOS / Manjaro:**
  ```bash
  sudo pacman -U motorhead-rust-0.11.0-1-x86_64.pkg.tar.zst
  ```
- **Snap (Ubuntu / универсальный):**
  ```bash
  sudo snap install --dangerous motorhead-rust_0.11.0_amd64.snap
  ```
- **Универсальный установщик в 1 клик (`.run`):**
  ```bash
  chmod +x motorhead-rust-0.11.0-linux.run && ./motorhead-rust-0.11.0-linux.run
  ```
- **Портативный архив:** распакуйте `motorhead-v0.11.0-linux-x64.tar.gz` и запустите `./motorhead-launcher`.

### Windows
- **Установщик Windows:** скачайте и запустите `motorhead-rust-0.11.0-windows-setup.exe` (создаёт ярлыки в меню «Пуск» и на Рабочем столе).
- **Портативная версия:** распакуйте `motorhead-v0.11.0-windows-x64.zip` и запустите `motorhead-launcher.exe`.

## Как начать играть (файлы оригинальной игры)
Сама игра не входит в состав репозитория — при первом запуске лаунчера укажите образ вашего диска с игрой (`.cue` + `.bin`):
1. Лаунчер автоматически распакует ресурсы в `game_files/Motorhead`, видеоролики в `game_files/Movies` и сконвертирует аудиотреки CD в Ogg Vorbis (`game_files/Music`).
2. После первой установки образ диска больше не требуется.

## Управление
- **F10** — открыть/закрыть внутриигровое меню настроек (в любой момент, даже во время гонки).
- **Alt + Enter** — переключение полноэкранного режима.
- **F12** — счётчик FPS.
- **Геймпад (Xbox / DualSense / XInput):** левый стик — руль, `RT`/`LT` — газ/тормоз, `RB`/`LB` — передачи, `A` — ручник, `B` — сигнал, `Y` — вид назад, `X` — смена камеры.

## Лицензия
Код порта распространяется под лицензией **MIT** (см. `LICENSE`). Оригинальные ресурсы игры принадлежат их правообладателям.

---

## English Overview

Native Rust port of the 1998 arcade racer **Motorhead** for Linux and Windows with a bilingual RU/EN launcher, 12 color themes, an animated 3D checkered flag, a HiDPI F10 settings overlay, and a system tray helper.

### Quick Install
- **Ubuntu / Debian:** `sudo apt install ./motorhead-rust_0.11.0_amd64.deb`
- **Arch / CachyOS:** `sudo pacman -U motorhead-rust-0.11.0-1-x86_64.pkg.tar.zst`
- **Snap:** `sudo snap install --dangerous motorhead-rust_0.11.0_amd64.snap`
- **Linux 1-Click Installer:** `chmod +x motorhead-rust-0.11.0-linux.run && ./motorhead-rust-0.11.0-linux.run`
- **Windows:** run `motorhead-rust-0.11.0-windows-setup.exe` or extract `motorhead-v0.11.0-windows-x64.zip`.

### Controls & Setup
- On first launch, select your original disc image (`.cue` + `.bin`) to extract game assets and Ogg audio tracks into `game_files/`.
- **F10:** open settings overlay | **Alt+Enter:** toggle fullscreen | **F12:** FPS counter.
