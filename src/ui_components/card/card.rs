use dioxus::prelude::*;
/// A "card" style component. Returns an Element. Card(title: String, children: Element). 
#[component]
pub fn Card(title: String, children: Element) -> Element {
    rsx! {
        div { 
            background_color: "black",
            color: "white",
            padding: "20px",
            border_radius: "8px",
            h3 { "{title}" }
            {children}
        }
    }
}