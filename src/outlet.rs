use dioxus::prelude::*;
use crate::ui_components::Card;

pub fn app() -> Element {
    rsx! {
        Card {
            title: "Counter",
            p { "Anything here is passed as children" }
        }
    }
}