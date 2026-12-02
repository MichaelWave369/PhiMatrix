# Villa archival map acquisition

The original historical artwork remains unchanged in `web/villa/assets/`.
Higher-resolution official Library of Congress service derivatives are acquired
separately into the gitignored `data/local/maps/` directory:

```sh
python tools/import_villa_maps.py --download --output data/local/maps
python tools/import_villa_maps.py --verify --output data/local/maps
```

For an existing acquired directory, use `--source-dir /path/to/maps` instead of
`--download`. All eight filenames must match the source table in the importer.
The importer strictly checks all four image sizes/SHA-256 values, verifies JP2 or
JPEG signatures, validates accession/dimensions in the four metadata files,
and atomically writes each accepted file. It does not decode full images or
modify the browser artwork. `--verify` is read-only and makes no network requests.

| Source | Acquired full-resolution derivative | Pixels | Bytes |
| --- | --- | --- | --- |
| V01 terrestrial | `villa-terrestrial-1858.jp2` | 15592 × 18132 | 87907568 |
| V02 celestial | `villa-celestial-1858.jp2` | 16364 × 10336 | 39302748 |

Both official 25% JPEG derivatives and LOC item/IIIF JSON are also retained.
Total observed acquisition: **133289828 bytes**; importer ceiling: 135000000
bytes; per-connection socket timeout: 45 seconds. File/aggregate wall budgets are
120/360 seconds, checked between chunk reads/files respectively (a blocked read
can add at most one socket timeout to a file budget). Byte streams are copied in
64 KiB chunks. No 507 MB/848 MB TIFF master is requested. JP2s are full-resolution
service derivatives; they are not the preservation TIFF masters.

These files are `HISTORICAL_SOURCE`, not calibrated observations or evidence of
a physical theory. Source integrity does not establish the projection, meridian,
interpretation of a legend, or truth of Villa's hypotheses. Transcriptions and
calibration require separate inspected regions, measurements and uncertainty.

Credit: **Library of Congress, Geography and Map Division**. The item-specific
LOC rights statement permits use/reuse unless a contrary advisory is present;
none was observed in these acquired records. Preserve this attribution and the
metadata with redistributed derivatives. Engine code remains MIT.

Full source URLs, cryptographic image pins, acquired metadata snapshot hashes,
local verification and tamper-control receipts are in
`docs/renaissance/evidence/map-acquisition.json`. Catalog metadata can change;
fresh metadata receives a new digest and must identify the same item and image
dimensions. The four image pins are never silently updated.

Large JP2 images require care when viewing: the terrestrial image has 282714144
pixels. Prefer the official pct25 JPEGs or a verified JP2 reduced decode for
interactive inspection. The importer itself performs no pixel allocation.
