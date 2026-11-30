# R0.6 — Nested Dimensions

A bounded tree of lifecycle worlds. The root advances once per scheduler step. Each child accumulates its parent's elapsed local ticks multiplied by a rational rate n/d, with integer remainder retained across root steps. Rates use integers 1–3, depth is at most six edges and total worlds at most 36. A root step preflights all local tick limits and a maximum of 369 local steps; execution is staged and committed only if all worlds validate. Parent-first batches are equivalent to interleaving because worlds do not influence each other's state during execution.

Each world is seeded independently at genesis, with its own resource/energy budget and stable local Spark IDs. Identity is scoped by world ID. No new worlds may be added after the root starts. There is no modeled transfer of matter, energy, agents, or computation budget between worlds. Total initial energy is the sum of independently initialized budgets, not conserved creation from a parent reservoir.

Boundary requests return a typed summary of an immediately adjacent parent or child only if the corresponding directional permission is enabled. No transitive, sibling, or self access. Host diagnostics are deliberately unrestricted; this is an API model, not a sandbox or authenticated security boundary. Boundary reads do not affect policies, and no agents are currently calling the API themselves. No physical higher-dimensional geometry, gravity, relativity, or real multiverse claim is made. Nested Bubble Gear and Infinite Pocket Square are design inspirations, not integrated dependencies.

Run:
```sh
cargo run --release --bin nested > nested.csv
```

Fixture: root seed 369 at rate 1; closed child seed 6 at 1/3; open child seed 9 at 3/1; grandchild seed 36 at 3/1 relative to the slow child. At root tick 36 the expected local ticks are 36,12,108,36. CSV is trusted-host evidence, not an agent view. Existing checkpoint formats remain intact; whole-tree serialization including clock phases and boundaries is not implemented. Next: material-inspired vessel dynamics and durable nested checkpoint/interaction evidence.
