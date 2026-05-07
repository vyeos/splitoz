use dioxus::prelude::*;

#[allow(non_snake_case)]
pub fn ActivityIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "24",
            height: "24",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 3v16a2 2 0 0 0 2 2h16" },
            path { d: "m19 9-5 5-4-4-3 3" }
        }
    }
}
