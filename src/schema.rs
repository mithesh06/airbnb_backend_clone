// @generated automatically by Diesel CLI.

diesel::table! {
    listing_images (id) {
        id -> Uuid,
        listing_id -> Uuid,
        url -> Text,
        position -> Int4,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    listings (id) {
        id -> Uuid,
        owner_id -> Uuid,
        title -> Text,
        description -> Nullable<Text>,
        base_price_amount -> Int4,
        max_guests -> Int4,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    reservations (id) {
        id -> Uuid,
        listing_id -> Uuid,
        user_id -> Uuid,
        start_date -> Date,
        end_date -> Date,
        nights -> Int4,
        total_amount -> Int4,
        currency -> Text,
        status -> Text,
        idempotency_key -> Nullable<Text>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    user_images (id) {
        id -> Uuid,
        user_id -> Uuid,
        url -> Text,
        is_primary -> Nullable<Bool>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        username -> Text,
        password -> Text,
        name -> Nullable<Text>,
        profile_image_url -> Nullable<Text>,
        created_at -> Nullable<Timestamptz>,
    }
}

diesel::joinable!(listing_images -> listings (listing_id));
diesel::joinable!(listings -> users (owner_id));
diesel::joinable!(reservations -> listings (listing_id));
diesel::joinable!(reservations -> users (user_id));
diesel::joinable!(user_images -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    listing_images,
    listings,
    reservations,
    user_images,
    users,
);
