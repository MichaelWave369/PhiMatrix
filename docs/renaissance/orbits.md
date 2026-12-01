# Mechanica reference — R0.11 candidate

Classification: **MODERN_VALIDATED**, scoped to a documented low-precision model
and sampled independent checks. This is not a reconstruction of Villa's dynamics.

## Executable model

```sh
cargo run --locked --release --bin villa_orbit -- snapshot 2451545
cargo run --locked --release --bin villa_orbit -- venus 2456084.5
```

Input is a **TDB Julian date**. Output is versioned JSON. The snapshot contains eight
fitted planetary/barycenter positions, current orbital elements, a fixed-epoch
ellipse, distance, approximate ecliptic longitude rate relative to EMB and JPL's
published nominal errors. Negative sky rate indicates model retrograde.

The implementation transcribes [JPL's Table 1 elements and rates](https://ssd.jpl.nasa.gov/planets/approx_pos.html).
These are fitted coefficients, not mean/osculating elements with unrestricted
validity. The supported interval is **1800-01-01 through 2050-01-01 TDB**. No
extrapolation beyond it is accepted. Table 2's wider-interval model is not implemented.

- Axes: heliocentric mean ecliptic/equinox J2000; distances in AU.
- Body 3: **Earth/Moon barycenter**, not geocentric Earth. Other target IDs are
  planetary-system barycenters 1/2/4/5/6/7/8, as in the comparison ephemerides.
- TDB is explicit in the CLI. The browser uses its supplied TT as a TDB
  approximation; millisecond periodic terms are omitted and identified in JSON/UI.
- Kepler's equation is solved with safeguarded Newton iteration and a bounded
  bracket; residual is reported. Invalid/nonfinite inputs and unsupported dates
  reject. Geometry sampling is limited to 12–720 segments per ellipse.
- Ellipse points freeze the fitted elements at one epoch. They are not a dense
  high-precision ephemeris or an N-body integration. They are shown on separate
  linear-radius inner/outer plots, with the scale stated for each.
- Solar separation and longitude rates use simultaneous geometric vectors relative
  to EMB. There is no light time, aberration, geocenter correction or precession of
  these J2000 vectors to apparent coordinates of date.
- Period in JSON derives from the fitted mean-longitude rate. It is labeled as
  such rather than treated as an independently measured sidereal period.
- Fixed J2000 equatorial rotation is available; no automatic epoch mixing occurs.

The native instrument adds two functioning orbital plots, all-eight-body numerical
readouts and four approximate seasonal events. Beyond the planetary fit interval,
it clears orbital measurements and states the supported interval; the independent
solar instrument continues within its own range. Existing session schema and
checkpoint formats are unchanged.

## Independent reference checks

`tests/fixtures/villa-orbits.csv` contains **24 independent Horizons vectors**:
eight bodies at JD2405866.5, JD2451545.0 and JD2456084.5 TDB. Full returned records,
query URLs, axes, corrections, units, sizes and SHA-256 digests are preserved.
The rows come from JPL's integrated ephemeris, not this Kepler implementation.

The per-body vector envelopes were fixed before running these checks. They are
implementation-check tolerances, not global error bounds. JPL calls its own
tabulated errors *nominal*. [Observed sample errors](evidence/orbit-validation.json)
are retained separately: for example, the largest Neptune sample discrepancy is
about 0.00735 AU, which must not be hidden by citing only a nominal-error table.
No full-interval accuracy certification is claimed.

Four low-precision solar longitude roots (0/90/180/270 degrees) are compared to
the [USNO 2000 seasonal almanac](https://aa.usno.navy.mil/api/seasons?year=2000&tz=0&dst=false),
whose original JSON is saved. The fixed comparison budget is 35 minutes, consistent
with the low-precision solar longitude model; it is not a new ephemeris accuracy claim.

## Venus alignment experiments

`venus_alignment_near` minimizes geometric Sun–Venus separation from EMB in a
bounded ±1-day window. It does not assume a transit exists. A non-transit-date
control is included. A minimum at a window boundary is a window minimum, not a
claim of a stationary conjunction or a transit.

Independent comparison: [Transit Predictions by Fred Espenak, NASA/GSFC](https://eclipse.gsfc.nasa.gov/transit/catalog/VenusCatalog.html).

| Date | NASA greatest UT | Model time difference | Interpretation |
| --- | --- | --- | --- |
| 1874-12-09 | 04:07 | about −618 seconds | Coarse alignment; Delta T assumed 0s |
| 1882-12-06 | 17:06 | about −264 seconds | Coarse alignment; Delta T assumed 0s |
| 2004-06-08 | 08:20 | about +68 seconds | Coarse alignment; Delta T assumed 64s |
| 2012-06-06 | 01:29 | about +92 seconds | Coarse alignment; Delta T assumed 67s |

The fixed budgets are one hour in time and 0.05 degrees in minimum separation.
These comparisons show the implemented approximation recovers the vicinity of
the four events. They do **not** validate contact timing, observer visibility,
eclipse geometry or a historical Villa prediction. Original-source recovery of
Villa's 1874 booklet remains outstanding. The Delta T values above are explicit
coarse assumptions, not measurements or a recovered historical time standard.

## Reproduce and remaining work

```sh
cargo test --locked --test villa_orbits
cargo test --locked
python tools/check_villa_sources.py
```

High-precision ephemerides, actual Earth-center observing geometry, light-time
corrections, contact/eclipsing events, gravitational/N-body experiments and full
stellar catalogs are still separate requirements. External repository APIs were
[inspected at pinned revisions](integration-audit.json); none is claimed integrated.
