use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use dotenvy::dotenv;
use std::env;

pub async fn connect_pool() -> Option<PgPool> {
    dotenv().ok();
    if let Ok(database_url) = env::var("DATABASE_URL") {
        match PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
        {
            Ok(pool) => Some(pool),
            Err(e) => {
                tracing::error!("Failed to connect to database: {}", e);
                None
            }
        }
    } else {
        tracing::info!("No DATABASE_URL configured; running in mock mode");

        None
    }
}
