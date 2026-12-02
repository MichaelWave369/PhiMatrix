"""Independent Fraction oracle for bounded synthetic clock handoff. Not external integration."""
import json
import pathlib
import subprocess
import sys
from fractions import Fraction

root=pathlib.Path(__file__).resolve().parents[1]
exe=root/"target"/"debug"/("villa_handoff.exe" if sys.platform=="win32" else "villa_handoff")
cases=[(3,2,-1,3),(60,1,3,1),(-7,5,17,16),(0,1,999,16),(1,256,-257,256),(86400,1,1000,1),(1,1,0,1)]
for sn,sd,tn,td in cases:
    p=subprocess.run([str(exe),"2451545",str(sn),str(sd),str(tn),str(td)],check=True,capture_output=True,text=True)
    out=json.loads(p.stdout)
    tick=Fraction(tn,td); offset=Fraction(sn,sd)*tick
    assert out["authority"]=="NONE"
    assert int(out["tick_floor"])==tick.numerator//tick.denominator
    assert (int(out["offset_num_seconds"]),int(out["offset_den_seconds"]))==(offset.numerator,offset.denominator)
    assert abs(out["mapped_offset_seconds"]-float(offset))<1e-7
for sn,sd,tn,td in [(2,4,1,1),(1,1,2,4),(1,1,1,257),(1,1,1000000001,1)]:
    p=subprocess.run([str(exe),"2451545",str(sn),str(sd),str(tn),str(td)],capture_output=True,text=True)
    assert p.returncode!=0 and not p.stdout
print("seven independent Fraction cases and four rejection cases passed")
