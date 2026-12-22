use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use chrono::{DateTime, TimeDelta, Utc};
use nalgebra::Vector3;
use satellite_tracker::elements::ISS_NORAD_ID;
use satellite_tracker::elements::get_elements;
use satellite_tracker::frames::EarthOrientationParameters;
use satellite_tracker::frames::EcefPosition;
use satellite_tracker::frames::TemePosition;
use satellite_tracker::frames::teme_position_to_ecef;
use satellite_tracker::propagation::propagate_position;
use serde::Serialize;
use sgp4::Elements;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::env;

#[derive(Serialize)]
struct TrajectoryPoint {
    ecef: EcefPosition,
    timestamp: DateTime<Utc>,
}

#[derive(Serialize)]
struct TrajectoryResponse {
    norad_id: i32,
    trajectory_points: Vec<TrajectoryPoint>,
}

fn satellite_routes() -> Router<PgPool> {
    Router::new().route("/{norad_id}/trajectory", get(get_trajectory))
}

async fn get_trajectory(
    State(pool): State<PgPool>,
    Path(norad_id): Path<i32>,
) -> Result<Json<TrajectoryResponse>, StatusCode> {
    println!("Fetching the ISS latest location now...");
    let element: Elements = get_elements(&pool, ISS_NORAD_ID)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let start = Utc::now();

    let timestamps = (0..=95).map(|minute| start + TimeDelta::minutes(minute));
    let eop = EarthOrientationParameters::default();
    let mut response = TrajectoryResponse {
        norad_id,
        trajectory_points: Vec::new(),
    };

    for timestamp in timestamps {
        let teme_prediction = propagate_position(&element, timestamp)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let teme = TemePosition(Vector3::new(
            teme_prediction.position[0],
            teme_prediction.position[1],
            teme_prediction.position[2],
        ));

        println!("Converting current propgagated prediction TEME (ECI) to ECEF");
        let ecef = teme_position_to_ecef(timestamp, teme, eop);

        let tp = TrajectoryPoint { ecef, timestamp };
        response.trajectory_points.push(tp);
    }

    Ok(Json(response))
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let db_url = env::var("DATABASE_URL").expect("Database URL must be set in .env");

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to database");

    let app = Router::new()
        .route("/health", get(health_check))
        .nest("/api/satellites", satellite_routes())
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind to port 3000");

    println!("Listening on http://{}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.expect("Server failed");
}

async fn health_check() -> &'static str {
    "OK"
}
