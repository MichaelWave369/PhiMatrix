//! Villa-inspired modern reference mathematics; not a reconstruction of the 1858 equations.
//! Longitude east-positive. UTC input is an idealized 86400-second day, no leap seconds.
pub mod coordinates;
pub mod time;
pub mod solar;
pub mod instrument;
pub mod web;
pub mod orbit;
pub mod stellar;
pub mod catalog;
pub mod historical;
pub mod mechanical;
pub mod fluidale;
pub mod handoff;
pub mod celestial;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error { Range, NonFinite, Singular, UnsupportedDate, InvalidLeapSecond, Overflow, NoConvergence }
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Villa reference engine: {self:?}")
    }
}
impl std::error::Error for Error {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolarClock { pub day_offset: i64, pub micros_of_day: i64 }
pub fn mean_solar_clock(utc_second: u32, east_microdeg: i32) -> Result<SolarClock, Error> {
    if utc_second >= 86400 || !(-180_000_000..=180_000_000).contains(&east_microdeg) { return Err(Error::Range); }
    let day = 86_400_000_000i64;
    let t = i64::from(utc_second) * 1_000_000 + i64::from(east_microdeg) * 240;
    Ok(SolarClock { day_offset: t.div_euclid(day), micros_of_day: t.rem_euclid(day) })
}
fn checked(v: f64, lo: f64, hi: f64) -> Result<f64, Error> {
    if !v.is_finite() { Err(Error::NonFinite) } else if v < lo || v > hi { Err(Error::Range) } else { Ok(v) }
}
/// Normalized azimuthal equidistant projection centered on the South Pole.
/// North Pole is a singular boundary circle, not a unique point.
pub fn south_polar(lat: f64, lon: f64) -> Result<(f64, f64), Error> {
    let radius = (checked(lat, -90., 90.)? + 90.) / 180.;
    let angle = checked(lon, -180., 180.)?.to_radians();
    Ok((radius * angle.sin(), radius * angle.cos()))
}
/// Returns signed hour angle in degrees, negative east of the local meridian.
pub fn stellar_hour_angle(greenwich_sidereal_deg: f64, east_lon: f64, ra_deg: f64) -> Result<f64, Error> {
    let g = checked(greenwich_sidereal_deg, 0., 360.)?;
    let l = checked(east_lon, -180., 180.)?;
    let r = checked(ra_deg, 0., 360.)?;
    Ok((g + l - r + 180.).rem_euclid(360.) - 180.)
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Daylight { Normal { rise_hour: f64, set_hour: f64 }, AlwaysAbove, AlwaysBelow, Grazing, Indeterminate }
/// Ideal geometric center of the Sun, fixed declination, no refraction or terrain.
/// Times are local apparent solar hours, not mean solar or civil clock readings.
pub fn daylight(lat: f64, declination: f64) -> Result<Daylight, Error> {
    let p = checked(lat, -90., 90.)?.to_radians();
    let d = checked(declination, -90., 90.)?.to_radians();
    let a = p.sin() * d.sin();
    let b = p.cos() * d.cos();
    let eps = 1e-12;
    if b.abs() <= eps {
        return Ok(if a > eps { Daylight::AlwaysAbove } else if a < -eps { Daylight::AlwaysBelow } else { Daylight::Indeterminate });
    }
    if a - b > eps { return Ok(Daylight::AlwaysAbove); }
    if a + b < -eps { return Ok(Daylight::AlwaysBelow); }
    if (a - b).abs() <= eps || (a + b).abs() <= eps { return Ok(Daylight::Grazing); }
    let h = (-a / b).clamp(-1., 1.).acos().to_degrees() / 15.;
    Ok(Daylight::Normal { rise_hour: 12. - h, set_hour: 12. + h })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f64,b: f64) { assert!((a-b).abs() < 1e-9, "{a} != {b}"); }
    #[test] fn longitude_clock() {
        assert_eq!(mean_solar_clock(0, -15_000_000), Ok(SolarClock { day_offset: -1, micros_of_day: 82_800_000_000 }));
        assert_eq!(mean_solar_clock(23*3600, 30_000_000), Ok(SolarClock { day_offset: 1, micros_of_day: 3_600_000_000 }));
        assert_eq!(mean_solar_clock(0, 1).unwrap().micros_of_day, 240);
        assert_eq!(mean_solar_clock(86400,0), Err(Error::Range));
        assert_eq!(mean_solar_clock(0,180_000_001), Err(Error::Range));
    }
    #[test] fn projection_reference() {
        assert_eq!(south_polar(-90., 42.).unwrap(), (0.,0.));
        let (x,y)=south_polar(0.,90.).unwrap(); near(x,0.5); near(y,0.);
        let (x,y)=south_polar(90.,0.).unwrap(); near(x,0.); near(y,1.);
        let a=south_polar(22.,-180.).unwrap(); let b=south_polar(22.,180.).unwrap(); near(a.0,b.0); near(a.1,b.1);
        assert_eq!(south_polar(f64::NAN,0.),Err(Error::NonFinite));
    }
    #[test] fn stellar_transit() {
        near(stellar_hour_angle(350.,20.,10.).unwrap(),0.);
        near(stellar_hour_angle(10.,0.,20.).unwrap(),-10.);
        near(stellar_hour_angle(0.,180.,0.).unwrap(),-180.);
        assert_eq!(stellar_hour_angle(0.,0.,f64::INFINITY),Err(Error::NonFinite));
    }
    #[test] fn horizon_cases() {
        match daylight(0.,0.).unwrap() { Daylight::Normal{rise_hour,set_hour}=>{near(rise_hour,6.);near(set_hour,18.);}, _=>panic!("normal daylight expected") }
        assert_eq!(daylight(80.,23.44),Ok(Daylight::AlwaysAbove));
        assert_eq!(daylight(80.,-23.44),Ok(Daylight::AlwaysBelow));
        assert_eq!(daylight(90.,0.),Ok(Daylight::Indeterminate));
        assert_eq!(daylight(60.,30.),Ok(Daylight::Grazing));
        assert_eq!(daylight(-91.,0.),Err(Error::Range));
        match (daylight(40.,20.).unwrap(),daylight(-40.,20.).unwrap()) {
            (Daylight::Normal{rise_hour:a,set_hour:b},Daylight::Normal{rise_hour:c,set_hour:d})=>near(b-a+d-c,24.),
            _=>panic!("normal daylight expected")
        }
    }
}
