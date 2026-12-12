use crate::skins::{SKINS, Skin};
use launcher::egui::text::{LayoutJob, TextFormat};
use launcher::egui::{
    self, Color32, CornerRadius, FontId, Frame, Galley, Margin, Painter, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, TextStyle, Ui, Vec2, pos2, vec2,
};
use launcher::{Lang, Look};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

type Gal = Arc<Galley>;
type Pts = Vec<Pos2>;

fn hex(c: u32) -> Color32 { Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8) }
fn alpha(c: Color32, a: u8) -> Color32 { Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a) }

fn theme_file() -> PathBuf {
    let b = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_CONFIG_HOME")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    let d = b.join("motorhead-rust");
    let _ = std::fs::create_dir_all(&d);
    d.join("theme_idx.txt")
}

pub struct MotorheadLook { idx: AtomicUsize }

impl MotorheadLook {
    pub fn new() -> Self {
        let prev = std::fs::read_to_string(theme_file()).ok().and_then(|s| s.trim().parse::<usize>().ok()).unwrap_or(0);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() as usize).unwrap_or(1);
        let next = if nanos % SKINS.len() == prev { (prev + 1) % SKINS.len() } else { nanos % SKINS.len() };
        let _ = std::fs::write(theme_file(), next.to_string());
        Self { idx: AtomicUsize::new(next) }
    }
    fn skin(&self) -> &'static Skin { &SKINS[self.idx.load(Ordering::Relaxed) % SKINS.len()] }
}

impl MotorheadLook {
    fn apply(&self, ctx: &egui::Context) {
        let s = self.skin();
        let mut style = (*ctx.global_style()).clone();
        style.visuals = if s.light { egui::Visuals::light() } else { egui::Visuals::dark() };
        let v = &mut style.visuals;
        v.panel_fill = hex(s.bg_bot);
        v.window_fill = hex(s.pan);
        v.window_stroke = Stroke::new(1.5, hex(s.pan_brd));
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        v.extreme_bg_color = hex(s.bg_bot);
        v.faint_bg_color = hex(s.pan);
        v.hyperlink_color = hex(s.acc_hot);
        v.selection.bg_fill = hex(s.acc);
        v.selection.stroke = Stroke::new(1.0, hex(s.ink));
        let w = &mut v.widgets;
        for (wv, fill, stroke, text) in [
            (&mut w.noninteractive, hex(s.pan), alpha(hex(s.pan_brd), 160), hex(s.txt)),
            (&mut w.inactive, hex(s.btn), hex(s.btn_brd), hex(s.txt)),
            (&mut w.hovered, hex(s.btn_brd), hex(s.acc), hex(s.txt)),
            (&mut w.active, hex(s.acc), hex(s.acc_hot), hex(s.ink)),
            (&mut w.open, hex(s.btn_brd), hex(s.acc), hex(s.txt)),
        ] {
            wv.bg_fill = fill;
            wv.weak_bg_fill = fill;
            wv.bg_stroke = Stroke::new(1.0, stroke);
            wv.fg_stroke = Stroke::new(1.0, text);
            wv.corner_radius = CornerRadius::ZERO;
            wv.expansion = 0.0;
        }
        use egui::FontFamily::{Monospace, Proportional};
        for (ts, sz, fam) in [
            (TextStyle::Small, 12.0, Proportional),
            (TextStyle::Body, 15.0, Proportional),
            (TextStyle::Button, 15.0, Proportional),
            (TextStyle::Heading, 22.0, Proportional),
            (TextStyle::Monospace, 14.0, Monospace),
        ] {
            style.text_styles.insert(ts, FontId::new(sz, fam));
        }
        ctx.set_global_style(style);
    }
}

impl Look for MotorheadLook {
    fn window_size(&self) -> ([f32; 2], [f32; 2]) { ([860.0, 620.0], [740.0, 520.0]) }
    fn install(&self, ctx: &egui::Context) { self.apply(ctx); }

