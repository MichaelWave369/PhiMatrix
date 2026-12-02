//! Bounded local HTTP instrument. All astronomical values and geographic projections
//! are computed in Rust. The browser applies only visual rotation/zoom and formatting.
use super::{
    coordinates::{equatorial_to_horizontal, signed_degrees, Location, Projection},
    instrument::Snapshot,
    stellar_hour_angle,
    time::{JulianDate, RationalClock},
    Error,
};
use std::collections::BTreeMap;

pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}
impl Response {
    pub(crate) fn new(status: u16, content_type: &'static str, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            content_type,
            body: body.into(),
        }
    }
    pub fn headers(&self) -> String {
        let reason = match self.status {
            200 => "OK",
            400 => "Bad Request",
            404 => "Not Found",
            405 => "Method Not Allowed",
            _ => "Error",
        };
        format!("HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'\r\n\r\n",self.status,reason,self.content_type,self.body.len())
    }
}

fn decode(value: &str) -> Result<String, Error> {
    let mut bytes = Vec::with_capacity(value.len());
    let input = value.as_bytes();
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'%' => {
                if i + 2 >= input.len() {
                    return Err(Error::Range);
                }
                let hex = std::str::from_utf8(&input[i + 1..i + 3]).map_err(|_| Error::Range)?;
                bytes.push(u8::from_str_radix(hex, 16).map_err(|_| Error::Range)?);
                i += 3;
            }
            b'+' => {
                bytes.push(b' ');
                i += 1;
            }
            b => {
                bytes.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(bytes).map_err(|_| Error::Range)
}
fn parse_query(query: &str, allowed: &[&str]) -> Result<BTreeMap<String, String>, Error> {
    if query.len() > 1024 {
        return Err(Error::Range);
    }
    let mut values = BTreeMap::new();
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').ok_or(Error::Range)?;
        let key = decode(key)?;
        let value = decode(value)?;
        if !allowed.contains(&key.as_str())
            || values.insert(key, value).is_some()
        {
            return Err(Error::Range);
        }
    }
    Ok(values)
}
fn query_map(query: &str) -> Result<BTreeMap<String, String>, Error> {
    parse_query(query, &["epoch", "tick", "rate", "lat", "lon", "dt", "projection", "ra", "dec"])
}

fn number(map: &BTreeMap<String, String>, key: &str, default: f64) -> Result<f64, Error> {
    let value = map
        .get(key)
        .map_or(Ok(default), |s| s.parse::<f64>().map_err(|_| Error::Range))?;
    if !value.is_finite() {
        return Err(Error::NonFinite);
    }
    Ok(value)
}
fn integer(map: &BTreeMap<String, String>, key: &str, default: i64) -> Result<i64, Error> {
    map.get(key)
        .map_or(Ok(default), |s| s.parse::<i64>().map_err(|_| Error::Range))
}

