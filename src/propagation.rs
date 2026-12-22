use chrono::{DateTime, Utc};
use sgp4::{Constants, Elements, MinutesSinceEpoch, Prediction};

// Determine the TEME ECI coordinates of a satellite at query time given its Element
pub fn propagate_position(
    element: &Elements,
    query_time: DateTime<Utc>,
) -> Result<Prediction, Box<dyn std::error::Error>> {
    // compute minutes since epoch
    let minutes_since_epoch = MinutesSinceEpoch(
        (query_time - element.datetime.and_utc()).num_milliseconds() as f64 / 60_000.0,
    );

    let constants = Constants::from_elements(element)?;
    let prediction = constants.propagate(minutes_since_epoch)?;

    println!(
        "Position (km): x={:.3}, y={:.3}, z={:.3}",
        prediction.position[0], prediction.position[1], prediction.position[2]
    );
    println!(
        "Velocity (km/s): vx={:.5}, vy={:.5}, vz={:.5}",
        prediction.velocity[0], prediction.velocity[1], prediction.velocity[2]
    );

    Ok(prediction)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("2020-07-12T21:16:01Z", [-4576.402,-4946.042,881.328,4.05024,-2.68012,5.92648])]
    #[case("2020-07-12T21:46:01Z", [5248.794,59.509,4307.431,2.83409,6.18553,-3.52843])]
    #[case("2020-07-12T22:46:01Z", [-5208.147,-4365.196,-149.913,2.95722,-3.72284,6.00707])]
    #[case("2020-07-12T20:46:01Z", [-1214.865,4322.016,-5109.601,-6.39724,-3.82672,-1.71712])]
    fn propagate_position_test(#[case] query_time: &str, #[case] expected_prediction: [f64; 6]) {
        let l1 = b"1 25544U 98067A   20194.88612269 -.00002218  00000-0 -31515-4 0  9992";
        let l2 = b"2 25544  51.6461 221.2784 0001413  89.1723 280.4612 15.49507896236008";
        let element = sgp4::Elements::from_tle(Some("TEST SAT".into()), l1, l2).unwrap();

        let prediction = propagate_position(&element, query_time.parse().unwrap()).unwrap();

        let actual = [
            prediction.position[0],
            prediction.position[1],
            prediction.position[2],
            prediction.velocity[0],
            prediction.velocity[1],
            prediction.velocity[2],
        ];

        for (i, (act, exp)) in actual.iter().zip(expected_prediction.iter()).enumerate() {
            assert!(
                (act - exp).abs() < 1e-3,
                "Mismatch at index {i} for {query_time}: actual={act}, expected={exp}"
            );
        }
    }
}
