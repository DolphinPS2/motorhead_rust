//! A launcher for a game recompiled with recomp, in egui: it installs the game from a CD image,
//! shows the port's settings (the pages of `Game::options`, outside the game: what they save
//! in the registry), backs up saves and starts the game. What it does is the same for every
//! game; how it looks is the game's own (`Look`).
//!
//! A game's launcher is a program of its own next to the game's (`launcher/` in the template):
//!
//! ```ignore
//! fn main() -> launcher::eframe::Result {
//!     launcher::run(launcher::Launcher::new(&mygame::GAME, look::MyLook, "mygame"))
//! }
//! ```
//!
//! Its files: `launcher.cfg` (the CD image chosen) and `backups/` next to it; the game files are
//! where the game looks for them (`win32::setup::root`).

pub mod i18n;
pub mod look;
mod saves;

pub use eframe::{self, egui};
pub use look::{Lang, Look, Plain};

use eframe::egui::{ComboBox, RichText, Sense, vec2};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, Sender, channel};
use win32::Game;
use win32::platform::dinput;
use win32::platform::options::{Bound, Kind, Page};

/// A tab of the game's own (its tools): drawn with the launcher's look; what it returns goes to
/// the status line.
pub struct Tab {
    pub title: &'static str,
    pub ui: Box<dyn FnMut(&mut egui::Ui, &dyn Look) -> Option<String>>,
}

/// What a game's launcher is made of.
pub struct Launcher {
    pub game: &'static dyn Game,
    pub look: Box<dyn Look>,
    /// the game's program next to the launcher, without ".exe": "fcop"
    pub program: &'static str,
    /// shown in the header: the launcher crate's `env!("CARGO_PKG_VERSION")`
    pub version: &'static str,
    pub icon: Option<egui::IconData>,
    /// the game's own tabs, after the launcher's
    pub tabs: Vec<Tab>,
}

impl Launcher {
    pub fn new(game: &'static dyn Game, look: impl Look + 'static, program: &'static str) -> Launcher {
        Launcher {
            game,
            look: Box::new(look),
            program,
            version: "",
            icon: None,
            tabs: Vec::new(),
        }
    }
}

/// Open the launcher's window; returns when it is closed.
fn xdg_cfg() -> PathBuf {
    let b = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_CONFIG_HOME")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    let d = b.join("motorhead-rust");
    let _ = std::fs::create_dir_all(&d);
    d
}
fn load_lang() -> Lang {
    if std::fs::read_to_string(xdg_cfg().join("lang.txt")).unwrap_or_default().trim().eq_ignore_ascii_case("EN") { Lang::En } else { Lang::Ru }
}
fn save_lang(l: Lang) { let _ = std::fs::write(xdg_cfg().join("lang.txt"), l.code()); }
fn tr_tab(t: &str, l: Lang) -> String { i18n::tr(t, l) }
fn _unused_tr_tab(t: &'static str, l: Lang) -> &'static str {
    if l == Lang::Ru { return t; }
    match t { "Игра" => "Game", "Графика" | "Видео" => "Video", "Звук" | "Аудио" => "Audio", "Управление" => "Controls", "Геймпад" => "Gamepad", "Руль" => "Wheel", "Сохранения" => "Saves", _ => t }
}

fn tr_opt(t: &str, l: Lang) -> String { return i18n::tr(t, l); }
fn _unused_tr_opt(t: &str, l: Lang) -> String {
    if l == Lang::Ru { return t.to_string(); }
    match t {
        "Полный экран" => "Fullscreen", "Разрешение" => "Resolution", "Сглаживание" => "Anti-aliasing",
        "Текстуры" => "Textures", "Счётчик FPS" => "FPS counter", "Широкий экран" => "Widescreen",
        "HUD по краям" => "HUD at the edges", "Размер HUD" => "HUD size", "Вертикальная синхронизация" => "Vsync",
        "Лимит кадров" => "Frame limit", "Вкл" => "On", "Выкл" => "Off", "Авто" => "Auto",
        "Экран" => "Display", "Без лимита" => "Unlimited", "Слабая" => "Light", "Средняя" => "Medium", "Полная" => "Full",
        "Чётче" => "Sharper", "Ещё чётче" => "Much sharper", "Макс. чёткость" => "Sharpest",
        "Анизотропная 16x" => "Anisotropic 16x", "Анизотропная 8x" => "Anisotropic 8x", "Анизотропная 4x" => "Anisotropic 4x",
        "Поворот руля" => "Wheel steering", "Педаль газа" => "Wheel gas", "Педаль тормоза" => "Wheel brake",
        _ => t,
    }.to_string()
}

pub fn run(l: Launcher) -> eframe::Result {
    win32::game::set(l.game);
    let (size, min) = l.look.window_size();
    let mut viewport = egui::ViewportBuilder::default().with_app_id("motorhead-rust")
        .with_title(format!("{} — Лаунчер", win32::game::id().title))
        .with_inner_size(size)
        .with_min_inner_size(min);
    if let Some(icon) = l.icon.clone() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "launcher",
        options,
        Box::new(|cc| {
            if let Some(bytes) = ["/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/noto/NotoSans-Regular.ttf", "/usr/share/fonts/TTF/LiberationSans-Regular.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf"].iter().find_map(|f| std::fs::read(f).ok()) {
                let mut fonts = egui::FontDefinitions::default();
                fonts.font_data.insert("cyrillic".to_owned(), egui::FontData::from_owned(bytes).into());
                fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "cyrillic".to_owned());
                fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "cyrillic".to_owned());
                cc.egui_ctx.set_fonts(fonts);
            }
            l.look.install(&cc.egui_ctx);
            Ok(Box::new(App::new(l, &cc.egui_ctx)))
        }),
    )
}

