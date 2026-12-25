use lynx_leptos::{ev, html::*, prelude::*};

fn main() {
    lynx_leptos::launch(app);
}

fn app() -> impl IntoView {
    let (count, set_count) = signal(0);
    div()
        .style(("width", "100%"))
        .style(("height", "100%"))
        .style(("align-items", "center"))
        .style(("justify-content", "center"))
        .child(
            p().style(("font-size", "32px"))
                .style(("color", "#2563eb"))
                .on(ev::click, move |_| set_count.update(|n| *n += 1))
                .child(("Count: ", move || count.get(), "  (+1)")),
        )
}
