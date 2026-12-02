//! Numerical reference comparisons and analytical event geometry, not observations.
use phimatrix::villa::{
    celestial::{
        ecliptic_to_equatorial_j2000, equatorial_j2000_to_ecliptic, galactic_to_icrs,
        icrs_to_galactic, stellar_events, EclipticJ2000, GalacticDirection, HorizonState,
        IcrsDirection,
    },
    coordinates::{equatorial_to_horizontal, signed_degrees, Location},
    stellar::{Equatorial, StellarMotion},
    time::{sidereal_time, JulianDate},
    Error,
};
fn near(a: f64, b: f64, tolerance: f64) {
    assert!(
        (a - b).abs() <= tolerance,
        "{a} != {b} (tolerance {tolerance})"
    );
}
fn jd(value: f64) -> JulianDate {
    JulianDate::from_f64(value).unwrap()
}
fn star(ra: f64, dec: f64) -> StellarMotion {
    StellarMotion::new(Equatorial::new(ra, dec).unwrap(), jd(2451545.), 0., 0.).unwrap()
}
#[test]
fn independent_erfa_fixed_frame_grid_and_published_galactic_example() {
    let mut count = 0;
    for row in include_str!("fixtures/villa-celestial/coordinates.csv")
        .lines()
        .filter(|r| !r.starts_with('#') && !r.trim().is_empty())
    {
        let c: Vec<_> = row.split(',').collect();
        let n: Vec<f64> = c[1..].iter().map(|s| s.parse().unwrap()).collect();
        let (lon, lat) = match c[0] {
            "galactic" => {
                let input = IcrsDirection::new(n[0], n[1]).unwrap();
                let p = icrs_to_galactic(input).unwrap();
                let back = galactic_to_icrs(p).unwrap();
                near(signed_degrees(back.right_ascension_deg() - n[0]), 0., n[4]);
                near(back.declination_deg(), n[1], n[4]);
                (p.longitude_deg(), p.latitude_deg())
            }
            "ecliptic" => {
                let input = Equatorial::new(n[0], n[1]).unwrap();
                let p = equatorial_j2000_to_ecliptic(input).unwrap();
                let back = ecliptic_to_equatorial_j2000(p).unwrap();
                near(signed_degrees(back.ra_deg() - n[0]), 0., n[4]);
                near(back.dec_deg(), n[1], n[4]);
                (p.longitude_deg(), p.latitude_deg())
            }
            _ => panic!("unrecognized fixture"),
        };
        near(signed_degrees(lon - n[2]), 0., n[4]);
        near(lat, n[3], n[4]);
        count += 1;
    }
    assert_eq!(count, 24);
    // Published ERFA t_icrs2g values, independent of the generated grid.
    let input = IcrsDirection::new(
        5.9338074302227188_f64.to_degrees(),
        (-1.1784870613579945_f64).to_degrees(),
    )
    .unwrap();
    let p = icrs_to_galactic(input).unwrap();
    near(p.longitude_deg().to_radians(), 5.585053606381855, 1e-14);
    near(
        p.latitude_deg().to_radians(),
        -std::f64::consts::FRAC_PI_4,
        1e-14,
    );
}
#[test]
fn independent_axis_limits_and_explicit_poles() {
    let p = ecliptic_to_equatorial_j2000(EclipticJ2000::new(90., 0.).unwrap()).unwrap();
    near(p.ra_deg(), 90., 1e-12);
    near(p.dec_deg(), 23.43929111111111, 1e-12);
    let p = equatorial_j2000_to_ecliptic(Equatorial::new(0., 0.).unwrap()).unwrap();
    near(p.longitude_deg(), 0., 1e-12);
    near(p.latitude_deg(), 0., 1e-12);
    assert_eq!(IcrsDirection::new(0., 90.), Err(Error::Singular));
    assert_eq!(GalacticDirection::new(0., -90.), Err(Error::Singular));
    assert_eq!(EclipticJ2000::new(0., 90.), Err(Error::Singular));
    assert_eq!(IcrsDirection::new(f64::NAN, 0.), Err(Error::NonFinite));
    assert_eq!(GalacticDirection::new(361., 0.), Err(Error::Range));
    assert_eq!(EclipticJ2000::new(0., 91.), Err(Error::Range));
    let pole = IcrsDirection::new(192.85948, 27.12825).unwrap();
    assert_eq!(icrs_to_galactic(pole), Err(Error::Singular));
    // Ecliptic north pole, expressed in mean equatorial J2000 axes.
    assert_eq!(
        equatorial_j2000_to_ecliptic(Equatorial::new(270., 66.56070888888889).unwrap()),
        Err(Error::Singular)
    );
}
#[test]
fn manufactured_equatorial_event_geometry_and_analytic_sidereal_period() {
    let t = jd(2451545.);
    let gmst = sidereal_time(t, t).unwrap().mean_deg;
    // At equator and zero declination: upper transit now, set after a quarter
    // sidereal rotation, rise after three quarters. Expected period is the
    // independently established mean sidereal day, with a deliberately loose
    // 0.1 s allowance for the pre-existing approximate USNO implementation.
    let result = stellar_events(star(gmst, 0.), t, Location::new(0., 0.).unwrap(), 0., 0.).unwrap();
    assert_eq!(result.state, HorizonState::RisesAndSets);
    near(result.upper_meridian.ut1.seconds_since(t), 0., 0.01);
    near(
        result.set.unwrap().ut1.seconds_since(t),
        86164.0905 / 4.,
        0.1,
    );
    near(
        result.rise.unwrap().ut1.seconds_since(t),
        86164.0905 * 3. / 4.,
        0.1,
    );
    near(
        result.lower_meridian.ut1.seconds_since(t),
        86164.0905 / 2.,
        0.1,
    );
    for (event, expected_alt) in [
        (result.rise.unwrap(), 0.),
        (result.set.unwrap(), 0.),
        (result.upper_meridian, 90.),
        (result.lower_meridian, -90.),
    ] {
        let g = sidereal_time(event.ut1, event.ut1).unwrap().mean_deg;
        let h = signed_degrees(g - result.frozen_direction.ra_deg());
        let alt = equatorial_to_horizontal(0., h, 0.).unwrap().altitude_deg;
        near(alt, expected_alt, 1e-5);
        assert!(event.numerical_residual_deg.abs() < 1e-5);
    }
}
#[test]
fn circumpolar_grazing_and_date_limits_are_distinct() {
    let t = jd(2451545.);
    let site = Location::new(60., 0.).unwrap();
    let above = stellar_events(star(30., 60.), t, site, 0., 0.).unwrap();
    assert_eq!(above.state, HorizonState::AlwaysAbove);
    assert!(above.rise.is_none() && above.set.is_none());
    let below = stellar_events(star(30., -60.), t, site, 0., 0.).unwrap();
    assert_eq!(below.state, HorizonState::AlwaysBelow);
    let grazing = stellar_events(star(30., 30.), t, site, 0., 0.).unwrap();
    assert_eq!(grazing.state, HorizonState::Grazing);
    assert_eq!(grazing.grazing, Some(grazing.lower_meridian));
    assert!(grazing.rise.is_none() && grazing.set.is_none());
    assert_eq!(
        stellar_events(star(0., 0.), t, Location::new(90., 0.).unwrap(), 0., 0.),
        Err(Error::Singular)
    );
    assert_eq!(
        stellar_events(star(0., 0.), t, site, f64::NAN, 0.),
        Err(Error::NonFinite)
    );
    assert_eq!(
        stellar_events(star(0., 0.), t, site, 0., 91.),
        Err(Error::Range)
    );
    assert_eq!(
        stellar_events(star(0., 0.), jd(2300000.), site, 0., 0.),
        Err(Error::UnsupportedDate)
    );
}
#[test]
fn supplied_delta_t_epoch_frozen_approximation_and_replay() {
    let t = jd(2451544.999);
    let site = Location::new(43.77, 11.25).unwrap();
    let moving = StellarMotion::new(Equatorial::new(100., 20.).unwrap(), t, 1000., -500.).unwrap();
    let a = stellar_events(moving, t, site, 69., -0.5).unwrap();
    let b = stellar_events(moving, t, site, 69., -0.5).unwrap();
    assert_eq!(a, b);
    near(a.direction_epoch_tt.seconds_since(t), 69., 1e-7);
    assert_eq!(
        a.frozen_direction,
        moving.mean_of_date(t.shift_seconds(69.).unwrap()).unwrap()
    );
    assert_eq!(a.state, HorizonState::RisesAndSets);
    for event in [
        a.rise.unwrap(),
        a.set.unwrap(),
        a.upper_meridian,
        a.lower_meridian,
    ] {
        let seconds = event.ut1.seconds_since(t);
        assert!((0. ..90000.).contains(&seconds));
        let g = sidereal_time(event.ut1, event.ut1.shift_seconds(69.).unwrap())
            .unwrap()
            .mean_deg;
        near(
            signed_degrees(
                g + site.longitude_deg() - a.frozen_direction.ra_deg() - event.hour_angle_deg,
            ),
            0.,
            1e-5,
        );
    }
}
