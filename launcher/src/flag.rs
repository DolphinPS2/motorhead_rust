use launcher::egui::{Color32, Painter, Pos2, Shape, Stroke, pos2};

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

pub fn draw(p: &Painter, anchor: Pos2, cols: usize, rows: usize, c1: Color32, c2: Color32) {
    p.ctx().request_repaint();
    let t = p.ctx().input(|i| i.time) as f32 * 0.65;
    let pt = |ci: usize, ri: usize| -> (Pos2, f32) {
        let u = ci as f32 / cols as f32;
        let v = ri as f32 / rows as f32;
        let persp = 1.0 - u * 0.28;
        let amp = (5.0 + u * 16.0) * persp;
        let phase = t - u * 6.0 - v * 0.85;
        let z = phase.sin();
        let x = anchor.x + u * 275.0 * (1.0 - u * 0.12) + (1.0 - v) * 28.0 - z * 4.5 * u;
        let y = anchor.y + v * 135.0 * persp + u * 18.0 + z * amp;
        let shade = (phase.cos() * 0.5 + 0.5).clamp(0.0, 1.0);
        (pos2(x, y), shade)
    };
    let (p0, _) = pt(0, 0);
    let (p1, _) = pt(0, rows);
    p.line_segment([pos2(p0.x - 3.0, p0.y - 6.0), pos2(p1.x - 3.0, p1.y + 12.0)], Stroke::new(3.0, Color32::from_rgba_unmultiplied(c1.r(), c1.g(), c1.b(), 120)));
    for c in 0..cols {
        let u = c as f32 / cols as f32;
        let fade = 0.25 + (1.0 - u) * 0.65;
        for r in 0..rows {
            let (tl, s0) = pt(c, r);
            let (tr, s1) = pt(c + 1, r);
            let (br, _) = pt(c + 1, r + 1);
            let (bl, _) = pt(c, r + 1);
            let light = (s0 + s1) * 0.5;
            let is_white = (c + r) % 2 == 0;
            let base = if is_white { mix(c1, Color32::WHITE, 0.35 + light * 0.55) } else { mix(c2, Color32::BLACK, 0.72 - light * 0.35) };
            let col = mix(Color32::BLACK, base, 0.45 + light * 0.55);
            let a = (95.0 * fade * (0.65 + light * 0.35)) as u8;
            let fill = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), a);
            let brd = Stroke::new(0.6, Color32::from_rgba_unmultiplied(c1.r(), c1.g(), c1.b(), (a as f32 * 0.45) as u8));
            p.add(Shape::convex_polygon(vec![tl, tr, br, bl], fill, brd));
        }
    }
}
