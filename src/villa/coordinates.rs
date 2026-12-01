//! Spherical geometry in degrees. Longitude east-positive, azimuth north through east.
//! No refraction, parallax, ellipsoid or automatic epoch transformation.
use super::{checked, Error};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    latitude_deg: f64,
    longitude_deg: f64,
}
impl Location {
    pub fn new(latitude_deg: f64, longitude_deg: f64) -> Result<Self, Error> {
        Ok(Self {
            latitude_deg: checked(latitude_deg, -90., 90.)?,
            longitude_deg: checked(longitude_deg, -180., 180.)?,
        })
    }
    pub fn latitude_deg(self) -> f64 {
        self.latitude_deg
    }
    pub fn longitude_deg(self) -> f64 {
        self.longitude_deg
    }
}

/// Azimuthal equidistant disk, radius = angular separation / pi.
/// x is east, y is north at the center. The antipode has no unique image.
/// A chosen modern projection, not a calibrated reconstruction of Villa's maps.
#[derive(Debug, Clone, Copy)]
pub struct Projection {
    center: Location,
}
impl Projection {
    pub fn new(center: Location) -> Self {
        Self { center }
    }
    pub fn south() -> Self {
        Self::new(Location::new(-90., 0.).unwrap())
    }
    pub fn north() -> Self {
        Self::new(Location::new(90., 0.).unwrap())
    }
    pub fn project(self, point: Location) -> Result<(f64, f64), Error> {
        let p = point.latitude_deg.to_radians();
        let p0 = self.center.latitude_deg.to_radians();
        let l = (point.longitude_deg - self.center.longitude_deg).to_radians();
        let east = p.cos() * l.sin();
        let north = p0.cos() * p.sin() - p0.sin() * p.cos() * l.cos();
        let dot = (p0.sin() * p.sin() + p0.cos() * p.cos() * l.cos()).clamp(-1., 1.);
        let sin_c = east.hypot(north);
        if sin_c < 1e-14 {
            return if dot < 0. {
                Err(Error::Singular)
            } else {
                Ok((0., 0.))
            };
        }
        let scale = sin_c.atan2(dot) / (PI * sin_c);
        Ok((east * scale, north * scale))
    }
    pub fn inverse(self, x: f64, y: f64) -> Result<Location, Error> {
        if !x.is_finite() || !y.is_finite() {
            return Err(Error::NonFinite);
        }
        let r = x.hypot(y);
        if r > 1. + 1e-14 {
            return Err(Error::Range);
        }
        if (r - 1.).abs() < 1e-14 {
            return Err(Error::Singular);
        }
        if r < 1e-15 {
            return Ok(self.center);
        }
        let p0 = self.center.latitude_deg.to_radians();
        let c = PI * r;
        let lat = (c.cos() * p0.sin() + y * c.sin() * p0.cos() / r)
            .clamp(-1., 1.)
            .asin();
        let dl = if self.center.latitude_deg.abs() == 90. {
            x.atan2(-self.center.latitude_deg.signum() * y)
        } else {
            (x * c.sin()).atan2(r * p0.cos() * c.cos() - y * p0.sin() * c.sin())
        };
        Location::new(
            lat.to_degrees(),
            signed_degrees(self.center.longitude_deg + dl.to_degrees()),
        )
    }
}

