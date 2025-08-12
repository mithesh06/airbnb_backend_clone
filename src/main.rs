use actix_web::{web, App, HttpServer};
use std::io;

mod config;
mod db;
pub mod models;
pub mod handlers;
pub mod routes;
mod schema;
pub mod services;


#[actix_web::main]
async fn main() -> io::Result<()> {

    let cfg = config::Config::from_env();

    let pool = db::establish_connection_pool(&cfg.database_url);

    {
        let mut conn = pool.get().expect("Failed to get DB connection for migrations");
        db::run_migrations(&mut conn).expect("Failed to run migrations");
        println!("Migrations applied successfully");
    }

    let pool_data = web::Data::new(pool);

    println!("Starting server on http://{}", cfg.server_addr);

    HttpServer::new(move || {
        App::new()
            .app_data(pool_data.clone())
            .configure(routes::configure) 
    })
    .bind(&cfg.server_addr)?
    .run()
    .await
}