    fn background(&self, p: &Painter, rect: Rect) {
        let s = self.skin();
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), hex(s.bg_top));
        mesh.colored_vertex(rect.right_top(), hex(s.bg_top));
        mesh.colored_vertex(rect.right_bottom(), hex(s.bg_bot));
        mesh.colored_vertex(rect.left_bottom(), hex(s.bg_bot));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
        let weave = Stroke::new(1.0, alpha(hex(s.txt), if s.light { 12 } else { 7 }));
        let mut x = rect.left() - rect.height();
        while x < rect.right() {
            p.line_segment([pos2(x, rect.bottom()), pos2(x + rect.height(), rect.top())], weave);
            x += 6.0;
        }
        for (k, w) in [(0.0, 14.0), (22.0, 1.6)] {
            let a = pos2(rect.right() - 260.0 + k, rect.bottom());
            let b = pos2(rect.right(), rect.bottom() - 260.0 + k);
            p.add(Shape::convex_polygon(vec![a, b, b + vec2(0.0, w), a + vec2(w, 0.0)], alpha(hex(s.wave1), 40), Stroke::NONE));
        }
    }

    fn header(&self, ui: &mut Ui, title: &str, version: &str, lang: Lang) -> bool {
        let s = self.skin();
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 66.0), Sense::hover());
        let p = ui.painter();
        let name = shimmer_galley(ui, &title.to_uppercase(), 34.0, hex(s.txt), hex(s.wave1), hex(s.wave2), 1.15);
        let at = pos2(rect.left() + 2.0, rect.top());
        bold(p, at, &name, hex(s.txt));
        let sub_txt = match lang { Lang::Ru => s.sub_ru, Lang::En => s.sub_en };
        let sub_col = if s.light { hex(s.acc) } else { hex(s.acc_hot) };
        let sub = italic(p, sub_txt, 11.5, sub_col);
        let sub_end = at.x + name.size().x + 12.0 + sub.size().x;
        p.galley(pos2(at.x + name.size().x + 12.0, at.y + 18.0), sub, sub_col);
        
        let cell = 5.5;
        let top = at.y + name.size().y + 2.0;
        let cols = ((name.size().x + 40.0) / cell) as usize;
        for c in 0..cols {
            for r in 0..2 {
                if (c + r) % 2 == 0 {
                    let a = (255.0 * (1.0 - c as f32 / cols as f32)) as u8;
                    let col = if c % 4 < 2 { hex(s.wave1) } else { hex(s.wave2) };
                    p.rect_filled(Rect::from_min_size(pos2(rect.left() + c as f32 * cell, top + r as f32 * cell), vec2(cell, cell)), 0, alpha(col, a));
                }
            }
        }
        let mut toggle_lang = false;
        let mut tr = rect;
        tr.min.y += 6.0;
        ui.scope_builder(egui::UiBuilder::new().max_rect(tr), |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                ui.add_space(4.0);
                let vcol = if s.light { hex(s.acc) } else { hex(s.acc_hot) };
                let ver = italic(ui.painter(), &format!("v{version}"), 15.0, vcol);
                let (vr, _) = ui.allocate_exact_size(ver.size() + vec2(4.0, 6.0), Sense::hover());
                ui.painter().galley(vr.min + vec2(2.0, 4.0), ver, vcol);
                let l_txt = match lang { Lang::Ru => "ЯЗЫК: RU", Lang::En => "LANG: EN" };
                if pill_btn(ui, l_txt, hex(s.btn), hex(s.btn_brd), hex(s.txt), hex(s.acc)).clicked() { toggle_lang = true; }
                let s_txt = match lang { Lang::Ru => format!("СКИН: {}", s.ru), Lang::En => format!("SKIN: {}", s.en) };
                if pill_btn(ui, &s_txt, hex(s.acc), hex(s.acc_hot), hex(s.ink), hex(s.txt)).clicked() {
                    let next = (self.idx.load(Ordering::Relaxed) + 1) % SKINS.len();
                    self.idx.store(next, Ordering::Relaxed);
                    let _ = std::fs::write(theme_file(), next.to_string());
                    self.apply(ui.ctx());
                }
            });
        });
        toggle_lang
    }

    fn tab(&self, ui: &mut Ui, text: &str, size: Vec2, on: bool) -> Response {
        let s = self.skin();
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let hot = resp.hovered() && ui.is_enabled();
        let (fill, stroke, col) = if on { (hex(s.acc), hex(s.acc_hot), hex(s.ink)) } else if hot { (hex(s.btn_brd), hex(s.acc), hex(s.txt)) } else { (alpha(hex(s.pan), 220), hex(s.pan_brd), hex(s.txt)) };
        let k = ui.ctx().animate_bool_with_time(resp.id, hot || on, 0.14);
        let rect = rect.expand2(vec2(2.5 * k, 1.5 * k));
        let p = ui.painter();
        if on {
            draw_shimmer(ui, rect, hex(s.acc), hex(s.wave2), Stroke::new(1.4, stroke), hot);
        } else {
            p.add(Shape::convex_polygon(slanted(rect), fill, Stroke::new(1.2, stroke)));
        }
        let g = if on || hot { shimmer_galley(ui, &text.to_uppercase(), 13.0 + 0.6 * k, col, if on { mix(col, hex(s.txt), 0.35) } else { hex(s.wave1) }, hex(s.acc_hot), 1.6) } else { italic(p, &text.to_uppercase(), 13.0, col) };
        let at = rect.center() - g.size() / 2.0;
        if on { bold(p, at, &g, col); } else { p.galley(at, g, col); }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn panel(&self, p: &Painter, rect: Rect) {
        let s = self.skin();
        let c = 14.0;
        let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
        p.add(Shape::convex_polygon(vec![pos2(l, t), pos2(r - c, t), pos2(r, t + c), pos2(r, b), pos2(l + c, b), pos2(l, b - c)], alpha(hex(s.pan), 235), Stroke::new(1.5, hex(s.pan_brd))));
        p.hline(l..=r - c, t, Stroke::new(2.5, hex(s.acc)));
        crate::flag::draw(p, pos2(r - 310.0, b - 172.0), 16, 8, hex(s.wave1), hex(s.wave2));
    }

    fn section(&self, ui: &mut Ui, text: &str) {
        let s = self.skin();
        ui.add_space(4.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        let p = ui.painter();
        let mark = Rect::from_min_size(pos2(rect.left(), rect.center().y - 7.0), vec2(5.0, 14.0));
        p.rect_filled(mark, 0, hex(s.acc));
        let g = italic(p, &text.to_uppercase(), 15.0, hex(s.txt));
        let x = mark.right() + 8.0;
        bold(p, pos2(x, rect.center().y - g.size().y / 2.0), &g, hex(s.txt));
        let end = x + g.size().x + 12.0;
        if end + 20.0 < rect.right() { p.hline(end..=rect.right(), rect.center().y, Stroke::new(1.0, hex(s.pan_brd))); }
        ui.add_space(4.0);
    }

    fn note(&self, ui: &mut Ui, text: &str) { ui.label(RichText::new(text).size(13.5).color(hex(self.skin().dim))); }

    fn button(&self, ui: &mut Ui, text: &str) -> Response {
        let s = self.skin();
        let g = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(15.0), hex(s.txt));
        let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 36.0, 28.0), Sense::click());
        let en = ui.is_enabled();
        let hot = resp.hovered() && en;
        let (fill, stroke, col) = if hot { (hex(s.btn_brd), hex(s.acc), hex(s.txt)) } else { (hex(s.btn), hex(s.btn_brd), hex(s.txt)) };
        let dim = |c: Color32| if en { c } else { c.gamma_multiply(0.45) };
        ui.painter().add(Shape::convex_polygon(slanted(rect), dim(fill), Stroke::new(1.2, dim(stroke))));
        ui.painter().galley(rect.center() - g.size() / 2.0, g, dim(col));
        if en { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }

    fn big_button(&self, ui: &mut Ui, text: &str, size: Vec2, main: bool) -> Response {
        let s = self.skin();
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let en = ui.is_enabled();
        let hot = resp.hovered() && en;
        let dim = |c: Color32| if en { c } else { c.gamma_multiply(0.45) };
        let (fill, stroke, col) = match (main, hot) {
            (true, false) => (hex(s.acc), hex(s.acc_hot), hex(s.ink)),
            (true, true) => (hex(s.acc_hot), hex(s.txt), hex(s.ink)),
            (false, false) => (hex(s.btn), hex(s.btn_brd), hex(s.txt)),
            (false, true) => (hex(s.btn_brd), hex(s.acc), hex(s.txt)),
        };
        let k = ui.ctx().animate_bool_with_time(resp.id, hot, 0.14);
        let rect = rect.expand2(vec2(4.0 * k, 2.0 * k));
        if main && en {
            draw_shimmer(ui, rect, hex(s.wave1), hex(s.wave2), Stroke::new(1.5 + 0.6 * k, dim(stroke)), hot);
        } else {
            ui.painter().add(Shape::convex_polygon(slanted(rect), dim(fill), Stroke::new(1.5, dim(stroke))));
        }
        let g = if main && en { shimmer_galley(ui, &text.to_uppercase(), size.y * (0.45 + 0.04 * k), dim(col), hex(s.txt), hex(s.wave2), 1.8) } else { italic(ui.painter(), &text.to_uppercase(), size.y * 0.45, dim(col)) };
        let at = rect.center() - g.size() / 2.0;
        if main { bold(ui.painter(), at, &g, dim(col)); } else { ui.painter().galley(at, g, dim(col)); }
        if en { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }

    fn dialog_title(&self, ui: &mut Ui, text: &str) { ui.label(RichText::new(text.to_uppercase()).size(19.0).italics().color(hex(self.skin().acc))); }
    fn dialog_frame(&self, ctx: &egui::Context) -> Frame { let s = self.skin(); Frame::popup(&ctx.global_style()).fill(hex(s.pan)).stroke(Stroke::new(1.5, hex(s.acc))).corner_radius(0).inner_margin(Margin::same(18)) }
    fn error_colour(&self) -> Color32 { Color32::from_rgb(255, 82, 82) }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}
