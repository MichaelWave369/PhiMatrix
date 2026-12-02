"""Bounded deterministic experiment receipts for the native cosmology reference CLIs."""
import argparse
import copy
import hashlib
import json
import math
import pathlib
import platform
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MANIFEST_SCHEMA = "phimatrix.empirical-experiment/1"
RECEIPT_SCHEMA = "phimatrix.empirical-receipt/1"
LIMIT = 2_000_000
MODELS = {
    "flat-flrw": ("cosmology", "phimatrix.flrw/1",
                  ("h0_km_s_mpc","omega_m0","omega_r0","redshift")),
    "curved-flrw": ("cosmology_curved", "phimatrix.flrw-curved/1",
                    ("h0_km_s_mpc","omega_m0","omega_r0","omega_k0","redshift")),
    "linear-growth": ("cosmology_growth", "phimatrix.linear-growth/1",
                      ("omega_m0","omega_k0","redshift")),
}
ID = re.compile(r"[a-z0-9][a-z0-9-]{0,79}")

def require(ok, reason):
    if not ok:
        raise ValueError(reason)

def unique(pairs):
    out = {}
    for key, value in pairs:
        require(key not in out, "duplicate JSON key")
        out[key] = value
    return out

def reject_constant(value):
    raise ValueError("nonfinite JSON constant: "+value)

def parse(raw):
    return json.loads(raw, object_pairs_hook=unique, parse_constant=reject_constant)

def read(path):
    with path.open("rb") as f:
        raw = f.read(LIMIT+1)
    require(len(raw)<=LIMIT, "JSON size budget")
    return parse(raw.decode("utf-8-sig"))

def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",",":"), ensure_ascii=True,
                      allow_nan=False).encode("ascii")

def sha(raw):
    return hashlib.sha256(raw).hexdigest()

def fingerprint(path):
    h = hashlib.sha256()
    size = 0
    with path.open("rb") as f:
        while True:
            block = f.read(65536)
            if not block:
                break
            size += len(block)
            require(size<=128_000_000, "native executable size budget")
            h.update(block)
    require(size>0, "empty native executable")
    return {"sha256":h.hexdigest(),"bytes":size}

def ident(s):
    return isinstance(s,str) and ID.fullmatch(s) is not None

def number(v):
    return type(v) in (int,float) and abs(v)<=1e12 and math.isfinite(v)

def validate(manifest):
    require(isinstance(manifest,dict) and set(manifest)=={"schema","id","classification","datasets","cases"}, "manifest shape")
    require(manifest["schema"]==MANIFEST_SCHEMA and ident(manifest["id"]), "manifest identity")
    require(manifest["classification"]=="MODERN_REFERENCE", "only modern numerical reference runs supported")
    require(manifest["datasets"]==[], "these native models do not consume observational datasets")
    require(isinstance(manifest["cases"],list) and 1<=len(manifest["cases"])<=32, "case budget")
    seen = set()
    for c in manifest["cases"]:
        require(isinstance(c,dict) and set(c)=={"id","model","parameters","expect"}, "case shape")
        require(ident(c["id"]) and c["id"] not in seen, "unique case identity")
        seen.add(c["id"])
        require(isinstance(c["model"],str) and c["model"] in MODELS, "unknown model")
        require(c["expect"] in ("SUCCESS","REJECTED"), "expected outcome")
        keys=MODELS[c["model"]][2]
        p=c["parameters"]
        require(isinstance(p,dict) and set(p)==set(keys) and all(number(v) for v in p.values()), "parameters must be finite numbers with explicit units/keys")
    return manifest

def executable(model):
    name=MODELS[model][0]+(".exe" if sys.platform=="win32" else "")
    return ROOT/"target"/"debug"/name

def execute(manifest):
    validate(manifest)
    models=sorted({c["model"] for c in manifest["cases"]})
    binaries={m:fingerprint(executable(m)) for m in models}
    rows=[]
    for c in manifest["cases"]:
        _,schema,keys=MODELS[c["model"]]
        path=executable(c["model"])
        args=[str(path)]+[repr(float(c["parameters"][k])) for k in keys]
        p=subprocess.run(args,cwd=ROOT,capture_output=True,timeout=10,check=False)
        require(len(p.stdout)+len(p.stderr)<=65536, "native output budget")
        if p.returncode==0:
            require(not p.stderr, "unexpected native stderr")
            result=parse(p.stdout)
            require(isinstance(result,dict) and result.get("schema")==schema and result.get("classification")=="MODERN_REFERENCE", "native schema/classification")
            require(all(type(v) in (int,float) and math.isfinite(v) for k,v in result.items() if k not in ("schema","classification")), "native output numbers")
            for k in keys:
                require(k in result and result[k]==float(c["parameters"][k]), "native input echo mismatch")
            outcome="SUCCESS"
            evidence={"result":result}
        elif p.returncode==2 and not p.stdout:
            outcome="REJECTED"
            evidence={"diagnostic":p.stderr.decode("utf-8").strip()}
            require(bool(evidence["diagnostic"]), "missing rejection diagnostic")
        else:
            raise ValueError("unexpected native process failure: "+str(p.returncode))
        rows.append({"id":c["id"],"model":c["model"],"expected":c["expect"],"outcome":outcome,
                     "matched":outcome==c["expect"],**evidence})
    require(binaries=={m:fingerprint(executable(m)) for m in models}, "native executable changed during run")
    payload={"schema":RECEIPT_SCHEMA,"manifest":manifest,"manifest_sha256":sha(canonical(manifest)),
             "environment":{"system":platform.system(),"machine":platform.machine()},
             "native_binaries":binaries,"cases":rows,
             "all_expectations_met":all(row["matched"] for row in rows),
             "scientific_validation":"NOT_ESTABLISHED_BY_REPLAY"}
    return {"payload":payload,"receipt_sha256":sha(canonical(payload))}

