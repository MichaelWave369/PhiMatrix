"""SPARC 2016 official MRT pair candidate importer; never confers source authenticity."""
import argparse
import hashlib
import json
import math
import pathlib
import re
import sys
from collections import Counter, defaultdict

CAP=2_000_000
NAME=re.compile(r"[A-Za-z0-9][A-Za-z0-9+-]{0,10}")
SOURCE="https://astroweb.cwru.edu/SPARC/"
TABLES=("SPARC_Lelli2016c.mrt","MassModels_Lelli2016c.mrt")
def require(ok,message):
    if not ok:
        raise ValueError(message)
def read(path):
    with path.open("rb") as f:
        data=f.read(CAP+1)
    require(0<len(data)<=CAP,"input byte budget")
    return data
def rows(raw,title):
    require(0<len(raw)<=CAP,"input byte budget")
    lines=raw.decode("ascii").splitlines()
    require(title in lines[:10],"incorrect MRT table identity")
    separators=[i for i,s in enumerate(lines) if len(s.strip())>=60 and set(s.strip())=={"-"}]
    require(bool(separators),"MRT header separator missing")
    result=lines[separators[-1]+1:]
    require(bool(result) and all(s.strip() for s in result),"empty or blank data row")
    require(len(result)<=10000,"row budget")
    return result
def name(s):
    require(NAME.fullmatch(s) is not None,"invalid galaxy ID: "+s)
    return s
def num(s):
    v=float(s)
    require(math.isfinite(v) and abs(v)<=1e8,"nonfinite/out-of-range value")
    return v
def sample(raw):
    out={}
    for line in rows(raw,"Table: Galaxy Sample"):
        require(len(line)>=99 and len(line)<=113,"sample width")
        g=name(line[:11].strip())
        require(g not in out,"duplicate sample galaxy: "+g)
        d,ed,inc,einc=map(num,(line[13:19],line[19:24],line[26:30],line[30:34]))
        q=int(line[96:99])
        require(d>0 and ed>=0 and 0<=inc<=90 and einc>=0 and q in (1,2,3),"invalid sample metadata")
        out[g]={"distance_mpc":d,"distance_error_mpc":ed,"inclination_deg":inc,"inclination_error_deg":einc,"quality":q,"references":line[99:].strip()}
    return out
def mass(raw):
    out=defaultdict(list)
    for line in rows(raw,"Table: Mass Models"):
        parts=line.split()
        require(len(parts)==10,"mass model column count")
        g=name(parts[0])
        d,r,v,e,gas,disk,bul,sbd,sbb=map(num,parts[1:])
        require(d>0 and r>0 and v>=0 and e>=0 and sbd>=0 and sbb>=0,"invalid mass-model values")
        prior=out[g]
        require(not prior or r>prior[-1]["radius_kpc"],"duplicate or unsorted radius: "+g)
        require(not prior or d==prior[0]["assumed_distance_mpc"],"inconsistent mass-model distance: "+g)
        require(len(prior)<512,"galaxy row budget")
        prior.append(dict(assumed_distance_mpc=d,radius_kpc=r,vobs_km_s=v,err_vobs_km_s=e,vgas_km_s=gas,vdisk_km_s=disk,vbul_km_s=bul,sbdisk_lsun_pc2=sbd,sbbul_lsun_pc2=sbb))
    return dict(out)
def digest(raw):
    return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}
