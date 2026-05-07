use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Menubar() -> Element {
    let links = [
        (Route::Friends {}, "Friends"),
        (Route::Groups {}, "Groups"),
        (Route::Activity {}, "Activity"),
        (Route::Profile {}, "Profile"),
    ];

    rsx! {
        div {
            class: "flex items-center justify-between",
            for (route, text) in links {
                Link {
                    to: route,
                    class: "no-underline hover:cursor-pointer hover:text-[#91a4d2]",
                    "{text}"
                }
            }
        }
        Outlet::<Route> {}
    }
}
