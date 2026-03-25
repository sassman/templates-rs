use gpui::{prelude::*, px, size, App, Application, Bounds, WindowBounds, WindowOptions};

mod views;

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(400.0), px(300.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| views::counter_view::Counter::new()),
        )
        .unwrap();
        cx.activate(true);
    });
}
