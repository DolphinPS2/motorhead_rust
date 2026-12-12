//! The port's own settings menu (`Game::options_key`, F10): pages of rows the game gives
//! (`Game::options`), drawn into the window's overlay over the game in the style of the
//! dialogs (`dialog::draw`). While it is open the game stands still: `window::pump` waits in
//! it and the guest's clock is put back to where it was when it opened. The game gets none of
//! the input but keys and buttons going up. Changes are used at once and saved.
//!
//! Keys: Up / Down choose a row, Left / Right change it, Enter / Space the next choice,
//! Page Up / Page Down (or Tab) the page, Escape or the menu's key close it. The mouse: a click
//! on a page's tab turns to it; on a value's left half back, else on. A binding row (`bind`)
//! waits after Enter or a click for the key (or pad control, `pad`) to bind; Escape gives up,
//! Delete or Backspace unbinds. A page longer than the panel scrolls, in smaller text.

use super::dialog::font::{FIRST, GLYPHS};
use std::sync::atomic::{AtomicI32, Ordering};
static HD_SCALE: AtomicI32 = AtomicI32::new(3);
pub fn set_screen_height(h: u32) {
    let sc = ((h as f32 / 480.0).round() as i32).clamp(1, 4);
    HD_SCALE.store(sc, Ordering::Relaxed);
}
fn hd() -> i32 { HD_SCALE.load(Ordering::Relaxed) }
const OV_W: i32 = 640;
const OV_H: i32 = 480;
use super::window::Input;
use super::{display, glide, stats};

/// One page of the menu (a tab).
pub struct Page {
    pub title: &'static str,
    pub rows: Vec<Row>,
}

/// One row: its name, a note shown while it is chosen, and what it changes.
///
/// The launcher shows the rows too, outside the game (`saved_choices`, `choose_saved`): a row's
/// functions then only have the registry (no window, no guest memory, no pads). A row that
/// needs the running game is `run_only`.
pub struct Row {
    pub name: &'static str,
    pub note: &'static str,
    pub kind: Kind,
    /// only in the game's own menu, not in the launcher
    pub run_only: bool,
}

pub enum Kind {
    /// the choices' texts and the one in effect; use the one at an index (and save it)
    Choice(Box<dyn Fn() -> (Vec<String>, usize)>, Box<dyn Fn(usize)>),
    /// the window: borderless fullscreen or not (done by the window)
    Fullscreen,
    /// the window's size and the resolution drawn at (done by the window)
    WindowSize,
    /// a binding: its text, bind what was pressed, unbind
    Bind(Box<dyn Fn() -> String>, Box<dyn Fn(Bound)>, Box<dyn Fn()>),
    /// a wheel's control, learned by moving it (`dinput::learned`): its text, take it, unbind
    Learn(
        Box<dyn Fn() -> String>,
        Box<dyn Fn(super::dinput::WheelAxis)>,
        Box<dyn Fn()>,
    ),
}

/// What a binding row gets: a key (its DirectInput code) or a pad control (the game's
/// numbering, as `pad` gets it).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bound {
    Key(u8),
    Pad(u32),
}

impl Row {
    pub fn choice(
        name: &'static str,
        note: &'static str,
        get: impl Fn() -> (Vec<String>, usize) + 'static,
        set: impl Fn(usize) + 'static,
    ) -> Row {
        Row {
            name,
            note,
            kind: Kind::Choice(Box::new(get), Box::new(set)),
            run_only: false,
        }
    }

    /// A binding: `text` shows it, `bind` adds what was pressed, `clear` removes all.
    pub fn bind(
        name: &'static str,
        note: &'static str,
        text: impl Fn() -> String + 'static,
        bind: impl Fn(Bound) + 'static,
        clear: impl Fn() + 'static,
    ) -> Row {
        Row {
            name,
            note,
            kind: Kind::Bind(Box::new(text), Box::new(bind), Box::new(clear)),
            run_only: false,
        }
    }

