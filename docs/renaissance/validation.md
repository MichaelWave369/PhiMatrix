# Villa numerical validation — R0.9

Classification: **MODERN_VALIDATED**, limited to the documented reference mathematics
and the fixtures below. This is not evidence of a mechanical or fluidal reconstruction.

## Coordinate and unit contract

All public angular arguments have `_deg` names or are documented in degrees.
Latitude is north-positive [-90,90], longitude east-positive [-180,180], right
ascension [0,360], hour angle west-positive [-180,180). Azimuth is clockwise
from north; `None` is returned at zenith, nadir and geographic poles.
Observer-centered, north- and south-polar azimuthal equidistant projections have
unit disk radius equal to angular distance/pi. Inverses reject the antipodal
boundary: it cannot encode a unique point. The R0.8 `south_polar` boundary-circle
behavior is preserved for compatibility. Neither API claims Villa used this metric.

`Date` supports proleptic Gregorian and Julian calendars, astronomical year numbering
(-4000..9999). Calendar selection is explicit, with no invented jurisdiction-wide
1582 switch. `JulianDate` stores whole and fractional days separately. Modified JD
subtracts 2400000.5. Calendar input seconds are uniform day seconds, not leap labels.

`UtcInstant` accepts the real positive leap label 23:59:60 only on a known leap day.
The preserved IERS table supports 1972-01-01 through 2027-06-27. Before 1972 UTC had
nonintegral adjustments; after the table expiry offsets are unknown. Both reject.
TAI and TT are uniform dates; TT=TAI+32.184s. DUT1 is a required argument in
[-0.9,0.9]s, never a silently fetched/assumed observation. UTC quasi-JD scales by the
actual UTC day length; it must not be passed to a uniform UT1 calculation. Reverse
TAI conversion preserves leap labels. No negative leap has occurred in this table.

## Models and limits

- Solar coordinates use the [USNO published approximation](https://aa.usno.navy.mil/faq/sun_approx).
  The supported range is 1800–2200. USNO describes coordinate accuracy around one
  arcminute; the fixtures here sample the implementation, not that entire range.
  Input is UT1 as in that reference. No high-precision ephemeris mode is claimed.
- Sidereal time uses the [USNO GMST/GAST approximation](https://aa.usno.navy.mil/faq/GAST)
  with separate UT1 and TT. GAST uses its truncated equation of the equinoxes;
  this is not an implementation of full IAU 2000A/2006 precession-nutation.
- Solar altitude/azimuth are geocentric, spherical, airless. Mean and apparent solar
  hours are distinct. Sunrise convention uses solar-center altitude -0.833 degrees,
  an aggregate conventional threshold, not an atmospheric refraction simulation.
- Daily event arrays cover a UT1 midnight-to-midnight interval, so one or zero of
  either event is possible. Day length integrates that interval. Event roots refine
  changing declination and bracket local extrema near polar tangencies. The 0.05s
  solver resolution is not an accuracy guarantee for observed sunrise. Terrain,
  observer elevation and atmospheric variability are absent.
- Illumination boundaries are spherical small circles at 0/-6/-12/-18 degrees.
- Rational clocks map integral ticks to a uniform date without cumulative stepping;
  zero and negative rates pause/reverse. This does not reverse a lifecycle world or
  alter any existing checkpoint format.

## Independent fixtures

Expected numbers in `tests/fixtures/villa-reference.csv` are transcribed from the
following external references, not produced by PhiMatrix. Tests are offline.

| Fixture | Original evidence | Frame and units | Tolerance |
| --- | --- | --- | --- |
| J2000 sidereal | [USNO API](https://aa.usno.navy.mil/api/siderealtime?date=2000-01-01&time=12:00:00&coords=0,0&reps=1&intv_mag=1&intv_unit=hours), saved JSON | UT1 2000-01-01 12:00; Greenwich hours | 0.1 seconds of sidereal time |
| 2020 sidereal | [USNO API](https://aa.usno.navy.mil/api/siderealtime?date=2020-03-04&time=21:00:00&coords=41.89,12.48&reps=1&intv_mag=1&intv_unit=hours), saved JSON | UT1; Greenwich hours; observer metadata retained | 0.1 seconds of sidereal time |
| Sun RA/declination | [Reda & Andreas, NREL/TP-560-34302, revised 2008](https://www.nrel.gov/docs/fy08osti/34302.pdf), Table A5.1, pp. A-15–A-16 | 2003-10-17 19:30:30 UT, apparent geocentric equatorial degrees | 0.025 degrees per component |
| Sun range / equation of time | Same NREL example | AU / minutes | 0.00005 AU / 0.1 minute |
| Sun azimuth | Same NREL example: 39.742476N, 105.1786W | NREL topocentric azimuth versus our geocentric approximation, degrees | 0.05 degrees, includes parallax/model difference |
| Sun on historical/modern transit dates | Preserved JPL Horizons DE441 output, `horizons-sun-1874-12-09.txt` / `horizons-sun-2012-06-06.txt`; Sun 10, geocenter `500@399`, quantity 2 | Airless apparent RA/declination, equator/equinox of date; 2 midnight samples each | 0.025 degrees per component; UTC/UT1 difference after 1962 negligible at this tolerance |
| Calendar dates | [USNO date conversion examples](https://aa.usno.navy.mil/faq/JD_formula) | 1877-08-11 07:30 = JD2406842.8125; 1978-07-21 15:00 = JD2443711.125 | Exact dyadic values |
| Leap offsets | [IERS Bulletin C72 table](https://hpiers.obspm.fr/iers/bul/bulc/Leap_Second.dat), saved text | Seconds; effective MJD, explicit expiry | Exact integer offsets; 1e-7s internal continuity tolerance |

The sidereal fixture uses TT=UT1 explicitly to exercise the published low-precision
path; the accuracy allowance includes this small time-scale approximation. The
snapshot CLI requires TT-UT1 explicitly. The NREL report's SPA algorithm is not
copied or claimed implemented. Its published outputs are comparison data.
The four JPL solar samples do not establish Venus transit geometry: Venus is not
calculated in this increment. JPL requests for 1882/2004 returned 503 and are not fixtures.

Additional tests cover coordinate inverses/cardinals, numeric singularities,
polar day/night, event residuals, leap-second continuity, bounded resource counts,
invalid/nonfinite inputs and deterministic repeated snapshots. Floating results
use tolerances; only the original integer simulator claims exact cross-platform replay.

## Reproduce

```sh
cargo test --locked
cargo run --locked --release --bin villa -- snapshot 2452930.312847222 39.742476 -105.1786 67
```

Every original world-engine CI command remains in place. No serialization or
simulation rules were changed. Historical clock gearing, stellar catalogs,
planetary ephemerides and electromagnetic dynamics are still unimplemented here.
