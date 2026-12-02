# ER01 R0.23 — Linear structure growth

Pressureless, subhorizon, scale-independent growing matter perturbations in expanding general-relativistic matter/curvature/Lambda backgrounds. Radiation is explicitly zero in this reference; not the radiation-inclusive background engine and not valid for radiation-era perturbations, massive-neutrino free streaming, nonlinear clustering or arbitrary modified gravity. H0 cancels in normalized dimensionless growth. Domain m in [0.05,1.5], k in [-0.5,0.5], k>=-m/2, Lambda=1-m-k>=0, redshift 0–20. No inference or fit to observations.

With x=ln(a), D''+(2+dlnH/dx)D'-(3/2)Omega_m(a)D=0. Integrate g=D/a and its derivative with fixed maximum step 0.005 in x using RK4, initializing g=1,g'=0 at a=1e-6 in the mathematical radiation-free model. Normalize D(1)=1; f=1+g'/g. Finite early initialization is approximate; independent comparisons and step refinement quantify tested cases only.

Independent numerical oracle: Heath growing-mode integral for matter/curvature/Lambda models, as documented by Hamilton (2001), https://academic.oup.com/mnras/article/322/2/419/963632 . D proportional to E(a) times integral from 0 to a of 1/(a^3 E(a)^3); f from its derivative. Fixture generated locally with mpmath 1.3.0 at 55 digits using the integral rather than the Rust ODE solver. Nine cases include flat, open, closed, matter-only and high curvature. Tests compare D and f (relative tolerance 1e-7), step-halving (1e-8), analytic Einstein-de Sitter D=a and f=1, normalization, replay and rejection. No observational calibration; no universal error bound. Rust execution pending CI.

Run: cargo run --locked --bin cosmology_growth -- 0.315 0 1

Regenerate: python tools/generate_flrw_growth_reference.py (optional mpmath). No new Rust runtime dependencies. No existing cosmology API behavior changed. Next: dataset registry and experiment manifest, then workbench and SPARC.