def ingest(a,b,expected=175,classification="UNVERIFIED_CANDIDATE"):
    meta=sample(a); curves=mass(b)
    require(len(meta)==len(curves)==expected,"unexpected galaxy count")
    require(set(meta)==set(curves),"sample/mass-model galaxy IDs differ")
    galaxies=[]
    quality=Counter()
    flags=Counter()
    for g in sorted(meta):
        m=meta[g]; rr=curves[g]; reasons=[]
        quality[str(m["quality"])]+=1
        if m["quality"]==3:reasons.append("LOW_QUALITY")
        if m["inclination_deg"]<30:reasons.append("LOW_INCLINATION")
        if any(row["err_vobs_km_s"]==0 for row in rr):reasons.append("ZERO_VELOCITY_ERROR")
        if any(row["vobs_km_s"]==0 for row in rr):reasons.append("ZERO_OBSERVED_VELOCITY")
        if abs(rr[0]["assumed_distance_mpc"]-m["distance_mpc"])>0.011:reasons.append("DISTANCE_MISMATCH")
        flags.update(reasons)
        galaxies.append({"id":g,"metadata":m,"flags":reasons,"rows":rr})
    return {"schema":"phimatrix.sparc-candidate/1","classification":classification,"source_authenticity":"NOT_ESTABLISHED","redistribution":"REVIEW_REQUIRED","source_url":SOURCE,"inputs":{TABLES[0]:digest(a),TABLES[1]:digest(b)},"summary":{"galaxies":len(galaxies),"rows":sum(len(g["rows"]) for g in galaxies),"quality_counts":dict(quality),"flag_counts":dict(flags),"excluded_galaxies":0,"excluded_rows":0},"galaxies":galaxies}
def self_test():
    # Constructed artificial fixtures, NOT SPARC observations.
    def header(t):return "Table: "+t+"\n"+"-"*80+"\n"
    def srow(g,d,inc,q):
        return f"{g:>11}{10:2d}{d:6.2f}{.2:5.2f}{2:2d}{inc:4.1f}{5:4.1f}"+" "*62+f"{q:3d}"+" Synthetic"
    a=(header("Galaxy Sample")+srow("TestA",4,25,3)+"\n"+srow("TestB",8,65,1)+"\n").encode()
    b=(header("Mass Models")+"TestA 4 1 15 2 -3 8 0 20 0\nTestA 4 2 20 0 4 9 0 10 0\nTestB 8 1 30 3 5 10 0 1 0\n").encode()
    d=ingest(a,b,2,"MANUFACTURED_TEST")
    assert d==ingest(a,b,2,"MANUFACTURED_TEST")
    assert d["summary"]["rows"]==3 and d["summary"]["excluded_rows"]==0
    assert d["galaxies"][0]["rows"][0]["vgas_km_s"]==-3
    assert d["galaxies"][0]["flags"]==["LOW_QUALITY","LOW_INCLINATION","ZERO_VELOCITY_ERROR"]
    def rejected(x,y,n=2):
        try:ingest(x,y,n)
        except ValueError:return
        raise AssertionError("expected rejection")
    rejected(a,b,175)
    rejected(a,b.replace(b"TestB",b"TestC"))
    rejected(a,b.replace(b"4 2 20",b"4 1 20"))
    rejected(a,b.replace(b"4 2 20",b"5 2 20"))
    rejected(a,b.replace(b"15 2 -3",b"15 -2 -3"))
    rejected(a,b.replace(b"15 2 -3",b"NaN 2 -3"))
    rejected(a,b.replace(b"15 2 -3",b"15 2"))
    rejected(a.replace(b"Galaxy Sample",b"Other"),b)
    rejected(a+srow("TestA",4,25,3).encode()+b"\n",b)
    print("SPARC manufactured importer checks: signed components, all flags retained, replay, nine rejections")
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--self-test",action="store_true")
    p.add_argument("--sample",type=pathlib.Path)
    p.add_argument("--mass-models",type=pathlib.Path)
    args=p.parse_args()
    if args.self_test:
        require(args.sample is None and args.mass_models is None,"self-test takes no files")
        self_test()
    else:
        require(args.sample is not None and args.mass_models is not None,"both official MRT files required")
        print(json.dumps(ingest(read(args.sample),read(args.mass_models)),sort_keys=True,separators=(",",":"),allow_nan=False))
if __name__=="__main__":
    try:main()
    except (ValueError,OSError,UnicodeError) as exc:
        print(str(exc),file=sys.stderr);sys.exit(2)
