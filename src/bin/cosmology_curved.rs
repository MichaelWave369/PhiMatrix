use phimatrix::cosmology::curvature::CurvedFlrw;
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=5{return Err("usage: cosmology_curved H0 OMEGA_M OMEGA_R OMEGA_K REDSHIFT".into());}
    let p:Vec<f64>=a.iter().map(|x|x.parse()).collect::<Result<_,_>>()?;
    let s=CurvedFlrw::new(p[0],p[1],p[2],p[3])?.sample(p[4])?;
    println!(r#"{{"schema":"phimatrix.flrw-curved/1","classification":"MODERN_REFERENCE","h0_km_s_mpc":{},"omega_m0":{},"omega_r0":{},"omega_k0":{},"omega_lambda0":{},"redshift":{},"scale_factor":{},"hubble_km_s_mpc":{},"age_gyr":{},"lookback_gyr":{},"radial_mpc":{},"transverse_mpc":{},"angular_mpc":{},"luminosity_mpc":{},"omega_m_z":{},"omega_r_z":{},"omega_k_z":{},"omega_lambda_z":{}}}"#,p[0],p[1],p[2],p[3],1.-(p[1]+p[2]+p[3]),s.z,s.scale_factor,s.hubble_km_s_mpc,s.age_gyr,s.lookback_gyr,s.radial_mpc,s.transverse_mpc,s.angular_mpc,s.luminosity_mpc,s.omega_m,s.omega_r,s.omega_k,s.omega_lambda);
    Ok(())
}
