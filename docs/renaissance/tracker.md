# Φ Operation Renaissance — durable mission tracker

Authority: [unaltered user mission](mission.md), SHA-256
`24c2ba819791faa12e6cbb9da38c2484b7e167f4bd9b49793d9176a41bc9697e`.
Current instruction > mission > bounded milestone > existing conventions.

R0.9 is published as [PR9](https://github.com/MichaelWave369/PhiMatrix/pull/9),
head `556d33b561b8f19f3831a7b298ff73a099a2eda3`, tree
`d368c2e32629d0b1dd0833549e526a788f320eeb`. Both exact-head CI runs passed:
[push](https://github.com/MichaelWave369/PhiMatrix/actions/runs/46718713167) and
[PR](https://github.com/MichaelWave369/PhiMatrix/actions/runs/46718725825).
Terminal push could not complete; the connected writer published the identical
tested tree with a new commit SHA. The local preparation commit is retained.
R0.10 continues on `villa/r0-10-interactive-instrument`, based on that published
head; PR9 remains open for human merge review.

R0.10 initial head `ab0e3c56f612287e1deae1af45b2833d121f057f`, tree
`cfa38ff29dc6610d35a529b3b53832fbcec021bb`, is published as
[PR10](https://github.com/MichaelWave369/PhiMatrix/pull/10), based on PR9.
Initial CI: Ubuntu passed; Windows engine/native HTTP checks passed but archival
size/hash checks failed after automatic LF→CRLF checkout conversion. The failure
was reproduced locally with `git -c core.autocrlf=true checkout-index`.
`.gitattributes` now preserves `tests/fixtures/**` as exact bytes and explicitly
marks historical JPEGs binary. The checksum test and expected digests are unchanged.
The same Windows-style checkout then passes the original provenance check. The repair
head is `bf44f7cc45f6d1d1980ee73f9eff1c9ca46d0f5a`, tree
`9e908e775fae58a27b6e8ea13cd6d74e92cc7e02`. Both updated exact-head CI runs passed:
https://github.com/MichaelWave369/PhiMatrix/actions/runs/46724087751 and
https://github.com/MichaelWave369/PhiMatrix/actions/runs/46724073193. Initial
failed run retained: https://github.com/MichaelWave369/PhiMatrix/actions/runs/46722722298
Mission date: 2026-12-01. No Daybreak Defense Factory is used.

## Live starting audit

- Main: `722cabf84a4ab70d75b7cadb10f6752c5f3c53df`.
- [PR8](https://github.com/MichaelWave369/PhiMatrix/pull/8): merged 2026-12-01;
  published head `99e307dc6781c4e96787c50298d0cec05ad8f3ea`.
- [Exact-head CI](https://github.com/MichaelWave369/PhiMatrix/actions/runs/46708326090):
  Ubuntu and Windows both successful. [Merge CI](https://github.com/MichaelWave369/PhiMatrix/actions/runs/46710248482) successful.
- Local baseline: 52 tests passed on Rust 1.91.1, Linux x86_64.
- No AGENTS.md in this repository, no repository rulesets returned, main reports
  unprotected. The integration cannot read the administrative protection endpoint.
  Technical push/admin capability is not standing human merge authorization. Work
  is published as reviewable PRs; no bypass or automatic merge is assumed.

## Acceptance register

Phase status is **partial**, not complete merely because a PR/test passes.
`IMPLEMENTED`, `TESTED`, `REFERENCE_VALIDATED`, `HISTORICALLY_RECONSTRUCTED` and
`INTEGRATED` are distinct evidence states, scoped below.

| ID / phase | Evidence delivered in R0.9 | Outstanding acceptance | State |
| --- | --- | --- | --- |
| REN-01 Foundation | Validated locations; three equidistant projections/inverses; singularity handling; sky coordinate conversion; existing mean-clock/daylight compatibility | Independent broader sky/projection fixtures; historical metric/meridian calibration | IMPLEMENTED, TESTED; external sidereal fixtures REFERENCE_VALIDATED |
| REN-02 Rediscovery | [21-source register](sources.json); two unmodified image derivatives with checked hashes and title-region transcriptions; complete Marconi/Matucci PDF recovered; contradictions and archive leads | Full-resolution masters, complete legend/table transcription, Villa full texts, manuscripts, clock gear description | PARTIAL RESEARCH |
| REN-03 Chronometry | Gregorian/Julian conversion, JD/MJD, leap labels, UTC↔TAI, TT, supplied DUT1→UT1, approximate GMST/GAST, signed rational tick mapping | Civil-time history, measured EOP ingestion, clock mechanism, external ecosystem adapters | IMPLEMENTED, TESTED; scoped fixtures REFERENCE_VALIDATED |
| REN-04 Helios | Solar coordinates, equation of time, altitude/azimuth, solar clocks, twilight, event roots, polar states, terminator boundaries; four seasonal roots with independent year-2000 check | Broader ephemeris grid; high precision / atmospheric modes | IMPLEMENTED, TESTED; NREL sample REFERENCE_VALIDATED |
| REN-05 Stellarium | Supplied-coordinate horizontal conversion and supplied-angle hour angle | Licensed star data, epochs, precession, catalog proper motion, constellation boundaries | PARTIAL IMPLEMENTATION |
| REN-06 Mechanica | R0.11: eight-body JPL fitted Kepler model, heliocentric/J2000/EMB-relative vectors, ellipses, sky rates/retrograde, 24 independent vector samples and four coarse Venus alignments | Integrated precision ephemerides, actual geocenter, light time, contact/eclipsing events and controlled gravity | IMPLEMENTED, TESTED; scoped samples REFERENCE_VALIDATED |
| REN-07 Fluidale | Historical title/catalog lead and explicit claim boundary | Original text and mathematical specification; isolated reproducible model only when warranted | BLOCKED ON SOURCE EVIDENCE |
| REN-08 Cosmographia | Rust-backed responsive local instrument, real coastlines/illumination, rotatable rings, time navigation, observers, JSON replay, original-image pan/zoom and keyboard/touch controls | Faithful clock gearing, catalog constellations, planetary/experimental modes and calibrated archival overlays | IMPLEMENTED, TESTED; local browser/native integration INTEGRATED |
| REN-09 Unification | Inspected PhiMatrix `nested::Rate`, `Nested::request`, permissions/checkpoints plus pinned PhiChronos/PhiSpacetime/XiPhiOmega implementations; stateless native reference service | Inspect remaining repos; agree bounded units/epoch/authority contracts; independent adapter conformance tests | INTERNAL MODULE INTEGRATED; EXTERNAL ADAPTERS DEFERRED |

## R0.9 bounded increment / implementation receipt

Branch: `villa/r0-9-chronometry-helios`, based on audited main. Added modules under
`src/villa/`, `villa snapshot` CLI, independently sourced fixtures and this archive.
No third-party Rust dependencies, migrations or existing checkpoint changes.
Compatibility: R0.8 function signatures/behavior retained; new error cases are additive.
Rollback: revert the scoped PR; original integer engine files are unchanged.

Local checks and source details: [validation protocol](validation.md). Local validation: 65 tests passed (62 unit + 3 independent-reference integration),
all 15 original/new CI-equivalent commands passed, JSON snapshot parsed, and resumed
legacy checkpoint bytes equal uninterrupted checkpoint bytes. Exact publication SHA, PR and CI receipt
will be recorded with the published increment and carried into the next checkpoint.
These checks were executed by the implementing collaborator, not an independent reviewer.

Scope boundaries are inherited from the mission's incremental execution and resource
management instructions. All unfinished requirements remain in this register; none
are removed or treated as satisfied by a prototype. Human release ownership retained.

## Historical questions / contradictions

1. Which mathematical projection and prime meridian did each Villa edition use?
   LOC says south polar; a dealer says stereographic. Equidistant is only our modern
   comparison mode until scales can be calibrated from the original.
2. V19's catalog year 1821 conflicts with the author's life dates; title-page inspection
   is needed. V12 is a distinct 1888 work, not an automatic correction.
3. V06 is approximately dated; 1874/1879 institutional dates reported by a dealer
   need independent confirmation. Do not call Venus transits solar eclipses.
4. V09's PDF filename ends in `-3`, but the article prints DOI `-2`; exact download
   locator and printed identity are both preserved.
5. A catalog title does not specify a force law. Fluidal equations, constants and
   predictions have not been recovered. No Villa-attributed dynamics are fabricated.
6. Full-resolution LOC/IIIF and Wikimedia downloads encountered 403/503; a surviving
   metadata record is not an acquired scan. Rights for dealer images remain separate.

## Next executable work

1. Publish R0.9 and verify exact-head Ubuntu/Windows CI; retain all failures if any.
2. Build a responsive local instrument driven by the Rust snapshot contract; verify
   desktop/mobile controls, temporal scrubbing, import/export and offline assets.
3. Recover originals and transcribe cited image regions; calibrate historical rings.
4. Add reference-validated modern celestial/Keplerian layers in isolated increments.
5. Hand candidate, controlling mission, fixtures, retained limits and receipts to
   human/independent review. No claim of independent proving-ground verification.

## R0.10 bounded increment / verification receipt

Branch: `villa/r0-10-interactive-instrument`, parent published R0.9 head
`556d33b561b8f19f3831a7b298ff73a099a2eda3`. Adds the loopback native service,
responsive browser instrument, 134 real coastline geometries, both retained map
images, explicit source regions, full control and session replay checks. No application
dependencies added. See [run and contract guide](instrument.md).

Local result: 67 Rust tests passed (64 unit + 3 independent-reference tests);
Python native HTTP and source checks passed; 21 records and 8 file digests verified.
Chromium 158.0.8127.88 passed 12 behavior groups, including real saved-session
replay, export/import, three projections, polar seasons, ring controls, keyboard,
touch-emulated zoom and 390px/320px layouts without horizontal overflow. No browser
errors or non-loopback resource requests were observed.

A first browser check failed because its string regex expected a specific CSS
whitespace serialization. The retained harness now asserts the actual DOM matrix
translation equals [30,20], preserving the intended coordinate check. The product
pan behavior was correct; no acceptance test was removed. Initial local browser
launcher/CDN setup was unavailable; a separate downloaded headless Chromium was
used for verification. No browser dependency is added to the product.

Candidate handoff: unaltered mission/hash, all acceptance rows, original R0.8
reference, fixture digests, runtime checks, browser receipt and declared unresolved
research are retained. These remain implementer-executed checks; independent
proving-ground verification and human merge/release review are outstanding.

New research: Google digitized-catalog copies of the 1874 Venus booklet report
79 and 80 pages; direct acquisition returned HTTP429. The 1872 land-reclamation
proposal is V21. These are catalog discoveries, not recovered full text.

Next safe increments: add bounded, independently checked Keplerian positions and
seasonal-event calculations; recover full-resolution legends and the clock
mechanism; inspect external repositories before defining any adapter.

## R0.11 bounded increment / continuation checkpoint

Branch: `villa/r0-11-orbital-reference`, based on the green repaired R0.10 head
`bf44f7cc45f6d1d1980ee73f9eff1c9ca46d0f5a`. Requirements advanced: REN-04
(seasonal crossings), REN-06 (fitted orbital reference and coarse events), REN-08
(actual planetary views) and REN-09 (three pinned interface inspections).

Delivered: [orbital reference contract and limits](orbits.md), native CLI, eight
fitted bodies, safeguarded elliptic solver/residuals, frozen-epoch ellipses, fixed
J2000 equatorial rotation, EMB-relative solar separation and sky-rate diagnostics,
four independently compared Venus event neighborhoods and a non-transit control.
There is no numerical force law attributed to Villa.

Local verification: 72 Rust tests passed (66 unit + 6 integration), 24 JPL vector
samples and four NASA alignment experiments within the predeclared budgets.
13 browser behavior groups passed, including native orbital views painting
nonempty pixels, model-range clearing, session replay, keyboard/touch and narrow
mobile layouts. HTTP/source checks passed; 21 historical source records and 18
preserved file digests verified. Cross-platform CI is required at the published
head; its live PR snapshot is the authority for publication SHA and CI state.

A visual inspection found blank orbital SVGs despite passing numerical/DOM checks.
Quoted SVG attributes repaired fragment parsing. A new image-rasterization assertion
requires each inner/outer plot to paint more than 1000 nontransparent pixels; the
full browser run and visual inspection then passed. This failure is retained to
distinguish numerical correctness from visible functionality.

Measured sample errors, including the largest Neptune discrepancy (~0.00735 AU),
and all Venus time/separation differences are in
[evidence/orbit-validation.json](evidence/orbit-validation.json). Do not replace
these with a favorable nominal-error claim. Nominal JPL errors are not rigorous
upper bounds; no full-domain certification is claimed.

[External integration audit](integration-audit.json): three repositories inspected
at pinned revisions; none modified, imported or executed. PhiChronos proper time,
PhiSpacetime numerical wave time and XiPhiOmega exact rational clock domains are
not interchangeable with astronomical standards. No external integration claim.

Safe resumption: inspect live PRs and main before any edits; finish any exact-head
CI failure first. Review/merge the stack in order only under human or explicit
repository authorization. Next executable science slice is a provenance-licensed
stellar catalog and epoch/coordinate transformations with independent fixtures.
In parallel, recover Villa’s 1858/1874 full texts, scan masters and the 1988 clock
mechanism description; transcribe by image region before reconstructing gears or
fluidal equations. Maintain all nine phase rows above.

Candidate handoff includes the controlling mission/hash, preserved baseline,
versioned snapshot/session/orbital contracts, source/fixture hashes, implementation
receipts, retained failures, scientific limits and the pinned interface audit.
Independent proving-ground verification and human merge/release authority remain
outstanding. No phase is declared complete solely from green checks.

## R0.12 candidate — bounded Stellarium reference

Main baseline 7c80aa864e998612eca13b1edbbd6891690990b3 (PR12 integrated R0.11; main CI 46741736125). Adds mean-of-date precession, tangential proper motion and observer meridian geometry; see [stellar reference](stellar.md). REN-05 remains partial: tests written, exact-head CI pending, no licensed catalog imported or browser integration. No other phase declared complete. Historical source recovery and external adapters remain open.

## R0.13 candidate — pinned catalog ingestion

R0.12 main eab39aacaa631af4d1bff842277d1e519699ab1e green (46743339916). REN-05: pinned HYG v4.1 source metadata/license, bounded offline TSV reader, hash-checked importer and native horizon CLI. See [catalog contract](catalog.md). Acquisition blocked by file-size/DNS restrictions; real rows not acquired, reference validation and UI pending. Preserve all Renaissance acceptance criteria; Empirical Reality remains queued until Renaissance milestones complete.

## R0.14 candidate — celestial instrument

Main f56c319a4d0706ce684f997d3a0ac2b9f66374e9 (PR14 merged; CI 46745080398). Adds optional local catalog startup, Rust horizon snapshot, interactive chart and constellation-label filter; see [celestial instrument](celestial.md). Missing or singular input explicitly unavailable; supplied data not authenticated by HTTP. Catalog acquisition and real-star validation remain outstanding; browser rendering not independently executed. All Renaissance phases remain tracked; Empirical Reality queued.

## R0.15 candidate — historical sky reference

Main 973125fffd543950a613242582e383266866eecb (PR15 merged; CI 46746523138). Adds explicit local mean solar time/calendar conversion, paired stellar observation comparison and common-frame proper motion, Delta T endpoint sensitivity, native TSV CLI and synthetic analytic tests. See [historical sky](historical-sky.md). Modern approximation only: no original observations, actual catalog acquisition, historical time-scale reference validation or calibrated Villa reconstruction. Remaining REN-02/05/07/08/09 criteria open. Empirical Reality stays queued.

## R0.16 candidate — Rediscovery

Main 414214731749e03ae4bae2f90de0ae891db8d526 (PR16 merged; CI 46756817063). Rechecked V01/V02/V04 catalog evidence, identified ISBN 8845028925 and inventory 5422, documented acquisition checklist, added synthetic-tested-in-CI candidate map projection calibration harness (fixed center, train/holdout, image digest). See [Rediscovery](rediscovery.md). No master images, 1858/1874 full texts or 1988 mechanism pages acquired; no real control measurements or Villa force law. REN-02/07/08 open; Empirical Reality queued.

## R0.17 candidate — mechanical functional reference

Parent 664cf5f27fd2953967d8792825c9f78543f6588d (PR17 merged; main CI 46758628852 was still running at initial inspection). Adds functional solar dial reference and generic exact rational gear train/phase mathematics with native CLI and test coverage. See [mechanical reference](mechanical.md). No historically attributed gear ratios or physical reconstruction; REN-02/07/08 remain blocked on missing sources. No merge until main and exact candidate head CI green. Empirical Reality remains queued.

### R0.17 repair — canonical rational ratios

PR18 initial head `3e7d884ef0303911dcc9f17e884f8185b8ae0a11`: [CI 46759022140](https://github.com/MichaelWave369/PhiMatrix/actions/runs/46759022140) failed Ubuntu `exact_ratios_and_reverse` (78/79 passed); Windows cancelled by fail-fast. Incoming gear ratios were not reduced before cross-cancellation, producing 5/60 rather than canonical 1/12. Repair reduces each incoming mesh before multiplying, retaining all assertions and checked overflow; adds exhaustive bounded single/compound mesh invariant tests. Original failure retained. Require new exact-head CI and green main before merging.

## R0.18 candidate — Fluidale evidence and modern reference

Main 6a11456eafc886e6a163d5c2b1ee0d8ceb920ec8 (PR18 repaired and merged; main CI 46777539222 green). V02/V03 rechecked, new dealer pagination lead recorded, claim-to-missing-evidence register. Historical force law BLOCKED_ON_SOURCE_EVIDENCE. Isolated modern manufactured linear transverse MHD reference with bounded periodic upwind solver, analytic convergence and conservation tests, native diagnostic CLI; see [Fluidale](fluidale.md). Not Villa's theory and not observational cosmology. Local Rust execution not performed; exact candidate CI required. Empirical Reality remains queued; next R0.19 Unification and honest acceptance handoff.

## R0.19 candidate — Unification

Main e9e2fa720b049cfd83ece7ff7a7e04c5f9bf0019 (PR19 merged; CI 46778450440 green). Read-only permitted nested-world tick snapshot adapter, canonical bounded fractional clock handoff with authority NONE, independent Python Fraction comparison harness and acceptance ledger. See [Unification](unification.md). No external integration or full historical reconstruction claimed. All unresolved criteria retained. Empirical Reality queued pending acceptance of bounded handoff; no silent waiver. Exact-head CI required.

## R0.20 — acquired evidence and bounded reference completion

Audited PR20 merged; main `e298e690a4f91583fa32fbc4384fd60d83c63412` green (run46782535945). Current user mission is [Operation Empirical Reality](../empirical-reality/mission.md); it authorizes continued implementation and an honest bounded handoff without treating historical blockers as science completed.

Acquired exact pinned HYGv4.1 (33,932,548bytes), preserved8,920 bright-star rows with CC-BY-SA attribution/license and hashes. Sixty ERFA cases and four CDS position checks validate stated approximations; shared Hipparcos ancestry is explicit. Additional fixed-J2000ecliptic/separateICRSgalactic transforms have24 compiled-ERFA cases. Frozen-mean-direction rise/set/grazing/circumpolar/meridian UT1 events are implemented with explicit limits. Current [catalog](catalog.md) and [celestial reference](celestial-reference.md) supersede the earlier acquisition-blocked statements.

Both full-resolution official LOCJP2service derivatives plus JPEG/metadata are now acquired and hash verified. [Actual radial calibration](map-calibration-current.md) preserves disagreements for every tested projection and primary-source northern expansion text. No standard projection/prime meridian is asserted from an attractive overlay. Original1858/1874 books and1988clock mechanism pages remain unacquired; see [fresh recovery evidence](evidence/source-recovery-2026-12-02.json).

Mechanical dial and manufactured modern linearMHD plots now calculate/display actual native outputs. Four web unit tests, HTTPanalytic/convergence/rejection checks and15browser groups passed with real catalog data, desktop and390/320px layouts, no browser errors/nonlocal requests. Scientific labels preserve modernreference vs manufacturedtest vs historicalsource distinctions.

The [current nine-phase handoff](handoff-current.md) retains all outstanding modern and historical requirements. No phase is fully historically reconstructed; nutation/boundaries, measured historical astrometry/EOP, precision event/gravity extensions, further regional map transcription and justified external conformance remain open. Independent modern Empirical Reality work proceeds under its explicit concurrency directive without claiming these complete. All existing engine/checkpoint behavior and tests preserved.

Local checks and exact publication evidence are retained per increment. Candidate CI and resulting main must be green before advancing. No branch deletion or force push.