    /// A wheel's control, learned (`Kind::Learn`): in the game and the launcher (both read
    /// the pads).
    pub fn learn(
        name: &'static str,
        note: &'static str,
        text: impl Fn() -> String + 'static,
        learned: impl Fn(super::dinput::WheelAxis) + 'static,
        clear: impl Fn() + 'static,
    ) -> Row {
        Row {
            name,
            note,
            kind: Kind::Learn(Box::new(text), Box::new(learned), Box::new(clear)),
            run_only: false,
        }
    }

    /// Off / On.
    pub fn on_off(
        name: &'static str,
        note: &'static str,
        get: impl Fn() -> bool + 'static,
        set: impl Fn(bool) + 'static,
    ) -> Row {
        Row::choice(
            name,
            note,
            move || (vec!["Выкл".into(), "Вкл".into()], get() as usize),
            move |k| set(k == 1),
        )
    }
}

impl Row {
    /// Only in the game's own menu (it needs the running game).
    pub fn run_only(mut self) -> Row {
        self.run_only = true;
        self
    }

    /// Outside the game (the launcher): the choices and the one saved, from the registry. None
    /// for a binding or a wheel's control (the launcher binds those itself, by the pads).
    pub fn saved_choices(&self, display: (u32, u32)) -> Option<(Vec<String>, usize)> {
        match &self.kind {
            Kind::Choice(get, _) => Some(get()),
            Kind::Fullscreen => Some((
                vec!["Выкл".into(), "Вкл".into()],
                display::fullscreen() as usize,
            )),
            Kind::WindowSize => Some(size_choices(display)),
            Kind::Bind(..) | Kind::Learn(..) => None,
        }
    }

    /// Outside the game: choice `k` saved (the game takes it at its start).
    pub fn choose_saved(&self, k: usize, display: (u32, u32)) {
        match &self.kind {
            Kind::Choice(_, set) => set(k),
            Kind::Fullscreen => display::remember_fullscreen(k == 1),
            Kind::WindowSize => {
                if let Some(&size) = window_sizes(display).get(k) {
                    display::remember_chosen(size);
                }
            }
            Kind::Bind(..) | Kind::Learn(..) => {}
        }
    }
}

/// The framework's own rows, for a game's display page.
pub fn fullscreen() -> Row {
    Row {
        name: "Полный экран",
        note: "Без рамок на весь экран (также Alt+Enter)",
        kind: Kind::Fullscreen,
        run_only: false,
    }
}

pub fn window_size() -> Row {
    Row {
        name: "Разрешение",
        note: "Размер окна и рендера. Авто: по размеру окна",
        kind: Kind::WindowSize,
        run_only: false,
    }
}

pub fn anti_aliasing() -> Row {
    Row::choice(
        "Сглаживание",
        "Сглаживание краёв (MSAA)",
        || {
            let c = glide::MSAA_CHOICES;
            let text = |n: u32| {
                if n == 0 {
                    "Выкл".into()
                } else {
                    format!("{n}x")
                }
            };
            let cur = c.iter().position(|&n| n == glide::msaa()).unwrap_or(0);
            (c.iter().map(|&n| text(n)).collect(), cur)
        },
        |k| glide::set_msaa(glide::MSAA_CHOICES[k]),
    )
}

pub fn textures() -> Row {
    Row::choice(
        "Текстуры",
        "Фильтрация текстур трассы и машин",
        || {
            let c = glide::FILTER_CHOICES;
            let text = |n: u32| match n {
                0 => "Оригинал".to_string(),
                1 => "Трилинейная".into(),
                n => format!("Анизотропная {n}x"),
            };
            let cur = c.iter().position(|&n| n == glide::filtering()).unwrap_or(0);
            (c.iter().map(|&n| text(n)).collect(), cur)
        },
        |k| glide::set_filtering(glide::FILTER_CHOICES[k]),
    )
}

/// How sharp textures stay in the distance (a mipmap bias, `glide::texture_lod`).
pub fn texture_lod() -> Row {
    Row::choice(
        "Чёткость вдалеке",
        "Резкость дороги вдалеке (только с фильтрацией)",
        || {
            let names = ["Оригинал", "Чётче", "Ещё чётче", "Макс. чёткость"];
            let c = glide::LOD_CHOICES;
            let cur = c.iter().position(|&n| n == glide::texture_lod()).unwrap_or(0);
            (c.iter().map(|&n| names[n as usize].to_string()).collect(), cur)
        },
        |k| glide::set_texture_lod(glide::LOD_CHOICES[k]),
    )
}

