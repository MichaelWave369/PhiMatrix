use phimatrix::{experiment::SEEDS,material::{MaterialWorld,Policy}};
use std::io::{self,Write};
fn main()->io::Result<()> {
    let mut out=io::BufWriter::new(io::stdout().lock());
    writeln!(out,"seed,policy,tick,bound,resources,vessel_energy,reserve,motion_cost,repair_cost,integrity,harvest,repairs,moves,initial")?;
    for seed in SEEDS { for p in [Policy::Rigid,Policy::Wear,Policy::Repair] {
        let mut w=MaterialWorld::new(seed,p);
        for t in 0..=36 {
            if t>0 { assert!(w.step()); }
            assert!(w.valid());
            let m=w.metrics();
            writeln!(out,"{},{},{},{},{},{},{},{},{},{},{},{},{},{}",seed,p.label(),m.tick,m.bound,m.resources,m.energy,m.reserve,m.motion_cost,m.repair_cost,m.integrity,m.harvest,m.repairs,m.moves,m.initial)?;
        }
    }}
    out.flush()
}
