use phimatrix::nested::{Nested,Rate,Boundary};
use std::io::{self,Write};
fn main()->Result<(),Box<dyn std::error::Error>> {
    let mut w=Nested::new(369);
    let slow=w.add(0,6,Rate::new(1,3)?,Boundary::CLOSED)?;
    w.add(0,9,Rate::new(3,1)?,Boundary::OPEN)?;
    w.add(slow,36,Rate::new(3,1)?,Boundary{parent_reads_child:true,child_reads_parent:false})?;
    let mut out=io::BufWriter::new(io::stdout().lock());
    writeln!(out,"root_tick,world,parent,depth,local_tick,bound,resources,vessel_energy,reserve,dissipated,initial")?;
    for tick in 0..=36 {
        if tick>0 { w.step()?; }
        for id in 0..w.len() {
            let v=w.view(id)?;
            let l=w.ledger(id)?;
            let parent=v.parent.map(|p|p.to_string()).unwrap_or_default();
            writeln!(out,"{},{},{},{},{},{},{},{},{},{},{}",tick,id,parent,v.depth,v.tick,v.bound,v.resources,v.vessel_energy,l.reserve,l.dissipated,l.initial)?;
        }
    }
    out.flush()?;
    Ok(())
}
