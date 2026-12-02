use phimatrix::villa::{
    celestial::{
        ecliptic_to_equatorial_j2000, equatorial_j2000_to_ecliptic, galactic_to_icrs,
        icrs_to_galactic, stellar_events, EclipticJ2000, GalacticDirection, IcrsDirection,
        StellarEvent,
    },
    coordinates::Location,
    stellar::{Equatorial, StellarMotion},
    time::JulianDate,
};
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
fn event_json(event: Option<StellarEvent>) -> String {
    event
        .map(|e| {
            format!(
                r#"{{"ut1_jd":{:.12},"hour_angle_deg":{:.12},"numerical_residual_deg":{:.12}}}"#,
                e.ut1.value(),
                e.hour_angle_deg,
                e.numerical_residual_deg
            )
        })
        .unwrap_or_else(|| "null".into())
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let usage = "usage: villa_celestial ecliptic|equatorial|galactic|icrs LONGITUDE_DEG LATITUDE_DEG; or events RA_DEG DEC_DEG EPOCH_TT_JD PM_RA_COSDEC_MAS_YR PM_DEC_MAS_YR START_UT1_JD LAT_DEG LON_DEG DELTA_T_SECONDS HORIZON_ALT_DEG";
    if args.is_empty() {
        return Err(usage.into());
    }
    let a: Vec<f64> = args[1..]
        .iter()
        .map(|v| v.parse())
        .collect::<Result<_, _>>()?;
    let (lon, lat, frame) = match (args[0].as_str(), a.len()) {
        ("ecliptic", 2) => {
            let p = equatorial_j2000_to_ecliptic(Equatorial::new(a[0], a[1])?)?;
            (
                p.longitude_deg(),
                p.latitude_deg(),
                "mean ecliptic/equinox J2000; IAU1980 obliquity",
            )
        }
        ("equatorial", 2) => {
            let p = ecliptic_to_equatorial_j2000(EclipticJ2000::new(a[0], a[1])?)?;
            (p.ra_deg(), p.dec_deg(), "mean equator/equinox J2000")
        }
        ("galactic", 2) => {
            let p = icrs_to_galactic(IcrsDirection::new(a[0], a[1])?)?;
            (
                p.longitude_deg(),
                p.latitude_deg(),
                "Hipparcos galactic coordinates from ICRS",
            )
        }
        ("icrs", 2) => {
            let p = galactic_to_icrs(GalacticDirection::new(a[0], a[1])?)?;
            (p.right_ascension_deg(), p.declination_deg(), "ICRS")
        }
        ("events", 10) => {
            let s = StellarMotion::new(
                Equatorial::new(a[0], a[1])?,
                JulianDate::from_f64(a[2])?,
                a[3],
                a[4],
            )?;
            let e = stellar_events(
                s,
                JulianDate::from_f64(a[5])?,
                Location::new(a[6], a[7])?,
                a[8],
                a[9],
            )?;
            println!(
                concat!(
                    r#"{{"schema":"phimatrix.villa.celestial-events/1","classification":"MODERN_REFERENCE","#,
                    r#""model":"frozen mean-of-date direction; approximate USNO GMST; geometric horizon","#,
                    r#""direction_epoch_tt_jd":{:.12},"frozen_ra_deg":{:.12},"frozen_dec_deg":{:.12},"horizon_altitude_deg":{},"state":"{:?}","#,
                    r#""numerical_timing_bracket_seconds":0.001,"rise":{},"set":{},"grazing":{},"upper_meridian":{},"lower_meridian":{}}}"#
                ),
                e.direction_epoch_tt.value(),
                e.frozen_direction.ra_deg(),
                e.frozen_direction.dec_deg(),
                e.horizon_altitude_deg,
                e.state,
                event_json(e.rise),
                event_json(e.set),
                event_json(e.grazing),
                event_json(Some(e.upper_meridian)),
                event_json(Some(e.lower_meridian))
            );
            return Ok(());
        }
        _ => return Err(usage.into()),
    };
    println!(
        r#"{{"schema":"phimatrix.villa.celestial-transform/1","classification":"MODERN_REFERENCE","frame":"{frame}","longitude_deg":{lon:.12},"latitude_deg":{lat:.12}}}"#
    );
    Ok(())
}
