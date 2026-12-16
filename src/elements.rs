use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use sgp4::Elements;
use sqlx::{FromRow, PgPool};

pub const ISS_NORAD_ID: i32 = 25544;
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
pub async fn get_elements(
    pool: &PgPool,
    norad_id: i32,
) -> Result<Elements, Box<dyn std::error::Error>> {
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
        return parse_single(row.raw_json);
    }

    println!("Cache is older than 2 hours old, or missing. Fetching new ISS data...");
    let url = format!("https://celestrak.org/NORAD/elements/gp.php?CATNR={norad_id}&FORMAT=JSON");
    let body = reqwest::get(&url).await?.text().await?;
    let value: serde_json::Value = serde_json::from_str(&body)?;
    let element = parse_single(value)?;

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
    .bind(element.datetime.and_utc())
    .bind(serde_json::from_str::<Value>(&body)?)
    .execute(pool)
    .await?;

    Ok(element)
}

fn is_fresh(fetched_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    now - fetched_at < CACHE_TTL
}

fn parse_single(raw: Value) -> Result<Elements, Box<dyn std::error::Error>> {
    let elements: Vec<Elements> = serde_json::from_value(raw)?;

    let Some(first) = elements.first() else {
        return Err("parse_single unable to read element".into());
    };

    Ok(first.clone())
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
