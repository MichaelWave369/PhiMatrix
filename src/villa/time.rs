//! Explicit Gregorian/Julian calendars and UTC, UT1, TAI, TT reference instants.
//! Calendar years use astronomical numbering (year 0 = 1 BCE). No civil zone rules.
//! Leap seconds: IERS Bulletin C 72 table; expires 2027-06-28 (exclusive).
use super::{checked, Error};

pub const SECONDS_PER_DAY: f64 = 86_400.;
pub const J2000: f64 = 2_451_545.;
pub const LEAP_TABLE_SOURCE: &str = "https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    Gregorian,
    Julian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
    calendar: Calendar,
}
impl Date {
    pub fn new(year: i32, month: u8, day: u8, calendar: Calendar) -> Result<Self, Error> {
        if !(-4000..=9999).contains(&year) || !(1..=12).contains(&month) {
            return Err(Error::Range);
        }
        let leap = year.rem_euclid(4) == 0
            && (calendar == Calendar::Julian
                || year.rem_euclid(100) != 0
                || year.rem_euclid(400) == 0);
        let days = match month {
            2 => {
                if leap {
                    29
                } else {
                    28
                }
            }
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if day == 0 || day > days {
            return Err(Error::Range);
        }
        Ok(Self {
            year,
            month,
            day,
            calendar,
        })
    }
    pub fn year(self) -> i32 {
        self.year
    }
    pub fn month(self) -> u8 {
        self.month
    }
    pub fn day(self) -> u8 {
        self.day
    }
    pub fn calendar(self) -> Calendar {
        self.calendar
    }
    pub fn julian_day_number(self) -> i64 {
        let a = (14 - i64::from(self.month)) / 12;
        let y = i64::from(self.year) + 4800 - a;
        let m = i64::from(self.month) + 12 * a - 3;
        let base = i64::from(self.day) + (153 * m + 2) / 5 + 365 * y + y / 4;
        match self.calendar {
            Calendar::Gregorian => base - y / 100 + y / 400 - 32045,
            Calendar::Julian => base - 32083,
        }
    }
    pub fn from_julian_day_number(jdn: i64, calendar: Calendar) -> Result<Self, Error> {
        if !(250_000..=5_374_000).contains(&jdn) {
            return Err(Error::Range);
        }
        let (b, d, e) = match calendar {
            Calendar::Gregorian => {
                let a = jdn + 32044;
                let b = (4 * a + 3) / 146097;
                let c = a - (146097 * b) / 4;
                let d = (4 * c + 3) / 1461;
                (b, d, c - (1461 * d) / 4)
            }
            Calendar::Julian => {
                let a = jdn + 32082;
                let d = (4 * a + 3) / 1461;
                (0, d, a - (1461 * d) / 4)
            }
        };
        let m = (5 * e + 2) / 153;
        let day = e - (153 * m + 2) / 5 + 1;
        let month = m + 3 - 12 * (m / 10);
        let year = 100 * b + d - 4800 + m / 10;
        Self::new(year as i32, month as u8, day as u8, calendar)
    }
    pub fn midnight(self) -> JulianDate {
        JulianDate::new(self.julian_day_number() - 1, 0.5).unwrap()
    }
    pub fn in_calendar(self, calendar: Calendar) -> Result<Self, Error> {
        Self::from_julian_day_number(self.julian_day_number(), calendar)
    }
}

/// Two-part date reduces cancellation when shifting seconds or computing differences.
/// A time scale is supplied by the containing API, never inferred from the number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JulianDate {
    day: i64,
    fraction: f64,
}
impl JulianDate {
    pub fn new(day: i64, fraction: f64) -> Result<Self, Error> {
        if !fraction.is_finite() {
            return Err(Error::NonFinite);
        }
        if !(-1_000_000..=10_000_000).contains(&day) || fraction.abs() > 10_000_000. {
            return Err(Error::Range);
        }
        let whole = day
            .checked_add(fraction.floor() as i64)
            .ok_or(Error::Overflow)?;
        if !(-1_000_000..=10_000_000).contains(&whole) {
            return Err(Error::Range);
        }
        Ok(Self {
            day: whole,
            fraction: fraction.rem_euclid(1.),
        })
    }
    pub fn from_f64(jd: f64) -> Result<Self, Error> {
        checked(jd, -1_000_000., 10_000_000.)?;
        Self::new(jd.floor() as i64, jd.rem_euclid(1.))
    }
    pub fn value(self) -> f64 {
        self.day as f64 + self.fraction
    }
    pub fn modified(self) -> f64 {
        (self.day - 2_400_000) as f64 + self.fraction - 0.5
    }
    pub fn days_since_j2000(self) -> f64 {
        (self.day - 2_451_545) as f64 + self.fraction
    }
    pub fn shift_seconds(self, seconds: f64) -> Result<Self, Error> {
        Self::new(self.day, self.fraction + seconds / SECONDS_PER_DAY)
    }
    pub fn seconds_since(self, earlier: Self) -> f64 {
        ((self.day - earlier.day) as f64 + self.fraction - earlier.fraction) * SECONDS_PER_DAY
    }
    /// Uniform 86400-second day, not a UTC leap-second label.
    pub fn from_calendar(date: Date, second_of_day: f64) -> Result<Self, Error> {
        checked(second_of_day, 0., SECONDS_PER_DAY)?;
        if second_of_day == SECONDS_PER_DAY {
            return Err(Error::Range);
        }
        date.midnight().shift_seconds(second_of_day)
    }
    pub fn to_calendar(self, calendar: Calendar) -> Result<(Date, f64), Error> {
        let x = self.fraction + 0.5;
        Ok((
            Date::from_julian_day_number(self.day + x.floor() as i64, calendar)?,
            x.rem_euclid(1.) * SECONDS_PER_DAY,
        ))
    }
}

