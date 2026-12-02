"""Replay the retained real latitude-ring comparison; do not certify georeferencing."""
import copy
import hashlib
import json
import math
from pathlib import Path
from calibrate_villa_radius import compare

root = Path(__file__).resolve().parents[1]
base = root / "docs/renaissance/evidence"
controls = json.loads((base / "map-calibration-real-controls.json").read_text())
expected = json.loads((base / "map-calibration-real-results.json").read_text())
actual = compare(controls)
sensitivity = expected.pop("measurement_sensitivity")


def same(a, b):
    if isinstance(a, dict):
        assert a.keys() == b.keys()
        for key in a: same(a[key], b[key])
    elif isinstance(a, list):
        assert len(a) == len(b)
        for x, y in zip(a, b): same(x, y)
    elif type(a) is float:
        assert math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-8), (a, b)
    else:
        assert a == b, (a, b)


same(actual, expected)
bound = 2 * math.sqrt(2) * controls["point_measurement_uncertainty_px"]
assert math.isclose(bound, sensitivity["maximum_radial_perturbation_px"], abs_tol=1e-12)
for candidate in actual["candidates"]:
    lower = max(0., candidate["train"]["rmse_px"] - bound)
    assert math.isclose(lower, sensitivity["minimum_possible_training_rmse_under_stated_bounds_px"][candidate["model"]], abs_tol=1e-9)
source = json.loads((base / "map-calibration-real-source.json").read_text())
assert hashlib.sha256((root / source["derivative_path"]).read_bytes()).hexdigest() == source["derivative_sha256"]
mutants = [
    "overlap", "renamed_training_as_holdout", "nonfinite", "outside_image",
    "outside_center", "invalid_dimensions", "invalid_digest",
    "synthetic_classification", "missing_classification", "insufficient_diversity",
    "overlapping_latitude_rings",
]
for mutant in mutants:
    bad = copy.deepcopy(controls)
    if mutant == "overlap": bad["holdout"][0] = bad["train"][0]
    elif mutant == "renamed_training_as_holdout":
        bad["holdout"] = [{**p, "id": "holdout_copy_" + str(i)} for i, p in enumerate(bad["train"])]
    elif mutant == "nonfinite": bad["train"][0]["x"] = float("nan")
    elif mutant == "outside_image": bad["train"][0]["x"] = -100
    elif mutant == "outside_center": bad["center_pixels"][1] = bad["image_dimensions"][1]
    elif mutant == "invalid_dimensions": bad["image_dimensions"][0] = True
    elif mutant == "invalid_digest": bad["image_sha256"] = "not-a-checksum"
    elif mutant == "synthetic_classification": bad["classification"] = "SYNTHETIC"
    elif mutant == "missing_classification": del bad["classification"]
    elif mutant == "insufficient_diversity":
        for p in bad["train"]: p["latitude_deg"] = -60
    elif mutant == "overlapping_latitude_rings":
        bad["holdout"][0]["latitude_deg"] = bad["train"][0]["latitude_deg"]
    try:
        compare(bad)
    except ValueError:
        pass
    else:
        raise AssertionError(mutant)
print(f"Real radial train/holdout comparison replayed; excerpt checksum and {len(mutants)} invalid controls verified. Full source images verified separately by import_villa_maps.py.")