pub fn signed_degrees(value: f64) -> f64 {
    (value + 180.).rem_euclid(360.) - 180.
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Horizontal {
    pub altitude_deg: f64,
    pub azimuth_deg: Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquatorialHour {
    pub hour_angle_deg: Option<f64>,
    pub declination_deg: f64,
}

/// Hour angle positive west of meridian. Azimuth undefined at zenith/nadir and geographic poles.
pub fn equatorial_to_horizontal(
    latitude_deg: f64,
    hour_angle_deg: f64,
    declination_deg: f64,
) -> Result<Horizontal, Error> {
    let p = checked(latitude_deg, -90., 90.)?.to_radians();
    let h = checked(hour_angle_deg, -180., 180.)?.to_radians();
    let d = checked(declination_deg, -90., 90.)?.to_radians();
    let east = -d.cos() * h.sin();
    let north = p.cos() * d.sin() - p.sin() * d.cos() * h.cos();
    let up = p.sin() * d.sin() + p.cos() * d.cos() * h.cos();
    let horizontal = east.hypot(north);
    Ok(Horizontal {
        altitude_deg: up.atan2(horizontal).to_degrees(),
        azimuth_deg: if horizontal < 1e-14 || latitude_deg.abs() == 90. {
            None
        } else {
            Some(east.atan2(north).to_degrees().rem_euclid(360.))
        },
    })
}

pub fn horizontal_to_equatorial(
    latitude_deg: f64,
    altitude_deg: f64,
    azimuth_deg: f64,
) -> Result<EquatorialHour, Error> {
    let p = checked(latitude_deg, -90., 90.)?.to_radians();
    let a = checked(altitude_deg, -90., 90.)?.to_radians();
    let z = checked(azimuth_deg, 0., 360.)?.to_radians();
    if latitude_deg.abs() == 90. {
        return Err(Error::Singular);
    }
    let east = a.cos() * z.sin();
    let north = a.cos() * z.cos();
    let dec_sin = p.sin() * a.sin() + p.cos() * north;
    let cos_h = p.cos() * a.sin() - p.sin() * north;
    let horizontal = east.hypot(cos_h);
    Ok(EquatorialHour {
        hour_angle_deg: if horizontal < 1e-14 {
            None
        } else {
            Some(signed_degrees((-east).atan2(cos_h).to_degrees()))
        },
        declination_deg: dec_sin.atan2(horizontal).to_degrees(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }
    #[test]
    fn polar_and_observer_roundtrips() {
        for center in [
            Location::new(-90., 0.).unwrap(),
            Location::new(90., 0.).unwrap(),
            Location::new(43.77, 11.25).unwrap(),
        ] {
            let projection = Projection::new(center);
            for lat in [-85., -45., 0., 45., 85.] {
                for lon in [-180., -100., 0., 99., 180.] {
                    let point = Location::new(lat, lon).unwrap();
                    let (x, y) = projection.project(point).unwrap();
                    let result = projection.inverse(x, y).unwrap();
                    near(result.latitude_deg, lat);
                    near(signed_degrees(result.longitude_deg - lon), 0.);
                }
            }
            assert_eq!(projection.inverse(0., 0.), Ok(center));
        }
        let (x, y) = Projection::south()
            .project(Location::new(0., 90.).unwrap())
            .unwrap();
        near(x, 0.5);
        near(y, 0.);
        let (x, y) = Projection::north()
            .project(Location::new(0., 0.).unwrap())
            .unwrap();
        near(x, 0.);
        near(y, -0.5);
    }
    #[test]
    fn singularities_and_invalid_inputs_are_explicit() {
        assert_eq!(
            Projection::south().project(Location::new(90., 0.).unwrap()),
            Err(Error::Singular)
        );
        assert_eq!(Projection::north().inverse(1., 0.), Err(Error::Singular));
        assert_eq!(Projection::south().inverse(1., 1.), Err(Error::Range));
        assert_eq!(
            Projection::north().inverse(f64::NAN, 0.),
            Err(Error::NonFinite)
        );
        assert_eq!(Location::new(91., 0.), Err(Error::Range));
        assert_eq!(Location::new(0., f64::INFINITY), Err(Error::NonFinite));
        assert_eq!(
            equatorial_to_horizontal(0., 0., 0.).unwrap().azimuth_deg,
            None
        );
        assert_eq!(
            equatorial_to_horizontal(90., 30., 0.).unwrap().azimuth_deg,
            None
        );
    }
    #[test]
    fn horizontal_cardinals_and_roundtrips() {
        let east = equatorial_to_horizontal(0., -90., 0.).unwrap();
        near(east.altitude_deg, 0.);
        near(east.azimuth_deg.unwrap(), 90.);
        let west = equatorial_to_horizontal(0., 90., 0.).unwrap();
        near(west.azimuth_deg.unwrap(), 270.);
        for p in [-70., 0., 50.] {
            for h in [-160., -90., -10., 45., 130.] {
                for d in [-80., 0., 60.] {
                    let v = equatorial_to_horizontal(p, h, d).unwrap();
                    let w = horizontal_to_equatorial(p, v.altitude_deg, v.azimuth_deg.unwrap())
                        .unwrap();
                    near(w.declination_deg, d);
                    near(w.hour_angle_deg.unwrap(), h);
                }
            }
        }
    }
}
