use actix_web::{get, post, web, HttpResponse, Responder};
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use serde::Serialize;
use uuid::Uuid;

use crate::models::{BookingReservation, Listing};
use crate::{db::DbPool, models::{NewReservation, Reservation}, schema::reservations, services::reservations::try_create_reservation};

#[post("")]
async fn create_reservation(
    pool: web::Data<DbPool>,
    new_reservation: web::Json<NewReservation>,
) -> impl Responder {
    println!("Inside the create reservation");
    let new_reservation = new_reservation.into_inner();

    let pool_clone = pool.clone();
    let result = web::block(move || {
        let mut conn = pool_clone.get().expect("couldn't get db connection");
        
        use crate::schema::listings::dsl::*;
        let listing = listings
            .find(new_reservation.listing_id)
            .first::<Listing>(&mut conn)
            .map_err(|e| DieselError::NotFound)?;

        let per_night_charge = listing.base_price_amount;

        // Calculate total amount
        let calculated_amount = per_night_charge * new_reservation.nights;
        let booked_reservation = BookingReservation::from((new_reservation, calculated_amount, "pending".to_string()));
        try_create_reservation(&mut conn, &booked_reservation)
    })
    .await;
    println!("Result from try_create_reservation: {:?}", result);

    match result {
        Ok(Ok(reservation)) => HttpResponse::Ok().json(reservation),

        Ok(Err(diesel_err)) => {
            match diesel_err {
                DieselError::DatabaseError(kind, info) => match kind {
                    DatabaseErrorKind::UniqueViolation => {
                        HttpResponse::Conflict().json(serde_json::json!({
                            "status": "Failed",
                            "error": info.message(),
                        }))
                    }
                    _ => HttpResponse::InternalServerError().json(serde_json::json!({
                        "status": "Failed",
                        "error": info.message(),
                    })),
                },
                _ => HttpResponse::InternalServerError().json(serde_json::json!({
                    "status": "Failed",
                    "error": diesel_err.to_string(),
                })),
            }
        }
        Err(block_err) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "status": "Failed",
                "error": format!("Internal error: {}", block_err),
            }))
        }
    }
}


#[get("/{id}")]
async fn get_reservation(
    pool: web::Data<DbPool>,
    path: web::Path<Uuid>
) -> impl Responder {
    let conn = &mut pool.get().expect("couldn't get db connection");

    let result = reservations::table
        .find(path.into_inner())
        .first::<Reservation>(conn);

    match result {
        Ok(res) => HttpResponse::Ok().json(res),
        Err(_) => HttpResponse::NotFound().body("Reservation not found"),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_reservation)
       .service(get_reservation);
}
