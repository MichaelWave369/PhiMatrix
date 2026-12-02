"""Fail-closed scientific dataset registry; byte integrity is not physical validation."""
import argparse
import hashlib
import json
import pathlib
import re
import sys
import tempfile
import copy
from urllib.parse import urlsplit

ROOT = pathlib.Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "docs/empirical-reality/datasets.json"
LIMIT = 250_000_000
ID = re.compile(r"[a-z0-9][a-z0-9-]{0,79}")
HEX = re.compile(r"[0-9a-f]{64}")

def require(ok, message):
    if not ok:
        raise ValueError(message)

def https(value):
    if not isinstance(value, str):
        return False
    p = urlsplit(value)
    return p.scheme == "https" and bool(p.hostname) and p.username is None and p.password is None

def nonempty(value):
    return isinstance(value, str) and bool(value.strip())

def validate(reg):
    require(isinstance(reg, dict) and set(reg)=={"schema","review_date","entries"}, "registry shape")
    require(reg["schema"]=="phimatrix.dataset-registry/1", "registry version")
    require(isinstance(reg["entries"],list) and 1<=len(reg["entries"])<=256,"entry budget")
    ids=set()
    paths=set()
    for e in reg["entries"]:
        require(isinstance(e,dict) and set(e)=={"id","phase","classification","status","title","version","source","download","attribution","rights","pin","max_bytes","notes"},"entry shape")
        ident=e["id"]
        require(isinstance(ident,str) and ID.fullmatch(ident) and ident not in ids,"unique dataset ID")
        ids.add(ident)
        require(e["classification"] in ("OBSERVATIONAL_DATA","MODERN_REFERENCE","MANUFACTURED_TEST","SYNTHETIC_SIMULATION","HISTORICAL_SOURCE"),"classification")
        require(all(nonempty(e[k]) for k in ("phase","title","version","attribution","notes")),"metadata")
        require(https(e["source"]) and (e["download"] is None or https(e["download"])),"source URL")
        require(type(e["max_bytes"]) is int and 0<e["max_bytes"]<=LIMIT,"byte budget")
        rights=e["rights"]
        require(isinstance(rights,dict) and set(rights)=={"state","license","evidence","redistribution"} and https(rights["evidence"]),"rights evidence")
        require(rights["state"] in ("DOCUMENTED","REVIEW_REQUIRED"),"rights state")
        if rights["state"]=="REVIEW_REQUIRED":
            require(rights["license"] is None and rights["redistribution"]=="NOT_AUTHORIZED_BY_REGISTRY","unreviewed rights cannot authorize redistribution")
        else:
            require(nonempty(rights["license"]) and rights["redistribution"] in ("LICENSE_CONDITIONS","NOT_AUTHORIZED_BY_REGISTRY"),"documented rights")
        if e["status"]=="DISCOVERED":
            require(e["pin"] is None,"discovery must not claim pin")
        else:
            require(e["status"]=="PINNED_LOCAL" and rights["state"]=="DOCUMENTED","pin state")
            p=e["pin"]
            require(isinstance(p,dict) and set(p)=={"sha256","bytes","path"},"pin shape")
            require(isinstance(p["sha256"],str) and HEX.fullmatch(p["sha256"]),"sha256")
            require(type(p["bytes"]) is int and 0<p["bytes"]<=e["max_bytes"],"pin size")
            path=p["path"]
            require(isinstance(path,str) and path.startswith(("data/","tests/fixtures/")) and all(re.fullmatch(r"[A-Za-z0-9_.-]+",x) and x not in (".","..") for x in path.split("/")) and path not in paths,"unique safe repository path")
            paths.add(path)
    return {e["id"]:e for e in reg["entries"]}

def digest(path, cap):
    require(path.is_file(),"regular file required")
    h=hashlib.sha256()
    n=0
    with path.open("rb") as f:
        while True:
            block=f.read(65536)
            if not block:
                break
            n+=len(block)
            require(n<=cap,"file exceeds byte budget")
            h.update(block)
    require(n>0,"empty data")
    return n,h.hexdigest()