/// Added lights screened instead of summed (`glide::SOFT_LIGHTS`).
pub fn soft_lights() -> Row {
    Row::on_off(
        "Мягкие блики",
        "Фары и фонари не засвечивают экран в белое пятно",
        || glide::SOFT_LIGHTS.get(),
        |on| glide::SOFT_LIGHTS.set(on),
    )
}

pub fn frame_rate_display() -> Row {
    Row::on_off(
        "Счётчик FPS",
        "Счётчик кадров в углу экрана",
        stats::on,
        |on| {
            if on != stats::on() {
                stats::toggle();
            }
        },
    )
}

/// Window sizes offered (those that fit the display): 4:3, then 16:9 (widescreen).
const SIZES: [(u32, u32); 11] = [
    (960, 720),
    (1280, 960),
    (1440, 1080),
    (1600, 1200),
    (1920, 1440),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
];

/// The resolutions the Resolution row offers besides Auto: those of `SIZES` that fit a display
/// of `display`, and the chosen one (a game's own resolution list can show the same).
pub fn resolutions(display: (u32, u32)) -> Vec<(u32, u32)> {
    let mut v: Vec<(u32, u32)> = SIZES
        .iter()
        .copied()
        .filter(|&(w, h)| w <= display.0 && h <= display.1)
        .collect();
    if let Some(cur) = display::chosen().filter(|cur| !v.contains(cur)) {
        v.push(cur);
    }
    v
}

/// The window sizes the Resolution row offers: None (Auto: the window's), then `resolutions`.
pub fn window_sizes(display: (u32, u32)) -> Vec<Option<(u32, u32)>> {
    let mut v = vec![None];
    v.extend(resolutions(display).into_iter().map(Some));
    v
}

/// The window sizes' texts and the one chosen.
fn size_choices(display: (u32, u32)) -> (Vec<String>, usize) {
    let v = window_sizes(display);
    let cur = display::chosen();
    let k = v.iter().position(|&z| z == cur).unwrap_or(0);
    let text = |z: &Option<(u32, u32)>| z.map_or("Авто".into(), |(w, h)| format!("{w}x{h}"));
    (v.iter().map(text).collect(), k)
}

/// What the window does for a change.
pub enum Action {
    Fullscreen(bool),
    /// the window's size (None: as it is, drawn at its size)
    Window(Option<(u32, u32)>),
}

pub struct Menu {
    pages: Vec<Page>,
    page: usize,
    sel: usize,
    /// the row under the mouse
    hot: Option<usize>,
    /// the mouse in overlay pixels
    mouse: (i32, i32),
    /// the display's size (larger window sizes are not offered)
    display: (u32, u32),
    /// the window is fullscreen
    fullscreen: bool,
    /// the first row shown (a long page scrolls)
    top: usize,
    /// the binding row waiting for a key or pad control
    capture: Option<usize>,
}

impl Menu {
    pub fn new(pages: Vec<Page>, display: (u32, u32), fullscreen: bool) -> Menu {
        Menu {
            pages,
            page: 0,
            sel: 0,
            hot: None,
            mouse: (-1, -1),
            display,
            fullscreen,
            top: 0,
            capture: None,
        }
    }

    /// The rows of the page shown, and a Close row after them (its index: `rows.len()`).
    fn rows(&self) -> &[Row] {
        &self.pages[self.page].rows
    }

    fn count(&self) -> usize {
        self.rows().len() + 1
    }

    fn sizes(&self) -> Vec<Option<(u32, u32)>> {
        window_sizes(self.display)
    }

    /// A row's choices and the one in effect.
    fn choices(&self, r: &Row) -> (Vec<String>, usize) {
        match &r.kind {
            Kind::Choice(get, _) => get(),
            Kind::Fullscreen => (vec!["Выкл".into(), "Вкл".into()], self.fullscreen as usize),
            Kind::WindowSize => size_choices(self.display),
            Kind::Bind(..) | Kind::Learn(..) => (Vec::new(), 0),
        }
    }

