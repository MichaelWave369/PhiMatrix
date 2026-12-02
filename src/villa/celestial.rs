//! Explicit fixed-frame sky transformations and geometric stellar event reference.
//! Scientific classification: MODERN_REFERENCE; fixture-scoped numerical validation only.
//! No nutation, aberration, parallax, frame bias, refraction, or terrain correction.
use super::{
    checked,
    coordinates::{signed_degrees, Location},
    stellar::{Equatorial, StellarMotion},
    time::{sidereal_time, JulianDate},
    Error,
};

pub const J2000_OBLIQUITY_DEG: f64 = 84381.448 / 3600.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EclipticJ2000 {
    longitude_deg: f64,
    latitude_deg: f64,
}
impl EclipticJ2000 {
    pub fn new(longitude_deg: f64, latitude_deg: f64) -> Result<Self, Error> {
        sphere(longitude_deg, latitude_deg)?;
        Ok(Self {
            longitude_deg: longitude_deg.rem_euclid(360.),
            latitude_deg,
        })
    }
    pub fn longitude_deg(self) -> f64 {
        self.longitude_deg
    }
    pub fn latitude_deg(self) -> f64 {
        self.latitude_deg
    }
}

/// ICRS axes, distinct from the existing mean-equator/equinox Equatorial type.
/// Constructing this type is an explicit caller assertion about the input frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcrsDirection {
    right_ascension_deg: f64,
    declination_deg: f64,
}
impl IcrsDirection {
    pub fn new(right_ascension_deg: f64, declination_deg: f64) -> Result<Self, Error> {
        sphere(right_ascension_deg, declination_deg)?;
        Ok(Self {
            right_ascension_deg: right_ascension_deg.rem_euclid(360.),
            declination_deg,
        })
    }
    pub fn right_ascension_deg(self) -> f64 {
        self.right_ascension_deg
    }
    pub fn declination_deg(self) -> f64 {
        self.declination_deg
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GalacticDirection {
    longitude_deg: f64,
    latitude_deg: f64,
}
impl GalacticDirection {
    pub fn new(longitude_deg: f64, latitude_deg: f64) -> Result<Self, Error> {
        sphere(longitude_deg, latitude_deg)?;
        Ok(Self {
            longitude_deg: longitude_deg.rem_euclid(360.),
            latitude_deg,
        })
    }
    pub fn longitude_deg(self) -> f64 {
        self.longitude_deg
    }
    pub fn latitude_deg(self) -> f64 {
        self.latitude_deg
    }
}

fn sphere(longitude: f64, latitude: f64) -> Result<(), Error> {
    checked(longitude, 0., 360.)?;
    checked(latitude, -90., 90.)?;
    if latitude.abs() == 90. {
        return Err(Error::Singular);
    }
    Ok(())
}
fn cartesian(longitude: f64, latitude: f64) -> [f64; 3] {
    let (sl, cl) = longitude.to_radians().sin_cos();
    let (sb, cb) = latitude.to_radians().sin_cos();
    [cb * cl, cb * sl, sb]
}
fn spherical(v: [f64; 3]) -> Result<(f64, f64), Error> {
    let r = v[0].hypot(v[1]);
    if r < 1e-14 {
        return Err(Error::Singular);
    }
    Ok((
        v[1].atan2(v[0]).to_degrees().rem_euclid(360.),
        v[2].atan2(r).to_degrees(),
    ))
}

/// Mean equator/equinox J2000 to mean ecliptic/equinox J2000, IAU 1980 obliquity.
/// This is a fixed rotation; do not pass mean-of-date or ICRS positions implicitly.
pub fn equatorial_j2000_to_ecliptic(position: Equatorial) -> Result<EclipticJ2000, Error> {
    if position.dec_deg().abs() == 90. {
        return Err(Error::Singular);
    }
    let [x, y, z] = cartesian(position.ra_deg(), position.dec_deg());
    let (s, c) = J2000_OBLIQUITY_DEG.to_radians().sin_cos();
    let (l, b) = spherical([x, c * y + s * z, -s * y + c * z])?;
    EclipticJ2000::new(l, b)
}
pub fn ecliptic_to_equatorial_j2000(position: EclipticJ2000) -> Result<Equatorial, Error> {
    let [x, y, z] = cartesian(position.longitude_deg, position.latitude_deg);
    let (s, c) = J2000_OBLIQUITY_DEG.to_radians().sin_cos();
    let (ra, dec) = spherical([x, c * y - s * z, s * y + c * z])?;
    Equatorial::new(ra, dec)
}

fn galactic_rotation() -> [[f64; 3]; 3] {
    // Canonical Hipparcos/ESA SP-1200 angles, treated as exact:
    // pole RA=192.85948, pole Dec=27.12825, ascending node l=32.93192 degrees.
    // Construct basis from angles rather than rounding tabulated matrix entries.
    let (sp, cp) = 192.85948_f64.to_radians().sin_cos();
    let (sq, cq) = 27.12825_f64.to_radians().sin_cos();
    let (sr, cr) = 32.93192_f64.to_radians().sin_cos();
    [
        [-cr * sp + sr * sq * cp, cr * cp + sr * sq * sp, -sr * cq],
        [-sr * sp - cr * sq * cp, sr * cp - cr * sq * sp, cr * cq],
        [cq * cp, cq * sp, sq],
    ]
}
/// Hipparcos realization of IAU 1958 galactic coordinates, from ICRS axes.
pub fn icrs_to_galactic(position: IcrsDirection) -> Result<GalacticDirection, Error> {
    let v = cartesian(position.right_ascension_deg, position.declination_deg);
    let m = galactic_rotation();
    let (l, b) = spherical(m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2]))?;
    GalacticDirection::new(l, b)
}
pub fn galactic_to_icrs(position: GalacticDirection) -> Result<IcrsDirection, Error> {
    let v = cartesian(position.longitude_deg, position.latitude_deg);
    let m = galactic_rotation();
    let w = std::array::from_fn(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2]);
    let (ra, dec) = spherical(w)?;
    IcrsDirection::new(ra, dec)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizonState {
    RisesAndSets,
    AlwaysAbove,
    AlwaysBelow,
    Grazing,
    Indeterminate,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StellarEvent {
    pub ut1: JulianDate,
    pub hour_angle_deg: f64,
    /// Residual of the event's GMST root in degrees, not astrometric uncertainty.
    pub numerical_residual_deg: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StellarEvents {
    pub direction_epoch_tt: JulianDate,
    pub frozen_direction: Equatorial,
    pub horizon_altitude_deg: f64,
    pub state: HorizonState,
    pub rise: Option<StellarEvent>,
    pub set: Option<StellarEvent>,
    pub grazing: Option<StellarEvent>,
    pub upper_meridian: StellarEvent,
    pub lower_meridian: StellarEvent,
}

fn next_event(
    position: Equatorial,
    site: Location,
    start: JulianDate,
    delta_t: f64,
    hour_angle: f64,
) -> Result<StellarEvent, Error> {
    let tt = start.shift_seconds(delta_t)?;
    let gmst0 = sidereal_time(start, tt)?.mean_deg;
    let raw_phase =
        (position.ra_deg() + hour_angle - site.longitude_deg() - gmst0).rem_euclid(360.);
    // A direction-to-vector round trip can leave an ulp just below zero.
    // Treat sub-nanosecond angular endpoint roundoff as the start event.
    let phase = if raw_phase < 1e-12 || 360. - raw_phase < 1e-12 {
        0.
    } else {
        raw_phase
    };
    // Unwrap against an approximate sidereal advance; the bracket is <26 hours.
    // This avoids incorrectly following the wrapped 0/360 discontinuity.
    let advance = |seconds: f64| -> Result<f64, Error> {
        let ut1 = start.shift_seconds(seconds)?;
        let gmst = sidereal_time(ut1, ut1.shift_seconds(delta_t)?)?.mean_deg;
        let expected = seconds * 360.98564736629 / 86400.;
        Ok(expected + signed_degrees(gmst - gmst0 - expected))
    };
    let mut lo = 0.;
    let mut hi = 90000.;
    if advance(hi)? < phase {
        return Err(Error::NoConvergence);
    }
    if phase < 1e-12 {
        return Ok(StellarEvent {
            ut1: start,
            hour_angle_deg: signed_degrees(hour_angle),
            numerical_residual_deg: -phase,
        });
    }
    for _ in 0..60 {
        if hi - lo < 0.001 {
            break;
        }
        let mid = (lo + hi) / 2.;
        if advance(mid)? < phase {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let seconds = (lo + hi) / 2.;
    let residual = advance(seconds)? - phase;
    // Rounded USNO coefficients can create a small discontinuity at UT1 midnight.
    // Reject if the root does not meet the published numerical budget.
    if residual.abs() > 1e-5 {
        return Err(Error::NoConvergence);
    }
    Ok(StellarEvent {
        ut1: start.shift_seconds(seconds)?,
        hour_angle_deg: signed_degrees(hour_angle),
        numerical_residual_deg: residual,
    })
}

/// Next geometric rise, set and meridian events within one sidereal cycle.
/// Propagates the catalog direction to start TT, then freezes that mean-of-date
/// RA/Dec for this short event calculation. DeltaT=TT-UT1 is supplied, not inferred.
/// Horizon altitude describes a geometric center, without atmospheric correction.
/// Geographic poles are rejected: a meridian crossing is not uniquely defined.
/// The 1 ms root bracket bounds numerical timing only, not the physical accuracy.
pub fn stellar_events(
    star: StellarMotion,
    start_ut1: JulianDate,
    site: Location,
    delta_t_seconds: f64,
    horizon_altitude_deg: f64,
) -> Result<StellarEvents, Error> {
    checked(delta_t_seconds, -86400., 86400.)?;
    checked(horizon_altitude_deg, -90., 90.)?;
    if site.latitude_deg().abs() == 90. {
        return Err(Error::Singular);
    }
    let tt = start_ut1.shift_seconds(delta_t_seconds)?;
    let position = star.mean_of_date(tt)?;
    // Entire supported event bracket must remain inside both underlying date models.
    let end = start_ut1.shift_seconds(90000.)?;
    super::stellar::precession_matrix(end.shift_seconds(delta_t_seconds)?)?;
    sidereal_time(end, end.shift_seconds(delta_t_seconds)?)?;
    let event = |h| next_event(position, site, start_ut1, delta_t_seconds, h);
    let upper = event(0.)?;
    let lower = event(180.)?;
    let (sp, cp) = site.latitude_deg().to_radians().sin_cos();
    let (sd, cd) = position.dec_deg().to_radians().sin_cos();
    let a = sp * sd;
    let b = cp * cd;
    let level = horizon_altitude_deg.to_radians().sin();
    let tolerance = 1e-12;
    let mut result = StellarEvents {
        direction_epoch_tt: tt,
        frozen_direction: position,
        horizon_altitude_deg,
        state: HorizonState::Indeterminate,
        rise: None,
        set: None,
        grazing: None,
        upper_meridian: upper,
        lower_meridian: lower,
    };
    if b.abs() < tolerance {
        result.state = if a > level + tolerance {
            HorizonState::AlwaysAbove
        } else if a < level - tolerance {
            HorizonState::AlwaysBelow
        } else {
            HorizonState::Indeterminate
        };
    } else if a - b > level + tolerance {
        result.state = HorizonState::AlwaysAbove;
    } else if a + b < level - tolerance {
        result.state = HorizonState::AlwaysBelow;
    } else if (a - b - level).abs() <= tolerance {
        result.state = HorizonState::Grazing;
        result.grazing = Some(lower);
    } else if (a + b - level).abs() <= tolerance {
        result.state = HorizonState::Grazing;
        result.grazing = Some(upper);
    } else {
        let h = ((level - a) / b).clamp(-1., 1.).acos().to_degrees();
        result.state = HorizonState::RisesAndSets;
        result.rise = Some(event(-h)?);
        result.set = Some(event(h)?);
    }
    Ok(result)
}