def verify(e, root):
    require(e["status"]=="PINNED_LOCAL","unacquired source cannot be verified")
    p=e["pin"]
    path=(root/p["path"]).resolve()
    require(path.is_relative_to(root.resolve()),"path escapes repository")
    n,h=digest(path,e["max_bytes"])
    require((n,h)==(p["bytes"],p["sha256"]),"byte integrity mismatch")
    return {"id":e["id"],"classification":e["classification"],"state":"BYTE_INTEGRITY_VERIFIED","bytes":n,"sha256":h,"scientific_validation":"NOT_ESTABLISHED_BY_DIGEST"}

def inspect(e,path):
    n,h=digest(path,e["max_bytes"])
    return {"id":e["id"],"state":"UNVERIFIED_CANDIDATE","bytes":n,"sha256":h,"source_authenticity":"NOT_ESTABLISHED","rights":e["rights"]["state"]}

def self_test(reg):
    entries=validate(reg)
    pinned=entries["hyg-v41-bright"]
    assert verify(pinned,ROOT)["state"]=="BYTE_INTEGRITY_VERIFIED"
    def rejected(fn):
        try:
            fn()
        except ValueError:
            return
        raise AssertionError("expected rejection")
    for mutate in (
        lambda x:x["entries"].append(copy.deepcopy(x["entries"][0])),
        lambda x:x["entries"][0]["pin"].update(path="data/../outside"),
        lambda x:x["entries"][0]["pin"].update(sha256="bad"),
        lambda x:x["entries"][0]["pin"].update(bytes=0),
        lambda x:x["entries"][1]["rights"].update(redistribution="LICENSE_CONDITIONS"),
        lambda x:x["entries"][1].update(download="http://example.org"),
        lambda x:x["entries"][1].update(pin=copy.deepcopy(x["entries"][0]["pin"])),
    ):
        bad=copy.deepcopy(reg)
        mutate(bad)
        rejected(lambda:validate(bad))
    rejected(lambda:verify(entries["sparc-rotmod"],ROOT))
    with tempfile.TemporaryDirectory() as td:
        root=pathlib.Path(td)
        e=copy.deepcopy(pinned)
        p=root/e["pin"]["path"]
        p.parent.mkdir(parents=True)
        p.write_bytes(b"abc")
        e["pin"].update(bytes=3,sha256=hashlib.sha256(b"abc").hexdigest())
        assert verify(e,root)["bytes"]==3
        assert inspect(e,p)["state"]=="UNVERIFIED_CANDIDATE"
        p.write_bytes(b"abd")
        rejected(lambda:verify(e,root))
        rejected(lambda:digest(p,2))
        p.write_bytes(b"")
        rejected(lambda:digest(p,3))
    print("registry self-test: pinned HYG and 11 rejection cases passed")

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    sub=parser.add_subparsers(dest="cmd",required=True)
    sub.add_parser("check")
    sub.add_parser("self-test")
    v=sub.add_parser("verify")
    v.add_argument("id")
    i=sub.add_parser("inspect")
    i.add_argument("id")
    i.add_argument("path",type=pathlib.Path)
    args=parser.parse_args()
    reg=json.loads(REGISTRY.read_text(encoding="utf-8"))
    entries=validate(reg)
    if args.cmd=="self-test":
        self_test(reg)
    elif args.cmd=="check":
        print(json.dumps({"schema":reg["schema"],"verified":[verify(e,ROOT) for e in entries.values() if e["status"]=="PINNED_LOCAL"],"unacquired":[e["id"] for e in entries.values() if e["status"]=="DISCOVERED"]},sort_keys=True))
    else:
        require(args.id in entries,"unknown dataset")
        e=entries[args.id]
        print(json.dumps(verify(e,ROOT) if args.cmd=="verify" else inspect(e,args.path),sort_keys=True))

if __name__=="__main__":
    try:
        main()
    except (ValueError,OSError,KeyError,TypeError) as exc:
        print(str(exc),file=sys.stderr)
        sys.exit(2)
