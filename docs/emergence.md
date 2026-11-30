# R0.2 — Emergence experiment protocol v1

Fixed seeds: 0, 1, 3, 6, 9, 36, 369, 666, 12345. Default horizon: 36 ticks. Each seed has four treatments: local/0, global cue/0 (negative control), global cue/16, global cue/64 (legacy policy). All start from identical state. Global/0 should match local/0 at every tick, not merely on average. Cue weights are additive integer score bonuses; no policy learning or social behavior is implemented. The seed list is a fixed engineering fixture, not a representative statistical sample.

```sh
cargo run --release --bin emergence -- summary 36 > summary.csv
cargo run --release --bin emergence -- history 36 > history.csv
cargo run --release --bin emergence -- replay 36 > replay.csv
```

Summary includes all paired outcomes and signed harvest difference versus local. History records tick zero and every subsequent tick for each vessel: identity, position, energy, movement and inferred harvest. Replay emits a versioned canonical FNV-1a fingerprint of every state, including all 666 coefficients. It excludes seed and treatment labels deliberately so equivalent state trajectories compare equal. This is a noncryptographic diagnostic, not a proof of equivalence, authenticated ledger, full checkpoint, or snapshot recovery. Save CSV externally for longitudinal analysis. Cross-platform CI runs the suite and emits evidence files; no cross-run comparison is implied until checked.

Report all treatments and seeds, including ties and losses. Metrics measure resources and movement, not cooperation, hierarchy, consciousness, or physical cosmology. Future work: explicit interactions, allocation metrics, full versioned checkpoints and restoration, then nested geometry.
