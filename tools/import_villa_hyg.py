#!/usr/bin/env python3
"""Normalize a pinned HYG v4.1 file; no network at import time unless explicitly requested."""
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path
import urllib.request

REV = "c7f7f883fe678cc7680169a50ccd7dcc49b060ce"
BLOB = "ba2dec4eb0f6768914c7fc1051258100214ddf84"
SIZE = 33932548
URL = f"https://raw.githubusercontent.com/astronexus/HYG-Database/{REV}/hyg/CURRENT/hygdata_v41.csv"
HEADER = ["id","name","ra_deg","dec_deg","pm_ra_cosdec_mas_yr","pm_dec_mas_yr","mag","constellation"]

def normalize(data):
    digest = hashlib.sha1(f"blob {len(data)}\0".encode()+data).hexdigest()
    if len(data) != SIZE or digest != BLOB:
        raise ValueError("source bytes do not match pinned Git blob")
    rows, dropped, seen = [], {}, set()
    def drop(reason):
        dropped[reason] = dropped.get(reason,0)+1
    reader = csv.DictReader(io.StringIO(data.decode("utf-8-sig"),newline=""))
    required = {"id","proper","ra","dec","pmra","pmdec","mag","con"}
    if not required.issubset(reader.fieldnames or []):
        raise ValueError("unexpected upstream columns")
    for row in reader:
        try:
            ident = int(row["id"])
            if ident in seen: raise RuntimeError("duplicate upstream ID")
            seen.add(ident)
            if ident == 0: drop("solar_reference"); continue
            mag = float(row["mag"])
            if not math.isfinite(mag): raise ValueError()
            if mag > 6.5: drop("faint"); continue
            ra,dec,pmra,pmdec = [float(row[k]) for k in ("ra","dec","pmra","pmdec")]
            if not all(map(math.isfinite,(ra,dec,pmra,pmdec))): raise ValueError()
            con = row["con"]
            name = row["proper"]
            if not (0 < ident <= 2**32-1 and 0 <= ra < 24 and -90 < dec < 90 and -10 <= mag <= 6.5 and abs(pmra)<=100000 and abs(pmdec)<=100000 and abs(pmra)!=9999.99 and abs(pmdec)!=9999.99 and len(con)==3 and con.isascii() and con.isalpha() and len(name.encode())<=160 and not any(ord(c)<32 or 127<=ord(c)<=159 for c in name)):
                raise ValueError()
            rows.append((ident,name,ra*15,dec,pmra,pmdec,mag,con))
        except (ValueError,TypeError,KeyError):
            drop("invalid_or_missing")
    if not 0 < len(rows) <= 20000:
        raise ValueError("unexpected normalized catalog size")
    out = io.StringIO(newline="")
    # TSV fields have no tabs or newlines; quotes are literal, not CSV quoting.
    out.write("\t".join(HEADER)+"\n")
    for row in sorted(rows): out.write("\t".join(map(str,row))+"\n")
    normalized=out.getvalue().encode("utf-8")
    if len(normalized)>4*1024*1024: raise ValueError("normalized catalog exceeds reader limit")
    return normalized, {"source_url":URL,"source_revision":REV,"source_git_blob_sha1":BLOB,"source_sha256":hashlib.sha256(data).hexdigest(),"output_sha256":hashlib.sha256(normalized).hexdigest(),"rows":len(rows),"excluded":dropped,"license":"CC-BY-SA-4.0","attribution":"David Nash / Astronexus HYG v4.1","frame":"epoch/equinox J2000; treated as mean J2000 approximation; pmra treated as mu_alpha*cos(dec)","transform":"mag <= 6.5; RA hours to degrees; selected fields; sorted ID; excluded invalid rows and Sun"}
def main():
    p=argparse.ArgumentParser()
    source=p.add_mutually_exclusive_group(required=True)
    source.add_argument("--source",type=Path)
    source.add_argument("--download",action="store_true")
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    if a.download:
        with urllib.request.urlopen(URL,timeout=60) as f: data=f.read(SIZE+1)
    else:
        with a.source.open("rb") as f: data=f.read(SIZE+1)
    out,receipt=normalize(data)
    a.output.parent.mkdir(parents=True,exist_ok=True)
    a.output.write_bytes(out)
    a.output.with_suffix(a.output.suffix+".json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n",encoding="utf-8")
    print(json.dumps(receipt,sort_keys=True))
if __name__=="__main__": main()
