#[macro_use]
extern crate diesel;

use dioxus::prelude::*;
use views::{Activity, Friends, Groups, Menubar, Profile};

mod db;
mod models;
mod schema;

mod components;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
enum Route {
    #[layout(Menubar)]
    #[route("/")]
    Friends {},
    #[route("/groups")]
    Groups {},
    #[route("/activity")]
    Activity {},
    #[route("/profile")]
    Profile {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::LaunchBuilder::new()
        // .with_cfg(mobile_window_config())
        .launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0, viewport-fit=cover",
        }
        document::Meta {
            name: "apple-mobile-web-app-status-bar-style",
            content: "black-translucent",
        }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Router::<Route> {}
    }
}

// #[cfg(all(feature = "mobile", target_os = "ios"))]
// fn mobile_window_config() -> dioxus::mobile::Config {
//     use dioxus::mobile::tao::platform::ios::WindowBuilderExtIOS;
//     use dioxus::mobile::{Config, WindowBuilder};

//     Config::new().with_window(
//         WindowBuilder::new()
//             .with_prefers_status_bar_hidden(true)
//             .with_prefers_home_indicator_hidden(true),
//     )
// }

// #[cfg(not(all(feature = "mobile", target_os = "ios")))]
// fn mobile_window_config() -> () {}
