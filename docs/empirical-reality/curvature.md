# ER01 R0.22 — Spatial curvature reference

Adds a separate curved FLRW API and CLI without changing R0.21 flat behavior. Matter and radiation nonnegative, Lambda nonnegative by closure, signed curvature Omega_k in [-0.5,0.5], negative curvature density term limited to k>=-m/2 to guarantee Q(a)>0 for 0<a<=1 given m+r>=0.01. H0 30–120, redshift 0–10000. This is a sufficient restricted expanding background domain, not a general recollapsing/bouncing universe solver.

Q(a)=r+m*a+k*a^2+Lambda*a^4. Radial distance D_C=(c/H0)*chi with chi the scale-factor integral of 1/sqrt(Q). Transverse D_M=(c/H0)*sinh(sqrt(k)*chi)/sqrt(k) for k>0, sin(sqrt(-k)*chi)/sqrt(-k) for k<0, and D_C at k=0. Closed models beyond the first antipode are rejected. Near zero curvature use the series through second order in k*chi^2. Angular D_A=a*D_M and luminosity D_L=D_M/a. Curvature is a signed geometrical contribution to Friedmann closure, not material energy density. See Hogg, Distance Measures in Cosmology, https://ned.ipac.caltech.edu/level5/Hogg/Hogg_contents.html (transverse comoving distance and distance duality).

Six numerical fixtures generated locally with 55-digit mpmath quadrature directly in a, separate from Rust's transformed fixed Simpson integration. Regenerate with tools/generate_flrw_curvature_reference.py (optional mpmath). Tests compare six sets of seven outputs, density closure, distance duality, 4096/8192 refinement, deterministic replay, near-flat limits and rejected inputs. These are numerical references, not observational data. Rust not executed locally; exact-head CI pending. No full-domain error guarantee.

Run: cargo run --locked --bin cosmology_curved -- 70 0.3 0.00009 0.1 1

Remaining ER01: growth, data registry and acquisition, experiment manifests, broader independent validation and workbench. All Renaissance acceptance gaps remain preserved.
