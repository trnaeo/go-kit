mod app;
mod config;
mod engine;
mod game;
mod messages;
mod styles;
mod util;
mod views;

use app::GoGuiApp;

pub fn main() -> iced::Result {
    iced::application(
        GoGuiApp::default,
        GoGuiApp::update,
        GoGuiApp::view,
    )
    .subscription(GoGuiApp::subscription)
    .window_size((1280.0, 880.0))
    .title("Go GUI - Professional Baduk / Weiqi Desktop")
    .run()
}
