# R0.19 Unification — bounded handoff and acceptance ledger

Main baseline e9e2fa720b049cfd83ece7ff7a7e04c5f9bf0019, CI 46778450440 green. Preserve the original mission and all unfinished criteria.

## Executable contract
A new read-only adapter maps a permitted nested-world tick to an explicitly assigned artificial UT1 epoch and rational seconds-per-tick, then calculates a Villa snapshot. It calls Nested::request, enforcing adjacency and directional permissions; never calls trusted host view/ledger as a fallback. No world mutation. Nested integer tick semantics are preserved.

A separate generic fractional handoff takes canonical signed tick numerator/denominator and canonical signed seconds-per-tick. Denominators <=256, absolute tick <=1e9, absolute seconds-per-tick <=86400. Exact reduced offset uses i128, then bounded conversion to split JulianDate; mapped duration <=86.4e9 seconds, further date/model bounds apply. Floor is mathematical floor, not truncation; mapping uses exact fraction before conversion, not the floor. No measured synchronization or physical authority; output authority NONE. Negative/zero rates supported. This is compatible in concept with the bounded subset of XiPhiOmega exact_local values, but no external code imported or executed and no actual external adapter conformance asserted. See pinned [integration audit](integration-audit.json). PhiMatrix nested discrete sampling and XPO continuous compose-before-floor are different.

Run:
```
cargo run --locked --bin villa_handoff -- 2451545 3 2 -1 3
cargo build --locked --bin villa_handoff
python tools/check_villa_handoff.py
```
Independent Python standard-library Fraction oracle compares seven cases and four invalid inputs to native CLI output. Rust tests cover permitted/denied/nonadjacent access, no mutation, replay and signed fraction mapping. CI added; local execution not performed.

## Acceptance handoff (not full mission completion)
| Phase | Delivered | Outstanding |
|---|---|---|
| REN-01 | Reference coordinate math, selected external fixtures | Broader reference grid; historical metric |
| REN-02 | 21-source registry, derivatives, scholarship, acquisition/calibration tools | Full masters, legends, primary books, mechanism |
| REN-03 | Explicit timescales, calendars, clocks, historical LMT | Measured EOP, historical civil conventions |
| REN-04 | Solar events, terminator, seasonal roots | Broader independent accuracy grid |
| REN-05 | Precession, proper-motion model, importer, sky panel, historical comparison | Actual catalog bytes, independent real-star grid, nutation/ecliptic/galactic transforms, boundaries and stellar rise/set |
| REN-06 | Fitted eight-body orbits, sample comparisons | Precision geocenter/light time, contacts/eclipses, gravity |
| REN-07 | Claim register and separate manufactured MHD | Original equations and historical quantitative model |
| REN-08 | Responsive modern/archival/planetary/stellar instrument | Real-catalog and current browser validation, calibrated historical overlays, clock/fluid/nested UI |
| REN-09 | Internal permission-aware clock handoff; pinned three external audits | External adapters, remaining repo inspections, independent conformance |

Planned implementation sequence has reached its handoff candidate. No phase is declared fully historically reconstructed or independently certified. Empirical Reality remains queued until the user accepts a bounded handoff or remaining evidence is obtained; keep outstanding Renaissance tasks visible, not silently waived. No external repo changes, no branch deletion. No Daybreak.
