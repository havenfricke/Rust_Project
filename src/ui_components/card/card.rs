use dioxus::prelude::*;
/// A "card" style component. Returns an Element. Card(title: String, children: Element). 
#[component]
pub fn Card(title: String, children: Element) -> Element {
    rsx! {
        div {
            h3 { "{title}" }
            {children}
        }
    }
}