    /// Move row `k`'s choice by `d` (wrapping) and use it.
    fn change(&mut self, k: usize, d: i32) -> Option<Action> {
        let r = self.rows().get(k)?;
        let (c, i) = self.choices(r);
        if c.is_empty() {
            return None;
        }
        let i = (i as i32 + d).rem_euclid(c.len() as i32) as usize;
        match &r.kind {
            Kind::Choice(_, set) => {
                set(i);
                None
            }
            Kind::Fullscreen => {
                self.fullscreen = i == 1;
                Some(Action::Fullscreen(self.fullscreen))
            }
            Kind::WindowSize => Some(Action::Window(self.sizes()[i])),
            Kind::Bind(..) | Kind::Learn(..) => None,
        }
    }

    /// Enter or a click on row `k`: Close closes, a binding waits for a key, the others go on.
    fn enter(&mut self, k: usize, d: i32, out: &mut Vec<Action>) -> Result<(), ()> {
        self.sel = k;
        match self.rows().get(k).map(|r| &r.kind) {
            None => return Err(()),
            Some(Kind::Bind(..)) => self.capture = Some(k),
            Some(Kind::Learn(..)) => {
                self.capture = Some(k);
                super::dinput::learn_start();
            }
            Some(_) => out.extend(self.change(k, d)),
        }
        Ok(())
    }

    fn unbind(&mut self) {
        match self.rows().get(self.sel).map(|r| &r.kind) {
            Some(Kind::Bind(_, _, clear) | Kind::Learn(_, _, clear)) => clear(),
            _ => {}
        }
    }

    /// Choose row `k` and scroll it into view.
    fn select(&mut self, k: usize) {
        self.sel = k;
        let shown = self.shown();
        if k < self.top {
            self.top = k;
        } else if k >= self.top + shown {
            self.top = k + 1 - shown;
        }
    }

    /// A binding row waits for a key or pad control.
    pub fn capturing(&self) -> bool {
        self.capture.is_some()
    }

    /// A pad control pressed while open: bound when a binding waits for one, else the D-pad
    /// (`Up` `Down` `Left` `Right`), `A` (Enter), `B` (back), `X` (unbind) work the menu.
    pub fn pad(&mut self, control: u32, menu: PadMenu, out: &mut Vec<Action>) -> Result<(), ()> {
        if self.learning() {
            // a wheel control is learned by moving it: its pedals may press the triggers
            // (controls 0, 1), its wheel push a stick's direction, another button gives up
            if control > 1 && control < super::dinput::DIRECTION {
                self.stop_learning();
            }
            return Ok(());
        }
        if let Some(k) = self.capture.take() {
            if let Some(Kind::Bind(_, bind, _)) = self.rows().get(k).map(|r| &r.kind) {
                bind(Bound::Pad(control));
            }
            return Ok(());
        }
        let key = |vk| Input::Key {
            vk,
            scan: 0,
            down: true,
            repeat: false,
        };
        match menu {
            PadMenu::Up => self.input(&key(0x26), out),
            PadMenu::Down => self.input(&key(0x28), out),
            PadMenu::Left => self.input(&key(0x25), out),
            PadMenu::Right => self.input(&key(0x27), out),
            PadMenu::Enter => self.input(&key(0x0d), out),
            PadMenu::Back => Err(()),
            PadMenu::Unbind => {
                self.unbind();
                Ok(())
            }
            PadMenu::PageUp => self.input(&key(0x21), out),
            PadMenu::PageDown => self.input(&key(0x22), out),
            PadMenu::None => Ok(()),
        }
    }

    /// A wheel control's row waits to be learned.
    fn learning(&self) -> bool {
        let row = self.capture.and_then(|k| self.rows().get(k));
        matches!(row.map(|r| &r.kind), Some(Kind::Learn(..)))
    }

    fn stop_learning(&mut self) {
        self.capture = None;
        super::dinput::learn_stop();
    }

