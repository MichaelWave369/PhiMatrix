# ER02 R0.28 — Newtonian baryonic control

A native, bounded pointwise reference for supplied SPARC-style circular-speed contributions. Uses original assumed distance/radius, supplied gas term (already helium corrected in SPARC), and explicit nonnegative stellar mass-to-light ratios in solar units. No new dataset acquired; no source authenticity, observed fit or scientific model preference claimed.

For signed contribution v, define S(v)=v*abs(v). The inward radial acceleration is (S(Vgas)+Udisk*S(Vdisk)+Ubulge*S(Vbulge))/R, with unit conversion from km²/s²/kpc to m/s² using 1 kpc = 3.0856775814913673e19 m. Circular speed exists as a nonnegative real value only for nonnegative total V². Zero is returned as zero (no inward centripetal acceleration); negative total produces null speed and explicit OUTWARD_NET_FORCE, not a clipped value or an absolute-value speed. This is radial force balance, not proof of orbital stability. Stellar ratios scale the squared contributions, not the velocities. See SPARC mass-model documentation https://astroweb.cwru.edu/SPARC/MassModels_Lelli2016c.mrt and Lelli et al. AJ 152 157 DOI 10.3847/0004-6256/152/6/157. No independent mass reconstruction from surface brightness, inclination correction or distance fitting. 

Implementation bounds: radius 1e-6 to 1e5 kpc; each signed input velocity magnitude <=1e4 km/s; stellar ratios 0–10. These are computational bounds, not astrophysical priors. User supplies ratios; examples 0.5 and 0.7 are illustrative, not fitted. Fixed gas normalization; no extra helium scaling. Signed outward contributions retained for all components.

Run: `cargo run --locked --bin galactic_baryonic -- 2 -30 100 50 0.5 0.7`

Native Rust unit tests cover signed terms, cancellation, scaling, bounds and replay. Independent Python Decimal oracle uses 55-digit arithmetic with eight manufactured inputs and six rejected CLI requests; compares signed components, total, acceleration and circular speed. No observational fixture and no local Rust execution. Cross-platform CI builds and invokes actual native binary; candidate CI pending.

Remaining: acquired and verified SPARC bytes, parser checks on actual source, preregistered usable-sample rules, batch evaluation and uncertainty treatment, competing halos and MOND, statistical holdouts and galactic visualization. ER02 remains partial. ER01 and Renaissance unmet requirements preserved.
