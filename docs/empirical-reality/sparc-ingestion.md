# ER02 R0.27 — SPARC ingestion candidate

Official source https://astroweb.cwru.edu/SPARC/ (reviewed 2026-12-01). Lelli, McGaugh & Schombert 2016, AJ 152 157, DOI 10.3847/0004-6256/152/6/157. Catalog documentation https://cdsarc.cds.unistra.fr/viz-bin/ReadMe/J/AJ/152/157 .

Direct distribution has both ZIP and MRT options. This increment selects the two plain-text MRT tables to avoid archive extraction and preserve the documented units and quality flags:
- https://astroweb.cwru.edu/SPARC/SPARC_Lelli2016c.mrt (Table 1, 175 galaxies)
- https://astroweb.cwru.edu/SPARC/MassModels_Lelli2016c.mrt (Table 2, mass models)

Both official tables were inspected through public web text. Direct byte retrieval of Table 1 and the ROTMOD ZIP failed DNS in this environment. No complete byte acquisition or actual-source parser execution is claimed; no mirror hashes adopted. Redistribution remains under review. Download locally from the official site and keep raw files and derived candidate output outside tracked repository paths until rights are reviewed.

```
python tools/import_sparc_mrt.py --sample PATH_TO_TABLE1 --mass-models PATH_TO_TABLE2 > sparc-candidate.json
python tools/import_sparc_mrt.py --self-test
```

Candidate output includes source file SHA-256 and size, all 175 matched galaxy IDs, distance/inclination uncertainties, quality flags, reference codes and every mass-model row. No row or galaxy silently excluded. Low inclination (<30 deg), low quality (Q=3), zero error/velocity and distance discrepancy flags are advisory, not fit exclusions. Actual usability rules must be preregistered before fitting. Strict ASCII table identity, field/row bounds, matching IDs and increasing unique radii. Sample parser retains selected columns, not a complete reproduction of Table 1. Source table order is preserved per galaxy; galaxies sorted by ID. Output classified UNVERIFIED_CANDIDATE; it must not be promoted automatically based on a matching count or checksum.

The official Table 2 notes: velocities in km/s, radii kpc, distances Mpc, surface brightness solar luminosities/pc². The gas term already includes helium correction. Disk and bulge velocities assume unit stellar mass-to-light ratio. Negative signed velocity contributions are preserved (especially gas); later baryonic computation must use V*abs(V), not blindly square a negative gas term. Quoted Vobs errors cover random kinematic effects, not systematic inclination uncertainty; no covariance assumed. No predictions, fits, inferred dark matter mass or observational comparisons yet.

Synthetic fixtures exercise the parser and rejection paths in offline CI. Local actual-source validation unavailable; exact candidate CI pending. ER02 remains partial, ER01 acceptance gaps preserved. Next: real acquisition, independent parser cross-check, then Newtonian baryonic baseline and preregistered comparisons. No changes to existing engines.
