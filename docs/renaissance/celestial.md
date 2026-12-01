# R0.14 candidate — local celestial instrument

The existing loopback web server accepts an optional explicit local normalized TSV path after the port. No automatic downloads or arbitrary HTTP file access. Startup rejects malformed catalog files. With no catalog, the sky panel explicitly reports unavailable. A user-provided file is labeled unverified, not claimed as authentic HYG data. Keep and independently check the importer receipt. Existing snapshot fields and replay schema remain unchanged; the HTTP response gains an additive celestial field.

```
python tools/import_villa_hyg.py --download --output data/local/hyg-v41-bright.tsv
cargo run --locked --release --bin villa_web -- 8369 data/local/hyg-v41-bright.tsv
```

Use http://127.0.0.1:8369; expand Celestial instrument. Shared time/observer drives mean-of-date positions from Rust, with supplied Delta T and mean sidereal angle. Geometric zenith-centered azimuthal equidistant horizon disk, north up and east right. Only above-horizon records; brightest 1000 maximum, sorted magnitude then ID. Filter by catalog constellation label (not a boundary or historical constellation shape). Readout includes altitude and hour angle; no apparent astrometry/refraction or naked-eye visibility assertion. Geographic poles explicitly unavailable under existing azimuth convention. Names rendered as text, never HTML. No new dependencies. Actual dataset acquisition, independent real-star reference grid, historical overlays and rendered browser validation remain outstanding. Synthetic tests do not constitute astronomical validation.
