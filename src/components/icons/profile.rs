use dioxus::prelude::*;

#[allow(non_snake_case)]
pub fn ProfileIcon() -> Element {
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
            path { d: "M17.925 20.056a6 6 0 0 0-11.851.001" },
            circle { cx: "12", cy: "11", r: "4" },
            circle { cx: "12", cy: "12", r: "10" }
        }
    }
}
