use phimatrix::{experiment::SEEDS,lifecycle::social::{experiment,Policy}};
use std::io::{self,Write};
fn main()->io::Result<()> {
    let mut out=io::BufWriter::new(io::stdout().lock());
    writeln!(out,"seed,policy,bound,energy_including_reserve,harvested,dissipated,status_responses,transfers,transferred,bound_agent_ticks,energy_gap_sum")?;
    for seed in SEEDS {
        for policy in [Policy::Isolated,Policy::StatusOnly,Policy::Sharing] {
            let m=experiment(seed,policy);
            writeln!(out,"{},{},{},{},{},{},{},{},{},{},{}",seed,policy.label(),m.bound,m.energy,m.harvested,m.dissipated,m.status_responses,m.transfers,m.transferred,m.alive_agent_ticks,m.energy_gap_sum)?;
        }
    }
    out.flush()
}
