use phimatrix::{paired, ObservationMode, MAX_TICKS};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parse = || -> Option<(u64,u32)> {
        if args.len() > 2 { return None; }
        let seed = match args.first() { Some(s) => s.parse().ok()?, None => 369 };
        let ticks = match args.get(1) { Some(s) => s.parse().ok()?, None => 36 };
        if ticks > MAX_TICKS { return None; }
        Some((seed,ticks))
    };
    let Some((seed,ticks)) = parse() else {
        eprintln!("Usage: phimatrix [seed: u64] [ticks: 0..10000]");
        std::process::exit(2);
    };
    let (local, global) = paired(seed,ticks);
    println!("mode,seed,ticks,harvested,remaining,vessel_energy,dissipated,moves");
    for (mode,m) in [(ObservationMode::Local,local),(ObservationMode::GlobalCue,global)] {
        println!("{},{},{},{},{},{},{},{}",mode.label(),seed,m.ticks,m.harvested,m.remaining,m.vessel_energy,m.dissipated,m.moves);
    }
}
