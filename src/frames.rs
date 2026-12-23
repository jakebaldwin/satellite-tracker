//! Orbital coordinate frame of reference transformations and time conversions

use chrono::{DateTime, Utc};
use nalgebra::{Matrix3, Vector3};
use serde::Serialize;
use std::f64::consts::TAU;

pub const SECONDS_PER_DAY: f64 = 86400.0;
pub const J2000_JD: f64 = 2451545.0;
pub const DAYS_PER_JULIAN_CENTURY: f64 = 36525.0;
pub const NANOS_PER_SECOND: f64 = 1_000_000_000.0;

#[derive(Debug, Clone, Copy, Default)]
pub struct EarthOrientationParameters {
    /// radians. note these are published in arcseconds so must be converted
    /// before using this struct
    pub x_polar_rad: f64,
    pub y_polar_rad: f64,

    /// seconds
    pub ut1_minus_utc_s: f64,
}

/// TEME True Equator Mean Equinox (ECI) Position in kilometers
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TemePosition(pub Vector3<f64>);

/// ECEF Position in kilometers
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct EcefPosition(pub Vector3<f64>);

/// converts a UTC datetime object to a Julian Date
fn to_julian_date(dt: DateTime<Utc>) -> f64 {
    const UNIX_EPOCH_JD: f64 = 2440587.5;

    let seconds = dt.timestamp() as f64;
    let nanoseconds = dt.timestamp_subsec_nanos() as f64 / NANOS_PER_SECOND;

    UNIX_EPOCH_JD + (seconds + nanoseconds) / SECONDS_PER_DAY
}

/// converts a UT1 time to theta GMST82 radians. Returns a value in the range
/// [0, 2pi)
///
/// Note - other (newer) GMST standards are assumed to be incompatible with
/// this code since TEME requires GMST82
fn gmst82(jd_ut1: f64) -> f64 {
    let julian_centuries = (jd_ut1 - J2000_JD) / DAYS_PER_JULIAN_CENTURY;

    // Equation IAU-1982 GMST, Vallado eq. 3-45
    let theta_gmst82_seconds = 67310.54841
        + (DAYS_PER_JULIAN_CENTURY * SECONDS_PER_DAY + 8640184.812866) * julian_centuries
        + 0.093104 * (julian_centuries.powi(2))
        - (0.0000062 * julian_centuries.powi(3));

    // convert from seconds of sidereal time to radians
    theta_gmst82_seconds.rem_euclid(SECONDS_PER_DAY) * (TAU / SECONDS_PER_DAY)
}

/// Convert from TEME (True Equator Mean Equinox) (ECI) to ECEF coordinates.
///
/// # Description
///
/// Applies a rotation around the Z-axis using the Greenwich Mean Sidereal Time
/// computed for the given UTC timestamp. Returns the International Terrestrial
/// Reference Frame when Earth Orientation Parameters are specified, otherwise
/// the Pseudo-Earth Fixed results
///
/// # Arguments
///
/// * `date` - the UTC date of the input data
/// * `teme` - the TEME (ECI) position vector to be converted to ECEF
/// * `eop`  - earth orientation parameters allowing for more accurate approximation
///
pub fn teme_position_to_ecef(
    date: DateTime<Utc>,
    teme: TemePosition,
    eop: EarthOrientationParameters,
) -> EcefPosition {
    let position_teme: Vector3<f64> = teme.0;

    let jd_ut1: f64 = to_julian_date(date) + (eop.ut1_minus_utc_s / SECONDS_PER_DAY);

    let theta_gmst82_rad = gmst82(jd_ut1);

    let (sin_t, cos_t) = theta_gmst82_rad.sin_cos();

    // TEME to Pseudo-Earth Fixed
    let teme_to_pef = Matrix3::new(cos_t, sin_t, 0.0, -sin_t, cos_t, 0.0, 0.0, 0.0, 1.0);

    let pef = teme_to_pef * position_teme;

    // Pseudo-Earth Fixed to International Terrestrial Reference Frame
    let pef_to_itrf = Matrix3::new(
        1.0,
        0.0,
        eop.x_polar_rad,
        0.0,
        1.0,
        -eop.y_polar_rad,
        -eop.x_polar_rad,
        eop.y_polar_rad,
        1.0,
    );

    EcefPosition(pef_to_itrf * pef)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("2000-01-01T12:00:00Z", 2451545.0)]
    #[case("1970-01-01T00:00:00Z", 2440587.5)]
    #[case("1970-01-01T00:00:00.123Z", 2440587.123)]
    fn to_julian_date_test(#[case] utc_str: &str, #[case] expected: f64) {
        let actual = to_julian_date(utc_str.parse().unwrap());

        println!("actual is {actual} and expected is {expected}");
        assert!((actual - expected).abs() < 0.5);
    }

    #[test]
    fn gmst82_test() {
        let utc_str = "1992-08-20T12:14:00Z";
        let expected = 2.6630022173;
        let actual = gmst82(to_julian_date(utc_str.parse().unwrap()));

        println!("actual is {actual} and expected is {expected}");
        assert!((actual - expected).abs() < 1e-8);
    }

    #[rstest]
    #[case(
        "2000-01-01T12:00:00Z",
        Vector3::new(0.0, 0.0, 0.43123),
        EarthOrientationParameters {x_polar_rad: 0.0, y_polar_rad: 0.0, ut1_minus_utc_s: 0.0},
        Vector3::new(0.0, 0.0, 0.43123)
    )]
    fn teme_position_to_ecef_test(
        #[case] utc: &str,
        #[case] teme: Vector3<f64>,
        #[case] eop: EarthOrientationParameters,
        #[case] expected: Vector3<f64>,
    ) {
        let actual = teme_position_to_ecef(utc.parse().unwrap(), TemePosition(teme), eop);

        for (act, exp) in actual.0.iter().zip(expected.iter()) {
            assert!((act - exp).abs() < 0.00001);
        }
    }
}
