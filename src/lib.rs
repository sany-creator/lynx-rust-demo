use lynx_dioxus::prelude::*;

lynx_dioxus::export!(App);

#[component]
pub fn App() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        div {
            width: "100%", height: "100%",
            align_items: "center", justify_content: "center",
            p {
                font_size: "32px", color: "#2563eb",
                onclick: move |_| count += 1,
                "Count: {count}  (+1)"
            }
        }
    }
}
