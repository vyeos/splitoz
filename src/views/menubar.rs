use crate::components::icons::{ActivityIcon, FriendsIcon, GroupsIcon, ProfileIcon};
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Menubar() -> Element {
    let current_route: Route = use_route();
    let icon_size = "24";
    let active_color = "var(--primary)";
    let inactive_color = "var(--foreground)";

    let friends_active = current_route == (Route::Friends {});
    let groups_active = current_route == (Route::Groups {});
    let activity_active = current_route == (Route::Activity {});
    let profile_active = current_route == (Route::Profile {});

    let links = [
        (
            Route::Friends {},
            "Friends",
            FriendsIcon(
                icon_size,
                if friends_active {
                    active_color
                } else {
                    inactive_color
                },
            ),
            friends_active,
        ),
        (
            Route::Groups {},
            "Groups",
            GroupsIcon(
                icon_size,
                if groups_active {
                    active_color
                } else {
                    inactive_color
                },
            ),
            groups_active,
        ),
        (
            Route::Activity {},
            "Activity",
            ActivityIcon(
                icon_size,
                if activity_active {
                    active_color
                } else {
                    inactive_color
                },
            ),
            activity_active,
        ),
        (
            Route::Profile {},
            "Profile",
            ProfileIcon(
                icon_size,
                if profile_active {
                    active_color
                } else {
                    inactive_color
                },
            ),
            profile_active,
        ),
    ];

    rsx! {
        div {
            class: "py-2 w-full absolute bottom-5 border-t flex items-center justify-between",
            for (route, text, icon, is_active) in links {
                Link {
                    class: "px-3 flex-1 flex flex-col items-center gap-1 font-semibold text-sm",
                    style: if is_active { "color: var(--primary);" } else { "color: var(--foreground);" },
                    to: route,
                    { icon },
                    span { "{text}" }
                }
            }
        }
        Outlet::<Route> {}
    }
}
