#!/usr/bin/env python3
"""Verify preserved source bytes and traceable, separately labeled transcriptions."""
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
registry = json.loads((root / 'docs/renaissance/sources.json').read_text(encoding='utf-8'))
assert registry['schema'] == 'phimatrix.villa.sources/1'
ids = set()
checksums = 0
for source in registry['sources']:
    assert source['id'] not in ids
    ids.add(source['id'])
    assert source['url'].startswith('https://')
    assert source['rights'] and source['evidence_kind']
    for file in source['preserved_files']:
        if 'path' not in file:
            assert file['download_url'].startswith('https://') and len(file['sha256']) == 64
            continue
        path = root / file['path']
        assert path.is_file()
        assert path.stat().st_size == file['size_bytes']
        assert hashlib.sha256(path.read_bytes()).hexdigest() == file['sha256']
        checksums += 1
    for excerpt in source['transcriptions']:
        assert excerpt['classification'] == 'HISTORICAL_SOURCE'
        assert excerpt['text_original'] and excerpt['translation_en'] and excerpt['confidence']
        assert len(excerpt['region_pixels']) == 4 and len(excerpt['image_dimensions']) == 2
        x0, y0, x1, y1 = excerpt['region_pixels']
        w, h = excerpt['image_dimensions']
        assert 0 <= x0 < x1 <= w and 0 <= y0 < y1 <= h

manifest = json.loads((root / 'docs/renaissance/evidence/fixture-manifest.json').read_text(encoding='utf-8'))
for file in manifest['files']:
    path = root / file['path']
    assert path.stat().st_size == file['size_bytes']
    assert hashlib.sha256(path.read_bytes()).hexdigest() == file['sha256']
    checksums += 1
assert {'V01', 'V02', 'V03', 'V04', 'V05', 'V09', 'V21'} <= ids
print(json.dumps({'passed': True, 'source_records': len(ids), 'verified_file_checksums': checksums}))
