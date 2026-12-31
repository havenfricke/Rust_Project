use dioxus::prelude::*;
use crate::ui_components::Card;
use crate::ui_components::Dropdown;

/// The main UI outlet where components are used.
#[component]
pub fn app() -> Element {
    rsx! {
        Card {
            title: "Card Title",
            div { 
                Dropdown {
                    items: &["Option 1", "Option 2", "Option 3"]
                } 
            }
        }
    }
}