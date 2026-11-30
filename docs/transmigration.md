# R0.4 — Transmigration
An opt-in experimental lifecycle engine preserves the existing Genesis engine and PHIMX001 checkpoints. Identity records have stable IDs, cumulative movement and harvest counters, and an optional body with its own generation, birth tick, energy and position. IDs are unique within one world, not across cloned worlds.

Every tick retains the original deterministic movement and resource rules, but ends by retiring bodies whose energy is zero or age has reached the configured lifespan. Retirement releases occupancy and transfers remaining energy into a shared reserve. Unbound identities cannot move, harvest or occupy cells. A host may also explicitly retire a body. Binding validates ID, unbound status, position, occupancy, positive energy, reserve balance and generation increment before mutation. No automatic binding occurs in the engine. Energy is conserved: remaining resources + body energy + reserve + dissipated energy = initial energy. Reserve is not a renewable energy source. The host controls access to the shared reserve; this is not yet a fairness or consent model.

The demonstration uses seed 369, global cue 16, lifespan 6 ticks, a 36-tick horizon and host-directed rebinding at the first available cell with 3 reserve energy. Rebinding is attempted in ID order; this deliberately simple allocation can bias outcomes. The CSV records post-binding tick samples, not a complete event log. The tests separately inspect unbound states and denied transitions.

```sh
cargo test --locked
cargo run --release --bin transmigration > lifecycle.csv
```

R0.4 does not serialize the new lifecycle state: PHIMX001 remains the legacy session format. Full lifecycle checkpoints, event ledger, allocation policies and explicit interactions are subsequent work. Spark counters are computational history, not experiential memory or evidence of consciousness or reincarnation. 