/// The game folder the game is (or will be) set up in, where its settings are saved.
fn settings_dir() -> PathBuf {
    win32::setup::root().join(win32::game::id().folder)
}

/// The launcher's folder: its settings, its backups and the game's program.
fn home() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// What a task on its own thread reports.
enum Msg {
    Progress(String),
    /// a task ended well
    Done(String),
    Failed(String),
    /// the game is set up: its EXE
    Installed(PathBuf),
    Launched,
    /// a CD image found next to the launcher or in game_files
    Found(PathBuf),
}

struct Status {
    text: String,
    error: bool,
}

struct App {
    l: Launcher,
    lang: Lang,
    tab: usize,
    settings: saves::Settings,
    /// the game's EXE, when it is set up
    exe: Option<PathBuf>,
    /// `Game::options` without what needs the running game (also before the game is set up:
    /// they are saved into the game folder, made for them)
    pages: Vec<Page>,
    backups: Vec<String>,
    backup: usize,
    status: Status,
    busy: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
    /// the restore waiting for the player's yes
    ask_restore: bool,
    /// a binding or wheel row waiting for the pads: page, row, the pad controls held when it
    /// began (a binding takes a control pressed since)
    capture: Option<(usize, usize, u32)>,
}

impl App {
    fn new(l: Launcher, ctx: &egui::Context) -> App {
        let (tx, rx) = channel();
        let lang = load_lang();
        let mut app = App {
            l,
            lang,
            tab: 0,
            settings: saves::Settings::load(&home()),
            exe: None,
            pages: Vec::new(),
            backups: Vec::new(),
            backup: 0,
            status: Status {
                text: match lang { Lang::Ru => "Готово к запуску.", Lang::En => "Ready to launch." }.into(),
                error: false,
            },
            busy: false,
            tx,
            rx,
            ctx: ctx.clone(),
            ask_restore: false,
            capture: None,
        };
        match win32::setup::installed(&win32::setup::root()) {
            Some(exe) => app.installed(exe),
            // the settings before the first start: in the folder the game will be set up in
            None => {
                win32::platform::set_game_dir(settings_dir());
            }
        }
        app.pages = app
            .l
            .game
            .options()
            .into_iter()
            .map(|mut p| {
                p.rows.retain(|r| !r.run_only);
                p
            })
            .filter(|p| !p.rows.is_empty())
            .collect();
        app.refresh_backups();
        if app.exe.is_none() && app.settings.image.is_empty() {
            let (tx, ctx) = (app.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                if let Some(p) = win32::setup::found_image(&win32::setup::root()) {
                    let _ = tx.send(Msg::Found(p));
                    ctx.request_repaint();
                }
            });
        }
        app
    }

    /// The game is set up: its settings are its folder's registry (when the launcher started
    /// before the game was set up, the folder was named already: the same one).
    fn installed(&mut self, exe: PathBuf) {
        let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
        win32::platform::set_game_dir(dir);
        self.exe = Some(exe);
    }

    fn game_dir(&self) -> Option<PathBuf> {
        Some(self.exe.as_ref()?.parent()?.to_path_buf())
    }

    fn say(&mut self, text: impl Into<String>, error: bool) {
        self.status = Status {
            text: text.into(),
            error,
        };
    }

    fn refresh_backups(&mut self) {
        self.backups = saves::list(&home().join(saves::BACKUP_DIR));
        self.backup = self.backup.min(self.backups.len().saturating_sub(1));
    }

    fn save_settings(&mut self) {
        if let Err(e) = self.settings.save(&home()) {
            self.say(format!("Не удалось сохранить настройки лаунчера: {e}"), true);
        }
    }

    /// Set the game up from the chosen image on a thread of its own; then start it with `play`.
    fn install(&mut self, play: bool) {
        self.save_settings();
        self.busy = true;
        self.say(match self.lang { Lang::Ru => "Установка игры...", Lang::En => "Installing game..." }, false);
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        let image = PathBuf::from(self.settings.image.trim());
        let program = self.program();
        let exe = self.exe.clone();
        std::thread::spawn(move || {
            let send = |m: Msg| {
                let _ = tx.send(m);
                ctx.request_repaint();
            };
            let result = (|| {
                let exe = match exe {
                    Some(exe) => exe,
                    None => {
                        if image.as_os_str().is_empty() {
                            return Err("Сначала выберите образ диска игры.".to_string());
                        }
                        let (tx, ctx) = (tx.clone(), ctx.clone());
                        win32::splash::set_listener(Some(Box::new(move |t: &str| {
                            let _ = tx.send(Msg::Progress(t.to_string()));
                            ctx.request_repaint();
                        })));
                        let exe = win32::setup::install_image(&image, &win32::setup::root());
                        win32::splash::set_listener(None);
                        let exe = exe?;
                        send(Msg::Installed(exe.clone()));
                        exe
                    }
                };
                if play {
                    if !program.is_file() {
                        return Err(format!("Не найден исполняемый файл игры: {}", program.display()));
                    }
                    Command::new(&program)
                        .arg(&exe)
                        .spawn()
                        .map_err(|e| format!("Не удалось запустить {}: {e}", program.display()))?;
                    send(Msg::Launched);
                } else {
                    send(Msg::Done("Игра успешно установлена.".into()));
                }
                Ok(())
            })();
            if let Err(e) = result {
                send(Msg::Failed(e));
            }
        });
    }

    fn program(&self) -> PathBuf {
        home().join(format!("{}{}", self.l.program, std::env::consts::EXE_SUFFIX))
    }

    fn messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Progress(t) => self.say(t, false),
                Msg::Done(t) => {
                    self.say(t, false);
                    self.busy = false;
                }
                Msg::Failed(t) => {
                    self.say(t, true);
                    self.busy = false;
                }
                Msg::Installed(exe) => self.installed(exe),
                Msg::Launched => {
                    // the game runs on its own: the launcher's work is done
                    self.busy = false;
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Msg::Found(p) => {
                    if self.settings.image.is_empty() {
                        self.settings.image = p.display().to_string();
                    }
                }
            }
        }
    }

    /// The tabs: the game, the settings' pages, saves, the game's own.
    fn titles(&self) -> Vec<String> {
        let mut v = vec![tr_tab("Игра", self.lang)];
        v.extend(self.pages.iter().map(|p| tr_tab(p.title, self.lang)));
        v.push(tr_tab("Сохранения", self.lang));
        v.extend(self.l.tabs.iter().map(|t| tr_tab(t.title, self.lang)));
        v
    }

    fn game_tab(&mut self, ui: &mut egui::Ui) {
        let mut install = false;
        let look = &*self.l.look;
        look.section(ui, match self.lang { Lang::Ru => "Установка", Lang::En => "Installation" });
        match self.game_dir() {
            Some(dir) => look.note(ui, &match self.lang { Lang::Ru => format!("Установлено в {}", dir.display()), Lang::En => format!("Installed in {}", dir.display()) }),
            None => {
                look.note(ui, &i18n::tr("Образ диска игры (.cue с файлами .bin, .iso, .bin, .img, .mdf): игра и музыка распакуются при первом запуске, сам образ не изменяется.", self.lang));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.settings.image)
                            .desired_width(ui.available_width() - 120.0)
                            .hint_text(match self.lang { Lang::Ru => "Образ не выбран", Lang::En => "No disc image selected" }),
                    );
                    if look.button(ui, match self.lang { Lang::Ru => "Обзор", Lang::En => "Browse" }).clicked()
                        && let Some(p) = rfd::FileDialog::new()
                            .add_filter("Образ диска", &["cue", "iso", "bin", "img", "mdf"])
                            .pick_file()
                    {
                        self.settings.image = p.display().to_string();
                    }
                });
                if look.button(ui, match self.lang { Lang::Ru => "Установить", Lang::En => "Install" }).clicked() {
                    install = true;
                }
            }
        }
        ui.add_space(6.0);
        look.section(ui, match self.lang { Lang::Ru => "Папка игры", Lang::En => "Game folder" });
        if look.button(ui, match self.lang { Lang::Ru => "Открыть папку", Lang::En => "Open folder" }).clicked() {
            let dir = self.game_dir().unwrap_or_else(win32::setup::root);
            if let Err(e) = open_folder(&dir) {
                self.say(format!("Не удалось открыть {}: {e}", dir.display()), true);
            }
        }
        if install {
            self.install(false);
        }
    }

    fn page_tab(&mut self, ui: &mut egui::Ui, k: usize) {
        let look = &*self.l.look;
        let display = ui.ctx().input(|i| {
            let ppp = i.pixels_per_point;
            i.viewport().monitor_size.map_or((1920, 1080), |s| ((s.x * ppp) as u32, (s.y * ppp) as u32))
        });
        let page = &self.pages[k];
        let mut error = None;
        look.section(ui, &tr_tab(page.title, self.lang));
        look.note(ui, &i18n::tr("Изменения сохраняются сразу и применяются при запуске. Наведите курсор на пункт для подсказки.", self.lang));
        // a row waiting for the pads: they are read at every frame
        let mut capture = self.capture.filter(|c| c.0 == k);
        if capture.is_some() {
            dinput::poll_outside();
            ui.ctx().request_repaint();
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (i, row) in page.rows.iter().enumerate() {
                let waiting = capture.is_some_and(|c| c.1 == i);
                match &row.kind {
                    Kind::Bind(text, bind, clear) => {
                        if let Some((_, _, before)) = capture.filter(|_| waiting) {
                            let held = dinput::held();
                            let new = held & !before;
                            if new != 0 {
                                bind(Bound::Pad(new.trailing_zeros()));
                                capture = None;
                            } else {
                                // a control let go counts when pressed again
                                capture = Some((k, i, before & held));
                            }
                        }
                        let waiting = capture.is_some_and(|c| c.1 == i);
                        let shown = if waiting { i18n::tr("Нажмите кнопку или отклоните стик...", self.lang) } else { text() };
                        match binding_row(look, ui, self.lang, row.name, row.note, shown, waiting, "Добавить") {
                            Some(true) if waiting => capture = None,
                            Some(true) => {
                                dinput::poll_outside();
                                capture = Some((k, i, dinput::held()));
                            }
                            Some(false) => clear(),
                            None => {}
                        }
                        continue;
                    }
                    Kind::Learn(text, learned, clear) => {
                        if waiting && let Some(a) = dinput::learned() {
                            learned(a);
                            capture = None;
                        }
                        let waiting = capture.is_some_and(|c| c.1 == i);
                        let shown = if waiting { i18n::tr("Поверните...", self.lang) } else { text() };
                        match binding_row(look, ui, self.lang, row.name, row.note, shown, waiting, "Назначить") {
                            Some(true) if waiting => {
                                dinput::learn_stop();
                                capture = None;
                            }
                            Some(true) => {
                                dinput::poll_outside();
                                dinput::learn_start();
                                capture = Some((k, i, 0));
                            }
                            Some(false) => clear(),
                            None => {}
                        }
                        continue;
                    }
                    _ => {}
                }
                let Some((choices, cur)) = row.saved_choices(display) else { continue };
                ui.horizontal(|ui| {
                    let (rect, label) = ui.allocate_exact_size(vec2(240.0, 26.0), Sense::hover());
                    ui.painter().text(
                        rect.left_center(),
                        egui::Align2::LEFT_CENTER,
                        &tr_opt(row.name, self.lang),
                        egui::TextStyle::Body.resolve(ui.style()),
                        ui.visuals().text_color(),
                    );
                    if !row.note.is_empty() {
                        label.on_hover_text(i18n::tr(row.note, self.lang));
                    }
                    let mut chosen = cur;
                    let shown = tr_opt(choices.get(cur).map(String::as_str).unwrap_or_default(), self.lang);
                    ComboBox::from_id_salt((k, i)).selected_text(shown).show_ui(ui, |ui| {
                        for (n, text) in choices.iter().enumerate() {
                            ui.selectable_value(&mut chosen, n, tr_opt(text, self.lang));
                        }
                    });
                    if chosen != cur {
                        // not set up yet: the game folder is made for the settings
                        match std::fs::create_dir_all(win32::platform::game_dir()) {
                            Ok(()) => row.choose_saved(chosen, display),
                            Err(e) => error = Some(format!("Не удалось создать {}: {e}", win32::platform::game_dir().display())),
                        }
                    }
                });
            }
        });
        if let Some(e) = error {
            self.say(e, true);
        }
        if self.capture.is_some_and(|c| c.0 == k) || capture.is_some() {
            self.capture = capture;
        }
    }

    fn saves_tab(&mut self, ui: &mut egui::Ui) {
        let look = &*self.l.look;
        look.section(ui, match self.lang { Lang::Ru => "Резервные копии", Lang::En => "Backups" });
        look.note(ui, &match self.lang { Lang::Ru => format!("Сохранения и настройки хранятся в {} рядом с лаунчером. Сначала закройте игру.", saves::BACKUP_DIR), Lang::En => format!("Saves and settings are stored in {} next to the launcher. Close the game first.", saves::BACKUP_DIR) });
        let Some(game) = self.game_dir() else {
            look.note(ui, match self.lang { Lang::Ru => "Игра ещё не установлена.", Lang::En => "Game is not installed yet." });
            return;
        };
        if look.button(ui, match self.lang { Lang::Ru => "Создать копию", Lang::En => "Create backup" }).clicked() {
            let r = saves::backup(&game, &home().join(saves::BACKUP_DIR), &saves::save_files());
            match r {
                Ok(p) => self.say(format!("Копия создана: {}", p.file_name().unwrap_or_default().to_string_lossy()), false),
                Err(e) => self.say(format!("Ошибка резервного копирования: {e}"), true),
            }
            self.refresh_backups();
            self.backup = 0;
        }
        let look = &*self.l.look;
        ui.horizontal(|ui| {
            let shown = self.backups.get(self.backup).cloned().unwrap_or_else(|| match self.lang { Lang::Ru => "Копий пока нет", Lang::En => "No backups yet" }.into());
            ComboBox::from_id_salt("backups").selected_text(shown).width(300.0).show_ui(ui, |ui| {
                for (i, name) in self.backups.iter().enumerate() {
                    ui.selectable_value(&mut self.backup, i, name);
                }
            });
            ui.add_enabled_ui(!self.backups.is_empty(), |ui| {
                if look.button(ui, match self.lang { Lang::Ru => "Восстановить", Lang::En => "Restore" }).clicked() {
                    self.ask_restore = true;
                }
            });
        });
    }

    fn restore(&mut self) {
        let (Some(game), Some(name)) = (self.game_dir(), self.backups.get(self.backup).cloned()) else { return };
        let r = saves::restore(&home().join(saves::BACKUP_DIR), &name, &game, &saves::save_files());
        match r {
            // the settings shown were read before (the registry is read once)
            Ok(n) => self.say(format!("Восстановлено файлов: {n} (старые предварительно сохранены). Перезапустите лаунчер для обновления настроек."), false),
            Err(e) => self.say(format!("Ошибка восстановления: {e}"), true),
        }
        self.refresh_backups();
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if !self.ask_restore {
            return;
        }
        let look = &*self.l.look;
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("restore")).frame(look.dialog_frame(ctx)).show(ctx, |ui| {
            ui.set_width(400.0);
            look.dialog_title(ui, match self.lang { Lang::Ru => "Подтверждение", Lang::En => "Confirmation" });
            ui.add_space(8.0);
            ui.label(i18n::tr("Сначала закройте игру. Восстановить эту резервную копию? Текущие файлы будут предварительно сохранены.", self.lang));
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if look.big_button(ui, match self.lang { Lang::Ru => "Да", Lang::En => "Yes" }, vec2(100.0, 32.0), true).clicked() {
                    answer = Some(true);
                }
                if look.big_button(ui, match self.lang { Lang::Ru => "Нет", Lang::En => "No" }, vec2(100.0, 32.0), false).clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = Some(false);
        }
        if let Some(yes) = answer {
            self.ask_restore = false;
            if yes {
                self.restore();
            }
        }
    }
}

