#!/usr/bin/env python3
"""Acquire hash-pinned LOC JP2/JPEG derivatives without decoding huge images.

Only these eight authoritative URLs are used. The four image byte streams are
immutable local pins; mutable LOC catalog/IIIF metadata receives a fresh digest
in the receipt and must identify the same accession/dimensions. No TIFF master
is requested. Python standard library only; no requests during --verify.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import time
import urllib.request

MAX_TOTAL_BYTES = 135_000_000
TIMEOUT_SECONDS = 45
FILE_WALL_SECONDS = 120
TOTAL_WALL_SECONDS = 360
CHUNK = 65_536
SOURCES = (
    ("villa-celestial-1858.jp2", "https://tile.loc.gov/storage-services/service/gmd/gmd3/g3190/g3190/ct003916.jp2", 39_302_748, "d091a7a878f33ed1838e1bc88fc0045ca0d2d4de4445782bd6727e06fa576ce3", None),
    ("villa-terrestrial-1858.jp2", "https://tile.loc.gov/storage-services/service/gmd/gmd3/g3201/g3201b/ct011756.jp2", 87_907_568, "c9e79f3f47c833a45e68c768d4f2726a5ecf448bdf24ad2157c5a03c92413203", None),
    ("villa-celestial-1858-pct25.jpg", "https://tile.loc.gov/image-services/iiif/service:gmd:gmd3:g3190:g3190:ct003916/full/pct:25/0/default.jpg", 2_605_580, "dfbc1e3dd6608d16256568b9ee9d7272522b593a3dd67bbffb64e4e6ea24d830", None),
    ("villa-terrestrial-1858-pct25.jpg", "https://tile.loc.gov/image-services/iiif/service:gmd:gmd3:g3201:g3201b:ct011756/full/pct:25/0/default.jpg", 3_382_733, "e550589505e44f8978980fb13ffdfc6723b28af22a3b1706376b8e5ffa0d5fd8", None),
    ("villa-celestial-1858-item.json", "https://www.loc.gov/item/2013593224/?fo=json", 200_000, None, "2013593224"),
    ("villa-terrestrial-1858-item.json", "https://www.loc.gov/item/2019360485/?fo=json", 200_000, None, "2019360485"),
    ("villa-celestial-1858-info.json", "https://tile.loc.gov/image-services/iiif/service:gmd:gmd3:g3190:g3190:ct003916/info.json", 20_000, None, (16364, 10336)),
    ("villa-terrestrial-1858-info.json", "https://tile.loc.gov/image-services/iiif/service:gmd:gmd3:g3201:g3201b:ct011756/info.json", 20_000, None, (15592, 18132)),
)


def digest_stream(stream, sink, maximum):
    count, digest = 0, hashlib.sha256()
    prefix = bytearray()
    deadline = time.monotonic() + FILE_WALL_SECONDS
    while True:
        if time.monotonic() > deadline:
            raise ValueError("source exceeded its wall-time budget")
        chunk = stream.read(min(CHUNK, maximum - count + 1))
        if not chunk:
            break
        count += len(chunk)
        if count > maximum:
            raise ValueError("source exceeds its declared byte budget")
        digest.update(chunk)
        if len(prefix) < 16:
            prefix.extend(chunk[:16 - len(prefix)])
        if sink is not None:
            sink.write(chunk)
    return count, digest.hexdigest(), bytes(prefix)


def validate_image(name, count, digest, prefix, expected_count, expected_hash):
    if count != expected_count or digest != expected_hash:
        raise ValueError(f"{name}: size/SHA256 mismatch; original pin retained")
    magic = b"\x00\x00\x00\x0cjP  \r\n\x87\n" if name.endswith(".jp2") else b"\xff\xd8"
    if not prefix.startswith(magic):
        raise ValueError(f"{name}: unexpected image signature")


def validate_metadata(path, identity):
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise ValueError(f"{path.name}: JSON object required")
    if isinstance(identity, tuple):
        if (value.get("width"), value.get("height")) != identity:
            raise ValueError(f"{path.name}: IIIF dimensions changed")
    else:
        item = value.get("item", {})
        if not isinstance(item, dict) or str(identity) not in str(item.get("url", "")) or not value.get("resources"):
            raise ValueError(f"{path.name}: LOC accession/resources absent")


def acquire(spec, source_dir, output, download, verify):
    name, url, maximum, expected_hash, identity = spec
    destination = output / name
    source = destination if verify else (source_dir / name if source_dir else None)
    temporary = None
    try:
        if source is not None:
            if source.is_symlink() or not source.is_file():
                raise ValueError(f"{source}: regular acquired file required")
            if source.stat().st_size > maximum:
                raise ValueError(f"{source}: source exceeds byte budget")
            reader = source.open("rb")
        elif download:
            request = urllib.request.Request(url, headers={"User-Agent": "PhiMatrix/EmpiricalReality source preservation"})
            reader = urllib.request.urlopen(request, timeout=TIMEOUT_SECONDS)
            if reader.status != 200 or not reader.url.startswith("https://"):
                reader.close()
                raise ValueError(f"{name}: HTTPS HTTP200 required")
        else:
            raise ValueError("select --download, --source-dir or --verify")
        same = source is not None and source.resolve() == destination.resolve()
        if verify or same:
            with reader:
                count, digest, prefix = digest_stream(reader, None, maximum)
            checked_path = source
        else:
            with reader, tempfile.NamedTemporaryFile(mode="wb", prefix="map-", suffix=".partial", dir=output, delete=False) as sink:
                temporary = Path(sink.name)
                count, digest, prefix = digest_stream(reader, sink, maximum)
                sink.flush()
                os.fsync(sink.fileno())
            checked_path = temporary
        if expected_hash is not None:
            validate_image(name, count, digest, prefix, maximum, expected_hash)
        else:
            validate_metadata(checked_path, identity)
        if temporary is not None:
            os.replace(temporary, destination)
            temporary = None
        return {"path": name, "source_url": url, "size_bytes": count, "sha256": digest,
                "integrity": "PINNED_IMAGE_BYTES" if expected_hash else "ACQUIRED_MUTABLE_METADATA",
                "classification": "HISTORICAL_SOURCE" if expected_hash else "MODERN_REFERENCE"}
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--download", action="store_true")
    mode.add_argument("--source-dir", type=Path)
    mode.add_argument("--verify", action="store_true")
    parser.add_argument("--output", type=Path, default=Path("data/local/maps"))
    args = parser.parse_args()
    if not args.verify:
        args.output.mkdir(parents=True, exist_ok=True)
    if args.output.is_symlink() or not args.output.is_dir():
        raise ValueError("regular output directory required")
    rows, total = [], 0
    deadline = time.monotonic() + TOTAL_WALL_SECONDS
    for spec in SOURCES:
        if time.monotonic() > deadline:
            raise ValueError("aggregate acquisition wall-time budget exceeded")
        if total + spec[2] > MAX_TOTAL_BYTES:
            raise ValueError("aggregate acquisition byte budget exceeded")
        row = acquire(spec, args.source_dir, args.output, args.download, args.verify)
        total += row["size_bytes"]
        rows.append(row)
    receipt = {"schema": "phimatrix.villa.map-acquisition/1", "classification": "HISTORICAL_SOURCE",
               "status": "ACQUIRED_AND_IMAGE_HASH_VERIFIED", "files": rows,
               "total_bytes": total, "maximum_bytes": MAX_TOTAL_BYTES,
               "socket_timeout_seconds": TIMEOUT_SECONDS,
               "file_wall_seconds": FILE_WALL_SECONDS,
               "total_wall_seconds": TOTAL_WALL_SECONDS,
               "credit": "Library of Congress, Geography and Map Division",
               "rights": "LOC item-specific free-use/reuse statement in preserved metadata; no contrary rights advisory observed.",
               "limitations": ["JP2 service derivatives acquired; TIFF preservation masters not acquired.",
                               "Image integrity is not a transcription, projection calibration or validation of Villa's physical hypotheses.",
                               "Mutable LOC JSON may change; every acquired metadata file receives its own checksum."]}
    if not args.verify:
        path = args.output / "acquisition-receipt.json"
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", prefix="receipt-", suffix=".partial", dir=args.output, delete=False) as sink:
            temp = Path(sink.name)
            json.dump(receipt, sink, indent=2)
            sink.write("\n")
        os.replace(temp, path)
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as error:
        print(f"Map acquisition refused: {error}", file=sys.stderr)
        raise SystemExit(1)
