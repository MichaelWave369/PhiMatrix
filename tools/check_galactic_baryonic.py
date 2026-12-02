"""Independent decimal arithmetic checks of native baryonic reference (manufactured inputs)."""
from decimal import Decimal, localcontext
import json
import math
import pathlib
import subprocess
import sys

ROOT=pathlib.Path(__file__).resolve().parents[1]
CASES=[
    ("2","-30","100","50",".5",".7"),
    ("1","-10","-20","5","1","1"),
    ("2","-10","10","0","1","0"),
    ("10","25","80","30",".5",".7"),
    ("1","0","0","0","0","0"),
    ("0.000001","10000","-10000","10000","0","10"),
    ("100000","3.14","-2.718","1.618",".123",".456"),
    ("1","30","100","50","0","0"),
]
def reference(args):
    with localcontext() as ctx:
        ctx.prec=55
        r,g,d,b,ud,ub=map(Decimal,args)
        terms=(g*abs(g),ud*d*abs(d),ub*b*abs(b))
        s=sum(terms)
        accel=s*Decimal("1e6")/(r*Decimal("3.0856775814913673e19"))
        return dict(zip(("gas_v2_km2_s2","disk_v2_km2_s2","bulge_v2_km2_s2","total_v2_km2_s2","inward_accel_m_s2","circular_km_s"),(*terms,s,accel,s.sqrt() if s>=0 else None)))
def main():
    exe=ROOT/"target"/"debug"/("galactic_baryonic.exe" if sys.platform=="win32" else "galactic_baryonic")
    for args in CASES:
        raw=subprocess.check_output([str(exe),*args],timeout=10)
        assert raw==subprocess.check_output([str(exe),*args],timeout=10)
        data=json.loads(raw)
        assert data["schema"]=="phimatrix.baryonic/1" and data["classification"]=="MODERN_REFERENCE"
        ref=reference(args)
        for k,v in ref.items():
            if v is None:assert data[k] is None,k
            else:assert math.isclose(data[k],float(v),rel_tol=1e-12,abs_tol=1e-30),(args,k,data[k],v)
        expected="OUTWARD_NET_FORCE" if ref["total_v2_km2_s2"]<0 else "ZERO_NET_FORCE" if ref["total_v2_km2_s2"]==0 else "INWARD_NET_FORCE"
        assert data["force_state"]==expected
    for args in [("0","1","2","3","1","1"),("1","NaN","2","3","1","1"),("1","1","2","3","-1","1"),("1","1","2","3","1","11"),("1","10001","2","3","1","1"),("1","1","2","3","1")]:
        p=subprocess.run([str(exe),*args],capture_output=True,timeout=10)
        assert p.returncode==2 and not p.stdout and p.stderr,args
    print("8 manufactured decimal-reference cases, deterministic replay and 6 native rejections passed")
if __name__=="__main__":main()
