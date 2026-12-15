use crate::views::home::SterlingApp;
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
mod models;
mod views;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(SterlingApp::new)
            })
            .expect("failed to open window");
        });
}