fn draw_shimmer(ui: &Ui, rect: Rect, c1: Color32, c2: Color32, stroke: Stroke, hot: bool) {
    ui.ctx().request_repaint();
    let t = ui.input(|i| i.time) as f32;
    let wave = (t * if hot { 4.5 } else { 2.4 }).sin() * 0.5 + 0.5;
    let base = mix(c1, c2, wave * 0.25);
    let pts = slanted(rect);
    ui.painter().add(Shape::convex_polygon(pts.clone(), base, stroke));
    
    
}

fn pill_btn(ui: &mut Ui, text: &str, fill: Color32, brd: Color32, col: Color32, hot_brd: Color32) -> Response {
    let g0 = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(13.0), col);
    let (base_rect, resp) = ui.allocate_exact_size(vec2(g0.size().x + 28.0, 27.0), Sense::click());
    let k = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
    let rect = base_rect.expand2(vec2(4.5 * k, 2.2 * k));
    let st = Stroke::new(1.2 + 0.8 * k, if resp.hovered() { hot_brd } else { brd });
    ui.painter().add(Shape::convex_polygon(slanted(rect), fill, st));
    let g = shimmer_galley(ui, text, 13.0 + 1.2 * k, col, hot_brd, mix(col, hot_brd, 0.6), if resp.hovered() { 2.2 } else { 1.2 });
    ui.painter().galley(rect.center() - g.size() / 2.0, g, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn shimmer_galley(ui: &Ui, text: &str, size: f32, c1: Color32, c2: Color32, c3: Color32, speed: f32) -> Gal {
    ui.ctx().request_repaint();
    let t = ui.input(|i| i.time) as f32 * speed;
    let mut job = LayoutJob::default();
    for (idx, ch) in text.chars().enumerate() {
        let w = (t - idx as f32 * 0.22).sin() * 0.5 + 0.5;
        let col = if w < 0.5 { mix(c1, c2, w * 2.0) } else { mix(c2, c3, (w - 0.5) * 2.0) };
        let mut buf = [0u8; 4];
        job.append(ch.encode_utf8(&mut buf), 0.0, TextFormat { font_id: FontId::proportional(size), color: col, italics: true, ..Default::default() });
    }
    ui.painter().layout_job(job)
}
fn draw_racing_flag(ui: &Ui, origin: Pos2, cols: usize, rows: usize, cell: f32, c1: Color32, c2: Color32, max_alpha: u8, speed: f32) {
    ui.ctx().request_repaint();
    let t = ui.input(|i| i.time) as f32 * speed;
    let p = ui.painter();
    for c in 0..cols {
        let cf = c as f32;
        let wave_y = (t - cf * 0.55).sin() * (cell * 0.42) * (cf / cols as f32);
        let shimmer = (t * 0.9 - cf * 0.35).sin() * 0.5 + 0.5;
        let fade = 1.0 - (cf / cols as f32) * 0.55;
        for r in 0..rows {
            let rf = r as f32;
            let lean = (rows as f32 - rf) * (cell * 0.25);
            let x = origin.x + cf * cell + lean;
            let y = origin.y + rf * cell + wave_y;
            let is_light = (c + r) % 2 == 0;
            let col = if is_light { mix(c1, c2, shimmer) } else { mix(c2, Color32::BLACK, 0.55) };
            let a = (max_alpha as f32 * fade * if is_light { 1.0 } else { 0.65 }) as u8;
            let pts = vec![
                pos2(x + cell * 0.2, y),
                pos2(x + cell + cell * 0.2, y),
                pos2(x + cell, y + cell),
                pos2(x, y + cell),
            ];
            p.add(Shape::convex_polygon(pts, alpha(col, a), Stroke::NONE));
        }
    }
}
fn italic(p: &Painter, text: &str, size: f32, colour: Color32) -> Gal { let mut job = LayoutJob::default(); job.append(text, 0.0, TextFormat { font_id: FontId::proportional(size), color: colour, italics: true, ..Default::default() }); p.layout_job(job) }
fn bold(p: &Painter, at: Pos2, g: &Gal, col: Color32) { let w = (g.size().y / 28.0).clamp(0.5, 1.4); for dx in [0.0, w / 2.0, w] { p.galley(at + vec2(dx, 0.0), g.clone(), col); } }
fn slanted(r: Rect) -> Pts { let lean = 9.0_f32.min(r.height() * 0.3); vec![pos2(r.left() + lean, r.top()), pos2(r.right(), r.top()), pos2(r.right() - lean, r.bottom()), pos2(r.left(), r.bottom())] }
pub fn icon() -> egui::IconData {
    const N: usize = 64; let mut rgba = vec![0u8; N * N * 4];
    for y in 0..N { for x in 0..N {
        let edge = x < 3 || x >= N - 3 || y < 3 || y >= N - 3;
        let pole = (x as i32 + (y as f32 * 0.08) as i32 - 14).abs() <= 1 && (12..=53).contains(&y);
        let fx = x as i32 - 17 + ((y as i32 - 14) as f32 * 0.14) as i32;
        let fy = y as i32 - 14 - ((fx as f32 / 5.5).sin() * 2.0) as i32;
        let in_flag = (0..35).contains(&fx) && (0..24).contains(&fy);
        let cell_on = ((fx / 7) + (fy / 6)) % 2 == 0;
        let px = if edge || pole || (in_flag && cell_on) { Color32::from_rgb(0, 229, 255) }
                 else if in_flag { Color32::from_rgb(28, 36, 48) }
                 else { Color32::from_rgb(13, 17, 23) };
        rgba[(y * N + x) * 4..][..4].copy_from_slice(&[px.r(), px.g(), px.b(), 255]);
    } }
    egui::IconData { rgba, width: N as u32, height: N as u32 }
}
