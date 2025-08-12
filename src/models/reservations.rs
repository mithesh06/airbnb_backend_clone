use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use diesel::{Queryable, Identifiable, Associations, Insertable};

use crate::{models::{Listing, User}, schema::reservations};

#[derive(Debug, Serialize, Deserialize, Queryable, Identifiable, Associations)]
#[diesel(table_name = reservations)]
#[diesel(belongs_to(Listing))]
#[diesel(belongs_to(User))]
pub struct Reservation {
    pub id: Uuid,
    pub listing_id: Uuid,
    pub user_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub nights: i32,
    pub total_amount: i32,
    pub currency: String,
    pub status: String,
    pub idempotency_key: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewReservation {
    pub listing_id: Uuid,
    pub user_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub nights: i32,
    pub currency: String,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name = reservations)]
pub struct BookingReservation {
    pub listing_id: Uuid,
    pub user_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub nights: i32,
    pub total_amount: i32,
    pub currency: String,
    pub status: String,
    pub idempotency_key: Option<String>,
}

impl From<(NewReservation, i32, String)> for BookingReservation {
    fn from((new_res, total_amount, status): (NewReservation, i32, String)) -> Self {
        BookingReservation {
            listing_id: new_res.listing_id,
            user_id: new_res.user_id,
            start_date: new_res.start_date,
            end_date: new_res.end_date,
            nights: new_res.nights,
            total_amount,
            currency: new_res.currency,
            status,
            idempotency_key: new_res.idempotency_key,
        }
    }
}
