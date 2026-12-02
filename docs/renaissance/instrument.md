# Interactive instrument — R0.10 candidate

```sh
cargo run --locked --release --bin villa_web
```

Open **http://127.0.0.1:8369**. An optional port and optional local catalog path are supported:
`cargo run --locked --release --bin villa_web -- 8369 data/catalogs/hyg-v41-bright.tsv`.
Port 0 chooses an available port. The bundled derived HYG subset has a separate
CC BY-SA 4.0 license and provenance receipt; the runtime treats supplied catalog
files as unverified input rather than asserting their authenticity. The server listens on loopback, embeds its local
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
See [orbital reference conventions](orbits.md). Civil time zones, historical gearing and Villa’s electromagnetic model remain
unavailable. A local catalog can drive the separate mean-of-date horizon chart.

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


## R0.20 modern mechanical and Fluidale views

The expandable **Mechanical reference** renders Rust `dial_reference` output as
mean and apparent 24-hour hands. Common date, observer, playback and session replay
controls drive both hands. It is classified `MODERN_REFERENCE`: noon points down,
midnight up; the fixed-declination rise/set estimates use −0.833° and apparent solar
hours. These estimates are distinct from the time-dependent UT1 event solver above.
No historical gear train, dimensions or Villa mechanism has been reconstructed.
The existing snapshot schema receives an additive `mechanical` object.

The **Fluidale modern reference** calls the existing bounded `Wave` solver through
`GET /api/fluidale?cells=64&cfl=0.5&steps=32`. It is classified
`MANUFACTURED_TEST`, not observation or a historical force law. The periodic unit
interval starts at `u=b=0.1 sin(2πx)`; its independent analytical reference is
`u=b=0.1 sin(2π(x+t))` at dimensionless propagation speed 1. The numerical method is
first-order conservative upwind. The plot exposes numerical diffusion, L₂ error,
mean perturbation and energy rather than claiming exact conservation at CFL < 1.

Controls select 32/64/128/256 cells, CFL 0.25/0.5/1, and 0–1,024 steps. Playback
advances the requested step count, pause freezes it, and reset returns to step zero.
Every request restarts from the prescribed initial state, so it is deterministic on
the same runtime. Work per request is bounded at 262,144 cell-steps. No file or
remote service is used. Invalid/duplicate/unknown query fields reject before work.
The `phimatrix.fluidale.experiment/1` export contains configuration and computed
samples with classification and method. Import accepts only the supported schema
and bounded configuration; all samples are recomputed through Rust. A separate
last-configuration browser checkpoint supports local recovery without changing
`phimatrix.villa.session/1` or legacy world checkpoints.

The extended native HTTP check verifies one-period exact transport at CFL 1,
energy diffusion at CFL 0.5, first-order convergence over three resolutions,
conserved mean perturbations, deterministic bytes and workload rejection. The
extended browser check uses the acquired real HYG subset when present (override
with `VILLA_CATALOG`), and tests the dial, wave controls, export/import, invalid
import preservation, actual stellar rendering/filtering, expanded 390px/320px
panels and all preceding acceptance groups. These are implementer-executed checks;
no independent historical or scientific certification is asserted.

Local results and initial browser-launch blockers are preserved in
[evidence/instrument-r0-20.json](evidence/instrument-r0-20.json),
[evidence/instrument-http-r0-20.json](evidence/instrument-http-r0-20.json) and
[evidence/instrument-browser-r0-20.json](evidence/instrument-browser-r0-20.json).
