"""Verify preserved independent numerical-reference fixture bytes, offline."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
manifest = json.loads(
    (ROOT / "tests/fixtures/villa-celestial/manifest.json").read_text(encoding="utf-8")
)
assert manifest["reference"]["commit"] == "9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3"
for entry in manifest["fixture_files"]:
    payload = (ROOT / entry["path"]).read_bytes()
    assert len(payload) == entry["bytes"], entry["path"]
    assert hashlib.sha256(payload).hexdigest() == entry["sha256"], entry["path"]
rows = [
    r for r in (ROOT / "tests/fixtures/villa-celestial/coordinates.csv")
    .read_text(encoding="utf-8").splitlines()
    if r and not r.startswith("#")
]
assert len(rows) == manifest["coordinate_cases"] == 24
assert sum(r.startswith("galactic,") for r in rows) == 12
assert sum(r.startswith("ecliptic,") for r in rows) == 12
print("Verified ERFA source pin, license and 24 preserved celestial reference cases")
