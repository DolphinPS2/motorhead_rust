#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod look;
mod flag;
mod skins;
fn main() -> launcher::eframe::Result {
    let mut l = launcher::Launcher::new(&motorhead::GAME, look::MotorheadLook::new(), "motorhead");
    l.version = env!("CARGO_PKG_VERSION");
    l.icon = Some(look::icon());
    launcher::run(l)
}