fn projected(projection: Projection, point: Location) -> String {
    projection
        .project(point)
        .map_or_else(|_| "null".into(), |(x, y)| format!("[{x:.6},{y:.6}]"))
}
fn line(projection: Projection, points: impl IntoIterator<Item = Location>) -> String {
    let mut previous: Option<(f64, f64)> = None;
    points
        .into_iter()
        .map(|p| match projection.project(p) {
            Ok((x, y)) => {
                let jump = previous.is_some_and(|(a, b)| (x - a).hypot(y - b) > 0.18);
                previous = Some((x, y));
                if jump {
                    format!("null,[{x:.6},{y:.6}]")
                } else {
                    format!("[{x:.6},{y:.6}]")
                }
            }
            Err(_) => {
                previous = None;
                "null".into()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn instrument_json(query: &str) -> Result<String, Error> {
    let q = query_map(query)?;
    let epoch = JulianDate::from_f64(number(&q, "epoch", 2458913.375)?)?;
    let tick = integer(&q, "tick", 0)?;
    let rate = integer(&q, "rate", 1)?;
    if tick.unsigned_abs() > 1_000_000_000 || rate.unsigned_abs() > 86_400 {
        return Err(Error::Range);
    }
    let instant = RationalClock::new(epoch, rate, 5)?.at_tick(tick)?;
    let observer = Location::new(number(&q, "lat", 43.77)?, number(&q, "lon", 11.25)?)?;
    let projection_id = integer(&q, "projection", 0)?;
    let projection = match projection_id {
        0 => Projection::south(),
        1 => Projection::north(),
        2 => Projection::new(observer),
        _ => return Err(Error::Range),
    };
    let snapshot = Snapshot::new(instant, observer, number(&q, "dt", 69.2)?)?;
    let ra = super::checked(number(&q, "ra", 0.)?, 0., 360.)?;
    let dec = super::checked(number(&q, "dec", 0.)?, -90., 90.)?;
    let hour = stellar_hour_angle(snapshot.sidereal.apparent_deg, observer.longitude_deg(), ra)?;
    let target = equatorial_to_horizontal(observer.latitude_deg(), hour, dec)?;
    let mut json = snapshot.to_json();
    json.pop();
    let mut grid = Vec::new();
    for lat in (-75..=75).step_by(15) {
        grid.push(format!(
            "[{}]",
            line(
                projection,
                (-180..=180)
                    .step_by(2)
                    .map(|lon| Location::new(f64::from(lat), f64::from(lon)).unwrap())
            )
        ));
    }
    for lon in (-180..180).step_by(15) {
        grid.push(format!(
            "[{}]",
            line(
                projection,
                (-88..=88)
                    .step_by(2)
                    .map(|lat| Location::new(f64::from(lat), f64::from(lon)).unwrap())
            )
        ));
    }
    let mut coast = Vec::new();
    for row in include_str!("../../web/villa/assets/coastline.csv").lines() {
        let points = row.split(';').filter_map(|pair| {
            let (lon, lat) = pair.split_once(',')?;
            Location::new(lat.parse().ok()?, lon.parse().ok()?).ok()
        });
        coast.push(format!("[{}]", line(projection, points)));
    }
    let mut illumination = Vec::new();
    for ix in -24..24 {
        for iy in -24..24 {
            let x = (f64::from(ix) + 0.5) / 24.;
            let y = (f64::from(iy) + 0.5) / 24.;
            let Ok(p) = projection.inverse(x, y) else {
                continue;
            };
            let h = signed_degrees(p.longitude_deg() - snapshot.sun.subsolar_point.longitude_deg());
            let alt = equatorial_to_horizontal(
                p.latitude_deg(),
                h,
                snapshot.sun.coordinates.declination_deg,
            )?
            .altitude_deg;
            illumination.push(format!("[{x:.6},{y:.6},{alt:.4}]"));
        }
    }
    let target_az = target
        .azimuth_deg
        .map_or_else(|| "null".into(), |v| format!("{v:.6}"));
    json.push_str(&format!(concat!(",\"view\":{{\"projection\":{},\"grid\":[{}],\"coast\":[{}],",
        "\"illumination\":[{}],\"terminator\":[{}],\"observer\":{},\"subsolar\":{},\"target_subpoint\":{}}},",
        "\"target\":{{\"ra_deg\":{:.6},\"declination_deg\":{:.6},\"altitude_deg\":{:.6},\"azimuth_deg\":{},\"hour_angle_deg\":{:.6},\"frame\":\"apparent equator/equinox of date\"}},",
        "\"clock\":{{\"epoch_jd\":{:.12},\"tick\":{},\"rate_numerator_seconds\":{},\"rate_denominator\":5}}}}"),
        projection_id,grid.join(","),coast.join(","),illumination.join(","),line(projection,snapshot.terminator.iter().copied()),
        projected(projection,observer),projected(projection,snapshot.sun.subsolar_point),
        projected(projection,Location::new(dec,signed_degrees(ra-snapshot.sidereal.apparent_deg))?),
        ra,dec,target.altitude_deg,target_az,hour,epoch.value(),tick,rate));
    json.pop();
    let planetary=match super::orbit::snapshot_json(snapshot.tt) {
        Ok(body)=>body,
        Err(Error::UnsupportedDate)=>"{\"available\":false,\"reason\":\"JPL fitted model supports 1800-01-01 through 2050-01-01 TDB\"}".into(),
        Err(error)=>return Err(error),
    };
    let (date, _) = instant.to_calendar(super::time::Calendar::Gregorian)?;
    let mut seasons = Vec::new();
    for which in [
        super::solar::Season::MarchEquinox,
        super::solar::Season::JuneSolstice,
        super::solar::Season::SeptemberEquinox,
        super::solar::Season::DecemberSolstice,
    ] {
        let jd = super::solar::season(date.year(), which)?;
        seasons.push(format!(
            "{{\"event\":\"{which:?}\",\"ut1_jd\":{:.12}}}",
            jd.value()
        ));
    }
    let dial = super::mechanical::dial_reference(instant, observer, -0.833)?;
    let daylight = match dial.daylight {
        super::Daylight::Normal { rise_hour, set_hour } => format!(r#"{{"state":"Normal","rising_apparent_hours":{rise_hour:.10},"setting_apparent_hours":{set_hour:.10}}}"#),
        other => format!(r#"{{"state":"{other:?}"}}"#),
    };
    json.push_str(&format!(r#","mechanical":{{"classification":"MODERN_REFERENCE","mean_hour_deg":{:.10},"apparent_hour_deg":{:.10},"mean_twelve_hour_deg":{:.10},"apparent_solar_hours":{:.10},"declination_deg":{:.10},"daylight":{},"horizon_deg":-0.833,"historical_gearing_reconstructed":false}}"#,
        dial.mean_hour_deg, dial.apparent_hour_deg, dial.mean_twelve_hour_deg, dial.apparent_solar_hours, dial.declination_deg, daylight));
    json.push_str(&format!(",\"planetary\":{planetary},\"planetary_time_assumption\":\"TT approximates TDB; millisecond periodic terms omitted\",\"seasonal_events\":[{}]}}",seasons.join(",")));
    Ok(json)
}


/// Observer-centered geometric horizon disk. North up, east right, zenith center.
/// The user-supplied catalog is not independently authenticated by the HTTP service.
fn celestial_json(query: &str, catalog: Option<&[super::catalog::Star]>) -> Result<String, Error> {
    let Some(stars) = catalog else {
        return Ok(r#"{"available":false,"reason":"No local stellar catalog loaded"}"#.into());
    };
    let q = query_map(query)?;
    let epoch = JulianDate::from_f64(number(&q,"epoch",2458913.375)?)?;
    let instant = RationalClock::new(epoch,integer(&q,"rate",1)?,5)?.at_tick(integer(&q,"tick",0)?)?;
    let observer = Location::new(number(&q,"lat",43.77)?,number(&q,"lon",11.25)?)?;
    let tt = instant.shift_seconds(number(&q,"dt",69.2)?)?;
    let gmst = super::time::sidereal_time(instant,tt)?.mean_deg;
    // At a geographic pole, azimuth is undefined in the existing coordinate contract.
    if observer.latitude_deg().abs()==90. {
        return Ok(r#"{"available":false,"reason":"Azimuth undefined at geographic pole"}"#.into());
    }
    let mut visible = Vec::new();
    for star in stars {
        let o = match star.observe(tt,observer,gmst) {
            Ok(o)=>o,
            Err(Error::UnsupportedDate)=>return Ok(r#"{"available":false,"reason":"Stellar model outside supported epoch"}"#.into()),
            Err(Error::Singular)=>continue,
            Err(e)=>return Err(e),
        };
        let alt=o.horizontal.altitude_deg;
        if alt < 0. { continue; }
        let radius=(90.-alt)/90.;
        let (x,y)=match o.horizontal.azimuth_deg {
            Some(az)=>(radius*az.to_radians().sin(),radius*az.to_radians().cos()),
            None if radius.abs()<1e-12=>(0.,0.),
            None=>continue,
        };
        visible.push((star,x,y,alt,o.hour_angle_deg));
    }
    visible.sort_by(|a,b|a.0.magnitude.total_cmp(&b.0.magnitude).then(a.0.id.cmp(&b.0.id)));
    let count=visible.len();
    let mut rows=Vec::new();
    for (s,x,y,alt,h) in visible.into_iter().take(1000) {
        // The catalog parser rejects control characters. Escape JSON metacharacters.
        let name=s.name.replace('\\',"\\\\").replace('"',"\\\"");
        rows.push(format!(r#"{{"id":{},"name":"{}","constellation":"{}","mag":{},"x":{:.8},"y":{:.8},"altitude_deg":{:.8},"hour_angle_deg":{:.8}}}"#,s.id,name,s.constellation,s.magnitude,x,y,alt,h));
    }
    Ok(format!(r#"{{"available":true,"provenance":"USER_SUPPLIED_UNVERIFIED","frame":"mean equator/equinox of date; geometric horizon","catalog_count":{},"visible_count":{},"stars":[{}]}}"#,stars.len(),count,rows.join(",")))
}

/// Stateless bounded replay of an explicitly manufactured linear MHD initial state.
/// The analytical solution is independent of the discrete upwind update.
pub fn fluidale_json(query: &str) -> Result<String, Error> {
    let q = parse_query(query, &["cells", "cfl", "steps"])?;
    let n = integer(&q, "cells", 64)?;
    let steps = integer(&q, "steps", 32)?;
    if ![32, 64, 128, 256].contains(&n) || !(0..=1024).contains(&steps) { return Err(Error::Range); }
    let cfl = number(&q, "cfl", 0.5)?;
    if ![0.25, 0.5, 1.].contains(&cfl) { return Err(Error::Range); }
    let n = n as usize;
    let dt = cfl / n as f64;
    let elapsed = dt * steps as f64;
    let mut wave = super::fluidale::sine_wave(n, 1.)?;
    let initial = wave.diagnostics();
    wave.advance(dt, steps as usize)?;
    let after = wave.diagnostics();
    let mut rows = Vec::with_capacity(n);
    let mut error = 0.;
    for i in 0..n {
        let x = i as f64 / n as f64;
        let (u, b) = wave.sample(i).unwrap();
        let exact = 0.1 * (std::f64::consts::TAU * (x + elapsed)).sin();
        error += (u - exact).powi(2);
        rows.push(format!("[{x:.12},{u:.12},{b:.12},{exact:.12}]"));
    }
    let l2 = (error / n as f64).sqrt();
    Ok(format!(r#"{{"schema":"phimatrix.fluidale.experiment/1","classification":"MANUFACTURED_TEST","model":"linear transverse ideal MHD; periodic unit domain; dimensionless; speed=1","method":"first-order conservative upwind","config":{{"cells":{n},"cfl":{cfl},"steps":{steps}}},"dt":{dt:.14},"elapsed":{elapsed:.14},"initial_energy":{initial_energy:.14},"energy":{energy:.14},"mean_u":{mean_u:.14},"mean_b":{mean_b:.14},"l2_u_error":{l2:.14},"columns":["x","numerical_u","numerical_b","analytical_u"],"samples":[{samples}]}}"#,
        initial_energy=initial.energy,energy=after.energy,mean_u=after.mean_u,mean_b=after.mean_b,samples=rows.join(",")))
}

pub fn response(method: &str, target: &str) -> Response {
    response_with_catalog(method,target,None)
}

// Separate Empirical Reality reference surface. No observational or historical claims.
pub fn empirical_json(query: &str) -> Result<String, Error> {
    use crate::cosmology::{FlatFlrw, curvature::CurvedFlrw, growth::GrowthModel};
    let q = parse_query(query, &["model","h0","m","r","k","z"])?;
    let model = q.get("model").map(String::as_str).ok_or(Error::Range)?;
    let keys: &[&str] = match model {
        "flat-flrw" => &["h0","m","r","z"],
        "curved-flrw" => &["h0","m","r","k","z"],
        "linear-growth" => &["m","k","z"],
        _ => return Err(Error::Range),
    };
    if q.len() != keys.len()+1 || keys.iter().any(|k| !q.contains_key(*k)) {return Err(Error::Range);}
    let z = number(&q,"z",0.)?;
    let m = number(&q,"m",0.)?;
    let k = number(&q,"k",0.)?;
    let h = number(&q,"h0",0.)?;
    let r = number(&q,"r",0.)?;
    let mut rows = Vec::new();
    let mut parameters = format!(r#"{{"omega_m0":{m},"redshift":{z}"#);
    if model != "linear-growth" {parameters.push_str(&format!(r#","h0_km_s_mpc":{h},"omega_r0":{r}"#));}
    if model != "flat-flrw" {parameters.push_str(&format!(r#","omega_k0":{k}"#));}
    parameters.push('}');
    let mut metric = "hubble_km_s_mpc";
    // Fixed 17 samples including both endpoints; no arbitrary workload parameter.
    for i in 0..=16 {
        let x = if i==16 {z} else {z*f64::from(i)/16.};
        let row = match model {
            "flat-flrw" => {
                let s=FlatFlrw::new(h,m,r).and_then(|f|f.sample(x)).map_err(|_|Error::Range)?;
                format!(r#"{{"redshift":{},"scale_factor":{},"hubble_km_s_mpc":{},"age_gyr":{},"lookback_gyr":{},"radial_mpc":{},"transverse_mpc":{},"angular_mpc":{},"luminosity_mpc":{},"omega_m_z":{},"omega_r_z":{},"omega_k_z":0,"omega_lambda_z":{}}}"#,s.z,s.scale_factor,s.hubble_km_s_mpc,s.age_gyr,s.lookback_gyr,s.comoving_mpc,s.comoving_mpc,s.angular_mpc,s.luminosity_mpc,s.omega_m_z,s.omega_r_z,s.omega_lambda_z)
            }
            "curved-flrw" => {
                let s=CurvedFlrw::new(h,m,r,k).and_then(|f|f.sample(x)).map_err(|_|Error::Range)?;
                format!(r#"{{"redshift":{},"scale_factor":{},"hubble_km_s_mpc":{},"age_gyr":{},"lookback_gyr":{},"radial_mpc":{},"transverse_mpc":{},"angular_mpc":{},"luminosity_mpc":{},"omega_m_z":{},"omega_r_z":{},"omega_k_z":{},"omega_lambda_z":{}}}"#,s.z,s.scale_factor,s.hubble_km_s_mpc,s.age_gyr,s.lookback_gyr,s.radial_mpc,s.transverse_mpc,s.angular_mpc,s.luminosity_mpc,s.omega_m,s.omega_r,s.omega_k,s.omega_lambda)
            }
            "linear-growth" => {
                metric="D_normalized_today";
                let s=GrowthModel::new(m,k).and_then(|f|f.sample(x)).map_err(|_|Error::Range)?;
                format!(r#"{{"redshift":{},"scale_factor":{},"D_normalized_today":{},"f_dlnD_dlna":{}}}"#,s.z,s.scale_factor,s.growth,s.growth_rate)
            }
            _=>unreachable!(),
        };
        rows.push(row);
    }
    Ok(format!(r#"{{"schema":"phimatrix.empirical-workbench/1","classification":"MODERN_REFERENCE","model":"{model}","parameters":{parameters},"default_metric":"{metric}","samples":[{}]}}"#,rows.join(",")))
}

pub fn response_with_catalog(method: &str, target: &str, catalog: Option<&[super::catalog::Star]>) -> Response {
    if !["GET", "HEAD"].contains(&method) {
        return Response::new(405, "text/plain; charset=utf-8", "GET and HEAD only");
    }
    if target.len() > 2048 {
        return Response::new(400, "text/plain; charset=utf-8", "Request target too long");
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let bytes: &[u8] = match path {
        "/" | "/index.html" => include_bytes!("../../web/villa/index.html"),
        "/app.js" => include_bytes!("../../web/villa/app.js"),
        "/style.css" => include_bytes!("../../web/villa/style.css"),
        "/assets/villa-terrestrial-1858.jpg" => {
            include_bytes!("../../web/villa/assets/villa-terrestrial-1858.jpg")
        }
        "/assets/villa-celestial-1858.jpg" => {
            include_bytes!("../../web/villa/assets/villa-celestial-1858.jpg")
        }
        "/sources.json" => include_bytes!("../../docs/renaissance/sources.json"),
        "/empirical" | "/empirical/" => include_bytes!("../../web/empirical/index.html"),
        "/empirical/app.js" => include_bytes!("../../web/empirical/app.js"),
        "/empirical/style.css" => include_bytes!("../../web/empirical/style.css"),
        "/api/empirical" => {
            return match empirical_json(query) {
                Ok(body) => Response::new(200,"application/json; charset=utf-8",body),
                Err(e) => Response::new(400,"text/plain; charset=utf-8",format!("Unsupported cosmology input: {e}")),
            }
        }
        "/api/fluidale" => {
            return match fluidale_json(query) {
                Ok(body) => Response::new(200, "application/json; charset=utf-8", body),
                Err(error) => Response::new(400, "text/plain; charset=utf-8", format!("Invalid manufactured-wave input: {error}")),
            }
        }
        "/api/instrument" => {
            return match instrument_json(query) {
                Ok(mut body) => match celestial_json(query,catalog) {
                    Ok(sky)=>{ body.pop(); body.push_str(",\"celestial\":"); body.push_str(&sky); body.push('}'); Response::new(200,"application/json; charset=utf-8",body) }
                    Err(e)=>Response::new(400,"text/plain; charset=utf-8",format!("Invalid celestial input: {e}")),
                },
                Err(e) => Response::new(
                    400,
                    "text/plain; charset=utf-8",
                    format!("Invalid instrument input: {e}"),
                ),
            }
        }
        _ => return Response::new(404, "text/plain; charset=utf-8", "Not found"),
    };
    let content_type = if path.ends_with(".js") {
        "text/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".jpg") {
        "image/jpeg"
    } else if path.ends_with(".json") {
        "application/json; charset=utf-8"
    } else {
        "text/html; charset=utf-8"
    };
    Response::new(200, content_type, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manufactured_wave_http_rejects_unbounded_work() {
        for q in ["cells=0", "cells=4096", "steps=-1", "steps=1025", "cfl=NaN", "cfl=1.1", "cells=64&cells=32", "speed=99"] {
            assert!(fluidale_json(q).is_err(), "{q}");
        }
        let a = fluidale_json("cells=64&cfl=1&steps=64").unwrap();
        assert_eq!(a, fluidale_json("cells=64&cfl=1&steps=64").unwrap());
        assert!(a.contains("\"classification\":\"MANUFACTURED_TEST\""));
        assert!(a.contains("\"l2_u_error\":0.00000000000000"));
        assert_eq!(response("GET", "/api/fluidale?steps=1025").status, 400);
    }
    #[test]
    fn celestial_local_input_and_missing_data() {
        let missing=celestial_json("",None).unwrap();
        assert!(missing.contains("\"available\":false"));
        let input=format!("{}\n1\tSynthetic \"A\"\t30\t0\t0\t0\t1\tOri\n",super::super::catalog::HEADER);
        let stars=super::super::catalog::read_catalog(input.as_bytes()).unwrap();
        let g=super::super::time::sidereal_time(JulianDate::from_f64(2451545.).unwrap(),JulianDate::from_f64(2451545.).unwrap()).unwrap().mean_deg;
        let lon=signed_degrees(30.-g);
        let q=format!("epoch=2451545&dt=0&lat=0&lon={lon}");
        let a=celestial_json(&q,Some(&stars)).unwrap();
        assert!(a.contains("\"visible_count\":1"));
        assert!(a.contains("Synthetic \\\"A\\\""));
        assert_eq!(a,celestial_json(&q,Some(&stars)).unwrap());
        assert!(celestial_json("lat=90",Some(&stars)).unwrap().contains("\"available\":false"));
        let response=response_with_catalog("GET",&format!("/api/instrument?{q}"),Some(&stars));
        assert_eq!(response.status,200);
        assert!(String::from_utf8(response.body).unwrap().contains("\"celestial\":{"));
    }
    #[test]
    fn malformed_and_unbounded_requests_reject_without_running_a_fake_snapshot() {
        for query in [
            "lat=NaN",
            "lon=181",
            "projection=9",
            "tick=1000000001",
            "tick=1.5",
            "rate=9999999",
            "lat=1&lat=2",
            "unknown=1",
            "dt=%GG",
            "epoch=2000000",
        ] {
            assert!(instrument_json(query).is_err(), "{query}");
        }
        assert_eq!(response("POST", "/api/instrument").status, 405);
        assert_eq!(response("GET", "/../../etc/passwd").status, 404);
        assert_eq!(
            response("GET", "/style.css").content_type,
            "text/css; charset=utf-8"
        );
    }
    #[test]
    fn signed_clock_requests_replay_and_singular_azimuth_is_json_null() {
        let query = "epoch=2451545&tick=-30&rate=60&lat=90&lon=0&projection=1";
        let a = instrument_json(query).unwrap();
        assert_eq!(a, instrument_json(query).unwrap());
        assert!(a.contains("\"azimuth_deg\":null"));
        assert!(!a.contains("NaN"));
        assert!(!a.contains("Infinity"));
        assert!(a.contains("\"tick\":-30"));
    }
}
