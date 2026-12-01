use phimatrix::villa::{
    orbit::{position, venus_alignment_near, Planet, Vector3},
    solar::{season, Season},
    time::{Calendar, Date, JulianDate},
};

#[test]
fn all_eight_jpl_fits_match_independent_horizons_vectors_at_three_epochs() {
    let fixture = include_str!("fixtures/villa-orbits.csv");
    let mut count = 0;
    for row in fixture
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("planet_id") && !s.is_empty())
    {
        let c: Vec<_> = row.split(',').collect();
        let id: usize = c[0].parse().unwrap();
        let jd = JulianDate::from_f64(c[1].parse().unwrap()).unwrap();
        let expected = Vector3 {
            x: c[2].parse().unwrap(),
            y: c[3].parse().unwrap(),
            z: c[4].parse().unwrap(),
        };
        let actual = position(Planet::ALL[id - 1], jd).unwrap();
        let tolerance: f64 = c[5].parse().unwrap();
        let error = actual.heliocentric_au.difference(expected).norm();
        assert!(
            error < tolerance,
            "planet {id}, JD{}: error {error} AU exceeds {tolerance}",
            jd.value()
        );
        assert!(actual.solution.residual_rad.abs() < 1e-14);
        count += 1;
    }
    assert_eq!(count, 24);
}

#[test]
fn four_low_precision_seasonal_crossings_match_usno_almanac_with_declared_budget() {
    // USNO API UTC rounded to minutes; our UT1 model, tolerance 35 min (~1 arcminute solar longitude).
    for (which, m, d, h, min) in [
        (Season::MarchEquinox, 3, 20, 7, 35),
        (Season::JuneSolstice, 6, 21, 1, 48),
        (Season::SeptemberEquinox, 9, 22, 17, 28),
        (Season::DecemberSolstice, 12, 21, 13, 37),
    ] {
        let expected = Date::new(2000, m, d, Calendar::Gregorian)
            .unwrap()
            .midnight()
            .shift_seconds(f64::from(h * 3600 + min * 60))
            .unwrap();
        let actual = season(2000, which).unwrap();
        assert!(actual.seconds_since(expected).abs() < 2100.);
    }
}

#[test]
fn historical_and_modern_venus_alignment_experiments_against_nasa_catalog() {
    // Transit Predictions by Fred Espenak, NASA/GSFC; VenusCatalog.html.
    // Independent UT greatest transit / minimum separation. Coarse model uses EMB,
    // simultaneous geometric vectors and TT≈TDB. No contact precision is claimed.
    // Budgets fixed before execution: 1 hour in time, 0.05 deg separation.
    for (year, month, day, hour, minute, separation_arcsec, assumed_delta_t) in [
        (1874, 12, 9, 4, 7, 829.9, 0.),
        (1882, 12, 6, 17, 6, 637.3, 0.),
        (2004, 6, 8, 8, 20, 626.9, 64.),
        (2012, 6, 6, 1, 29, 554.4, 67.),
    ] {
        let midnight = Date::new(year, month, day, Calendar::Gregorian)
            .unwrap()
            .midnight();
        let center = midnight.shift_seconds(assumed_delta_t).unwrap();
        let minimum = venus_alignment_near(center).unwrap();
        let model_ut1 = minimum.tdb.shift_seconds(-assumed_delta_t).unwrap();
        let expected = midnight
            .shift_seconds(f64::from(hour * 3600 + minute * 60))
            .unwrap();
        assert!(
            model_ut1.seconds_since(expected).abs() < 3600.,
            "{year}: time error {}s",
            model_ut1.seconds_since(expected)
        );
        assert!(
            (minimum.separation_deg - separation_arcsec / 3600.).abs() < 0.05,
            "{year}: separation {}",
            minimum.separation_deg
        );
        assert!(minimum.foreground);
    }
    let non_transit = Date::new(2004, 7, 8, Calendar::Gregorian)
        .unwrap()
        .midnight();
    assert!(venus_alignment_near(non_transit).unwrap().separation_deg > 0.5);
}
