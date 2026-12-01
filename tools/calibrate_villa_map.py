#!/usr/bin/env python3
"""Compare south-polar projection hypotheses against explicitly measured map control points."""
import argparse
import hashlib
import json
import math
from pathlib import Path

MODELS = ("equidistant", "stereographic", "equal_area", "orthographic")
MAX_BYTES = 1024 * 1024

def radius(model, lat):
    c = math.radians(lat + 90)
    if model == "equidistant": return c
    if model == "stereographic":
        if lat >= 89.9: raise ValueError("stereographic antipode")
        return 2 * math.tan(c / 2)
    if model == "equal_area": return 2 * math.sin(c / 2)
    if model == "orthographic":
        if lat > 0: raise ValueError("orthographic far hemisphere")
        return math.sin(c)
    raise ValueError("unknown model")

def points(rows, width, height):
    if not isinstance(rows, list) or not 3 <= len(rows) <= 500:
        raise ValueError("require 3–500 points per split")
    seen = set()
    for p in rows:
        if set(p) != {"id","lat","lon","x","y"} or not isinstance(p["id"], str) or not p["id"] or p["id"] in seen:
            raise ValueError("invalid or duplicate point ID")
        seen.add(p["id"])
        for k in ("lat","lon","x","y"):
            if type(p[k]) not in (int,float) or not math.isfinite(p[k]): raise ValueError("invalid coordinate")
        if not (-90 <= p["lat"] <= 90 and -180 <= p["lon"] <= 180 and 0 <= p["x"] < width and 0 <= p["y"] < height):
            raise ValueError("coordinate out of range")
    if len({(p["lat"],p["lon"]) for p in rows}) != len(rows):
        raise ValueError("duplicate geographic coordinate")
    return seen

def fit_model(model, train, holdout, cx, cy, handedness):
    def uv(p):
        r=radius(model,p["lat"]); a=math.radians(p["lon"])*handedness
        return r*math.sin(a),-r*math.cos(a)
    # Fixed, independently measured center. Fit one uniform scale and one rotation.
    den=dot=cross=0.
    for p in train:
        u,v=uv(p); x,y=p["x"]-cx,p["y"]-cy
        den+=u*u+v*v; dot+=u*x+v*y; cross+=u*y-v*x
    if den < 1e-12: raise ValueError("degenerate training radii")
    a,b=dot/den,cross/den
    scale=math.hypot(a,b)
    if scale < 1e-12: raise ValueError("degenerate fitted scale")
    def residuals(rows):
        result=[]
        for p in rows:
            u,v=uv(p); x=cx+a*u-b*v; y=cy+b*u+a*v
            result.append({"id":p["id"],"dx_px":x-p["x"],"dy_px":y-p["y"],"error_px":math.hypot(x-p["x"],y-p["y"])})
        return {"rmse_px":math.sqrt(sum(p["error_px"]**2 for p in result)/len(result)), "points":result}
    return {"model":model,"handedness":handedness,"scale_px":scale,"rotation_image_deg":math.degrees(math.atan2(b,a)),"train":residuals(train),"holdout":residuals(holdout)}

def compare(spec):
    if spec.get("schema") != "phimatrix.villa.calibration/1": raise ValueError("unknown schema")
    if spec.get("classification") not in ("SYNTHETIC","MEASURED_UNVERIFIED"): raise ValueError("unsupported classification")
    digest=spec["image_sha256"]
    if not isinstance(digest,str) or len(digest)!=64 or any(c not in "0123456789abcdef" for c in digest): raise ValueError("invalid image digest")
    w,h=spec["image_dimensions"]; cx,cy=spec["center_pixels"]
    if not all(type(n) is int and 1<=n<=100000 for n in (w,h)) or not all(type(n) in (int,float) and math.isfinite(n) for n in (cx,cy)) or not (0<=cx<w and 0<=cy<h): raise ValueError("invalid image geometry")
    train,holdout=spec["train"],spec["holdout"]
    if points(train,w,h)&points(holdout,w,h): raise ValueError("point IDs overlap")
    if {(p["lat"],p["lon"]) for p in train}&{(p["lat"],p["lon"]) for p in holdout}: raise ValueError("geographic controls overlap")
    # Longitude must span more than one direction and latitude more than one ring.
    if len({p["lat"] for p in train})<2 or len({p["lon"] for p in train})<2: raise ValueError("insufficient training diversity")
    candidates=[]; rejected=[]
    for model in MODELS:
        for handedness in (-1,1):
            try: candidates.append(fit_model(model,train,holdout,cx,cy,handedness))
            except ValueError as e: rejected.append({"model":model,"handedness":handedness,"reason":str(e)})
    if not candidates: raise ValueError("no valid candidate")
    return {"schema":"phimatrix.villa.calibration-result/1","classification":spec["classification"],"image_sha256":digest,"source_id":spec["source_id"],"candidates":sorted(candidates,key=lambda x:(x["train"]["rmse_px"],x["model"],x["handedness"])),"rejected":rejected,"interpretation":"rank by training residual only; holdout is diagnostic; not historical proof"}

def self_test():
    def row(i,lat,lon):
        r=radius("equidistant",lat)*50; angle=math.radians(lon)+0.3
        return {"id":str(i),"lat":lat,"lon":lon,"x":500+r*math.sin(angle),"y":500-r*math.cos(angle)}
    spec={"schema":"phimatrix.villa.calibration/1","classification":"SYNTHETIC","image_sha256":"0"*64,"source_id":"synthetic","image_dimensions":[1000,1000],"center_pixels":[500,500],"train":[row(1,-60,0),row(2,-20,90),row(3,30,-90),row(4,45,170)],"holdout":[row(5,-45,-90),row(6,10,30),row(7,60,140)]}
    out=compare(spec); best=out["candidates"][0]
    assert best["model"]=="equidistant" and best["handedness"]==1
    assert best["train"]["rmse_px"]<1e-9 and best["holdout"]["rmse_px"]<1e-9
    assert abs(best["scale_px"]-50)<1e-9
    assert any(x["model"]=="orthographic" for x in out["rejected"])
    spec["holdout"][0]=spec["train"][0]
    try: compare(spec)
    except ValueError: pass
    else: raise AssertionError("overlap accepted")
    print("synthetic calibration checks passed")

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--self-test",action="store_true")
    p.add_argument("--controls",type=Path)
    p.add_argument("--image",type=Path)
    args=p.parse_args()
    if args.self_test:
        self_test(); return
    if not args.controls or not args.image: p.error("provide --controls and --image")
    with args.controls.open("rb") as f: raw=f.read(MAX_BYTES+1)
    if len(raw)>MAX_BYTES: raise ValueError("control file too large")
    spec=json.loads(raw)
    digest=hashlib.sha256()
    with args.image.open("rb") as f:
        for chunk in iter(lambda:f.read(1024*1024),b""): digest.update(chunk)
    if digest.hexdigest()!=spec["image_sha256"]: raise ValueError("image hash mismatch")
    print(json.dumps(compare(spec),indent=2,allow_nan=False))

if __name__=="__main__": main()
