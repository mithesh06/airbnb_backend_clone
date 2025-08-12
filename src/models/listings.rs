use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use diesel::{Queryable, Identifiable, Associations, Insertable};

use crate::{models::User, schema::{listings, listing_images}};

#[derive(Debug, Serialize, Deserialize, Queryable, Identifiable, Associations)]
#[diesel(table_name = listings)]
#[diesel(belongs_to(User, foreign_key = owner_id))]
pub struct Listing {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub base_price_amount: i32,
    pub max_guests: i32,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name = listings)]
pub struct NewListing {
    pub owner_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub base_price_amount: i32,
    pub max_guests: i32,
}

#[derive(Debug, Serialize, Deserialize, Queryable, Identifiable, Associations)]
#[diesel(table_name = listing_images)]
#[diesel(belongs_to(Listing))]
pub struct ListingImage {
    pub id: Uuid,
    pub listing_id: Uuid,
    pub url: String,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name = listing_images)]
pub struct NewListingImage {
    pub listing_id: Uuid,
    pub url: String,
}
