# R0.18 Fluidale — evidence boundary and modern controlled experiment

## Historical evidence register

V02: LOC 2013593224, Florence 1858, celestial chart title associates creation with a fluidal electromagnetic hypothesis; the item description records text, indexes and a planetary-properties table. https://www.loc.gov/item/2013593224/ . Preserved derivative contains the title only as a reliable transcription; no equations recovered.

V03: BiblioToscana author record, identifier sdiaf_MORT10CP00020923, Firenze: Stamperia Granducale, 1858. https://biblio.toscana.it/catalogo/autore/villa_ignazio . Its extended title attributes celestial rotation, resulting translation and sustained luminosity of planetary-system centers to an electromagnetic-fluid system. These are title-level historical claims, not validated results or a full theory. Rechecked 2026-12-01.

Acquisition lead: dealer listing describes a 20-page separately titled scientific part with a final plate following XVI introductory pages, and a proposed larger work. https://www.abebooks.de/buch-suchen/autor/villa-ignazio--/ . Dealer description only, not verified pagination of a recovered copy. Seek title page, full 20 pages and plate; identify edition, institution, rights, digest and transcription regions. Do not infer equations from the title.

| Claim | Evidence | Missing before quantitative testing |
|---|---|---|
| Celestial rotation | V03 extended title | mechanism, dynamical equations, variables, units |
| Translation | V03 extended title | force law, initial conditions, orbital predictions |
| Luminous supply | V03 extended title | energy source, radiation mechanism, conservation accounting |
| Creation | V02 title | full text, meaning and operational predictions |

Villa-attributed numerical model remains BLOCKED_ON_SOURCE_EVIDENCE. Modern MHD, plasma cosmology, quantum condensates and standard cosmology are distinct theories; no equivalence or priority claim.

## Modern manufactured reference (not Villa)

For educational numerical-method validation only, solve the dimensionless 1D linear transverse ideal-MHD system u_t = c b_x, b_t = c u_x, where b is magnetic perturbation in velocity units and c is prescribed nonnegative Alfvén speed. Uniform background, constant density, small perturbations, periodic unit-length domain; not self-gravitating, not 3D hydro, not nonlinear MHD, not a cosmological model. Characteristic variables z+ = u+b and z- = u-b move left and right respectively. Conservative first-order upwind scheme with CFL=c*dt*N <=1. Periodic means are conserved to floating-point roundoff. Quadratic energy 0.5*mean(u^2+b^2) is conserved in the analytic model; the scheme is dissipative for nonconstant waves and 0<CFL<1. Do not describe numerical dissipation as physical damping. At CFL=1, exact cyclic cell shifts.

Analytic manufactured sine wave initial amplitude 0.1, z- zero, exact u=b=0.1 sin(2*pi*(x+c*t)). Compare at time 0.25, N=32,64,128, CFL=0.5, with L2 convergence ratio >1.8; separate opposing-wave and periodic conservation tests, invalid input atomicity, zero speed control. These are analytic checks, not independently acquired observations. Bounded work <=20 million cell steps, 8–4096 cells, <=100000 steps. No changes to existing world engine.

```
cargo run --locked --bin villa_fluidale -- 64 1 0.0078125 32
```
The CLI reports initial/final means and energy. No local Rust execution claimed; exact-head CI required. No historical claim is numerically tested by this experiment. Operation Empirical Reality remains queued until the Renaissance handoff; its observational benchmark design must remain separate from this manufactured example.
