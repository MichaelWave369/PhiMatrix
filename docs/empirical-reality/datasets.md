# ER01 R0.24 — Dataset provenance registry

This increment records source identity and byte integrity separately from scientific validation and redistribution rights. The registry is not a license grant. Existing HYG bright-star derivative is the first actual pinned observational artifact, with exact bytes and SHA-256 reused from its preserved provenance sidecar. Existing catalog scientific checks remain unchanged. SPARC, Bullet Cluster, Planck and DESI are discovery leads, not acquired or validated observations.

## Acquisition procedure
1. Select a named version and official distribution. Inspect product documentation, units, quality flags, uncertainty/covariance, licensing and attribution. Record upstream links and any publisher checksum.
2. Download to a local staging directory (outside tracked paths) using a trusted browser or explicit HTTPS request. Do not automatically unpack archives, execute downloaded code, or import unreviewed files. Limit download and extraction size, inspect archive members before extraction, reject traversal and duplicates.
3. Run `python tools/empirical_datasets.py inspect sparc-rotmod PATH_TO_ZIP`. The receipt is UNVERIFIED_CANDIDATE even if a checksum matches; it never changes the registry. Independently establish upstream identity and confirm usage rights before pinning.
4. Review file format and scientific semantics, record checksum and byte length, and update registry in a scoped PR only when the license permits the intended repository use. If redistribution is unresolved, retain download instructions and local evidence without committing raw bytes. This version supports local repository pins only; external/private cache pins are a future extension.
5. Run `python tools/empirical_datasets.py check` and `python tools/empirical_datasets.py verify hyg-v41-bright`. A successful digest is BYTE_INTEGRITY_VERIFIED, not observational validation.
6. `python tools/empirical_datasets.py self-test` exercises the existing HYG pin and synthetic temporary-file tests (including failure paths). No network in CI. Python stdlib only.

SPARC official source inspected 2026-12-01: https://astroweb.cwru.edu/SPARC/ and fixed-width sample table https://astroweb.cwru.edu/SPARC/SPARC_Lelli2016c.mrt. Direct download of Rotmod_LTG.zip attempted from container and failed DNS; web tool cannot retrieve ZIP bytes. A Zenodo record https://zenodo.org/records/16284118 lists an MD5 and CC BY 4.0; not independently verified as authorized or byte-identical to the official distribution. No redistribution based on this lead.

Bullet Cluster quantitative product discovery: https://doi.org/10.1051/0004-6361/201527959. Planck archive: https://pla.esac.esa.int/pla/; ESA archive rights lead https://esdcdoi.esac.esa.int/doi/html/data/astronomy/planck/Catalogue_PCNT.html. DESI DR1 Lyman-alpha: https://data.desi.lbl.gov/doc/releases/dr1/vac/lya-deltas/. Exact file versions, permissions and validation remain open.

## Scope and limitations
Strict registry fields, bounded streaming SHA-256, duplicate ID/path rejection, safe relative paths, containment and rights-state guards. No network downloader, source authenticity certification, automatic promotion, observed model fitting, or blanket archive license. Pin values are reviewed metadata, not cryptographic signatures. Existing observational dataset HYG verified by prior CI; new checker execution pending candidate CI. ER01-02 remains PARTIAL. ER02 remains PLANNED until SPARC bytes are acquired, validated and usable-sample policy defined. No change to native scientific calculations.