// MJD at effective midnight, TAI-UTC seconds. Observed IERS table, not predictions.
const LEAPS: [(i64, i32); 28] = [
    (41317, 10),
    (41499, 11),
    (41683, 12),
    (42048, 13),
    (42413, 14),
    (42778, 15),
    (43144, 16),
    (43509, 17),
    (43874, 18),
    (44239, 19),
    (44786, 20),
    (45151, 21),
    (45516, 22),
    (46247, 23),
    (47161, 24),
    (47892, 25),
    (48257, 26),
    (48804, 27),
    (49169, 28),
    (49534, 29),
    (50083, 30),
    (50630, 31),
    (51179, 32),
    (53736, 33),
    (54832, 34),
    (56109, 35),
    (57204, 36),
    (57754, 37),
];
fn leap_offset(date: Date) -> Result<i32, Error> {
    let mjd = date.julian_day_number() - 2_400_001;
    let expiry = Date::new(2027, 6, 28, Calendar::Gregorian)
        .unwrap()
        .julian_day_number();
    if mjd < LEAPS[0].0 || date.julian_day_number() >= expiry {
        return Err(Error::UnsupportedDate);
    }
    Ok(LEAPS.iter().rev().find(|&&(d, _)| d <= mjd).unwrap().1)
}
fn utc_day_length(date: Date) -> i32 {
    let next_mjd = date.julian_day_number() - 2_400_000;
    if LEAPS.iter().skip(1).any(|&(d, _)| d == next_mjd) {
        86_401
    } else {
        86_400
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UtcInstant {
    date: Date,
    second_of_day: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeScales {
    /// UTC quasi-JD uses the actual day length. Never use it as a uniform UT1 JD.
    pub utc_quasi_jd: JulianDate,
    pub ut1: JulianDate,
    pub tai: JulianDate,
    pub tt: JulianDate,
    pub tai_minus_utc_seconds: i32,
    pub dut1_seconds: f64,
}
impl UtcInstant {
    pub fn new(date: Date, hour: u8, minute: u8, second: f64) -> Result<Self, Error> {
        if date.calendar != Calendar::Gregorian || hour > 23 || minute > 59 {
            return Err(Error::Range);
        }
        checked(second, 0., 61.)?;
        if second >= 61. {
            return Err(Error::Range);
        }
        leap_offset(date)?;
        if second >= 60. && !(hour == 23 && minute == 59 && utc_day_length(date) == 86_401) {
            return Err(Error::InvalidLeapSecond);
        }
        Ok(Self {
            date,
            second_of_day: f64::from(hour) * 3600. + f64::from(minute) * 60. + second,
        })
    }
    pub fn date(self) -> Date {
        self.date
    }
    pub fn second_of_day(self) -> f64 {
        self.second_of_day
    }
    /// DUT1 must be supplied from an Earth-orientation source, or explicitly assumed.
    pub fn scales(self, dut1_seconds: f64) -> Result<TimeScales, Error> {
        checked(dut1_seconds, -0.9, 0.9)?;
        let offset = leap_offset(self.date)?;
        let midnight = self.date.midnight();
        let tai = midnight.shift_seconds(self.second_of_day + f64::from(offset))?;
        Ok(TimeScales {
            utc_quasi_jd: JulianDate::new(
                midnight.day,
                midnight.fraction + self.second_of_day / f64::from(utc_day_length(self.date)),
            )?,
            ut1: midnight.shift_seconds(self.second_of_day + dut1_seconds)?,
            tai,
            tt: tai.shift_seconds(32.184)?,
            tai_minus_utc_seconds: offset,
            dut1_seconds,
        })
    }
    pub fn from_tai(tai: JulianDate) -> Result<Self, Error> {
        let (estimate, _) = tai.to_calendar(Calendar::Gregorian)?;
        for jdn in (estimate.julian_day_number() - 1)..=(estimate.julian_day_number() + 1) {
            let date = Date::from_julian_day_number(jdn, Calendar::Gregorian)?;
            let Ok(offset) = leap_offset(date) else {
                continue;
            };
            let start = date.midnight().shift_seconds(f64::from(offset))?;
            let seconds = tai.seconds_since(start);
            if seconds >= 0. && seconds < f64::from(utc_day_length(date)) {
                return Ok(Self {
                    date,
                    second_of_day: seconds,
                });
            }
        }
        Err(Error::UnsupportedDate)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiderealTime {
    pub mean_deg: f64,
    pub apparent_deg: f64,
}
/// USNO approximate GMST/GAST. Mean/true equinox of date; degrees, 1800–2200.
pub fn sidereal_time(ut1: JulianDate, tt: JulianDate) -> Result<SiderealTime, Error> {
    let min = Date::new(1800, 1, 1, Calendar::Gregorian)?.midnight();
    let max = Date::new(2201, 1, 1, Calendar::Gregorian)?.midnight();
    if ut1.seconds_since(min) < 0.
        || ut1.seconds_since(max) >= 0.
        || tt.seconds_since(ut1).abs() > 86_400.
    {
        return Err(Error::UnsupportedDate);
    }
    let (_, seconds) = ut1.to_calendar(Calendar::Gregorian)?;
    let d0 = ut1.days_since_j2000() - seconds / SECONDS_PER_DAY;
    let dtt = tt.days_since_j2000();
    let t = dtt / 36525.;
    let mean_hours = (6.697375
        + 0.065707485828 * d0
        + 1.0027379 * seconds / 3600.
        + 0.0854103 * t
        + 0.0000258 * t * t)
        .rem_euclid(24.);
    let omega = (125.04 - 0.052954 * dtt).to_radians();
    let l = (280.47 + 0.98565 * dtt).to_radians();
    let e = (23.4393 - 0.0000004 * dtt).to_radians();
    let eqeq_hours = (-0.000319 * omega.sin() - 0.000024 * (2. * l).sin()) * e.cos();
    Ok(SiderealTime {
        mean_deg: mean_hours * 15.,
        apparent_deg: ((mean_hours + eqeq_hours) * 15.).rem_euclid(360.),
    })
}

/// Explicit mapping from integral simulation ticks to a chosen uniform time scale.
/// Negative numerator reverses time; zero pauses. Does not mutate nested world state.
#[derive(Debug, Clone, Copy)]
pub struct RationalClock {
    epoch: JulianDate,
    numerator: i64,
    denominator: u32,
}
impl RationalClock {
    pub fn new(epoch: JulianDate, numerator_seconds: i64, denominator: u32) -> Result<Self, Error> {
        if denominator == 0 {
            return Err(Error::Range);
        }
        Ok(Self {
            epoch,
            numerator: numerator_seconds,
            denominator,
        })
    }
    pub fn at_tick(self, tick: i64) -> Result<JulianDate, Error> {
        let n = i128::from(tick) * i128::from(self.numerator);
        let d = i128::from(self.denominator);
        self.epoch.shift_seconds(
            n.div_euclid(d) as f64 + n.rem_euclid(d) as f64 / f64::from(self.denominator),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date(y: i32, m: u8, d: u8, c: Calendar) -> Date {
        Date::new(y, m, d, c).unwrap()
    }
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-7, "{a} != {b}");
    }
    #[test]
    fn calendar_boundaries_and_known_dates() {
        let g = Calendar::Gregorian;
        let j = Calendar::Julian;
        assert_eq!(
            date(1582, 10, 4, j).in_calendar(g),
            Ok(date(1582, 10, 14, g))
        );
        assert_eq!(
            date(1582, 10, 15, g).in_calendar(j),
            Ok(date(1582, 10, 5, j))
        );
        assert!(Date::new(1900, 2, 29, g).is_err());
        assert!(Date::new(1900, 2, 29, j).is_ok());
        assert!(Date::new(2000, 2, 29, g).is_ok());
        assert!(Date::new(0, 2, 29, g).is_ok());
        for c in [g, j] {
            for y in [-4000, -100, 0, 1, 1500, 1582, 1900, 2000, 9999] {
                for m in 1..=12 {
                    let d = date(y, m, 1, c);
                    assert_eq!(
                        Date::from_julian_day_number(d.julian_day_number(), c),
                        Ok(d)
                    );
                }
            }
        }
        assert_eq!(
            JulianDate::from_calendar(date(2000, 1, 1, g), 43200.)
                .unwrap()
                .value(),
            J2000
        );
        assert_eq!(
            JulianDate::from_calendar(date(1858, 11, 17, g), 0.)
                .unwrap()
                .modified(),
            0.
        );
        assert_eq!(
            JulianDate::from_calendar(date(1877, 8, 11, g), 27000.)
                .unwrap()
                .value(),
            2406842.8125
        );
        assert_eq!(
            JulianDate::from_calendar(date(1978, 7, 21, g), 54000.)
                .unwrap()
                .value(),
            2443711.125
        );
    }
    #[test]
    fn seconds_shift_and_reverse_calendar() {
        let start = date(2020, 2, 28, Calendar::Gregorian).midnight();
        let next = start.shift_seconds(86400.).unwrap();
        assert_eq!(
            next.to_calendar(Calendar::Gregorian).unwrap().0,
            date(2020, 2, 29, Calendar::Gregorian)
        );
        near(next.seconds_since(start), 86400.);
        near(
            start.shift_seconds(0.001).unwrap().seconds_since(start),
            0.001,
        );
        assert_eq!(start.shift_seconds(f64::NAN), Err(Error::NonFinite));
        let (prior, s) = start
            .shift_seconds(-0.25)
            .unwrap()
            .to_calendar(Calendar::Gregorian)
            .unwrap();
        assert_eq!(prior, date(2020, 2, 27, Calendar::Gregorian));
        near(s, 86399.75);
    }
    #[test]
    fn leap_second_is_unique_and_tai_continuous() {
        let g = Calendar::Gregorian;
        let a = UtcInstant::new(date(2016, 12, 31, g), 23, 59, 59.).unwrap();
        let b = UtcInstant::new(date(2016, 12, 31, g), 23, 59, 60.).unwrap();
        let c = UtcInstant::new(date(2017, 1, 1, g), 0, 0, 0.).unwrap();
        let sa = a.scales(-0.4).unwrap();
        let sb = b.scales(-0.4).unwrap();
        let sc = c.scales(0.6).unwrap();
        near(sb.tai.seconds_since(sa.tai), 1.);
        near(sc.tai.seconds_since(sb.tai), 1.);
        near(sc.ut1.seconds_since(sb.ut1), 1.);
        near(sc.tt.seconds_since(sc.tai), 32.184);
        assert!(sb.utc_quasi_jd.value() < sc.utc_quasi_jd.value());
        assert_eq!(sb.tai_minus_utc_seconds, 36);
        assert_eq!(sc.tai_minus_utc_seconds, 37);
        for v in [a, b, c] {
            let w = UtcInstant::from_tai(v.scales(0.).unwrap().tai).unwrap();
            assert_eq!(w.date, v.date);
            near(w.second_of_day, v.second_of_day);
        }
        assert_eq!(
            UtcInstant::new(date(2016, 12, 30, g), 23, 59, 60.),
            Err(Error::InvalidLeapSecond)
        );
        assert_eq!(
            UtcInstant::new(date(2016, 12, 31, g), 12, 59, 60.),
            Err(Error::InvalidLeapSecond)
        );
        assert_eq!(
            UtcInstant::new(date(1874, 12, 9, g), 0, 0, 0.),
            Err(Error::UnsupportedDate)
        );
        assert_eq!(
            UtcInstant::new(date(2027, 6, 28, g), 0, 0, 0.),
            Err(Error::UnsupportedDate)
        );
        assert_eq!(c.scales(1.), Err(Error::Range));
    }
    #[test]
    fn rational_clocks_are_tick_addressable_and_bounded() {
        let epoch = JulianDate::from_f64(J2000).unwrap();
        let clock = RationalClock::new(epoch, 1, 3).unwrap();
        near(clock.at_tick(3).unwrap().seconds_since(epoch), 1.);
        near(clock.at_tick(-3).unwrap().seconds_since(epoch), -1.);
        let reverse = RationalClock::new(epoch, -2, 3).unwrap();
        near(reverse.at_tick(9).unwrap().seconds_since(epoch), -6.);
        assert_eq!(
            RationalClock::new(epoch, 0, 1).unwrap().at_tick(i64::MAX),
            Ok(epoch)
        );
        assert!(RationalClock::new(epoch, 1, 0).is_err());
        assert!(RationalClock::new(epoch, i64::MAX, 1)
            .unwrap()
            .at_tick(i64::MAX)
            .is_err());
    }
}
