/// Master ui_component module list. For each folder UI component created, add global access here.
// Example: Import component to outlet.rs by using crate::ui_components::Card;
#[path = "card/card.rs"]
mod card;
pub use card::Card;

#[path = "dropdown_menu/dropdown_menu.rs"]
mod dropdown_menu;
pub use dropdown_menu::Dropdown;