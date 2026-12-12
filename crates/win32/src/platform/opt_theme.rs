use std::path::PathBuf;

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: u32, pub panel: u32, pub cap: u32, pub edge: u32,
    pub acc: u32, pub hot: u32, pub face: u32, pub txt: u32, pub off: u32, pub w2: u32,
}

fn cfg() -> PathBuf {
    let b = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_CONFIG_HOME")).map(PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    b.join("motorhead-rust")
}

pub fn is_en() -> bool {
    std::fs::read_to_string(cfg().join("lang.txt")).unwrap_or_default().trim().eq_ignore_ascii_case("EN")
}

pub fn current() -> Theme {
    let idx = std::fs::read_to_string(cfg().join("theme_idx.txt")).ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
    const T: [Theme; 12] = [
        Theme { bg: 0xff1c1308, panel: 0xf52b1d0e, cap: 0xff4f361a, edge: 0xff61421f, acc: 0xffffa000, hot: 0xffffca28, face: 0xff3d2914, txt: 0xfffff8e1, off: 0xffffe082, w2: 0xffff6d00 }, // 0: ЯНТАРЬ
        Theme { bg: 0xff21140e, panel: 0xf53b2419, cap: 0xff5d3a29, edge: 0xff6d4c41, acc: 0xffffcc80, hot: 0xffffe0b2, face: 0xff4d3022, txt: 0xfffff3e0, off: 0xffbcaaa4, w2: 0xffd84315 }, // 1: ОРЕХ
        Theme { bg: 0xffb8bec6, panel: 0xf5dce1e7, cap: 0xfff5f7fa, edge: 0xff788492, acc: 0xff1c2530, hot: 0xffffb300, face: 0xffcfd5dc, txt: 0xff11161d, off: 0xff4e5d6c, w2: 0xff78909c }, // 2: СЕРЕБРО
        Theme { bg: 0xff1e2226, panel: 0xf52b3036, cap: 0xff424a52, edge: 0xff4f5863, acc: 0xff90a4ae, hot: 0xffeceff1, face: 0xff383e45, txt: 0xffffffff, off: 0xffb0bec5, w2: 0xff40c4ff }, // 3: ТИТАН
        Theme { bg: 0xff141414, panel: 0xf5212121, cap: 0xff383838, edge: 0xff424242, acc: 0xffff7043, hot: 0xffffab91, face: 0xff2e2e2e, txt: 0xfffafafa, off: 0xffbdbdbd, w2: 0xffff3d00 }, // 4: ГРАФИТ
        Theme { bg: 0xff050608, panel: 0xf80a0c10, cap: 0xff181e29, edge: 0xff1e2430, acc: 0xff40c4ff, hot: 0xffe0e6ed, face: 0xff12161f, txt: 0xffeceff1, off: 0xff788596, w2: 0xff00acc1 }, // 5: НОЧЬ
        Theme { bg: 0xff0d1117, panel: 0xf5161b22, cap: 0xff283240, edge: 0xff30363d, acc: 0xff00e5ff, hot: 0xff84ffff, face: 0xff1f2937, txt: 0xffffffff, off: 0xff8b949e, w2: 0xff0097a7 }, // 6: КАРБОН
        Theme { bg: 0xff121016, panel: 0xf51c2029, cap: 0xff323a4a, edge: 0xff3a4252, acc: 0xffd4af37, hot: 0xffffd54f, face: 0xff2a303d, txt: 0xfff5f7fa, off: 0xffb0bec5, w2: 0xffffa000 }, // 7: ЗОЛОТО
        Theme { bg: 0xff1a0b12, panel: 0xf526121b, cap: 0xff472232, edge: 0xff5c2b3d, acc: 0xffe57373, hot: 0xffffcdd2, face: 0xff381a27, txt: 0xfffff8f9, off: 0xffd7ccc8, w2: 0xffd50000 }, // 8: РУБИН
        Theme { bg: 0xff0a1713, panel: 0xf5112620, cap: 0xff1f453a, edge: 0xff264d40, acc: 0xff00e676, hot: 0xff69f0ae, face: 0xff18362d, txt: 0xffe8f5e9, off: 0xffa5d6a7, w2: 0xff00bfa5 }, // 9: ИЗУМРУД
        Theme { bg: 0xff0a1124, panel: 0xf5111d3b, cap: 0xff21376e, edge: 0xff29437a, acc: 0xff40c4ff, hot: 0xff80d8ff, face: 0xff192b57, txt: 0xfff0f7ff, off: 0xff90caf9, w2: 0xff2979ff }, // 10: САПФИР
        Theme { bg: 0xff140b24, panel: 0xf51e1136, cap: 0xff382163, edge: 0xff4a2b80, acc: 0xffe040fb, hot: 0xffea80fc, face: 0xff2c194f, txt: 0xfff3e5f5, off: 0xffce93d8, w2: 0xffaa00ff }, // 11: АМЕТИСТ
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
