#!/usr/bin/env python3
"""Bounded 1D radial-hypothesis comparison, never a 2D georeferencing claim."""
import argparse
import hashlib
import json
import math
from pathlib import Path
from calibrate_villa_map import MODELS, radius


def compare(spec):
    if not isinstance(spec, dict) or spec.get("schema") != "phimatrix.villa.radial-controls/1":
        raise ValueError("unknown radial control schema")
    # This schema is reserved for measured-but-unverified source-image controls.
    # Manufactured projection checks use the separate calibration self-test.
    if spec.get("classification") != "MEASURED_UNVERIFIED":
        raise ValueError("radial controls must declare MEASURED_UNVERIFIED")
    digest = spec.get("image_sha256")
    if not isinstance(digest, str) or len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
        raise ValueError("invalid image digest")
    dimensions = spec.get("image_dimensions")
    if not isinstance(dimensions, list) or len(dimensions) != 2 or any(type(n) is not int or not 1 <= n <= 100000 for n in dimensions):
        raise ValueError("invalid image dimensions")
    width, height = dimensions
    center = spec["center_pixels"]
    if not isinstance(center, list) or len(center) != 2 or any(type(x) not in (int, float) or not math.isfinite(x) for x in center):
        raise ValueError("invalid measured center")
    if not (0 <= center[0] < width and 0 <= center[1] < height):
        raise ValueError("measured center outside image")
    splits = {name: spec[name] for name in ("train", "holdout")}
    seen_ids, seen_pixels = set(), set()
    split_latitudes = {}
    for name, rows in splits.items():
        if not isinstance(rows, list) or not 3 <= len(rows) <= 500:
            raise ValueError("require 3–500 controls per split")
        for point in rows:
            if not isinstance(point, dict) or set(point) != {"id", "latitude_deg", "x", "y"} or not isinstance(point["id"], str) or not point["id"]:
                raise ValueError("invalid radial control")
            if point["id"] in seen_ids:
                raise ValueError("overlapping control IDs")
            seen_ids.add(point["id"])
            if any(type(point[k]) not in (int, float) or not math.isfinite(point[k]) for k in ("latitude_deg", "x", "y")):
                raise ValueError("nonfinite radial control")
            if not -90 <= point["latitude_deg"] <= 90:
                raise ValueError("invalid latitude")
            if not (0 <= point["x"] < width and 0 <= point["y"] < height):
                raise ValueError("radial control outside image")
            pixel = (point["x"], point["y"])
            if pixel in seen_pixels:
                raise ValueError("duplicate measured pixel, even with a renamed control")
            seen_pixels.add(pixel)
        split_latitudes[name] = {p["latitude_deg"] for p in rows}
        if len(split_latitudes[name]) < 2:
            raise ValueError("insufficient latitude-ring diversity")
    # Hold out latitude rings as well as measurements: fitting and evaluating
    # the same radial predictor at renamed controls is not this split contract.
    if split_latitudes["train"] & split_latitudes["holdout"]:
        raise ValueError("latitude rings overlap between training and holdout")
    def measured(point):
        return math.hypot(point["x"] - center[0], point["y"] - center[1])
    candidates, rejected = [], []
    for model in MODELS:
        try:
            train = [(radius(model, p["latitude_deg"]), measured(p)) for p in spec["train"]]
            denominator = sum(r*r for r, _ in train)
            if denominator <= 0:
                raise ValueError("degenerate training radii")
            scale = sum(r*m for r, m in train) / denominator
            def residuals(rows):
                result = [{"id": p["id"], "latitude_deg": p["latitude_deg"],
                           "measured_radius_px": measured(p),
                           "predicted_radius_px": scale*radius(model, p["latitude_deg"]),
                           "residual_px": scale*radius(model, p["latitude_deg"])-measured(p)} for p in rows]
                return {"rmse_px": math.sqrt(sum(p["residual_px"]**2 for p in result)/len(result)),
                        "max_abs_residual_px": max(abs(p["residual_px"]) for p in result), "points": result}
            candidates.append({"model": model, "scale_px": scale, "train": residuals(spec["train"]),
                               "holdout": residuals(spec["holdout"])})
        except ValueError as error:
            rejected.append({"model": model, "reason": str(error)})
    if not candidates:
        raise ValueError("no supported radial candidate")
    return {"schema": "phimatrix.villa.radial-result/1", "classification": "MEASURED_UNVERIFIED",
            "source_id": spec["source_id"], "image_sha256": spec["image_sha256"],
            "candidates": sorted(candidates, key=lambda c: (c["train"]["rmse_px"], c["model"])),
            "rejected": rejected,
            "interpretation": "Uniform radial scale fitted on training controls only; holdout diagnostic; no 2D georeferencing, calibrated error distribution or historical projection proof."}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--controls", required=True, type=Path)
    parser.add_argument("--image", required=True, type=Path)
    args = parser.parse_args()
    with args.controls.open("rb") as source:
        raw = source.read(1024*1024 + 1)
    if len(raw) > 1024*1024:
        raise ValueError("controls too large")
    spec = json.loads(raw)
    sha = hashlib.sha256()
    with args.image.open("rb") as source:
        for chunk in iter(lambda: source.read(1024*1024), b""):
            sha.update(chunk)
    if sha.hexdigest() != spec["image_sha256"]:
        raise ValueError("source image hash mismatch")
    print(json.dumps(compare(spec), indent=2, allow_nan=False))


if __name__ == "__main__":
    main()
