use gpui::{div, prelude::*, rgb, Context, Window};

pub struct Counter {
    count: i64,
}

impl Counter {
    pub fn new() -> Self {
        Self { count: 0 }
    }

    fn increment(&mut self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        cx.notify();
    }

    fn decrement(&mut self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.count -= 1;
        cx.notify();
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .size_full()
            .bg(rgb(0x2e2e2e))
            .text_color(rgb(0xffffff))
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .child(format!("Count: {}", self.count)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("increment")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x4CAF50))
                            .text_color(rgb(0xffffff))
                            .rounded_md()
                            .cursor_pointer()
                            .child("+1")
                            .on_click(cx.listener(Self::increment)),
                    )
                    .child(
                        div()
                            .id("decrement")
                            .px_4()
                            .py_2()
                            .bg(rgb(0xF44336))
                            .text_color(rgb(0xffffff))
                            .rounded_md()
                            .cursor_pointer()
                            .child("-1")
                            .on_click(cx.listener(Self::decrement)),
                    ),
            )
    }
}
