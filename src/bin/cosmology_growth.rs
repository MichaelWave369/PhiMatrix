use phimatrix::cosmology::growth::GrowthModel;
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=3{return Err("usage: cosmology_growth OMEGA_M OMEGA_K REDSHIFT".into());}
    let m:f64=a[0].parse()?;let k:f64=a[1].parse()?;let z:f64=a[2].parse()?;
    let s=GrowthModel::new(m,k)?.sample(z)?;
    println!(r#"{{"schema":"phimatrix.linear-growth/1","classification":"MODERN_REFERENCE","omega_m0":{},"omega_k0":{},"omega_lambda0":{},"omega_r0":0,"redshift":{},"scale_factor":{},"D_normalized_today":{},"f_dlnD_dlna":{}}}"#,m,k,1.-(m+k),z,s.scale_factor,s.growth,s.growth_rate);
    Ok(())
}
