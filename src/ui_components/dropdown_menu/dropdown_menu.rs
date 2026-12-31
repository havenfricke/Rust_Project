use dioxus::prelude::*;
/// Dropdown menu component. Takes a read-only array of dropdown items -> Dropdown { items: &[["Option 1", "Option 2", "Option 3"]] }
#[component]
pub fn Dropdown(items: &'static [&'static str]) -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(|| "Select");

    rsx! {
        button { onclick: move |_| open.toggle(), "{selected}" }
        if open() {
            ul {
                for item in items {
                    li { key: "{item}",
                        button {
                            onclick: move |_| {
                                selected.set(item);
                                open.set(false);
                            },
                            "{item}"
                        }
                    }
                }
            }
        }
    }
}