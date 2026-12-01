//! Versioned, stateless instrument snapshot. Read-only boundary to the existing world engine.
use super::{
    checked,
    coordinates::Location,
    solar::{daily_events, illumination_boundary, solar_position, DailyEvents, SolarPosition},
    time::{sidereal_time, JulianDate, SiderealTime},
    Error,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub ut1: JulianDate,
    pub tt: JulianDate,
    pub delta_t_seconds: f64,
    pub observer: Location,
    pub sun: SolarPosition,
    pub sidereal: SiderealTime,
    pub events: DailyEvents,
    pub terminator: Vec<Location>,
}
impl Snapshot {
    /// Caller supplies TT-UT1 (Delta T). No measured Earth orientation is invented.
    pub fn new(ut1: JulianDate, observer: Location, delta_t_seconds: f64) -> Result<Self, Error> {
        checked(delta_t_seconds, -1000., 1000.)?;
        let tt = ut1.shift_seconds(delta_t_seconds)?;
        let (date, _) = ut1.to_calendar(super::time::Calendar::Gregorian)?;
        Ok(Self {
            ut1,
            tt,
            delta_t_seconds,
            observer,
            sun: solar_position(ut1, observer)?,
            sidereal: sidereal_time(ut1, tt)?,
            events: daily_events(date, observer, -0.833)?,
            terminator: illumination_boundary(ut1, 0., 180)?,
        })
    }
    pub fn to_json(&self) -> String {
        let number = |v: Option<f64>| v.map_or_else(|| "null".into(), |n| format!("{n:.9}"));
        let array = |values: &[f64]| {
            values
                .iter()
                .map(|v| format!("{v:.6}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let sun = &self.sun;
        let c = &sun.coordinates;
        let e = &self.events;
        let boundary = self
            .terminator
            .iter()
            .map(|p| format!("[{:.9},{:.9}]", p.latitude_deg(), p.longitude_deg()))
            .collect::<Vec<_>>()
            .join(",");
        format!(concat!("{{\"schema\":\"phimatrix.villa.snapshot/1\",\"classification\":\"MODERN_VALIDATED\",",
            "\"ut1_jd\":{:.12},\"tt_jd\":{:.12},\"delta_t_seconds\":{:.6},\"mjd_ut1\":{:.12},",
            "\"latitude_deg\":{:.9},\"longitude_deg\":{:.9},\"gmst_deg\":{:.9},\"gast_deg\":{:.9},",
            "\"sun\":{{\"ra_deg\":{:.9},\"declination_deg\":{:.9},\"ecliptic_longitude_deg\":{:.9},\"distance_au\":{:.9},",
            "\"obliquity_deg\":{:.9},\"equation_of_time_minutes\":{:.9},\"altitude_deg\":{:.9},\"azimuth_deg\":{},",
            "\"hour_angle_deg\":{:.9},\"subsolar_latitude_deg\":{:.9},\"subsolar_longitude_deg\":{:.9},",
            "\"mean_solar_hours\":{:.9},\"apparent_solar_hours\":{:.9},\"twilight\":\"{:?}\"}},",
            "\"events\":{{\"date_basis\":\"UT1 midnight to midnight\",\"threshold_altitude_deg\":{:.6},\"state\":\"{:?}\",",
            "\"rising_ut1_seconds\":[{}],\"setting_ut1_seconds\":[{}],\"transit_ut1_seconds\":{:.6},\"seconds_above\":{:.6}}},",
            "\"terminator_lat_lon_deg\":[{}],\"accuracy\":{{\"solar_coordinates_approx_arcmin\":1,\"observational_event_error_bound_seconds\":null,",
            "\"refraction_model\":\"none; event threshold is conventional -0.833 degrees\",",
            "\"sources\":[\"https://aa.usno.navy.mil/faq/sun_approx\",\"https://aa.usno.navy.mil/faq/GAST\"]}}}}"),
            self.ut1.value(),self.tt.value(),self.delta_t_seconds,self.ut1.modified(),
            self.observer.latitude_deg(),self.observer.longitude_deg(),self.sidereal.mean_deg,self.sidereal.apparent_deg,
            c.right_ascension_deg,c.declination_deg,c.ecliptic_longitude_deg,c.distance_au,c.mean_obliquity_deg,c.equation_of_time_minutes,
            sun.horizontal.altitude_deg,number(sun.horizontal.azimuth_deg),sun.hour_angle_deg,sun.subsolar_point.latitude_deg(),sun.subsolar_point.longitude_deg(),
            sun.local_mean_solar_hours,sun.local_apparent_solar_hours,sun.twilight,e.threshold_altitude_deg,e.state,
            array(&e.rising_ut1_seconds),array(&e.setting_ut1_seconds),e.transit_ut1_seconds,e.seconds_above,boundary)
    }
}
