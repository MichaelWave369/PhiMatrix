# Fixed-frame celestial reference and geometric stellar events

This bounded increment advances REN-05. Classifications: `MODERN_REFERENCE`
for the calculations, `REFERENCE_VALIDATED` for the specified comparisons to
ERFA, and `MANUFACTURED_TEST` for analytical event geometry. No new observed
star measurements or historical conventions are inferred here.

## Frame contracts

- `equatorial_j2000_to_ecliptic` and its inverse rotate between **mean
  equator/equinox J2000** and **mean ecliptic/equinox J2000**, using IAU 1980
  J2000 obliquity 84381.448 arcseconds. These are fixed axes, not IAU 2006
  ecliptic-of-date transformations and not apparent sky coordinates.
- `icrs_to_galactic` and its inverse use the canonical Hipparcos/ESA SP-1200
  realization of the IAU 1958 galactic system. The basis is computed from the
  three exact defining angles: ICRS pole RA 192.85948 degrees, pole declination
  27.12825 degrees, ascending-node longitude 32.93192 degrees.
- `IcrsDirection` is a separate type. There is no automatic conversion from
  the existing `stellar::Equatorial` mean-axis type. Loading a mean-J2000
  catalog does not silently authorize precision ICRS claims. Frame bias is
  omitted; callers must explicitly establish the input frame or declare their
  low-precision approximation outside this interface.
- Longitudes/right ascensions are degrees in [0,360], normalized to [0,360).
  Latitudes/declinations are degrees in [-90,90]. Input/output spherical poles
  have undefined longitude and return `Singular`; invalid and nonfinite
  values are rejected. There is no implicit epoch propagation in a rotation.

## Event model

`stellar_events` propagates an existing `StellarMotion` to **start TT** using
its established IAU 1976 precession and tangential-motion approximation. It
then **freezes that mean-of-date RA/Dec** for the short event calculation. The
caller supplies start UT1, TT−UT1 (Delta T), observer location and geometric
horizon altitude. No civil time zone or atmospheric horizon is inferred.

The geometric equation is

`sin(alt) = sin(lat) sin(dec) + cos(lat) cos(dec) cos(H)`.

Analytical hour angles identify rise/set and grazing cases without a coarse
time grid that could miss very short intervals above the horizon. A bounded,
unwrapped GMST bisection finds the next occurrence of each hour angle within
one sidereal cycle, including an event at the supplied start. Upper/lower
meridian events are returned separately. Circumpolar, never-rises, grazing
and indeterminate states are explicit; a tangency is not labeled a crossing.
Geographic poles return `Singular`, since the requested meridian is undefined.
The horizon-state comparison uses an absolute tolerance of 1e-12 in sine
altitude; near a tangency this is a numerical classification tolerance.
An indeterminate case is not reported as an observed crossing.

The 90,000-second solver bracket must fit both underlying date domains.
Delta T is finite within +/-86,400 seconds. The 1 ms final timing bracket and
1e-5-degree GMST residual ceiling are **numerical budgets**, not physical
accuracy claims. Frozen direction, approximate USNO sidereal time, omitted
nutation/refraction/parallax, catalog errors and Delta T errors can dominate
those numerical figures. This is a practical mean-sky reference, not a
precision event ephemeris or historical observation reconstruction.

## Independent evidence and reproduction

The [fixture manifest](../../tests/fixtures/villa-celestial/manifest.json)
pins ERFA v2.0.1 at commit
`9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3`. The 24-coordinate grid invokes
ERFA's compiled C routines, independently of the Rust implementation. It
covers four longitudes and three latitudes in each transformation. Absolute
comparison tolerance is 2e-11 degrees. ERFA's published `t_icrs2g` example is
also tested at 1e-14 radians, independently of the generated grid. These
comparisons establish agreement with that numerical reference over the
fixture sample; they are not observational validation.

Sources:

- [ERFA pinned ICRS/galactic definition](https://github.com/liberfa/erfa/blob/9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3/src/icrs2g.c)
- [ERFA pinned IAU 1980 obliquity](https://github.com/liberfa/erfa/blob/9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3/src/obl80.c)
- [ERFA published numerical test](https://github.com/liberfa/erfa/blob/9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3/src/t_erfa_c.c)
- [USNO approximate sidereal-time method](https://aa.usno.navy.mil/faq/GAST)

No ERFA implementation is linked into the product. Its license is retained
with the numerical fixture. To regenerate, acquire the pinned ERFA tree, then
compile `tools/generate_villa_celestial_reference.c` against its sources:

```
cc -O2 -I /path/to/erfa/src tools/generate_villa_celestial_reference.c /path/to/erfa/src/icrs2g.c /path/to/erfa/src/s2c.c /path/to/erfa/src/c2s.c /path/to/erfa/src/rxp.c /path/to/erfa/src/anp.c /path/to/erfa/src/anpm.c /path/to/erfa/src/ir.c /path/to/erfa/src/rx.c /path/to/erfa/src/obl80.c /path/to/erfa/src/cp.c -lm -o generate-reference
./generate-reference > coordinates.csv
cargo test --locked --test villa_celestial
python tools/check_villa_celestial_reference.py
```

CLI examples:

```
cargo run --locked --bin villa_celestial -- ecliptic 90 23.439291111111
cargo run --locked --bin villa_celestial -- galactic 0 0
cargo run --locked --bin villa_celestial -- events 30 0 2451545 0 0 2451545 43.77 11.25 64 0
```

The first two commands require frames as described above. The third is an
illustrative manufactured direction, not an observed star. All outputs name
schema, method and classification. Existing Villa instrument behavior remains.

## Retained implementation failures

- Initial C oracle linkage omitted ERFA's `cp.c` dependency; the linker rejected
  the executable. Adding that source produced the reference. No data from the
  failed invocation was used.
- The initial event test found an upper transit at start reported one sidereal
  day later: spherical roundoff left the phase just below zero and modulo
  mapped it near 360 degrees. Canonicalizing endpoint roundoff within 1e-12
  degrees fixed the root. The original assertion remains and now passes.

Still outstanding: full nutation and modern precision frame handling,
constellation boundaries, independent observed event timing, evolving-direction
event corrections, historical sky observations/Delta T evidence and Villa
source calibration. No full Renaissance phase completion is claimed.
