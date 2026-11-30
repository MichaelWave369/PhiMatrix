use phimatrix::{experiment::{run, SEEDS, TREATMENTS}, MAX_TICKS};
use std::io::{self, Write};
fn emit(out: &mut impl Write, kind: &str, ticks: u32) -> io::Result<()> {
    match kind {
        "summary" => writeln!(out,"seed,mode,strength,ticks,initial_hash,final_hash,harvested,remaining,vessel_energy,dissipated,moves,delta_harvested_vs_local")?,
        "history" => writeln!(out,"seed,mode,strength,tick,id,x,y,z,energy,moved,harvested")?,
        "replay" => writeln!(out,"seed,mode,strength,tick,state_hash")?,
        _ => unreachable!(),
    }
    for seed in SEEDS {
        let mut baseline = 0;
        for (mode,strength) in TREATMENTS {
            let r = run(seed,ticks,mode,strength);
            let m = &r.metrics;
            if mode == phimatrix::ObservationMode::Local { baseline = m.harvested; }
            match kind {
                "summary" => writeln!(out,"{},{},{},{},{:016x},{:016x},{},{},{},{},{},{}",seed,mode.label(),strength,m.ticks,r.initial_hash,r.final_hash,m.harvested,m.remaining,m.vessel_energy,m.dissipated,m.moves,m.harvested as i64 - baseline as i64)?,
                "history" => for s in r.history {
                    writeln!(out,"{},{},{},{},{},{},{},{},{},{},{}",seed,mode.label(),strength,s.tick,s.id,s.position[0],s.position[1],s.position[2],s.energy,u8::from(s.moved),s.harvested)?;
                },
                "replay" => for (tick,hash) in r.trace_hashes.iter().enumerate() {
                    writeln!(out,"{},{},{},{},{:016x}",seed,mode.label(),strength,tick,hash)?;
                },
                _ => unreachable!(),
            }
        }
    }
    Ok(())
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = args.first().map(String::as_str).unwrap_or("summary");
    let ticks = args.get(1).map(|x|x.parse::<u32>().ok()).unwrap_or(Some(36));
    let Some(ticks) = ticks.filter(|&t|t<=MAX_TICKS) else { usage(); };
    if args.len()>2 || !matches!(kind,"summary"|"history"|"replay") { usage(); }
    if let Err(err) = emit(&mut io::BufWriter::new(io::stdout().lock()),kind,ticks) {
        if err.kind()!=io::ErrorKind::BrokenPipe { eprintln!("{err}"); std::process::exit(1); }
    }
}
fn usage() -> ! {
    eprintln!("Usage: emergence [summary|history|replay] [ticks: 0..10000]");
    std::process::exit(2);
}