fn open_folder(dir: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(dir).spawn().map(drop)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.messages();
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.busy {
                // installing: closing waits for it
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.say("Пожалуйста, дождитесь завершения операции.", false);
            } else {
                self.save_settings();
            }
        }
        let full = ui.max_rect();
        self.l.look.background(ui.painter(), full);
        let inner = full.shrink2(vec2(20.0, 14.0));
        let titles = self.titles();
        self.tab = self.tab.min(titles.len() - 1);
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.add_enabled_ui(!self.busy, |ui| {
                if self.l.look.header(ui, win32::game::id().title, self.l.version, self.lang) { self.lang = self.lang.toggle(); save_lang(self.lang); }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let n = titles.len() as f32;
                    let w = ((ui.available_width() - 8.0 * (n - 1.0)) / n).min(165.0);
                    for (i, t) in titles.iter().enumerate() {
                        if self.l.look.tab(ui, t, vec2(w, 30.0), self.tab == i).clicked() {
                            self.tab = i;
                        }
                    }
                });
                ui.add_space(10.0);
                let rect = egui::Rect::from_min_max(ui.cursor().min, egui::pos2(inner.right(), inner.bottom() - 54.0));
                self.l.look.panel(ui.painter(), rect);
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(20.0, 14.0))), |ui| {
                    let pages = self.pages.len();
                    match self.tab {
                        0 => self.game_tab(ui),
                        k if k <= pages => self.page_tab(ui, k - 1),
                        k if k == pages + 1 => self.saves_tab(ui),
                        k => {
                            let look = &*self.l.look;
                            if let Some(t) = self.l.tabs.get_mut(k - pages - 2)
                                && let Some(text) = (t.ui)(ui, look)
                            {
                                self.status = Status { text, error: false };
                            }
                        }
                    }
                });
            });
            let bottom = egui::Rect::from_min_max(egui::pos2(inner.left(), inner.bottom() - 38.0), inner.max);
            ui.scope_builder(egui::UiBuilder::new().max_rect(bottom), |ui| {
                ui.horizontal(|ui| {
                    if self.busy {
                        ui.spinner();
                    }
                    let mut text = RichText::new(&self.status.text);
                    if self.status.error {
                        text = text.color(self.l.look.error_colour());
                    }
                    ui.label(text);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(!self.busy, |ui| {
                            if self.l.look.big_button(ui, match self.lang { Lang::Ru => "Играть", Lang::En => "Play" }, vec2(140.0, 38.0), true).clicked() {
                                self.install(true);
                            }
                        });
                    });
                });
            });
        });
        self.dialogs(&ctx);
    }
}

