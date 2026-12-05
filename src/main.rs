use gpui_kit::base::StyledExt;
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;

struct MessagePanel;

impl Render for MessagePanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            .child(format!("hello world"))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| MessagePanel)
        })
        .expect("failed to open window");
    });
}