    /// While a wheel control's row waits (each pump): the control moved, if any, is taken.
    /// Returns whether it was (the menu is drawn again).
    pub fn learn(&mut self) -> bool {
        if !self.learning() {
            return false;
        }
        let Some(a) = super::dinput::learned() else {
            return false;
        };
        if let Some(Kind::Learn(_, learned, _)) =
            self.capture.take().and_then(|k| self.rows().get(k)).map(|r| &r.kind)
        {
            learned(a);
        }
        true
    }

    fn turn(&mut self, d: i32) {
        self.page = (self.page as i32 + d).rem_euclid(self.pages.len() as i32) as usize;
        self.sel = 0;
        self.top = 0;
        self.hot = None;
        self.capture = None;
    }

    /// Input while open (`Move` in overlay pixels); `Err(())` closes the menu. The actions are
    /// the window's to do.
    pub fn input(&mut self, i: &Input, out: &mut Vec<Action>) -> Result<(), ()> {
        let n = self.count();
        // a wheel control waiting: a key or a click gives up
        if self.learning() {
            if matches!(i, Input::Key { down: true, .. } | Input::Button(_, true)) {
                self.stop_learning();
            }
            return Ok(());
        }
        // a binding waiting: the key goes to it, Escape or a click gives up
        if let Some(k) = self.capture {
            match *i {
                Input::Key {
                    vk,
                    scan,
                    down: true,
                    ..
                } => {
                    self.capture = None;
                    if vk != 0x1b {
                        if let Some(Kind::Bind(_, bind, _)) = self.rows().get(k).map(|r| &r.kind) {
                            bind(Bound::Key(super::dinput::dik(vk, scan)));
                        }
                    }
                }
                Input::Button(_, true) => self.capture = None,
                _ => {}
            }
            return Ok(());
        }
        match *i {
            Input::Key { vk, down: true, .. } => match vk {
                0x1b => return Err(()),
                0x26 => self.select((self.sel + n - 1) % n),
                0x28 => self.select((self.sel + 1) % n),
                0x25 => out.extend(self.change(self.sel, -1)),
                0x27 => out.extend(self.change(self.sel, 1)),
                0x21 => self.turn(-1),
                0x22 | 0x09 => self.turn(1),
                0x0d | 0x20 => return self.enter(self.sel, 1, out),
                0x2e | 0x08 => self.unbind(),
                _ => {}
            },
            Input::Move(x, y) => {
                self.mouse = (x, y);
                self.hot = self.row_at(x, y).map(|(k, _)| k);
            }
            Input::Button(0, true) => {
                let (x, y) = self.mouse;
                if let Some(p) = self.tab_at(x, y) {
                    self.turn(p as i32 - self.page as i32);
                } else if let Some((k, left)) = self.row_at(x, y) {
                    return self.enter(k, if left { -1 } else { 1 }, out);
                }
            }
            // the wheel scrolls a long page, else changes the row's value
            Input::Wheel(w) if self.shown() < n => {
                let most = n - self.shown();
                self.top = (self.top as i32 - w.signum()).clamp(0, most as i32) as usize;
            }
            Input::Wheel(w) => out.extend(self.change(self.sel, w.signum())),
            _ => {}
        }
        Ok(())
    }

