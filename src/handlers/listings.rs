use actix_web::{get, post, web, HttpResponse, Responder};
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use uuid::Uuid;

use crate::{models::{Listing, NewListing}, schema::listings, db::DbPool};

#[post("/create")]
async fn create_listing(
    pool: web::Data<DbPool>,
    new_listing: web::Json<NewListing>,
) -> impl Responder {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            log::error!("Failed to get DB connection: {}", e);
            return HttpResponse::InternalServerError().body("Database connection error");
        }
    };

    let inserted = diesel::insert_into(listings::table)
        .values(new_listing.into_inner())
        .get_result::<Listing>(&mut conn);

    match inserted {
        Ok(listing) => {
            log::info!("Listing created successfully: {:?}", listing);
            HttpResponse::Ok().json(listing)
        }
        Err(err) => {
            log::error!("Failed to insert listing: {:?}", err);
            match err {
                DieselError::DatabaseError(kind, info) => {
                    match kind {
                        DatabaseErrorKind::UniqueViolation => {
                            HttpResponse::Conflict()
                                .body(format!("Listing conflict: {}", info.message()))
                        }
                        DatabaseErrorKind::ForeignKeyViolation => {
                            HttpResponse::BadRequest()
                                .body(format!("Invalid foreign key: {}", info.message()))
                        }
                        _ => HttpResponse::InternalServerError()
                            .body(format!("Database error: {}", info.message())),
                    }
                }
                DieselError::NotFound => {
                    HttpResponse::NotFound().body("Resource not found")
                }
                _ => HttpResponse::InternalServerError()
                    .body(format!("Unexpected database error: {}", err)),
            }
        }
    }
}

#[get("/{id}")]
async fn get_listing(
    pool: web::Data<DbPool>,
    path: web::Path<Uuid>
) -> impl Responder {
    let conn = &mut pool.get().expect("couldn't get db connection");

    let result = listings::table
        .find(path.into_inner())
        .first::<Listing>(conn);

    match result {
        Ok(listing) => HttpResponse::Ok().json(listing),
        Err(_) => HttpResponse::NotFound().body("Listing not found"),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(create_listing)
       .service(get_listing);
}
