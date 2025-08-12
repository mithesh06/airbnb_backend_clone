use diesel::prelude::*;
use diesel::result::{DatabaseErrorInformation, DatabaseErrorKind, Error as DieselError};
use crate::models::{Reservation, BookingReservation};
use crate::schema::reservations;
use std::fmt;

struct SimpleDbError(String);

impl DatabaseErrorInformation for SimpleDbError {
    fn message(&self) -> &str { &self.0 }
    fn details(&self) -> Option<&str> { None }
    fn hint(&self) -> Option<&str> { None }
    fn table_name(&self) -> Option<&str> { None }
    fn column_name(&self) -> Option<&str> { None }
    fn constraint_name(&self) -> Option<&str> { None }
    fn statement_position(&self) -> Option<i32> { None }
}

impl fmt::Debug for SimpleDbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SimpleDbError").field(&self.0).finish()
    }
}

pub fn try_create_reservation(conn: &mut PgConnection, new_res: &BookingReservation) -> Result<Reservation, DieselError> {
    conn.transaction::<Reservation, DieselError, _>(|conn| {

        if let Some(ref key) = new_res.idempotency_key {
            if let Ok(existing_reservation) = reservations::table
                .filter(reservations::idempotency_key.eq(key))
                .first::<Reservation>(conn) {
                return Ok(existing_reservation);
            }
        }

        let conflict = reservations::table
            .filter(reservations::listing_id.eq(new_res.listing_id))
            .filter(reservations::start_date.lt(new_res.end_date))
            .filter(reservations::end_date.gt(new_res.start_date))
            .first::<Reservation>(conn)
            .optional()?;

        if conflict.is_some() {
            return Err(DieselError::DatabaseError(
                DatabaseErrorKind::UniqueViolation,
                Box::new(SimpleDbError("Listing already booked for these dates".to_string())),
            ));
        }

        let inserted_reservation: Reservation = diesel::insert_into(reservations::table)
            .values(new_res)
            .get_result(conn)?;

        let updated_reservation = diesel::update(reservations::table.find(inserted_reservation.id))
            .set(reservations::status.eq("Success"))
            .get_result(conn)?;

        Ok(updated_reservation)
    })
}
