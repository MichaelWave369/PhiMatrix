use phimatrix::{lifecycle::Lifecycle,ObservationMode,Position,CELLS};
use std::io::{self,Write};
fn emit(out:&mut impl Write)->Result<(),Box<dyn std::error::Error>> {
    let mut w=Lifecycle::new(369,ObservationMode::GlobalCue,16,6)?;
    writeln!(out,"tick,id,generation,bound,energy,lifetime_moves,lifetime_harvest,reserve,dissipated")?;
    for tick in 0..=36 {
        if tick>0 {
            w.step()?;
            let ids:Vec<_>=w.identities().iter().filter(|s|s.body.is_none()).map(|s|s.id).collect();
            for id in ids {
                if w.ledger().reserve<3 { break; }
                let p=(0..CELLS).map(Position::from_index).find(|p|!w.identities().iter().any(|s|s.body.as_ref().map_or(false,|b|b.position==*p))).expect("free cell");
                w.bind(id,p,3)?;
            }
        }
        let l=w.ledger();
        for s in w.identities() {
            writeln!(out,"{},{},{},{},{},{},{},{},{}",l.tick,s.id,s.generations,u8::from(s.body.is_some()),s.body.as_ref().map_or(0,|b|b.energy),s.lifetime_moves,s.lifetime_harvest,l.reserve,l.dissipated)?;
        }
    }
    Ok(())
}
fn main() {
    if std::env::args().len()!=1 {
        eprintln!("Usage: transmigration"); std::process::exit(2);
    }
    let result=emit(&mut io::BufWriter::new(io::stdout().lock()));
    if let Err(e)=result { eprintln!("{e}"); std::process::exit(1); }
}
