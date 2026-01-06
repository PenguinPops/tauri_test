pub mod domain;
pub mod infrastructure;
pub mod application;
pub mod api;

use infrastructure::postgres_repo::PostgresRepository;
use application::service::LicenseService;
use api::commands::*;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use dotenv::dotenv;
use std::env;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenv().ok();

    tauri::Builder::default()
        .setup(|app| {
            let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

            let pool = tauri::async_runtime::block_on(async {
                PgPoolOptions::new()
                .max_connections(5)
                .connect(&db_url)
                .await
                .expect("Failed to connect to Postgres")
            });

            let repo = Arc::new(PostgresRepository::new(pool));

            let service = LicenseService::new(repo);

            app.manage(service);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_license,
            list_licenses
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}