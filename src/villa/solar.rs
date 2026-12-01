//! USNO low-precision solar model, 1800–2200 inclusive: about 1 arcminute in coordinates.
//! Geocentric spherical geometry; no terrain, observer height, refraction or parallax.
//! Event times are UT1, with an explicit chosen center-altitude threshold.
use super::{
    checked,
    coordinates::{equatorial_to_horizontal, signed_degrees, Horizontal, Location},
    time::{Calendar, Date, JulianDate, SECONDS_PER_DAY},
    Daylight, Error,
};

pub const ALGORITHM_SOURCE: &str = "https://aa.usno.navy.mil/faq/sun_approx";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarCoordinates {
    pub right_ascension_deg: f64,
    pub declination_deg: f64,
    pub ecliptic_longitude_deg: f64,
    pub distance_au: f64,
    pub mean_obliquity_deg: f64,
    pub equation_of_time_minutes: f64,
}
pub fn solar_coordinates(ut1: JulianDate) -> Result<SolarCoordinates, Error> {
    let (date, _) = ut1.to_calendar(Calendar::Gregorian)?;
    if !(1800..=2200).contains(&date.year()) {
        return Err(Error::UnsupportedDate);
    }
    let days = ut1.days_since_j2000();
    let g = (357.529 + 0.98560028 * days).rem_euclid(360.).to_radians();
    let q = (280.459 + 0.98564736 * days).rem_euclid(360.);
    let longitude = (q + 1.915 * g.sin() + 0.020 * (2. * g).sin()).rem_euclid(360.);
    let l = longitude.to_radians();
    let obliquity = 23.439 - 0.00000036 * days;
    let e = obliquity.to_radians();
    let ra = (e.cos() * l.sin())
        .atan2(l.cos())
        .to_degrees()
        .rem_euclid(360.);
    Ok(SolarCoordinates {
        right_ascension_deg: ra,
        declination_deg: (e.sin() * l.sin()).asin().to_degrees(),
        ecliptic_longitude_deg: longitude,
        distance_au: 1.00014 - 0.01671 * g.cos() - 0.00014 * (2. * g).cos(),
        mean_obliquity_deg: obliquity,
        equation_of_time_minutes: signed_degrees(q - ra) * 4.,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Twilight {
    Daylight,
    Civil,
    Nautical,
    Astronomical,
    Night,
}
pub fn twilight(altitude_deg: f64) -> Result<Twilight, Error> {
    checked(altitude_deg, -90., 90.)?;
    Ok(if altitude_deg >= 0. {
        Twilight::Daylight
    } else if altitude_deg >= -6. {
        Twilight::Civil
    } else if altitude_deg >= -12. {
        Twilight::Nautical
    } else if altitude_deg >= -18. {
        Twilight::Astronomical
    } else {
        Twilight::Night
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarPosition {
    pub coordinates: SolarCoordinates,
    pub horizontal: Horizontal,
    pub hour_angle_deg: f64,
    pub subsolar_point: Location,
    pub local_mean_solar_hours: f64,
    pub local_apparent_solar_hours: f64,
    pub twilight: Twilight,
}
pub fn solar_position(ut1: JulianDate, observer: Location) -> Result<SolarPosition, Error> {
    let coordinates = solar_coordinates(ut1)?;
    let (_, second_of_day) = ut1.to_calendar(Calendar::Gregorian)?;
    let mean = (second_of_day / 3600. + observer.longitude_deg() / 15.).rem_euclid(24.);
    let apparent = (mean + coordinates.equation_of_time_minutes / 60.).rem_euclid(24.);
    let hour_angle = signed_degrees(apparent * 15. - 180.);
    let horizontal = equatorial_to_horizontal(
        observer.latitude_deg(),
        hour_angle,
        coordinates.declination_deg,
    )?;
    Ok(SolarPosition {
        coordinates,
        horizontal,
        hour_angle_deg: hour_angle,
        subsolar_point: Location::new(
            coordinates.declination_deg,
            signed_degrees(180. - second_of_day / 240. - coordinates.equation_of_time_minutes / 4.),
        )?,
        local_mean_solar_hours: mean,
        local_apparent_solar_hours: apparent,
        twilight: twilight(horizontal.altitude_deg)?,
    })
}

/// Fixed-declination analytic horizon, local apparent solar hours. Altitude is degrees.
pub fn daylight_at_altitude(
    latitude_deg: f64,
    declination_deg: f64,
    altitude_deg: f64,
) -> Result<Daylight, Error> {
    let p = checked(latitude_deg, -90., 90.)?.to_radians();
    let d = checked(declination_deg, -90., 90.)?.to_radians();
    let threshold = checked(altitude_deg, -90., 90.)?.to_radians().sin();
    let a = p.sin() * d.sin() - threshold;
    let b = p.cos() * d.cos();
    let eps = 1e-12;
    if b.abs() < eps {
        return Ok(if a > eps {
            Daylight::AlwaysAbove
        } else if a < -eps {
            Daylight::AlwaysBelow
        } else {
            Daylight::Indeterminate
        });
    }
    if a - b > eps {
        return Ok(Daylight::AlwaysAbove);
    }
    if a + b < -eps {
        return Ok(Daylight::AlwaysBelow);
    }
    if (a - b).abs() <= eps || (a + b).abs() <= eps {
        return Ok(Daylight::Grazing);
    }
    let h = (-a / b).clamp(-1., 1.).acos().to_degrees() / 15.;
    Ok(Daylight::Normal {
        rise_hour: 12. - h,
        set_hour: 12. + h,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayState {
    Crossings,
    AlwaysAbove,
    AlwaysBelow,
    Grazing,
}
#[derive(Debug, Clone, PartialEq)]
pub struct DailyEvents {
    pub rising_ut1_seconds: Vec<f64>,
    pub setting_ut1_seconds: Vec<f64>,
    pub transit_ut1_seconds: f64,
    pub seconds_above: f64,
    pub state: DayState,
    pub threshold_altitude_deg: f64,
}
/// Events within [midnight, midnight+86400), not a local civil date. The varying solar
/// declination is evaluated at every step. Four-minute brackets include refined extrema
/// so a narrow near-polar crossing pair is not discarded by coarse sign sampling.
/// Bisection resolution 0.05 s is solver precision, not ephemeris/observational accuracy.
pub fn daily_events(
    date: Date,
    observer: Location,
    threshold_altitude_deg: f64,
) -> Result<DailyEvents, Error> {
    checked(threshold_altitude_deg, -18., 0.)?;
    let midnight = date.midnight();
    let eval = |seconds: f64| -> Result<f64, Error> {
        Ok(solar_position(midnight.shift_seconds(seconds)?, observer)?
            .horizontal
            .altitude_deg
            - threshold_altitude_deg)
    };
    let step = 240.;
    let mut samples = Vec::with_capacity(365);
    for i in 0..=360 {
        let t = i as f64 * step;
        samples.push((t, eval(t)?));
    }
    let mut extrema = Vec::new();
    for w in samples.windows(3) {
        let maximum = w[1].1 > w[0].1 && w[1].1 > w[2].1;
        let minimum = w[1].1 < w[0].1 && w[1].1 < w[2].1;
        if maximum || minimum {
            let mut a = w[0].0;
            let mut b = w[2].0;
            for _ in 0..40 {
                let l = a + (b - a) / 3.;
                let r = b - (b - a) / 3.;
                let yl = eval(l)?;
                let yr = eval(r)?;
                if (yl < yr) == maximum {
                    a = l;
                } else {
                    b = r;
                }
            }
            let t = (a + b) / 2.;
            extrema.push((t, eval(t)?));
        }
    }
    samples.extend(extrema);
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    let minimum = samples.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
    let maximum = samples
        .iter()
        .map(|s| s.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let mut rising = Vec::new();
    let mut setting = Vec::new();
    let mut all = Vec::new();
    for w in samples.windows(2) {
        if w[0].1.is_sign_positive() == w[1].1.is_sign_positive() {
            continue;
        }
        let mut a = w[0].0;
        let mut b = w[1].0;
        while b - a > 0.05 {
            let middle = (a + b) / 2.;
            if eval(middle)?.is_sign_positive() == w[0].1.is_sign_positive() {
                a = middle;
            } else {
                b = middle;
            }
        }
        let t = (a + b) / 2.;
        if t >= SECONDS_PER_DAY {
            continue;
        }
        if all.last().is_some_and(|last: &f64| (t - last).abs() < 0.1) {
            continue;
        }
        if w[0].1 < w[1].1 {
            rising.push(t);
        } else {
            setting.push(t);
        }
        all.push(t);
    }
    let mut above = eval(0.)? > 0.;
    let mut previous = 0.;
    let mut seconds_above = 0.;
    for &t in &all {
        if above {
            seconds_above += t - previous;
        }
        above = !above;
        previous = t;
    }
    if above {
        seconds_above += SECONDS_PER_DAY - previous;
    }
    let state = if !all.is_empty() {
        DayState::Crossings
    } else if minimum.abs() < 1e-8 || maximum.abs() < 1e-8 {
        DayState::Grazing
    } else if minimum > 0. {
        DayState::AlwaysAbove
    } else {
        DayState::AlwaysBelow
    };
    let mut noon = (43200. - observer.longitude_deg() * 240.).rem_euclid(SECONDS_PER_DAY);
    for _ in 0..5 {
        let e = solar_coordinates(midnight.shift_seconds(noon)?)?.equation_of_time_minutes;
        noon = (43200. - observer.longitude_deg() * 240. - e * 60.).rem_euclid(SECONDS_PER_DAY);
    }
    Ok(DailyEvents {
        rising_ut1_seconds: rising,
        setting_ut1_seconds: setting,
        transit_ut1_seconds: noon,
        seconds_above,
        state,
        threshold_altitude_deg,
    })
}

/// A closed spherical illumination boundary. Zero is the geometric terminator;
/// -6/-12/-18 degrees give civil/nautical/astronomical twilight boundaries.
pub fn illumination_boundary(
    ut1: JulianDate,
    altitude_deg: f64,
    segments: usize,
) -> Result<Vec<Location>, Error> {
    checked(altitude_deg, -18., 0.)?;
    if !(12..=1440).contains(&segments) {
        return Err(Error::Range);
    }
    let sun = solar_position(ut1, Location::new(0., 0.)?)?.subsolar_point;
    let p = sun.latitude_deg().to_radians();
    let l = sun.longitude_deg().to_radians();
    let s = [p.cos() * l.cos(), p.cos() * l.sin(), p.sin()];
    let u = [-l.sin(), l.cos(), 0.];
    let v = [-p.sin() * l.cos(), -p.sin() * l.sin(), p.cos()];
    let a = altitude_deg.to_radians();
    let mut points = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f64 * std::f64::consts::TAU / segments as f64;
        let mut r = [0.; 3];
        for j in 0..3 {
            r[j] = a.sin() * s[j] + a.cos() * (u[j] * t.cos() + v[j] * t.sin());
        }
        points.push(Location::new(
            r[2].clamp(-1., 1.).asin().to_degrees(),
            r[1].atan2(r[0]).to_degrees(),
        )?);
    }
    Ok(points)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    MarchEquinox,
    JuneSolstice,
    SeptemberEquinox,
    DecemberSolstice,
}
/// Low-precision seasonal longitude crossing in UT1, not a high-precision almanac.
pub fn season(year: i32, which: Season) -> Result<JulianDate, Error> {
    if !(1800..=2200).contains(&year) {
        return Err(Error::UnsupportedDate);
    }
    let (month, target) = match which {
        Season::MarchEquinox => (3, 0.),
        Season::JuneSolstice => (6, 90.),
        Season::SeptemberEquinox => (9, 180.),
        Season::DecemberSolstice => (12, 270.),
    };
    let start = Date::new(year, month, 15, Calendar::Gregorian)?.midnight();
    let mut lo = 0.;
    let mut hi = 10. * SECONDS_PER_DAY;
    for _ in 0..32 {
        let mid = (lo + hi) / 2.;
        let longitude = solar_coordinates(start.shift_seconds(mid)?)?.ecliptic_longitude_deg;
        if signed_degrees(longitude - target) < 0. {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    start.shift_seconds((lo + hi) / 2.)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminator_and_twilight_are_actual_spherical_boundaries() {
        let jd = Date::new(2020, 6, 21, Calendar::Gregorian)
            .unwrap()
            .midnight();
        for threshold in [0., -6., -12., -18.] {
            let boundary = illumination_boundary(jd, threshold, 180).unwrap();
            assert_eq!(boundary.len(), 181);
            for point in boundary {
                let h = solar_position(jd, point).unwrap().horizontal.altitude_deg;
                assert!((h - threshold).abs() < 1e-10);
            }
        }
        assert_eq!(twilight(-6.), Ok(Twilight::Civil));
        assert_eq!(twilight(-6.01), Ok(Twilight::Nautical));
        assert_eq!(twilight(f64::NAN), Err(Error::NonFinite));
    }
    #[test]
    fn polar_days_and_event_residuals() {
        let summer = Date::new(2020, 6, 21, Calendar::Gregorian).unwrap();
        let winter = Date::new(2020, 12, 21, Calendar::Gregorian).unwrap();
        let north = Location::new(80., 0.).unwrap();
        assert_eq!(
            daily_events(summer, north, 0.).unwrap().state,
            DayState::AlwaysAbove
        );
        assert_eq!(
            daily_events(winter, north, 0.).unwrap().state,
            DayState::AlwaysBelow
        );
        let observer = Location::new(38.9, -77.).unwrap();
        let events = daily_events(summer, observer, -0.833).unwrap();
        assert_eq!(events.rising_ut1_seconds.len(), 1);
        assert_eq!(events.setting_ut1_seconds.len(), 1);
        for t in events
            .rising_ut1_seconds
            .iter()
            .chain(events.setting_ut1_seconds.iter())
        {
            let alt = solar_position(summer.midnight().shift_seconds(*t).unwrap(), observer)
                .unwrap()
                .horizontal
                .altitude_deg;
            assert!((alt + 0.833).abs() < 0.0002);
        }
        assert!(events.seconds_above > 14. * 3600.);
        let noon = solar_position(
            summer
                .midnight()
                .shift_seconds(events.transit_ut1_seconds)
                .unwrap(),
            observer,
        )
        .unwrap();
        assert!(noon.hour_angle_deg.abs() < 1e-7);
    }
    #[test]
    fn dates_and_resources_are_bounded() {
        assert_eq!(
            solar_coordinates(
                Date::new(1799, 12, 31, Calendar::Gregorian)
                    .unwrap()
                    .midnight()
            ),
            Err(Error::UnsupportedDate)
        );
        assert_eq!(
            illumination_boundary(JulianDate::from_f64(2451545.).unwrap(), 0., 1),
            Err(Error::Range)
        );
        assert_eq!(
            illumination_boundary(JulianDate::from_f64(2451545.).unwrap(), 1., 180),
            Err(Error::Range)
        );
        assert_eq!(
            daylight_at_altitude(0., 0., 0.),
            super::super::daylight(0., 0.)
        );
    }
}
