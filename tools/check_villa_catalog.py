#!/usr/bin/env python3
"""Verify preserved real catalog bytes, attribution, source receipt, and oracle hashes."""
import argparse
import csv
import hashlib
import importlib.util
import io
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="also verify acquired full HYG CSV and its proper-motion convention")
    args = parser.parse_args()
    reference = json.loads((ROOT / "docs/renaissance/evidence/catalog-reference.json").read_text(encoding="utf-8"))
    for record in reference["preserved_files"]:
        data = (ROOT / record["path"]).read_bytes()
        assert len(data) == record["bytes"], record["path"]
        assert hashlib.sha256(data).hexdigest() == record["sha256"], record["path"]
    receipt = json.loads((ROOT / "data/catalogs/hyg-v41-bright.tsv.json").read_text(encoding="utf-8"))
    assert receipt["source_git_blob_sha1"] == "ba2dec4eb0f6768914c7fc1051258100214ddf84"
    assert receipt["source_sha256"] == "d9f69fd86bbf90a4e4d52b4c5c53eacfa6dfc0bfdef85bfd94f095e0bebe4ebd"
    catalog = ROOT / "data/catalogs/hyg-v41-bright.tsv"
    assert hashlib.sha256(catalog.read_bytes()).hexdigest() == receipt["output_sha256"]
    rows = list(csv.DictReader(catalog.open(encoding="utf-8"), delimiter="\t"))
    assert len(rows) == receipt["rows"] == 8920
    assert receipt["excluded"] == {"faint": 110705, "solar_reference": 1}
    assert receipt["license"] == "CC-BY-SA-4.0"
    assert {"Sirius", "Vega", "Arcturus", "Polaris"}.issubset({r["name"] for r in rows})
    source_checks = []
    if args.source:
        spec = importlib.util.spec_from_file_location("hyg_importer", ROOT / "tools/import_villa_hyg.py")
        importer = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(importer)
        with args.source.open("rb") as stream:
            data = stream.read(importer.SIZE + 1)
        normalized, regenerated = importer.normalize(data)
        assert normalized == catalog.read_bytes()
        assert regenerated == receipt
        for row in csv.DictReader(io.StringIO(data.decode("utf-8-sig"))):
            if row["proper"] not in {"Sirius", "Vega", "Arcturus", "Polaris"}:
                continue
            ra, dec = math.radians(float(row["ra"]) * 15), math.radians(float(row["dec"]))
            east = [-math.sin(ra), math.cos(ra), 0.0]
            north = [-math.cos(ra)*math.sin(dec), -math.sin(ra)*math.sin(dec), math.cos(dec)]
            velocity = [float(row[k]) for k in ("vx", "vy", "vz")]
            angular_rates = [math.degrees(sum(v*u for v, u in zip(velocity, direction)) / float(row["dist"])) * 3_600_000 for direction in (east, north)]
            errors = [abs(angular_rates[i] - float(row[k])) for i, k in enumerate(("pmra", "pmdec"))]
            # Full CSV velocities are rounded to 1e-8 pc/year. This is an internal
            # catalog consistency check, not an independent observation.
            assert max(errors) < 0.5, (row["proper"], errors)
            source_checks.append({"name": row["proper"], "pmra_cosdec_consistency_error_mas_yr": errors[0], "pmdec_consistency_error_mas_yr": errors[1]})
        assert len(source_checks) == 4
    print(json.dumps({"catalog_rows": len(rows), "preserved_files": len(reference["preserved_files"]), "license": receipt["license"], "source_checks": source_checks, "status": "verified"}, sort_keys=True))


if __name__ == "__main__":
    main()
