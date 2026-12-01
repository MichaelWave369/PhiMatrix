# Interactive instrument — R0.10 candidate

```sh
cargo run --locked --release --bin villa_web
```

Open **http://127.0.0.1:8369**. An optional port is the sole command-line argument;
port 0 chooses an available port. The server listens on loopback, embeds its local
assets and requires no third-party Rust or browser runtime dependencies. After
building, the executable works without an internet connection. External citations
still require network access when opened. No hosting or public deployment is implied.

## Functional controls

- Three spherical projections: south polar, north polar, observer centered.
- Actual Natural Earth coastlines, graticule, solar illumination/twilight cells,
  geometric terminator, observer and solar subpoint.
- Local mean/apparent solar clocks, local apparent sidereal clock, solar
  altitude/azimuth, date-based event arrays and daylight duration.
- Explicit UT1 date/time, time-of-day slider, forward/pause/reverse, speed selection
  and reset. The epoch plus signed integral ticks maps through Rust `RationalClock`;
  each tick is rate/5 seconds. The browser does not implement an astronomical model.
- Custom/preset observer, editable TT−UT1 assumption, supplied apparent RA/declination
  of date and observer-relative sky position. This is not a sourced star catalog.
- Independent solar/sidereal ring alignment and disk rotation. Alignment offsets
  calibrate the display and do not change the astronomical measurements.
- Pointer/touch view controls and keyboard arrows on the focused modern instrument.
- Two authentic archival images with pan, zoom, rotation, Italian title excerpts,
  English translations and stable source links. Historical projection/clock gearing
  is not calibrated; modern readouts are independently labeled.
- Versioned JSON session export/import and a single last-session browser checkpoint.
  Import validates all fields before replacing state; oversized, unknown-version,
  malformed and out-of-range data is rejected. Restoring a tick replays that
  reference instant. It does not rewind an existing PhiMatrix lifecycle world.
- Evidence dialog linking object, map, algorithm and validation provenance.

## Contracts and bounds

`GET /api/instrument` takes epoch (uniform UT1 JD), tick (signed integer), rate
(signed integer seconds), lat/lon, dt (TT−UT1), projection (0/1/2), ra/dec in degrees.
Query size ≤1024 bytes, request header ≤8192 bytes, tick magnitude ≤1e9 and rate
magnitude ≤86400. Duplicate/unknown fields, invalid encodings and nonfinite numbers
reject. The service exposes only a fixed asset allowlist and performs no state writes.

The Now control uses the device UTC clock as an approximation to UT1 with DUT1
assumed zero; its tooltip and accuracy panel disclose this. Manually entered
dates/times are explicitly UT1.

The JSON extends `phimatrix.villa.snapshot/1` with `clock`, `target`, `view`,
`planetary` and `seasonal_events`.
The separate session file is `phimatrix.villa.session/1`; all fields are required,
unknown fields reject, and import size is limited to 16KiB. Original simulation
checkpoint formats remain unchanged. Time/coordinate assumptions are in
[validation.md](validation.md).

The UI limits dates to 1800-01-01 through 2200-12-30, leaving a day for event-root
sampling within the solar model. R0.11 adds seasonal crossings and an expandable
planetary system: separate linear-scale inner/outer plots and eight-body readouts,
driven by the same native rational clock. Planetary fitting has the narrower
1800-01-01 through 2050-01-01 TDB interval and clears its measurements outside it.
See [orbital reference conventions](orbits.md). Civil time zones, a catalog star
overlay, historical gearing and an electromagnetic model remain unavailable.

## Reproduce verification

```sh
cargo test --locked
cargo build --locked --bin villa_web
python tools/check_villa_http.py
```

The native HTTP check uses Python's standard library and runs on Windows and Linux
CI. For a separate browser check, install Playwright in the developer environment
and run `node tools/check_villa_browser.cjs`. `VILLA_CHROMIUM` can select an existing
Chromium executable; `VILLA_RECEIPTS` selects the output folder. This optional
verification dependency is not part of the application.

The check exercises real native responses, three projections, seasonal polar cases,
clock navigation, both ring controls, light overlay, supplied sky coordinates,
custom observers, actual download/import, reload restoration, invalid-import
preservation, original image decoding/pan, citations, keyboard controls and narrow
mobile layouts. Non-loopback network requests are blocked in the desktop test.
Screenshots are inspection evidence, not independent proof of scientific accuracy.
