use crate::types::*;
use dioxus::prelude::*;

#[component]
pub fn Friends() -> Element {
    let users = vec![
        User {
            id: 1,
            name: "Aarav".to_string(),
            email: "aarav@example.com".to_string(),
            payment_link: Some("upi://pay?pa=aarav@upi".to_string()),
        },
        User {
            id: 2,
            name: "Diya".to_string(),
            email: "diya@example.com".to_string(),
            payment_link: Some("upi://pay?pa=diya@upi".to_string()),
        },
        User {
            id: 3,
            name: "Kabir".to_string(),
            email: "kabir@example.com".to_string(),
            payment_link: None,
        },
        User {
            id: 4,
            name: "Meera".to_string(),
            email: "meera@example.com".to_string(),
            payment_link: Some("upi://pay?pa=meera@upi".to_string()),
        },
        User {
            id: 5,
            name: "Rohan".to_string(),
            email: "rohan@example.com".to_string(),
            payment_link: None,
        },
    ];

    let group = Group {
        id: 1,
        name: "Goa Trip".to_string(),
        link: "spitox.app/groups/goa-trip".to_string(),
        group_type: GroupType::Trip,
        currency: "INR".to_string(),
        created_by: users[0].clone(),
        members: users.clone(),
        simplified_debts: true,
        whiteboard: Some("Plan stays, food, and cab splits here.".to_string()),
        default_split_type: SplitType::Equal,
    };

    rsx! {
        div {
            h1 { "{group.name}" }
            p { "Members: {group.members.len()}" }

            ul {
                for user in group.members {
                    li {
                        "{user.name} - {user.email}"
                    }
                }
            }
        }
    }
}
