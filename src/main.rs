use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use sgp4::Elements;
use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};
use std::env;

const ISS_NORAD_ID: i32 = 25544;
const CACHE_TTL: TimeDelta = TimeDelta::hours(2);

#[derive(Debug, FromRow)]
pub struct ElementsCachedRow {
    pub fetched_at: DateTime<Utc>,
    pub raw_json: serde_json::Value,
}

// Get CelesTrak Elements data for particular NORAD ID
//
// This method will grab from cache if the data is fresh (within 2 hours of
// previus fetch, in compliance with CelesTrak TOS) else fetch and upsert
async fn get_elements(
    pool: &PgPool,
    norad_id: i32,
) -> Result<Vec<Elements>, Box<dyn std::error::Error>> {
    println!("Entering fetch_iss_latest. Fetching database for ISS...");
    let cached = sqlx::query_as::<_, ElementsCachedRow>(
        "SELECT fetched_at, raw_json FROM elements WHERE norad_cat_id = $1 ORDER BY epoch DESC LIMIT 1",
    )
    .bind(norad_id)
    .fetch_optional(pool)
    .await?;

    if let Some(row) = cached
        && is_fresh(row.fetched_at, Utc::now())
    {
        println!("Cache is recent. Using that data...");
        return Ok(serde_json::from_value(row.raw_json)?);
    }

    println!("Cache is older than 2 hours old, or missing. Fetching new ISS data...");
    let url = format!("https://celestrak.org/NORAD/elements/gp.php?CATNR={norad_id}&FORMAT=JSON");
    let body = reqwest::get(&url).await?.text().await?;
    let elements: Vec<Elements> = serde_json::from_str(&body)?;

    let Some(first) = elements.first() else {
        return Err(format!("no GP data returned for NORAD {norad_id}").into());
    };

    sqlx::query(
        r#"
        INSERT INTO elements (norad_cat_id, epoch, fetched_at, raw_json)
        VALUES ($1, $2, NOW(), $3)
        ON CONFLICT (norad_cat_id, epoch)
        DO UPDATE SET
            fetched_at = NOW(),
            raw_json = EXCLUDED.raw_json
        "#,
    )
    .bind(norad_id)
    .bind(first.datetime.and_utc())
    .bind(serde_json::from_str::<Value>(&body)?)
    .execute(pool)
    .await?;

    Ok(elements)
}

fn is_fresh(fetched_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    now - fetched_at < CACHE_TTL
}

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
    let elements: Vec<Elements> = get_elements(&pool, ISS_NORAD_ID).await?;

    for element in elements {
        println!(
            "Celestrak data for NORAD ID: {} has right ascension: {}",
            ISS_NORAD_ID, element.right_ascension
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(TimeDelta::seconds(1), true)]
    #[case(CACHE_TTL - TimeDelta::seconds(1), true)]
    #[case(CACHE_TTL, false)]
    #[case(CACHE_TTL + TimeDelta::seconds(1), false)]
    fn is_fresh_when_fresh(#[case] delta: TimeDelta, #[case] fresh: bool) {
        let now: DateTime<Utc> = Utc::now();
        let fetched_at: DateTime<Utc> = now - delta;

        assert_eq!(fresh, is_fresh(fetched_at, now));
    }
}
