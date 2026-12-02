# ER01 R0.25 — Reproducible experiment receipts

Three existing native reference executables are called by a standard-library Python runner. Manifest v1 explicitly names a model, parameter keys with units, expected execution outcome and scientific classification. No new physics equations are introduced. No observational inputs are accepted by these models; datasets must be empty. A future dataset-aware runner must consume verified dataset bytes, not merely list a dataset identifier.

## Execute and replay

From the repository root using the default Cargo target directory:

```
cargo build --locked --bin cosmology --bin cosmology_curved --bin cosmology_growth
python tools/empirical_experiments.py run docs/empirical-reality/experiments/background-reference.json > empirical-receipt.json
python tools/empirical_experiments.py replay empirical-receipt.json
python tools/empirical_experiments.py self-test
```

The checked-in example contains seven cases: six valid numerical references and one deliberately unsupported redshift. A receipt includes canonical manifest and SHA-256, model output or native rejection diagnostic, expectation match, environment system/machine, executable byte length/SHA-256 before and after execution, and canonical payload digest. No timestamps or random identifiers in the receipt. It records neither a verified source commit nor a cryptographic signature; a binary fingerprint identifies bytes, not trust or build provenance.

Exact replay requires identical executable bytes, recorded system/machine and canonical results. It is not a cross-build or cross-platform equality guarantee. Existing independent numerical fixtures and tolerances remain the separate scientific reference checks. No physical validation or observational fit follows from receipt equality.

The runner is bounded to 32 cases, 2 MB input JSON, fixed allowlisted executable locations, 10-second per-case process timeout and output size check (trusted native binaries only), no shell or executable paths from manifests. Only finite numeric parameters with exact recognized keys are accepted, and the native engine owns domain validation. Exit 0 means all expected outcomes matched, 3 means at least one mismatch (receipt still emitted, replay retains it), 2 means malformed input, integrity failure, unavailable executable or unexpected process failure. Unexpected process failure does not produce a complete receipt. Native rejection is not scientific falsification. No arbitrary code execution, network requests or automatic model promotion. Hashes are not signatures or protection against a malicious local executable.

CI builds the three binaries, runs the self-test, exports the actual receipt and replays it on each runner. Existing assertions remain unchanged. Local native execution not performed; exact-head CI pending. Remaining ER01 work: workbench, stronger unit contracts, uncertainty/error budgets, cross-build reference comparison and dataset-aware experiments. No Renaissance requirements waived.