def replay(receipt):
    require(isinstance(receipt,dict) and set(receipt)=={"payload","receipt_sha256"},"receipt shape")
    payload=receipt["payload"]
    require(isinstance(payload,dict) and payload.get("schema")==RECEIPT_SCHEMA,"receipt version")
    require(receipt["receipt_sha256"]==sha(canonical(payload)),"receipt digest mismatch")
    manifest=validate(payload["manifest"])
    require(payload["manifest_sha256"]==sha(canonical(manifest)),"manifest digest mismatch")
    require(payload["environment"]=={"system":platform.system(),"machine":platform.machine()},"different execution environment")
    models=sorted({c["model"] for c in manifest["cases"]})
    require(payload["native_binaries"]=={m:fingerprint(executable(m)) for m in models},"different native executable")
    actual=execute(manifest)
    require(canonical(actual)==canonical(receipt),"replayed result differs")
    return {"state":"EXACT_RECEIPT_REPLAYED","receipt_sha256":receipt["receipt_sha256"],
            "all_expectations_met":payload["all_expectations_met"],"scientific_validation":"NOT_ESTABLISHED_BY_REPLAY"}

def self_test():
    m=read(ROOT/"docs/empirical-reality/experiments/background-reference.json")
    r=execute(m)
    assert r["payload"]["all_expectations_met"]
    assert replay(r)["state"]=="EXACT_RECEIPT_REPLAYED"
    assert any(c["outcome"]=="REJECTED" for c in r["payload"]["cases"])
    def rejected(fn):
        try:
            fn()
        except ValueError:
            return
        raise AssertionError("expected rejection")
    for edit in (
        lambda x:x["cases"].append(copy.deepcopy(x["cases"][0])),
        lambda x:x["cases"][0].update(model="../arbitrary"),
        lambda x:x["cases"][0]["parameters"].update(redshift=True),
        lambda x:x["cases"][0]["parameters"].update(redshift=float("nan")),
        lambda x:x.update(datasets=["sparc-rotmod"]),
        lambda x:x.update(classification="OBSERVATIONAL_DATA"),
        lambda x:x["cases"][0]["parameters"].update(extra=0),
    ):
        bad=copy.deepcopy(m)
        edit(bad)
        rejected(lambda:validate(bad))
    rejected(lambda:parse('{"a":1,"a":2}'))
    rejected(lambda:parse('{"a":NaN}'))
    bad=copy.deepcopy(r)
    bad["payload"]["cases"][0]["result"]["age_gyr"]+=1
    rejected(lambda:replay(bad))
    bad["receipt_sha256"]=sha(canonical(bad["payload"]))
    rejected(lambda:replay(bad))
    bad=copy.deepcopy(r)
    model=m["cases"][0]["model"]
    bad["payload"]["native_binaries"][model]["sha256"]="0"*64
    bad["receipt_sha256"]=sha(canonical(bad["payload"]))
    rejected(lambda:replay(bad))
    mismatch=copy.deepcopy(m)
    mismatch["cases"]=[mismatch["cases"][0]]
    mismatch["cases"][0]["expect"]="REJECTED"
    negative=execute(mismatch)
    assert not negative["payload"]["all_expectations_met"]
    assert not replay(negative)["all_expectations_met"]
    print("experiment self-test: three native models, expected rejection, mismatch retention, exact replay and 12 rejection checks passed")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    sub=p.add_subparsers(dest="command",required=True)
    for command in ("run","replay"):
        a=sub.add_parser(command)
        a.add_argument("path",type=pathlib.Path)
    sub.add_parser("self-test")
    args=p.parse_args()
    if args.command=="self-test":
        self_test()
        return 0
    obj=read(args.path)
    result=execute(obj) if args.command=="run" else replay(obj)
    print(canonical(result).decode("ascii"))
    ok=result["payload"]["all_expectations_met"] if args.command=="run" else result["all_expectations_met"]
    return 0 if ok else 3

if __name__=="__main__":
    try:
        sys.exit(main())
    except (ValueError,OSError,KeyError,TypeError,OverflowError,subprocess.TimeoutExpired,RecursionError) as exc:
        print(str(exc),file=sys.stderr)
        sys.exit(2)