    /// The menu as ARGB pixels, `OV_W` x `OV_H`.
    pub fn render(&self, key: &str) -> Vec<u32> {
        let th = super::opt_theme::current();
        
        let mut cv = Canvas {
            px: vec![th.dim; (OV_W * hd() * OV_H * hd()) as usize],
        };
        let p = self.panel();
        cv.fill(p, th.panel);
        for y in p[1]..p[3] { for x in p[0]..p[2] { if (x + y) % 8 == 0 { cv.put(x, y, 0x0c_ffffff); } } }
        cv.frame(p, th.edge);
        cv.fill([p[0], p[1], p[2], p[1] + 3], th.mark);
        cv.fill([p[0], p[3] - 2, p[2], p[3]], th.mark);
        cv.fill([p[0] + 12, p[3] - 52, p[2] - 12, p[3] - 51], th.edge);
        cv.text(p[0] + 14, p[1] + 7, if super::opt_theme::is_en() { "MOTORHEAD // SETTINGS" } else { "MOTORHEAD // НАСТРОЙКИ" }, th.mark, 2);
        for c in 0..18 { for r in 0..2 { if (c + r) % 2 == 0 {
            let col = if c % 4 < 2 { th.mark } else { 0xff00_7a8c };
            cv.fill([p[2] - 14 - (18 - c) * 6, p[1] + 8 + r * 5, p[2] - 14 - (17 - c) * 6, p[1] + 13 + r * 5], col);
        } } }
        for (k, page) in self.pages.iter().enumerate() {
            let t = self.tab(k);
            let on = k == self.page;
            cv.fill(t, if on { th.hot } else { th.cap });
            if on {
                cv.fill([t[0], t[1], t[2], t[1] + 3], th.mark);
                cv.frame(t, th.hi);
            }
            cv.label(t, &super::opt_theme::tr(page.title), if on { th.txt } else { th.off }, 1, 2);
        }
        let rows = self.rows();
        let scale = self.scale();
        for k in 0..self.count() {
            let Some(rr) = self.row_rect(k) else {
                continue;
            };
            let sel = k == self.sel;
            if sel || self.hot == Some(k) {
                cv.fill(rr, if sel { th.hot } else { th.face });
            }
            if sel {
                cv.frame(rr, th.edge);
                cv.fill([rr[0] + 3, rr[1] + 5, rr[0] + 7, rr[3] - 5], th.mark);
            }
            let Some(r) = rows.get(k) else {
                let btn = [(rr[0] + rr[2]) / 2 - 80, rr[1] + 3, (rr[0] + rr[2]) / 2 + 80, rr[3] - 3];
                cv.fill(btn, if sel { th.hot } else { th.cap });
                cv.frame(btn, if sel { th.mark } else { th.edge });
                cv.label(btn, if super::opt_theme::is_en() { "CLOSE" } else { "ЗАКРЫТЬ" }, th.txt, 1, scale);
                continue;
            };
            let v = value_rect(rr);
            cv.fill([v[0] - 6, v[1] + 3, v[2] + 6, v[3] - 3], th.cap);
            cv.frame([v[0] - 6, v[1] + 3, v[2] + 6, v[3] - 3], if sel { th.mark } else { th.edge });
            cv.label([rr[0] + 12, rr[1], rr[2], rr[3]], &super::opt_theme::tr(r.name), th.txt, 0, scale);
            if let Kind::Bind(text, ..) | Kind::Learn(text, ..) = &r.kind {
                if self.capture == Some(k) {
                    let wait = if matches!(r.kind, Kind::Learn(..)) {
                        if super::opt_theme::is_en() { "Move it..." } else { "Отклоните..." }
                    } else {
                        if super::opt_theme::is_en() { "Press..." } else { "Нажмите..." }
                    };
                    cv.label(v, wait, th.mark, 1, scale);
                } else {
                    cv.label(v, &text(), th.txt, 1, scale);
                }
                continue;
            }
            let (c, i) = self.choices(r);
            cv.label(v, "<", th.mark, 0, scale);
            cv.label(v, ">", th.mark, 2, scale);
            if let Some(t) = c.get(i) {
                cv.label(v, &super::opt_theme::tr(t), th.txt, 1, scale);
            }
        }
        // more rows above or below
        if self.top > 0 {
            cv.label(self.list_edge(false), "^", th.mark, 1, 1);
        }
        if self.top + self.shown() < self.count() {
            cv.label(self.list_edge(true), "v", th.mark, 1, 1);
        }
        let note = match rows.get(self.sel) {
            Some(Row {
                kind: Kind::Bind(..),
                note,
                ..
            }) if note.is_empty() => if super::opt_theme::is_en() { "Enter: bind   Delete: clear" } else { "Enter: назначить   Delete: очистить" },
            Some(r) => r.note,
            None => "",
        };
        cv.label([p[0], p[3] - 46, p[2], p[3] - 30], note, th.off, 1, 1);
        let help = if super::opt_theme::is_en() { format!("Arrows: choose and change   PgUp/PgDn: page   {key} or Esc: close") } else { format!("Стрелки: выбор и изменение   PgUp/PgDn: вкладка   {key} или Esc: закрыть") };
        cv.label([p[0], p[3] - 26, p[2], p[3] - 8], &help, th.off, 1, 1);
        cv.px
    }

