#![windows_subsystem = "windows"]
use gpui::{prelude::*, *};
use gpui_platform::application;

struct Blud;
impl Render for Blud {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(rgb(0x123747)).text_color(rgb(0xfff7db)).child("blud")
    }
}
fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(460.), px(648.)), cx);
        cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            is_resizable: false,
            titlebar: Some(TitlebarOptions { title: Some("blud".into()), ..Default::default() }),
            ..Default::default()
        }, |_,cx| cx.new(|_| Blud)).unwrap();
        cx.on_window_closed(|cx| { if cx.windows().is_empty(){cx.quit()} }).detach();
        cx.activate(true);
    });
}
