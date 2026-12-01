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
    fn new(status: u16, content_type: &'static str, body: impl Into<Vec<u8>>) -> Self {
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
fn query_map(query: &str) -> Result<BTreeMap<String, String>, Error> {
    if query.len() > 1024 {
        return Err(Error::Range);
    }
    let mut values = BTreeMap::new();
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').ok_or(Error::Range)?;
        let key = decode(key)?;
        let value = decode(value)?;
        if ![
            "epoch",
            "tick",
            "rate",
            "lat",
            "lon",
            "dt",
            "projection",
            "ra",
            "dec",
        ]
        .contains(&key.as_str())
            || values.insert(key, value).is_some()
        {
            return Err(Error::Range);
        }
    }
    Ok(values)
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
    json.push_str(&format!(",\"planetary\":{planetary},\"planetary_time_assumption\":\"TT approximates TDB; millisecond periodic terms omitted\",\"seasonal_events\":[{}]}}",seasons.join(",")));
    Ok(json)
}

pub fn response(method: &str, target: &str) -> Response {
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
        "/api/instrument" => {
            return match instrument_json(query) {
                Ok(body) => Response::new(200, "application/json; charset=utf-8", body),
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
