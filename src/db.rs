use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};
use std::time::Duration;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};


pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub fn establish_connection_pool(database_url: &str) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(database_url.to_string());

    r2d2::Pool::builder()
        .max_size(10)
        .connection_timeout(Duration::from_secs(5))
        .build(manager)
        .expect("Failed to create DB connection pool")
}


pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations"); 

pub fn run_migrations(conn: &mut PgConnection) -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
    let applied_migrations = conn.run_pending_migrations(MIGRATIONS)?;
    for migration in applied_migrations {
        println!("Applied migration: {}", migration);
    }
    Ok(())
}