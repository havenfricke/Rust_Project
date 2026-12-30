use dioxus::prelude::*;
/// A "card" style component. Returns an Element. Card(title: String, children: Element). 
#[component]
pub fn Card(title: String, children: Element) -> Element {
    let mut value = use_signal(|| 0);
    rsx! {
        div {
            h2 { "{value}" }
            h3 { "{title}" }
            {children}
            button { onclick: move |_| value -= 1, "Decrease" },
            button { onclick: move |_| value += 1, "Increase"}
        }
    }
}