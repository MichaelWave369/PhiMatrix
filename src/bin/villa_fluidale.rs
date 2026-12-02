use phimatrix::villa::fluidale::sine_wave;
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=4{return Err("usage: villa_fluidale CELLS SPEED DT STEPS".into());}
    let n:usize=a[0].parse()?;let speed:f64=a[1].parse()?;let dt:f64=a[2].parse()?;let steps:usize=a[3].parse()?;
    let mut w=sine_wave(n,speed)?;let initial=w.diagnostics();
    w.advance(dt,steps)?;let final_d=w.diagnostics();
    println!(r#"{{"schema":"phimatrix.villa.fluidale-reference/1","classification":"MODERN_MANUFACTURED_EXPERIMENT","cells":{},"speed":{},"dt":{},"steps":{},"initial_energy":{},"final_energy":{},"initial_mean_u":{},"final_mean_u":{},"initial_mean_b":{},"final_mean_b":{}}}"#,n,speed,dt,steps,initial.energy,final_d.energy,initial.mean_u,final_d.mean_u,initial.mean_b,final_d.mean_b);
    Ok(())
}
