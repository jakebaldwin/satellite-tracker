use nalgebra::Vector3;
use satellite_tracker::frames::EarthOrientationParameters;
use satellite_tracker::frames::TemePosition;
use satellite_tracker::frames::teme_position_to_ecef;
use satellite_tracker::propagation::propagate_position;
use sgp4::Elements;

fn setup() -> Result<Elements, Box<dyn std::error::Error>> {
    let test_value = serde_json::from_str(include_str!("fixtures/iss.json"))?;

    let elements: Vec<Elements> = serde_json::from_value(test_value)?;

    let Some(first) = elements.first() else {
        return Err("parse_single unable to read element".into());
    };

    Ok(first.clone())
}

#[test]
fn propagate_through_ecef_conversion() -> Result<(), Box<dyn std::error::Error>> {
    // arrange
    println!("Setting up propagate_through_ecef_conversion integration test");
    let element: Elements = setup()?;

    let utc = element.datetime.and_utc();

    // execute
    println!("Calling propagate_position");
    let teme_prediction = propagate_position(element, utc)?;

    // until we pull real eop from CelesTrak use default
    let eop = EarthOrientationParameters::default();

    let teme = TemePosition(Vector3::new(
        teme_prediction.position[0],
        teme_prediction.position[1],
        teme_prediction.position[2],
    ));

    println!("Calling teme_position_to_ecef with default eop");
    let ecef = teme_position_to_ecef(utc, teme, eop);

    // assert
    let tol = 1e-10;
    let actual_ecef = ecef.0;
    let expected_ecef = Vector3::new(-5985.881909520403, -3226.072282292187, 0.017989664276630304);

    println!(
        "The actual ECEF output of the ISS at the last pull was: ({}, {}, {})",
        actual_ecef[0], actual_ecef[1], actual_ecef[2],
    );

    println!(
        "The expected ECEF output of the ISS at the last pull was: ({}, {}, {})",
        expected_ecef[0], expected_ecef[1], expected_ecef[2],
    );
    assert!((expected_ecef[0] - actual_ecef[0]).abs() < tol);
    assert!((expected_ecef[1] - actual_ecef[1]).abs() < tol);
    assert!((expected_ecef[2] - actual_ecef[2]).abs() < tol);

    Ok(())
}
