# R0.17 — Mechanical reference

V04, Italian heritage object 0100216111 (inventory 5422), documents meridian time and sunrise/sunset functionality. See [Rediscovery](rediscovery.md). This increment models those functions with modern mathematics, not the actual mechanism. No teeth counts, escapement, winding torque, dial scale, gearing ratios, dimensions or original instructions have been recovered.

## Functional dial
Mean and apparent solar 24-hour clockwise dial angles, mean 12-hour hand, solar declination and fixed-declination sunrise/sunset indications, with explicit polar and grazing states. Input UT1 Julian date, east-positive longitude, latitude and horizon threshold in degrees (-18 to 0). Midnight is zero on the 24-hour dial. Apparent sunrise/sunset hours are not civil timestamps. This is an approximation separate from the existing varying-declination event solver.

## Generic gear reference
An ideal mesh contributes signed driver teeth / driven teeth; external reverses, internal (small driver pinion into larger ring) preserves direction. Stages compound at common shaft speed. Exact reduced rational arithmetic, checked overflow, maximum 16 stages, 1–10000 teeth per gear. Phase is a rational turn modulo one for signed ticks at a declared input ticks-per-turn, with zero initial alignment. Negative ticks replay backward; no accumulation. These are generic mathematical examples, not validated physical designs or Villa ratios. No backlash, inertia, wear, pitch geometry, interference, escapement or physical load calculations.

```
cargo run --locked --bin villa_mechanical -- dial 2451545 43.77 11.25 -0.833
cargo run --locked --bin villa_mechanical -- train 1 1 12:48:external 20:60:external
```
Second example gives +1/12 output turns per input turn and 1/12 phase at tick 1. JSON integer fractions are strings to preserve precision in clients.

Tests cover ratios, reversal, internal mesh convention, tick replay, overflow, invalid inputs, solar longitude offset and polar conditions. CI includes both CLI examples. No independent historical mechanism validation or local test execution is claimed. Historical acceptance remains blocked by mechanism photographs, 1988 description and measured dials; source-backed constraints must precede any faithful reconstruction. No browser or world-engine changes.