/// A binding or wheel row: its name, what is bound, a button to bind (`act`; while `waiting`:
/// Cancel) and Clear. Some(true): the first clicked, Some(false): Clear.
fn binding_row(
    look: &dyn Look,
    ui: &mut egui::Ui,
    lang: Lang,
    name: &str,
    note: &str,
    shown: String,
    waiting: bool,
    act: &str,
) -> Option<bool> {
    let mut out = None;
    ui.horizontal(|ui| {
        let (rect, label) = ui.allocate_exact_size(vec2(240.0, 26.0), Sense::hover());
        ui.painter().text(
            rect.left_center(),
            egui::Align2::LEFT_CENTER,
            &i18n::tr(name, lang),
            egui::TextStyle::Body.resolve(ui.style()),
            ui.visuals().text_color(),
        );
        if !note.is_empty() {
            label.on_hover_text(i18n::tr(note, lang));
        }
        let (rect, _) = ui.allocate_exact_size(vec2(220.0, 26.0), Sense::hover());
        ui.painter().text(
            rect.left_center(),
            egui::Align2::LEFT_CENTER,
            shown,
            egui::TextStyle::Body.resolve(ui.style()),
            ui.visuals().text_color(),
        );
        if look.button(ui, &i18n::tr(if waiting { "Отмена" } else { act }, lang)).clicked() {
            out = Some(true);
        }
        if !waiting && look.button(ui, &i18n::tr("Очистить", lang)).clicked() {
            out = Some(false);
        }
    });
    out
}
