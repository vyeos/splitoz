use crate::components::icons::{ActivityIcon, FriendsIcon, GroupsIcon, ProfileIcon};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Menubar() -> Element {
    let links = [
        (Route::Friends {}, "Friends", FriendsIcon()),
        (Route::Groups {}, "Groups", GroupsIcon()),
        (Route::Activity {}, "Activity", ActivityIcon()),
        (Route::Profile {}, "Profile", ProfileIcon()),
    ];

    rsx! {
        div {
            class: "px-6 py-2 w-full absolute bottom-5 border-t flex items-center justify-between",
            for (route, text, icon) in links {
                Link {
                    class: "flex flex-col items-center gap-1 font-semibold text-sm",
                    to: route,
                    { icon },
                    span { "{text}" }
                }
            }
        }
        Outlet::<Route> {}
    }
}
