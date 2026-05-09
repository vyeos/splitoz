// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::query_builder::QueryId, Clone, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "GroupType"))]
    pub struct GroupType;
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::GroupType;

    groups (id) {
        id -> Uuid,
        name -> Text,
        group_link -> Text,
        group_type -> GroupType,
        currency -> Text,
        created_by_user_id -> Uuid,
        created_at -> Timestamp,
        deleted_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        name -> Text,
        email -> Text,
        password -> Text,
        payment_link -> Nullable<Text>,
        created_at -> Timestamp,
        deleted_at -> Nullable<Timestamp>,
    }
}

diesel::joinable!(groups -> users (created_by_user_id));

diesel::allow_tables_to_appear_in_same_query!(groups, users,);