    // Layout (overlay pixels).

    fn panel(&self) -> [i32; 4] {
        let most = self
            .pages
            .iter()
            .map(|p| p.rows.len() + 1)
            .max()
            .unwrap_or(1) as i32;
        let h = (TOP + most * ROW_H + BOTTOM).min(MAX_H);
        let (x, y) = ((OV_W - th.panel_W) / 2, (OV_H - h) / 2);
        [x, y, x + th.panel_W, y + h]
    }

    /// The page's rows fit at full size.
    fn roomy(&self) -> bool {
        let p = self.panel();
        TOP + self.count() as i32 * ROW_H + BOTTOM <= p[3] - p[1]
    }

    fn row_h(&self) -> i32 {
        if self.roomy() { ROW_H } else { ROW_H_SMALL }
    }

    fn scale(&self) -> i32 {
        if self.roomy() { 2 } else { 1 }
    }

    /// How many rows the panel shows.
    fn shown(&self) -> usize {
        let p = self.panel();
        (((p[3] - p[1] - TOP - BOTTOM) / self.row_h()).max(1) as usize).min(self.count())
    }

    /// Where the marks for more rows go: above the first row shown or below the last.
    fn list_edge(&self, below: bool) -> [i32; 4] {
        let p = self.panel();
        let y = if below {
            p[1] + TOP + self.shown() as i32 * self.row_h()
        } else {
            p[1] + TOP - 9
        };
        [p[0], y, p[2], y + 8]
    }

    fn tab(&self, k: usize) -> [i32; 4] {
        let p = self.panel();
        let n = self.pages.len() as i32;
        let w = (p[2] - p[0] - 4) / n;
        let x = p[0] + 2 + k as i32 * w;
        [x, p[1] + 28, x + w, p[1] + 52]
    }

    /// Row `k`'s rectangle, None when it is scrolled out of view.
    fn row_rect(&self, k: usize) -> Option<[i32; 4]> {
        let at = k.checked_sub(self.top).filter(|&a| a < self.shown())?;
        let p = self.panel();
        let h = self.row_h();
        let y = p[1] + TOP + at as i32 * h;
        Some([p[0] + 10, y, p[2] - 10, y + h - 2])
    }

    fn tab_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.pages.len()).find(|&k| inside(self.tab(k), x, y))
    }

    /// The row at (x, y), and whether it is on the left half of its value.
    fn row_at(&self, x: i32, y: i32) -> Option<(usize, bool)> {
        (0..self.count()).find_map(|k| {
            let r = self.row_rect(k)?;
            let v = value_rect(r);
            inside(r, x, y).then_some((k, x < (v[0] + v[2]) / 2))
        })
    }
}

const th.panel_W: i32 = 620;
const ROW_H: i32 = 32;
const ROW_H_SMALL: i32 = 18;
/// the rows' start below the panel's top (under the tabs), the room under them (notes)
const TOP: i32 = 64;
const BOTTOM: i32 = 60;
/// the tallest panel
const MAX_H: i32 = 486;

/// What a pad control does in the menu (the game's port says which control is which).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PadMenu {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
    Unbind,
    PageUp,
    PageDown,
    None,
}

fn value_rect(r: [i32; 4]) -> [i32; 4] {
    [r[0] + 320, r[1], r[2] - 14, r[3]]
}

fn inside(r: [i32; 4], x: i32, y: i32) -> bool {
    x >= r[0] && x < r[2] && y >= r[1] && y < r[3]
}

