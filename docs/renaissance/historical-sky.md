# R0.15 candidate — Villa-era sky comparison

This increment reconstructs approximate modern stellar reference conditions for explicitly selected historical dates, not a documented observation by Villa. Input local mean solar time is a modeled convention (UT1 + east longitude * 240 seconds), not historical civil time, apparent solar time or UTC. Choose Gregorian or Julian calendar explicitly; same calendar and observer for both dates. Supply Delta T = TT - UT1 for each epoch and a sensitivity span; no historical Delta T values inferred. The two endpoint evaluations are a sensitivity experiment at fixed UT1, not a probability interval or global error bound. Date domain inherits the existing sidereal/precession limits. No historical catalog or clock calibration is implied.

The CLI compares altitude and meridian hour angle at two dates. It also transforms each propagated stellar direction back to common J2000 mean axes before measuring angular displacement; this isolates modeled tangential proper motion from a change of equinox. Altitudes include stars below horizon. No refraction, parallax, nutation, atmospheric extinction or historical terrain. User-supplied catalog remains unverified. No actual observations acquired in this increment.

Example (7 and 64 seconds are illustrative user assumptions, not validated Delta T estimates; 10-second span is a sensitivity experiment):
```
cargo run --locked --bin villa_history -- data/local/hyg-v41-bright.tsv gregorian 43.77 11.25 1858 1 1 43200 7 2000 1 1 43200 64 10
```

Tests: analytic longitude rollover, equivalent Julian/Gregorian dates, time-scale separation, unsupported inputs, zero and nonzero motion in common axes, angle wrap, and sensitivity endpoints. Synthetic fixtures only. Next acceptance: obtain actual pinned catalog, independent historical astrometric and Delta T references, full browser checks, primary-source map scale calibration and documented Villa-era time conventions. Do not claim historically reconstructed status until primary evidence supports it.
