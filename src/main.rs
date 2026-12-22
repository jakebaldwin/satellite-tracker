use nalgebra::Vector3;
use satellite_tracker::elements::ISS_NORAD_ID;
use satellite_tracker::elements::get_elements;
use satellite_tracker::frames::EarthOrientationParameters;
use satellite_tracker::frames::TemePosition;
use satellite_tracker::frames::teme_position_to_ecef;
use satellite_tracker::propagation::propagate_position;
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

    println!("Now starting test of propagation");

    let utc = element.datetime.and_utc();

    let teme_prediction = propagate_position(element, utc)?;

    // until we pull real eop from CelesTrak use default
    let eop = EarthOrientationParameters::default();

    let teme = TemePosition(Vector3::new(
        teme_prediction.position[0],
        teme_prediction.position[1],
        teme_prediction.position[2],
    ));

    let ecef = teme_position_to_ecef(utc, teme, eop);

    println!(
        "The ECEF output of the ISS at the last pull was: ({}, {}, {})",
        ecef.0[0], ecef.0[1], ecef.0[2],
    );

    Ok(())
}
