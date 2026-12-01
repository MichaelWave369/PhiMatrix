# ΦMatrix — The World Machine

An experimental, deterministic world simulator inspired by Gnostic cosmology, recursive geometry, and the 6 → 36 → 666 construction.

## R0.1: Genesis

A dependency-free Rust reference engine with a finite 6×6×6 world, six axial directions, 36 ordered directional features, and a symmetric interaction matrix stored in exactly 666 independent integer coefficients. Embodied agents ("Sparks") have distinct identities and vessels. A paired experiment changes only the observation boundary.

```sh
cargo test
cargo run --release -- 369 36
```

Arguments are an unsigned seed and a tick count (0–10000). Output is CSV. Each row reports mode, seed, ticks, harvested resource, remaining resource, vessel energy, dissipated energy, and movement count. Compare paired runs; no outcome is assumed.

## Architecture

| Layer | R0.1 status |
| --- | --- |
| Monad | Seeded world state |
| Pleroma | Full world resource state (host only) |
| Sophia | Deterministic initialization |
| Demiurge | Bounded world construction and ticks |
| Archon | Movement, occupancy, resource and energy constraints |
| Matrix666 | Packed symmetric scoring matrix |
| Carbon12 | Abstract vessel with 6/6/6 metadata |
| Pneuma | Stable agent ID, separate vessel state |
| Gnosis | Paired local versus global-cue observation experiment |

These are modern engineering metaphors, not claims of ancient mathematical discovery or proof of simulation theory. Neutral carbon-12 has six protons, six neutrons and six electrons; the Spark is a software abstraction, not evidence of a spiritual property of carbon. This model is not molecular physics or conscious life.

See [model specification](docs/model.md) and [roadmap](docs/roadmap.md).

## R0.2: Emergence

Run the fixed nine-seed, four-treatment experiment:

```sh
cargo run --release --bin emergence -- summary 36
cargo run --release --bin emergence -- history 36
cargo run --release --bin emergence -- replay 36
```

See [experiment protocol](docs/emergence.md). The original CLI remains compatible. CSV is exported by stdout; full checkpoint restoration is not implemented.


## R0.3: Continuity

Save and restore the complete current world state with its experimental configuration. See [checkpoint specification](docs/continuity.md). The R0.2 CSV outputs remain unchanged.


## R0.4: Transmigration

Opt-in lifecycle experiments separate stable Spark identity from replaceable vessel generations. Run `cargo run --release --bin transmigration`. See [lifecycle specification](docs/transmigration.md). Legacy checkpoints remain unchanged; the new lifecycle engine is in-memory only.


## R0.5: Interconnectedness

Local status exchange, bilateral energy transfers, lifecycle checkpoint bytes and three-treatment experiments. Run `cargo run --release --bin interconnectedness`. See [protocol](docs/interconnectedness.md).

## R0.6: Nested Dimensions

Bounded parent-child lifecycle worlds, rational local clocks, directional summary permissions and staged deterministic stepping. Run `cargo run --release --bin nested`. See [nested topology protocol](docs/nested.md).


## R0.7: Carbon12 material dynamics

Six-vertex structural graphs, wear, sensor degradation, energy-costed repair and paired material experiments. Run `cargo run --release --bin carbon12`. See [material protocol](docs/carbon12.md).

## Villa Engine — Operation Renaissance

The additive Villa reference engine preserves the historical instruments separately
from modern astronomical calculations. R0.9 supplies calendars, explicit time scales,
sidereal time, solar coordinates, twilight, sunrise/sunset and spherical projections.

```sh
cargo run --release --bin villa -- snapshot 2452930.312847222 39.742476 -105.1786 67
```

Arguments are UT1 Julian date, latitude, east longitude and TT−UT1 seconds. Output
is versioned JSON. See the [mission tracker](docs/renaissance/tracker.md),
[accuracy and independent fixtures](docs/renaissance/validation.md) and
[historical source register](docs/renaissance/sources.json). Historical mechanics
and the electromagnetic-fluid hypothesis are not yet reconstructed.

Run the offline-capable interactive instrument locally:

```sh
cargo run --locked --release --bin villa_web
```

Open `http://127.0.0.1:8369`. It includes three projections, native solar and
sidereal calculations, forward/reverse time navigation, rotatable rings, session
export/import and the two preserved historical map images. See the
[instrument controls and verification](docs/renaissance/instrument.md).

R0.11 adds JPL fitted Keplerian positions for eight bodies, separate inner/outer
orbital views, approximate seasonal crossings and coarse Venus-alignment
experiments. Run `cargo run --release --bin villa_orbit -- snapshot 2451545`.
See [orbital frames, accuracy and independent event checks](docs/renaissance/orbits.md).