fn inset(r: [i32; 4], d: i32) -> [i32; 4] {
    [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
}

const th.dim: u32 = 0xa805_070a;
const th.panel: u32 = 0xf50d_1117;
const th.cap: u32 = 0xff16_1b22;
const th.edge: u32 = 0xff30_363d;
const th.hi: u32 = 0xff00_e5ff;
const th.face: u32 = 0xff1c_222b;
const th.hot: u32 = 0xff13_2d38;
const th.txt: u32 = 0xfff5_f7fa;
const th.off: u32 = 0xff8b_949e;
const th.mark: u32 = 0xff00_e5ff;

struct Canvas {
    px: Vec<u32>,
}

impl Canvas {
    fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && x < OV_W * hd() && y >= 0 && y < OV_H * hd() {
            let p = &mut self.px[(y * OV_W * hd() + x) as usize];
            *p = over(*p, c);
        }
    }

    fn fill(&mut self, r: [i32; 4], c: u32) {
        for y in (r[1] * hd())..(r[3] * hd()) {
            for x in (r[0] * hd())..(r[2] * hd()) {
                self.put(x, y, c);
            }
        }
    }

    fn frame(&mut self, r: [i32; 4], c: u32) {
        self.fill([r[0], r[1], r[2], r[1] + 1], c);
        self.fill([r[0], r[3] - 1, r[2], r[3]], c);
        self.fill([r[0], r[1] + 1, r[0] + 1, r[3] - 1], c);
        self.fill([r[2] - 1, r[1] + 1, r[2], r[3] - 1], c);
    }

    /// Smooth TrueType text with Cyrillic & gamepad symbol support.
    fn text(&mut self, x: i32, y: i32, s: &str, c: u32, scale: i32) {
        use ab_glyph::{Font, PxScale, ScaleFont, point};
        let font = ui_font();
        let px = (scale as f32 * 8.5 * hd() as f32).max(22.0);
        let sf = font.as_scaled(PxScale::from(px));
        let mut pen = (x * hd()) as f32;
        let base = (y * hd()) as f32 + sf.ascent().round();
        let a_base = (c >> 24) as f32;
        let rgb = c & 0x00ff_ffff;
        for ch in s.chars() {
            let id = sf.glyph_id(ch);
            let glyph = id.with_scale_and_position(PxScale::from(px), point(pen, base));
            if let Some(o) = font.outline_glyph(glyph) {
                let r = o.px_bounds();
                o.draw(|gx, gy, cov| {
                    if cov > 0.02 {
                        let alpha = ((a_base * cov.min(1.0)).round() as u32) << 24;
                        self.put(r.min.x as i32 + gx as i32, r.min.y as i32 + gy as i32, alpha | rgb);
                    }
                });
            }
            pen += sf.h_advance(id);
        }
    }

    /// Text in a rectangle: `align` 0 left, 1 centred, 2 right; vertically centred.
    fn label(&mut self, r: [i32; 4], s: &str, c: u32, align: u8, scale: i32) {
        let w = text_width_scaled(s, scale) / hd();
        let x = match align {
            1 => (r[0] + r[2] - w) / 2,
            2 => r[2] - w,
            _ => r[0],
        };
        let h = (scale as f32 * 8.5).round() as i32;
        self.text(x, (r[1] + r[3] - h) / 2, s, c, scale);
    }
}

fn ui_font() -> &'static ab_glyph::FontVec {
    use std::sync::OnceLock;
    static FONT: OnceLock<ab_glyph::FontVec> = OnceLock::new();
    FONT.get_or_init(|| {
        let paths = [
            "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/TTF/LiberationSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        ];
        for p in paths {
            if let Ok(bytes) = std::fs::read(p) {
                if let Ok(f) = ab_glyph::FontVec::try_from_vec(bytes) {
                    return f;
                }
            }
        }
        panic!("No TTF font found");
    })
}

/// `c` (ARGB) over `p` (ARGB).
fn over(p: u32, c: u32) -> u32 {
    let a = c >> 24;
    if a == 255 || p >> 24 == 0 {
        return c;
    }
    let mix = |sh: u32| (((c >> sh) & 0xff) * a + ((p >> sh) & 0xff) * (255 - a)) / 255 << sh;
    (a.max(p >> 24) << 24) | mix(16) | mix(8) | mix(0)
}

fn text_width_scaled(s: &str, scale: i32) -> i32 {
    use ab_glyph::{Font, PxScale, ScaleFont};
    let font = ui_font();
    let px = (scale as f32 * 8.5 * hd() as f32).max(22.0);
    let sf = font.as_scaled(PxScale::from(px));
    s.chars().map(|ch| sf.h_advance(sf.glyph_id(ch))).sum::<f32>().round() as i32
}
