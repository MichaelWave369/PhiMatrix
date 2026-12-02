# Actual Villa map evidence and bounded radial comparison

The official LOC terrestrial JP2 and 25-percent JPEG have been acquired and
hashed; source-image acquisition is no longer blocked. See
[acquisition receipt](evidence/map-acquisition.json). The former unavailable-image
statements describe earlier attempts, not the current state.

The newly readable explanatory text calls the northern pole expanded, describes
ordinary-style geographic construction to approximately latitude 59 degrees, and
expansion between 59 and 75 degrees. This is the author's description, not a
modern mathematical definition. Short Italian excerpts, original pixel regions,
an inspected reduced crop and its digest are preserved in
[primary evidence](evidence/map-calibration-real-source.json). No closed-form
radial law, historical prime meridian or clock gear train is inferred from it.

## Measured experiment

[Controls](evidence/map-calibration-real-controls.json) record fifteen visually
read latitude rings on the legible lower meridian sector of the **unmodified**
3898-by-4533-pixel official JPEG. Five training and five distinct holdout rings
were selected before fitting; five other readings are preserved unused. Center
and point coordinates have conservative manual-reading bounds of five pixels
per coordinate. Those bounds are sensitivity assumptions, not calibrated
measurement standard deviations.

The existing 2D calibration tool requires known longitude controls in multiple
directions. These have not been established. A separate
`tools/calibrate_villa_radius.py` therefore compares only radial distance from
the fixed measured south-polar center, fitting one uniform scale on training
points. It verifies the input-image SHA-256. No longitude values were invented.

| Candidate radial law | Training RMSE, pixels | Holdout RMSE, pixels |
| --- | ---: | ---: |
| Stereographic | 88.22 | 230.27 |
| Equidistant | 100.87 | 142.84 |
| Equal-area | 152.00 | 211.36 |
| Orthographic | Unsupported northern hemisphere | Not evaluated |

All supported simple global radial laws leave substantial disagreement on this
sampled axis. Under the declared coordinate bounds the best possible training
RMSE remains at least 74 pixels. Complete residuals and the conditional bound
are in [results](evidence/map-calibration-real-results.json). Training ranking is
retained even though holdout ranking differs; no favorable subset was removed.

This is **MEASURED_UNVERIFIED**, a partial map calibration experiment. It does
not establish a different unique projection, correct paper-fold distortions,
validate 2D registration, or falsify a physical cosmological model. Full
transcription, measurements in other sectors, historical meridian identification
and piecewise radial construction remain open.

Reproduce after the hash-pinned map acquisition:

```sh
python tools/calibrate_villa_radius.py --controls docs/renaissance/evidence/map-calibration-real-controls.json --image data/local/maps/villa-terrestrial-1858-pct25.jpg
```

The raw command regenerates model residuals. The preserved result also carries
the stated manual-reading sensitivity calculation and its assumptions. Map
content is credited to Library of Congress, Geography and Map Division; public
domain historical artwork, with item-specific rights in the acquisition receipt.
