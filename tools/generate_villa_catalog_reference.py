#!/usr/bin/env python3
"""Recreate the ERFA oracle fixtures; optional reference dependency, never product code.

Run with pyerfa==2.0.1.5 (ERFA 2.0.1) and numpy==2.5.5. Does not invoke PhiMatrix.
The propagation deliberately verifies the documented rectilinear tangential model,
not full apparent astrometry. Data agreement and numerical agreement are separate.
"""
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "data/catalogs/hyg-v41-bright.tsv"
FIXTURE = ROOT / "tests/fixtures/villa-catalog-erfa.tsv"


def generate():
    import erfa
    import numpy as np
    if erfa.__version__ != "2.0.1.5" or erfa.version.erfa_version != "2.0.1":
        raise RuntimeError("reference requires pyerfa 2.0.1.5 / ERFA 2.0.1")
    stars = {s["name"]: s for s in csv.DictReader(CATALOG.open(encoding="utf-8"), delimiter="\t")}
    out = io.StringIO(newline="")
    out.write("# ERFA 2.0.1 via pyerfa 2.0.1.5: s2pv,pvu,pmat76,rxp,c2s,hd2ae\n")
    out.write("# Actual HYG stars; rectilinear tangential motion; mean IAU1976 axes; geometric horizon\n")
    w = csv.writer(out, delimiter="\t", lineterminator="\n")
    w.writerow(["id", "name", "tt_jd", "lat_deg", "lon_deg", "gmst_deg", "ra_deg", "dec_deg", "alt_deg", "az_deg"])
    for name in ["Sirius", "Vega", "Arcturus", "Polaris"]:
        star = stars[name]
        ra, dec = [math.radians(float(star[k])) for k in ("ra_deg", "dec_deg")]
        # RA rate is mu_alpha*cos(delta) divided by cos(delta), in radians/year.
        dra = math.radians(float(star["pm_ra_cosdec_mas_yr"]) / 3_600_000) / math.cos(dec)
        ddec = math.radians(float(star["pm_dec_mas_yr"]) / 3_600_000)
        pv = erfa.s2pv(ra, dec, 1.0, dra, ddec, 0.0)
        for year in [1800, 1858, 2000, 2050, 2199]:
            a, b = erfa.cal2jd(year, 1, 1)
            jd = float(a + b)
            propagated = erfa.pvu((jd - 2451545.0) / 365.25, pv)["p"]
            mean_of_date = erfa.rxp(erfa.pmat76(a, b), propagated)
            alpha, delta = erfa.c2s(mean_of_date)
            alpha = float(erfa.anp(alpha))
            for lat, lon, gmst in [(43.77, 11.25, 280.46), (39.742476, -105.1786, 120.0), (-33.8688, 151.2093, 0.0)]:
                az, alt = erfa.hd2ae(math.radians(gmst + lon) - alpha, delta, math.radians(lat))
                w.writerow([star["id"], name, format(jd, ".17g"), lat, lon, gmst] + [format(math.degrees(x), ".17g") for x in (alpha, delta, alt, az)])
    return out.getvalue().encode("utf-8"), {"pyerfa": erfa.__version__, "erfa": erfa.version.erfa_version, "numpy": np.__version__}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--write", action="store_true", help="replace the preserved fixture with independently computed ERFA values")
    args = p.parse_args()
    data, versions = generate()
    if args.write:
        FIXTURE.write_bytes(data)
    elif FIXTURE.read_bytes() != data:
        raise RuntimeError("reference fixture differs; inspect differences before accepting an update")
    print(json.dumps({"fixture": str(FIXTURE.relative_to(ROOT)), "sha256": hashlib.sha256(data).hexdigest(), "cases": 60, "versions": versions}, sort_keys=True))


if __name__ == "__main__":
    main()
