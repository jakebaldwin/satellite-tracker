use satellite_tracker::elements::ISS_NORAD_ID;
use satellite_tracker::elements::get_elements;
use sgp4::Elements;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Welcome to satellite-tracker. Establishing database connection...");

    dotenvy::dotenv().ok();

    let db_url = env::var("DATABASE_URL").expect("Database URL must be set in .env");

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    println!("Fetching the ISS latest location now...");
    let element: Elements = get_elements(&pool, ISS_NORAD_ID).await?;

    println!(
        "Celestrak data for NORAD ID: {} has right ascension: {}",
        ISS_NORAD_ID, element.right_ascension
    );

    Ok(())
}
