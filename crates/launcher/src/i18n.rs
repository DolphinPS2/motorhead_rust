use crate::look::Lang;

pub const TABS: &[(&str, &str)] = &[
    ("Игра", "Game"), ("Экран", "Display"), ("Видео", "Video"), ("Графика", "Graphics"),
    ("Звук", "Audio"), ("Аудио", "Audio"), ("Управление", "Controls"), ("Геймпад", "Gamepad"),
    ("Руль", "Wheel"), ("Дополнительно", "Extra"), ("Сохранения", "Saves"),
];

pub const UI: &[(&str, &str)] = &[
    ("Готово к запуску.", "Ready to launch."),
    ("Установка", "Installation"),
    ("Папка игры", "Game folder"),
    ("Открыть папку", "Open folder"),
    ("Обзор", "Browse"),
    ("Образ диска", "Disc image"),
    ("Образ не выбран", "No disc image selected"),
    ("Установить", "Install"),
    ("Установка игры...", "Installing game..."),
    ("Игра успешно установлена.", "Game installed successfully."),
    ("Сначала выберите образ диска игры.", "Please select a game disc image first."),
    ("Играть", "Play"),
    ("Резервные копии", "Backups"),
    ("Создать копию", "Create backup"),
    ("Копий пока нет", "No backups yet"),
    ("Восстановить", "Restore"),
    ("Игра ещё не установлена.", "Game is not installed yet."),
    ("Подтверждение", "Confirmation"),
    ("Да", "Yes"),
    ("Нет", "No"),
    ("Добавить", "Bind"),
    ("Назначить", "Assign"),
    ("Отмена", "Cancel"),
    ("Очистить", "Clear"),
    ("Нажмите кнопку или отклоните стик...", "Press a button or move a stick..."),
    ("Поверните...", "Turn axis..."),
    ("Пожалуйста, дождитесь завершения операции.", "Please wait for the current operation to finish."),
    ("Образ диска игры (.cue с файлами .bin, .iso, .bin, .img, .mdf): игра и музыка распакуются при первом запуске, сам образ не изменяется.",
     "Game disc image (.cue with .bin files, .iso, .bin, .img, .mdf): game and music extract on first run; the image itself stays untouched."),
    ("Изменения сохраняются сразу и применяются при запуске. Наведите курсор на пункт для подсказки.",
     "Changes are saved immediately and applied on launch. Hover over an item for details."),
    ("Сначала закройте игру. Восстановить эту резервную копию? Текущие файлы будут предварительно сохранены.",
     "Close the game first. Restore this backup? Current files will be backed up beforehand."),
];

pub const OPTIONS: &[(&str, &str)] = &[
    ("Полный экран", "Fullscreen"),
    ("Без рамок на весь экран (также Alt+Enter)", "Borderless fullscreen (also Alt+Enter)"),
    ("Разрешение", "Resolution"),
    ("Размер окна и рендера. Авто: по размеру окна", "Window and render size. Auto: match window"),
    ("Авто", "Auto"),
    ("Сглаживание", "Anti-aliasing"),
    ("Сглаживание краёв (MSAA)", "Edge smoothing (MSAA)"),
    ("Выкл", "Off"), ("Вкл", "On"),
    ("Текстуры", "Textures"),
    ("Фильтрация текстур трассы и машин", "Track and car texture filtering"),
    ("Оригинал", "Original"), ("Трилинейная", "Trilinear"),
    ("Анизотропная 2x", "Anisotropic 2x"), ("Анизотропная 4x", "Anisotropic 4x"),
    ("Анизотропная 8x", "Anisotropic 8x"), ("Анизотропная 16x", "Anisotropic 16x"),
    ("Чёткость вдалеке", "Mipmap sharpness"),
    ("Резкость дороги вдалеке (только с фильтрацией)", "Distant road sharpness (filtered only)"),
    ("Чётче", "Sharper"), ("Ещё чётче", "Much sharper"), ("Макс. чёткость", "Sharpest"),
    ("Мягкие блики", "Soft glare"),
    ("Фары и фонари не засвечивают экран в белое пятно", "Headlights and lamps will not white-out the screen"),
    ("Счётчик FPS", "FPS counter"),
    ("Счётчик кадров в углу экрана", "Frame rate counter in the corner"),
    ("Широкий экран", "Widescreen"),
    ("Гонка на всю ширину окна (Hor+)", "Race across full window width (Hor+)"),
    ("HUD по краям", "HUD at the edges"),
    ("Спидометр, время и карта по краям окна (выкл: по центру 4:3)", "Speed, times and map at window edges (off: 4:3 center)"),
    ("Размер HUD", "HUD size"),
    ("Масштаб спидометра, времени и карты в углах экрана", "Scale of speed, times and map in screen corners"),
    ("Вертикальная синхронизация", "Vsync"),
    ("Лимит кадров", "Frame limit"),
    ("Максимум кадров в секунду в гонке. Экран: по частоте монитора", "Max FPS in race. Display: monitor refresh rate"),
    ("Экран", "Display"), ("Без лимита", "Unlimited"),
    ("Виброотдача", "Rumble"), ("Вибрация при ударах и неровностях", "Vibration on crashes and bumps"),
    ("Вибрация дороги", "Road rumble"), ("Вибрация от скорости (кочки всегда)", "Speed vibration (bumps always)"),
    ("Слабая", "Light"), ("Средняя", "Medium"), ("Полная", "Full"),
    ("Мёртвая зона", "Dead zone"), ("Порог в центре стика (0% для стиков Холла)", "Center stick threshold (0% for Hall sticks)"),
    ("Угол поворота руля", "Wheel rotation"), ("Ход руля до максимального выворота", "Wheel travel to full lock"),
    ("Центровка руля", "Wheel centering"), ("Сила возврата руля в центр", "How strongly wheel pulls back to center"),
    ("Эффекты руля", "Wheel effects"), ("Сила отдачи руля от дороги и столкновений", "How strongly crashes and road shake wheel"),
    ("Поворот налево", "Steer left"), ("Поворот направо", "Steer right"),
    ("Газ", "Accelerate"), ("Тормоз", "Brake"),
    ("Передача вверх", "Gear up"), ("Передача вниз", "Gear down"),
    ("Ручной тормоз", "Handbrake"), ("Сигнал", "Horn"),
    ("Вид назад", "Rear view"), ("Смена камеры", "Next camera"), ("Меню паузы", "Pause menu"),
    ("Поворот руля", "Wheel steering"), ("Педаль газа", "Wheel gas"), ("Педаль тормоза", "Wheel brake"),
    ("Enter, затем кнопка геймпада для назначения. X или Del — очистить", "Enter, then press gamepad button to bind. X or Del clears"),
    ("Нажмите Enter и поверните руль вправо. X или Delete — очистить", "Enter, then turn wheel right. X or Delete clears"),
    ("Нажмите Enter и выжмите газ. X или Delete — очистить", "Enter, then press gas pedal. X or Delete clears"),
    ("Нажмите Enter и выжмите тормоз. X или Delete — очистить", "Enter, then press brake pedal. X or Delete clears"),
];

pub fn tr(text: &str, lang: Lang) -> String {
    if lang == Lang::Ru { return text.to_string(); }
    for list in [TABS, UI, OPTIONS] {
        for &(ru, en) in list {
            if ru == text { return en.to_string(); }
        }
    }
    text.to_string()
}
