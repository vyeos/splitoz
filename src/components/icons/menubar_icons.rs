use dioxus::prelude::*;

#[allow(non_snake_case)]
pub fn ActivityIcon(size: &'static str, color: &'static str) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: size,
            height: size,
            view_box: "0 0 24 24",
            fill: "none",
            stroke: color,
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 3v16a2 2 0 0 0 2 2h16" },
            path { d: "m19 9-5 5-4-4-3 3" }
        }
    }
}

#[allow(non_snake_case)]
pub fn FriendsIcon(size: &'static str, color: &'static str) -> Element {
    rsx! {
        svg {
            xmlns:"http://www.w3.org/2000/svg",
            width: size,
            height: size,
            view_box:"0 0 24 24",
            fill:"none",
            stroke: color,
            stroke_width: "2",
            stroke_linecap:"round",
            stroke_linejoin:"round",
            class:"lucide lucide-user-round-icon lucide-user-round",
            circle {cx:"12", cy:"8", r:"5"},
            path {d:"M20 21a8 8 0 0 0-16 0"}
        }
    }
}

#[allow(non_snake_case)]
pub fn GroupsIcon(size: &'static str, color: &'static str) -> Element {
    rsx! {
        svg {
            xmlns:"http://www.w3.org/2000/svg", width: size, height: size,
            view_box:"0 0 24 24",
            fill:"none",
            stroke: color,
            stroke_width:"2",
            stroke_linecap:"round",
            stroke_linejoin:"round",
            class:"lucide lucide-users-round-icon lucide-users-round",
            path {d:"M18 21a8 8 0 0 0-16 0"}
            circle {cx:"10",cy:"8",r:"5"}
            path {d:"M22 20c0-3.37-2-6.5-4-8a5 5 0 0 0-.45-8.3"}
        }
    }
}

#[allow(non_snake_case)]
pub fn ProfileIcon(size: &'static str, color: &'static str) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: size,
            height: size,
            view_box: "0 0 24 24",
            fill: "none",
            stroke: color,
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M17.925 20.056a6 6 0 0 0-11.851.001" },
            circle { cx: "12", cy: "11", r: "4" },
            circle { cx: "12", cy: "12", r: "10" }
        }
    }
}
