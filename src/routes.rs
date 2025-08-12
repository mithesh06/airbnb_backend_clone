use actix_web::web;

use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/health")
            .service(handlers::health::health_check),
    )
    .service(
        web::scope("/users")
            .service(handlers::users::signup)
            .service(handlers::users::signin),
    )
    .service(
        web::scope("/listings")
        .service(handlers::listings::create_listing)
        .service(handlers::listings::get_listing),
    )
    .service(
        web::scope("/reservations")
            .service(handlers::reservations::create_reservation)
            .service(handlers::reservations::get_reservation),
    );
}

