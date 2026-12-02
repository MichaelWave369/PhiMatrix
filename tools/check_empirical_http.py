"""Native workbench HTTP and CLI parity checks, no browser dependency."""
import json
import math
import pathlib
import subprocess
import sys
import urllib.request
import urllib.error
ROOT=pathlib.Path(__file__).resolve().parents[1]
def binary(name):
    return ROOT/"target"/"debug"/(name+(".exe" if sys.platform=="win32" else ""))
def main():
    p=subprocess.Popen([str(binary("villa_web")),"0"],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    try:
        line=p.stdout.readline().strip()
        assert line.startswith("Villa Engine instrument: http://127.0.0.1:")
        base=line.split("instrument: ",1)[1]
        def fetch(path):
            with urllib.request.urlopen(base+path,timeout=10) as response:
                return response.read(),response.headers
        for path,mime in [("/empirical","text/html"),("/empirical/app.js","text/javascript"),("/empirical/style.css","text/css"),("/","text/html")]:
            body,headers=fetch(path)
            assert len(body)>100 and headers["Content-Type"].startswith(mime)
            assert "script-src 'self'" in headers["Content-Security-Policy"]
        assert b"/empirical" in fetch("/")[0]
        cases=[
            ("flat-flrw&h0=67.4&m=.315&r=.000092&z=3","cosmology",["67.4",".315",".000092","3"]),
            ("curved-flrw&h0=70&m=.4&r=.00009&k=-.1&z=3","cosmology_curved",["70",".4",".00009","-.1","3"]),
            ("linear-growth&m=.315&k=0&z=5","cosmology_growth",[".315","0","5"]),
            ("flat-flrw&h0=70&m=.3&r=0&z=0","cosmology",["70",".3","0","0"]),
        ]
        for query,exe,args in cases:
            path="/api/empirical?model="+query
            body,_=fetch(path)
            assert body==fetch(path)[0]
            d=json.loads(body)
            assert d["classification"]=="MODERN_REFERENCE" and len(d["samples"])==17
            assert d["samples"][0]["redshift"]==0
            assert all(math.isfinite(v) for row in d["samples"] for v in row.values())
            native=json.loads(subprocess.check_output([str(binary(exe)),*args]))
            end=d["samples"][-1]
            for k,v in end.items():
                key="comoving_mpc" if exe=="cosmology" and k in ("radial_mpc","transverse_mpc") else k
                if exe=="cosmology" and k=="omega_k_z":
                    assert v==0
                else:
                    assert math.isclose(v,native[key],rel_tol=1e-12,abs_tol=1e-12),(k,v,native[key])
            for i,row in enumerate(d["samples"]):
                assert math.isclose(row["redshift"],float(args[-1])*i/16,abs_tol=1e-12)
        for query in ["","model=other","model=flat-flrw&h0=70&m=.3&r=0&z=NaN","model=linear-growth&m=.3&k=0&z=21","model=linear-growth&m=.3&k=0&z=1&r=0","model=linear-growth&m=.3&m=.4&k=0&z=1","model=flat-flrw&h0=70&m=.3&z=1","model=curved-flrw&h0=70&m=.1&r=0&k=-.4&z=1"]:
            try:
                fetch("/api/empirical?"+query)
            except urllib.error.HTTPError as e:
                assert e.code==400
            else:
                raise AssertionError("invalid input accepted: "+query)
        print("workbench assets, four native CLI parity cases, replay and eight invalid inputs passed")
    finally:
        p.terminate()
        try:p.communicate(timeout=5)
        except subprocess.TimeoutExpired:p.kill();p.communicate()
if __name__=="__main__":
    main()
