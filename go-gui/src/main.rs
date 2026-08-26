//#![windows_subsystem = "windows"]

mod app;
mod config;
mod engine;
mod game;
mod messages;
mod styles;
mod util;
mod views;

use app::GoGuiApp;

fn load_app_icon() -> Option<iced::window::Icon> {
    let icon_bytes = include_bytes!("../resources/go-kit.ico");
    let img = image::load_from_memory_with_format(icon_bytes, image::ImageFormat::Ico).ok()?;
    let rgba = img.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());
    iced::window::icon::from_rgba(rgba.into_raw(), width, height).ok()
}

pub fn main() -> iced::Result {
    let window_settings = iced::window::Settings {
        size: iced::Size::new(1280.0, 880.0),
        icon: load_app_icon(),
        ..Default::default()
    };

    iced::application(GoGuiApp::default, GoGuiApp::update, GoGuiApp::view)
        .subscription(GoGuiApp::subscription)
        .window(window_settings)
        .title("Go GUI - Professional Baduk / Weiqi Desktop")
        .run()
}
