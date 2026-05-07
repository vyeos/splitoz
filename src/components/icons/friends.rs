use dioxus::prelude::*;

#[allow(non_snake_case)]
pub fn FriendsIcon() -> Element {
    rsx! {
        svg {
            xmlns:"http://www.w3.org/2000/svg",
            width:"24",
            height:"24",
            view_box:"0 0 24 24",
            fill:"none",
            stroke:"currentColor",
            stroke_width: "2",
            stroke_linecap:"round",
            stroke_linejoin:"round",
            class:"lucide lucide-user-round-icon lucide-user-round",
            circle {cx:"12", cy:"8", r:"5"},
            path {d:"M20 21a8 8 0 0 0-16 0"}
        }
    }
}
