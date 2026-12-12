use std::path::PathBuf;

#[derive(Clone, Copy)]
pub struct Theme { pub dim: u32, pub panel: u32, pub cap: u32, pub edge: u32, pub hi: u32, pub face: u32, pub hot: u32, pub txt: u32, pub off: u32, pub mark: u32 }

fn cfg() -> PathBuf {
    let b = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    b.join("motorhead-rust")
}

pub fn is_en() -> bool {
    std::fs::read_to_string(cfg().join("lang.txt")).unwrap_or_default().trim().eq_ignore_ascii_case("EN")
}

pub fn current() -> Theme {
    let idx = std::fs::read_to_string(cfg().join("theme_idx.txt")).ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
    const T: [Theme; 12] = [
        Theme { dim: 0xa805070a, panel: 0xf50d1117, cap: 0xff161b22, edge: 0xff30363d, hi: 0xff00e5ff, face: 0xff1c222b, hot: 0xff132d38, txt: 0xfff5f7fa, off: 0xff8b949e, mark: 0xff00e5ff },
        Theme { dim: 0xa805070a, panel: 0xf5121016, cap: 0xff1c2029, edge: 0xff3a4252, hi: 0xffd4af37, face: 0xff282e3b, hot: 0xff3b3219, txt: 0xfff5f7fa, off: 0xffb0bec5, mark: 0xffd4af37 },
        Theme { dim: 0xa805070a, panel: 0xf51a0b12, cap: 0xff26121b, edge: 0xff5c2b3d, hi: 0xffe57373, face: 0xff361926, hot: 0xff4a1f2e, txt: 0xfffff8f9, off: 0xffd7ccc8, mark: 0xffe57373 },
        Theme { dim: 0xa805070a, panel: 0xf50a1713, cap: 0xff112620, edge: 0xff264d40, hi: 0xff00e676, face: 0xff18362d, hot: 0xff0f3d2e, txt: 0xffe8f5e9, off: 0xffa5d6a7, mark: 0xff00e676 },
        Theme { dim: 0xa805070a, panel: 0xf50a1124, cap: 0xff111d3b, edge: 0xff29437a, hi: 0xff40c4ff, face: 0xff192a54, hot: 0xff133863, txt: 0xfff0f7ff, off: 0xff90caf9, mark: 0xff40c4ff },
        Theme { dim: 0xa805070a, panel: 0xf5140b24, cap: 0xff1e1136, edge: 0xff4a2b80, hi: 0xffe040fb, face: 0xff2c194f, hot: 0xff3d1c66, txt: 0xfff3e5f5, off: 0xffce93d8, mark: 0xffe040fb },
        Theme { dim: 0xa805070a, panel: 0xf51c1308, cap: 0xff2b1d0e, edge: 0xff61421f, hi: 0xffffa000, face: 0xff3d2914, hot: 0xff4f3412, txt: 0xfffff8e1, off: 0xffffe082, mark: 0xffffa000 },
        Theme { dim: 0xa805070a, panel: 0xf521140e, cap: 0xff3b2419, edge: 0xff6d4c41, hi: 0xffffcc80, face: 0xff4d3022, hot: 0xff5c3824, txt: 0xfffff3e0, off: 0xffbcaaa4, mark: 0xffffcc80 },
        Theme { dim: 0x901c2530, panel: 0xf5dce1e7, cap: 0xffb8bec6, edge: 0xff788492, hi: 0xff1c2530, face: 0xffcfd5dc, hot: 0xffffb300, txt: 0xff11161d, off: 0xff4e5d6c, mark: 0xff1c2530 },
        Theme { dim: 0xa805070a, panel: 0xf51e2226, cap: 0xff2b3036, edge: 0xff4f5863, hi: 0xff90a4ae, face: 0xff383e45, hot: 0xff424c57, txt: 0xffffffff, off: 0xffb0bec5, mark: 0xff90a4ae },
        Theme { dim: 0xa805070a, panel: 0xf5141414, cap: 0xff212121, edge: 0xff424242, hi: 0xffff7043, face: 0xff2e2e2e, hot: 0xff47261b, txt: 0xfffafafa, off: 0xffbdbdbd, mark: 0xffff7043 },
        Theme { dim: 0xb8000000, panel: 0xf8050608, cap: 0xff0a0c10, edge: 0xff1e2430, hi: 0xff40c4ff, face: 0xff12161f, hot: 0xff0e283d, txt: 0xffeceff1, off: 0xff788596, mark: 0xff40c4ff },
    ];
    T[idx % 12]
}

pub fn tr(t: &str) -> String {
    if !is_en() { return t.to_string(); }
    match t {
        "Экран" => "Display", "Геймпад" => "Gamepad", "Дополнительно" => "Extra",
        "Полный экран" => "Fullscreen", "Разрешение" => "Resolution", "Сглаживание" => "Anti-aliasing",
        "Текстуры" => "Textures", "Счётчик FPS" => "FPS counter", "Широкий экран" => "Widescreen",
        "HUD по краям" => "HUD at the edges", "Размер HUD" => "HUD size",
        "Вертикальная синхронизация" => "Vsync", "Лимит кадров" => "Frame limit",
        "Мягкие блики" => "Soft glare", "Чёткость вдалеке" => "Mipmap sharpness",
        "Виброотдача" => "Rumble", "Вибрация дороги" => "Road rumble", "Мёртвая зона" => "Dead zone",
        "Угол поворота руля" => "Wheel rotation", "Центровка руля" => "Wheel centering", "Эффекты руля" => "Wheel effects",
        "Поворот налево" => "Steer left", "Поворот направо" => "Steer right", "Газ" => "Accelerate", "Тормоз" => "Brake",
        "Передача вверх" => "Gear up", "Передача вниз" => "Gear down", "Ручной тормоз" => "Handbrake",
        "Сигнал" => "Horn", "Вид назад" => "Rear view", "Смена камеры" => "Next camera", "Меню паузы" => "Pause menu",
        "Поворот руля" => "Wheel steering", "Педаль газа" => "Wheel gas", "Педаль тормоза" => "Wheel brake",
        "Вкл" => "On", "Выкл" => "Off", "Авто" => "Auto", "Без лимита" => "Unlimited",
        "Слабая" => "Light", "Средняя" => "Medium", "Полная" => "Full",
        "Оригинал" => "Original", "Трилинейная" => "Trilinear",
        "Анизотропная 2x" => "Anisotropic 2x", "Анизотропная 4x" => "Anisotropic 4x",
        "Анизотропная 8x" => "Anisotropic 8x", "Анизотропная 16x" => "Anisotropic 16x",
        "Чётче" => "Sharper", "Ещё чётче" => "Much sharper", "Макс. чёткость" => "Sharpest",
        _ => t,
    }.to_string()
}
