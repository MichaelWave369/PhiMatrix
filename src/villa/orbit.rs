//! JPL Table 1 fitted Keplerian approximation, TDB, heliocentric ecliptic J2000.
//! Valid 1800-01-01..2050-01-01 only. EMB is Earth/Moon barycenter, not Earth center.
//! No light time, aberration, n-body integration or high-precision contacts.
use super::{
    checked,
    coordinates::signed_degrees,
    time::{Calendar, Date, JulianDate},
    Error,
};
use std::f64::consts::{PI, TAU};
pub const SOURCE: &str = "https://ssd.jpl.nasa.gov/planets/approx_pos.html";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Vector3 {
    pub fn norm(self) -> f64 {
        self.x.hypot(self.y).hypot(self.z)
    }
    pub fn difference(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
    pub fn longitude_deg(self) -> f64 {
        self.y.atan2(self.x).to_degrees().rem_euclid(360.)
    }
    pub fn latitude_deg(self) -> f64 {
        self.z.atan2(self.x.hypot(self.y)).to_degrees()
    }
    pub fn separation_deg(self, other: Self) -> Result<f64, Error> {
        let a = self.norm();
        let b = other.norm();
        if !a.is_finite() || !b.is_finite() {
            return Err(Error::NonFinite);
        }
        if a == 0. || b == 0. {
            return Err(Error::Singular);
        }
        let s = Self {
            x: self.x / a,
            y: self.y / a,
            z: self.z / a,
        };
        let o = Self {
            x: other.x / b,
            y: other.y / b,
            z: other.z / b,
        };
        let cross = Self {
            x: s.y * o.z - s.z * o.y,
            y: s.z * o.x - s.x * o.z,
            z: s.x * o.y - s.y * o.x,
        };
        let dot = s.x * o.x + s.y * o.y + s.z * o.z;
        Ok(cross.norm().atan2(dot).to_degrees())
    }
    /// Fixed J2000 obliquity as specified by JPL; not precession to another epoch.
    pub fn equatorial_j2000(self) -> Self {
        let e = 23.43928f64.to_radians();
        Self {
            x: self.x,
            y: e.cos() * self.y - e.sin() * self.z,
            z: e.sin() * self.y + e.cos() * self.z,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Planet {
    Mercury,
    Venus,
    EarthMoonBarycenter,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}
impl Planet {
    pub const ALL: [Self; 8] = [
        Self::Mercury,
        Self::Venus,
        Self::EarthMoonBarycenter,
        Self::Mars,
        Self::Jupiter,
        Self::Saturn,
        Self::Uranus,
        Self::Neptune,
    ];
    pub fn id(self) -> usize {
        match self {
            Self::Mercury => 1,
            Self::Venus => 2,
            Self::EarthMoonBarycenter => 3,
            Self::Mars => 4,
            Self::Jupiter => 5,
            Self::Saturn => 6,
            Self::Uranus => 7,
            Self::Neptune => 8,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Mercury => "Mercury",
            Self::Venus => "Venus",
            Self::EarthMoonBarycenter => "Earth/Moon barycenter",
            Self::Mars => "Mars",
            Self::Jupiter => "Jupiter",
            Self::Saturn => "Saturn",
            Self::Uranus => "Uranus",
            Self::Neptune => "Neptune",
        }
    }
    pub fn nominal_errors(self) -> [f64; 3] {
        match self {
            Self::Mercury => [15., 1., 1000.],
            Self::Venus => [20., 1., 4000.],
            Self::EarthMoonBarycenter => [20., 8., 6000.],
            Self::Mars => [40., 2., 25000.],
            Self::Jupiter => [400., 10., 600000.],
            Self::Saturn => [600., 25., 1500000.],
            Self::Uranus => [50., 2., 1000000.],
            Self::Neptune => [10., 1., 200000.],
        }
    }
}
// a [AU], e [dimensionless], I,L,longitude of perihelion,node [degrees]; rates / century.
const ELEMENTS: [[[f64; 6]; 2]; 8] = [
    [
        [
            0.38709927,
            0.20563593,
            7.00497902,
            252.25032350,
            77.45779628,
            48.33076593,
        ],
        [
            0.00000037,
            0.00001906,
            -0.00594749,
            149472.67411175,
            0.16047689,
            -0.12534081,
        ],
    ],
    [
        [
            0.72333566,
            0.00677672,
            3.39467605,
            181.97909950,
            131.60246718,
            76.67984255,
        ],
        [
            0.00000390,
            -0.00004107,
            -0.00078890,
            58517.81538729,
            0.00268329,
            -0.27769418,
        ],
    ],
    [
        [
            1.00000261,
            0.01671123,
            -0.00001531,
            100.46457166,
            102.93768193,
            0.,
        ],
        [
            0.00000562,
            -0.00004392,
            -0.01294668,
            35999.37244981,
            0.32327364,
            0.,
        ],
    ],
    [
        [
            1.52371034,
            0.09339410,
            1.84969142,
            -4.55343205,
            -23.94362959,
            49.55953891,
        ],
        [
            0.00001847,
            0.00007882,
            -0.00813131,
            19140.30268499,
            0.44441088,
            -0.29257343,
        ],
    ],
    [
        [
            5.20288700,
            0.04838624,
            1.30439695,
            34.39644051,
            14.72847983,
            100.47390909,
        ],
        [
            -0.00011607,
            -0.00013253,
            -0.00183714,
            3034.74612775,
            0.21252668,
            0.20469106,
        ],
    ],
    [
        [
            9.53667594,
            0.05386179,
            2.48599187,
            49.95424423,
            92.59887831,
            113.66242448,
        ],
        [
            -0.00125060,
            -0.00050991,
            0.00193609,
            1222.49362201,
            -0.41897216,
            -0.28867794,
        ],
    ],
    [
        [
            19.18916464,
            0.04725744,
            0.77263783,
            313.23810451,
            170.95427630,
            74.01692503,
        ],
        [
            -0.00196176,
            -0.00004397,
            -0.00242939,
            428.48202785,
            0.40805281,
            0.04240589,
        ],
    ],
    [
        [
            30.06992276,
            0.00859048,
            1.77004347,
            -55.12002969,
            44.96476227,
            131.78422574,
        ],
        [
            0.00026291,
            0.00005105,
            0.00035372,
            218.45945325,
            -0.32241464,
            -0.00508664,
        ],
    ],
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeplerSolution {
    pub eccentric_anomaly_rad: f64,
    pub residual_rad: f64,
    pub iterations: u16,
}
/// Safeguarded Newton solve, bracketed on [-pi,pi], for elliptic orbits only.
pub fn solve_kepler(mean_anomaly_deg: f64, eccentricity: f64) -> Result<KeplerSolution, Error> {
    checked(mean_anomaly_deg, -1e12, 1e12)?;
    checked(eccentricity, 0., 1.)?;
    if eccentricity >= 1. {
        return Err(Error::Range);
    }
    let m = signed_degrees(mean_anomaly_deg).to_radians();
    let mut lower = -PI;
    let mut upper = PI;
    let mut e = if eccentricity < 0.8 {
        m + eccentricity * m.sin()
    } else {
        m.signum() * PI
    };
    for i in 1..=128 {
        let f = e - eccentricity * e.sin() - m;
        if f.abs() < 1e-14 {
            return Ok(KeplerSolution {
                eccentric_anomaly_rad: e,
                residual_rad: f,
                iterations: i,
            });
        }
        if f < 0. {
            lower = e;
        } else {
            upper = e;
        }
        let next = e - f / (1. - eccentricity * e.cos());
        e = if next > lower && next < upper {
            next
        } else {
            (lower + upper) / 2.
        };
    }
    Err(Error::NoConvergence)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FittedElements {
    pub semimajor_au: f64,
    pub eccentricity: f64,
    pub inclination_deg: f64,
    pub mean_longitude_deg: f64,
    pub perihelion_longitude_deg: f64,
    pub node_longitude_deg: f64,
}
pub fn fitted_elements(planet: Planet, tdb: JulianDate) -> Result<FittedElements, Error> {
    let first = Date::new(1800, 1, 1, Calendar::Gregorian)?.midnight();
    let last = Date::new(2050, 1, 1, Calendar::Gregorian)?.midnight();
    if tdb.seconds_since(first) < 0. || tdb.seconds_since(last) > 0. {
        return Err(Error::UnsupportedDate);
    }
    let t = tdb.days_since_j2000() / 36525.;
    let row = ELEMENTS[planet.id() - 1];
    let mut e = [0.; 6];
    for i in 0..6 {
        e[i] = row[0][i] + row[1][i] * t;
    }
    Ok(FittedElements {
        semimajor_au: e[0],
        eccentricity: e[1],
        inclination_deg: e[2],
        mean_longitude_deg: e[3].rem_euclid(360.),
        perihelion_longitude_deg: e[4],
        node_longitude_deg: e[5],
    })
}
fn position_at_eccentric_anomaly(elements: FittedElements, e: f64) -> Vector3 {
    let x = elements.semimajor_au * (e.cos() - elements.eccentricity);
    let y = elements.semimajor_au * (1. - elements.eccentricity.powi(2)).sqrt() * e.sin();
    let w = (elements.perihelion_longitude_deg - elements.node_longitude_deg).to_radians();
    let node = elements.node_longitude_deg.to_radians();
    let i = elements.inclination_deg.to_radians();
    Vector3 {
        x: (w.cos() * node.cos() - w.sin() * node.sin() * i.cos()) * x
            + (-w.sin() * node.cos() - w.cos() * node.sin() * i.cos()) * y,
        y: (w.cos() * node.sin() + w.sin() * node.cos() * i.cos()) * x
            + (-w.sin() * node.sin() + w.cos() * node.cos() * i.cos()) * y,
        z: w.sin() * i.sin() * x + w.cos() * i.sin() * y,
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitalPosition {
    pub planet: Planet,
    pub tdb: JulianDate,
    pub elements: FittedElements,
    pub heliocentric_au: Vector3,
    pub solution: KeplerSolution,
}
pub fn position(planet: Planet, tdb: JulianDate) -> Result<OrbitalPosition, Error> {
    let elements = fitted_elements(planet, tdb)?;
    let solution = solve_kepler(
        elements.mean_longitude_deg - elements.perihelion_longitude_deg,
        elements.eccentricity,
    )?;
    Ok(OrbitalPosition {
        planet,
        tdb,
        elements,
        heliocentric_au: position_at_eccentric_anomaly(elements, solution.eccentric_anomaly_rad),
        solution,
    })
}
/// Geometric ellipse with fitted elements frozen at the selected epoch; not a precise time track.
pub fn ellipse(planet: Planet, tdb: JulianDate, segments: usize) -> Result<Vec<Vector3>, Error> {
    if !(12..=720).contains(&segments) {
        return Err(Error::Range);
    }
    let elements = fitted_elements(planet, tdb)?;
    Ok((0..=segments)
        .map(|i| position_at_eccentric_anomaly(elements, i as f64 * TAU / segments as f64))
        .collect())
}
pub fn relative_to_emb(planet: Planet, tdb: JulianDate) -> Result<Vector3, Error> {
    Ok(position(planet, tdb)?
        .heliocentric_au
        .difference(position(Planet::EarthMoonBarycenter, tdb)?.heliocentric_au))
}
pub fn solar_separation_from_emb(planet: Planet, tdb: JulianDate) -> Result<f64, Error> {
    let earth = position(Planet::EarthMoonBarycenter, tdb)?.heliocentric_au;
    let sun = Vector3 {
        x: -earth.x,
        y: -earth.y,
        z: -earth.z,
    };
    relative_to_emb(planet, tdb)?.separation_deg(sun)
}
/// Ecliptic longitude rate as seen from EMB, deg/day; negative indicates model retrograde.
pub fn apparent_longitude_rate(planet: Planet, tdb: JulianDate) -> Result<f64, Error> {
    if planet == Planet::EarthMoonBarycenter {
        return Err(Error::Singular);
    }
    let before = relative_to_emb(planet, tdb.shift_seconds(-43200.)?)?.longitude_deg();
    let after = relative_to_emb(planet, tdb.shift_seconds(43200.)?)?.longitude_deg();
    Ok(signed_degrees(after - before))
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlignmentMinimum {
    pub tdb: JulianDate,
    pub separation_deg: f64,
    pub foreground: bool,
}
/// Coarse inferior-alignment experiment over a bounded +-1-day window.
/// No transit contacts or observed/geocentric accuracy claim.
pub fn venus_alignment_near(center_tdb: JulianDate) -> Result<AlignmentMinimum, Error> {
    let mut best = (0., f64::INFINITY);
    for i in -144..=144 {
        let seconds = f64::from(i) * 600.;
        let a = solar_separation_from_emb(Planet::Venus, center_tdb.shift_seconds(seconds)?)?;
        if a < best.1 {
            best = (seconds, a);
        }
    }
    let mut lo = (best.0 - 600.).max(-86400.);
    let mut hi = (best.0 + 600.).min(86400.);
    for _ in 0..50 {
        let a = lo + (hi - lo) / 3.;
        let b = hi - (hi - lo) / 3.;
        if solar_separation_from_emb(Planet::Venus, center_tdb.shift_seconds(a)?)?
            < solar_separation_from_emb(Planet::Venus, center_tdb.shift_seconds(b)?)?
        {
            hi = b;
        } else {
            lo = a;
        }
    }
    let tdb = center_tdb.shift_seconds((lo + hi) / 2.)?;
    Ok(AlignmentMinimum {
        tdb,
        separation_deg: solar_separation_from_emb(Planet::Venus, tdb)?,
        foreground: relative_to_emb(Planet::Venus, tdb)?.norm()
            < position(Planet::EarthMoonBarycenter, tdb)?
                .heliocentric_au
                .norm(),
    })
}

pub fn snapshot_json(tdb: JulianDate) -> Result<String, Error> {
    let mut bodies = Vec::new();
    for planet in Planet::ALL {
        let p = position(planet, tdb)?;
        let v = p.heliocentric_au;
        let e = p.elements;
        let errors = planet.nominal_errors();
        let separation = solar_separation_from_emb(planet, tdb)
            .map_or_else(|_| "null".into(), |v| format!("{v:.6}"));
        let rate = apparent_longitude_rate(planet, tdb)
            .map_or_else(|_| "null".into(), |v| format!("{v:.6}"));
        let points = ellipse(planet, tdb, 180)?
            .iter()
            .map(|v| format!("[{:.8},{:.8},{:.8}]", v.x, v.y, v.z))
            .collect::<Vec<_>>()
            .join(",");
        let period = 360. * 36525. / ELEMENTS[planet.id() - 1][1][3].abs();
        bodies.push(format!(concat!("{{\"id\":{},\"name\":\"{}\",\"heliocentric_au\":[{:.10},{:.10},{:.10}],",
            "\"distance_au\":{:.9},\"eccentricity\":{:.9},\"inclination_deg\":{:.9},\"semimajor_au\":{:.9},",
            "\"fitted_longitude_period_days\":{:.6},\"sun_separation_from_emb_deg\":{},\"apparent_longitude_rate_deg_day\":{},",
            "\"nominal_model_errors\":{{\"longitude_arcsec\":{},\"latitude_arcsec\":{},\"range_km\":{}}},",
            "\"kepler_residual_rad\":{:.16},\"ellipse_au\":[{}]}}"),
            planet.id(),planet.name(),v.x,v.y,v.z,v.norm(),e.eccentricity,e.inclination_deg,e.semimajor_au,period,separation,rate,errors[0],errors[1],errors[2],p.solution.residual_rad,points));
    }
    Ok(format!("{{\"available\":true,\"schema\":\"phimatrix.villa.orbits/1\",\"classification\":\"MODERN_VALIDATED\",\"method\":\"JPL fitted Keplerian Table 1; approximate\",\"frame\":\"heliocentric ecliptic J2000\",\"time_scale\":\"TDB\",\"tdb_jd\":{:.12},\"source\":\"{}\",\"bodies\":[{}]}}",tdb.value(),SOURCE,bodies.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elliptic_solver_residuals_high_eccentricity_and_bounds() {
        for eccentricity in [0., 0.2, 0.9, 0.999999] {
            for mean in [-180., -90., -0.0001, 0., 0.0001, 30., 179.9, 360.] {
                let r = solve_kepler(mean, eccentricity).unwrap();
                assert!(r.residual_rad.abs() < 1e-14);
                assert!(r.iterations <= 128);
            }
        }
        assert_eq!(solve_kepler(0., 1.), Err(Error::Range));
        assert_eq!(solve_kepler(f64::NAN, 0.), Err(Error::NonFinite));
        let jd = JulianDate::from_f64(2451545.).unwrap();
        assert_eq!(ellipse(Planet::Mars, jd, 721), Err(Error::Range));
        assert_eq!(
            position(
                Planet::Mars,
                Date::new(2050, 1, 2, Calendar::Gregorian)
                    .unwrap()
                    .midnight()
            ),
            Err(Error::UnsupportedDate)
        );
    }
    #[test]
    fn ellipse_limits_frames_and_retrograde() {
        let jd = JulianDate::from_f64(2456084.5).unwrap();
        for planet in Planet::ALL {
            let e = fitted_elements(planet, jd).unwrap();
            let path = ellipse(planet, jd, 180).unwrap();
            assert!((path[0].norm() - e.semimajor_au * (1. - e.eccentricity)).abs() < 1e-10);
            assert!((path[90].norm() - e.semimajor_au * (1. + e.eccentricity)).abs() < 1e-10);
            let p = position(planet, jd).unwrap().heliocentric_au;
            assert!((p.norm() - p.equatorial_j2000().norm()).abs() < 1e-12);
        }
        assert!(apparent_longitude_rate(Planet::Venus, jd).unwrap() < 0.);
        assert_eq!(
            solar_separation_from_emb(Planet::EarthMoonBarycenter, jd),
            Err(Error::Singular)
        );
        assert_eq!(
            Vector3 {
                x: f64::NAN,
                y: 0.,
                z: 0.
            }
            .separation_deg(Vector3 {
                x: 1.,
                y: 0.,
                z: 0.
            }),
            Err(Error::NonFinite)
        );
        assert!(
            (Vector3 {
                x: 1e200,
                y: 0.,
                z: 0.
            }
            .separation_deg(Vector3 {
                x: 0.,
                y: 1e200,
                z: 0.
            })
            .unwrap()
                - 90.)
                .abs()
                < 1e-12
        );
        assert_eq!(snapshot_json(jd).unwrap(), snapshot_json(jd).unwrap());
    }
}
