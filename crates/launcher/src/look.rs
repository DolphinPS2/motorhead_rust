use eframe::egui::{self, Color32, Frame, Painter, Rect, Response, RichText, StrokeKind, Ui, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang { Ru, En }

impl Lang {
    pub fn code(self) -> &'static str { match self { Lang::Ru => "RU", Lang::En => "EN" } }
    pub fn toggle(self) -> Self { match self { Lang::Ru => Lang::En, Lang::En => Lang::Ru } }
}

pub trait Look {
    fn window_size(&self) -> ([f32; 2], [f32; 2]) { ([800.0, 600.0], [660.0, 500.0]) }
    fn install(&self, _ctx: &egui::Context) {}
    fn background(&self, painter: &Painter, rect: Rect) {
        let fill = painter.ctx().global_style().visuals.panel_fill;
        painter.rect_filled(rect, 0, fill);
    }
    fn header(&self, ui: &mut Ui, title: &str, version: &str, lang: Lang) -> bool {
        let mut toggle_lang = false;
        ui.horizontal(|ui| {
            ui.heading(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak(format!("v{version}"));
                let label = match lang { Lang::Ru => "ЯЗЫК: RU", Lang::En => "LANG: EN" };
                if ui.button(label).clicked() { toggle_lang = true; }
            });
        });
        toggle_lang
    }
    fn tab(&self, ui: &mut Ui, text: &str, size: Vec2, on: bool) -> Response {
        ui.add_sized(size, egui::Button::selectable(on, text))
    }
    fn panel(&self, painter: &Painter, rect: Rect) {
        let v = &painter.ctx().global_style().visuals;
        painter.rect_filled(rect, 6, v.faint_bg_color);
        painter.rect_stroke(rect, 6, v.widgets.noninteractive.bg_stroke, StrokeKind::Inside);
    }
    fn section(&self, ui: &mut Ui, text: &str) {
        ui.add_space(4.0);
        ui.strong(text);
        ui.separator();
    }
    fn note(&self, ui: &mut Ui, text: &str) { ui.label(RichText::new(text).weak()); }
    fn button(&self, ui: &mut Ui, text: &str) -> Response { ui.button(text) }
    fn big_button(&self, ui: &mut Ui, text: &str, size: Vec2, main: bool) -> Response {
        let mut b = egui::Button::new(RichText::new(text).size(size.y * 0.42));
        if main { b = b.fill(ui.visuals().selection.bg_fill); }
        ui.add_sized(size, b)
    }
    fn dialog_title(&self, ui: &mut Ui, text: &str) { ui.heading(text); }
    fn dialog_frame(&self, ctx: &egui::Context) -> Frame { Frame::popup(&ctx.global_style()) }
    fn error_colour(&self) -> Color32 { Color32::from_rgb(230, 90, 80) }
}

pub struct Plain;
impl Look for Plain {}
