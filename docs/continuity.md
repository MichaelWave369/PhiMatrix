# R0.3 — Continuity of existence

A session binds world state to its observation mode and cue strength. The fixed binary format PHIMX001 stores all resources, tick and accounting fields, ordered Spark IDs, vessel positions and energy, all 666 coefficients, and a trailing FNV-1a checksum. Numeric fields are little endian; positions are single-byte axes. Exact size: 1693 bytes (8 magic + 1 mode + 2 strength + 4 tick + 32 accounting + 216 resources + 90 agents + 1332 coefficients + 8 checksum). No external dependencies.

Restore rejects unsupported versions, incorrect lengths, checksum mismatches, invalid modes, out-of-bounds/duplicate positions, invalid IDs, impossible counters, and conservation violations before stepping. These are structural checks, not proof of historical reachability or authenticity. Checksum is not cryptographic. No untrusted process isolation. R0.3 persists the existing identity and vessel state; it does not implement vessel migration, replacement, autobiographical memory or consciousness.

```sh
cargo run --release --bin continuity -- create 369 global 16 9 first.phmx
cargo run --release --bin continuity -- resume first.phmx 27 resumed.phmx
cargo run --release --bin continuity -- create 369 global 16 36 direct.phmx
cargo run --release --bin continuity -- compare resumed.phmx direct.phmx
```

Use fresh filenames. The CLI refuses to overwrite files, syncs new file contents, and limits reads to the expected size plus one byte. Interrupted writes may leave a partial new file; restoration rejects it. Directory durability and atomic publication are not guaranteed. Preserve the prior valid checkpoint until the new one is verified. The format does not store historical CSV samples or the original seed, which is unnecessary for deterministic stepping after initialization.

CI runs split/resume/direct across separate processes and uploads checkpoint files. Unit tests cover all nine seeds and four treatments, and compare every tick after restoration. Future: crash-safe atomic publication, explicit vessel lifecycle with conservation, consent-scoped Spark memory.
