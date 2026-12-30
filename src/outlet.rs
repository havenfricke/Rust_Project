use dioxus::prelude::*;
use crate::ui_components::Card;

/// The main UI outlet where components are used.
pub fn app() -> Element {
    rsx! {
        Card {
            title: "Counter",
            p { "Anything here is passed as children" }
        }
    }
}