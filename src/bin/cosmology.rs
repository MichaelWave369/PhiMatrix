use phimatrix::cosmology::FlatFlrw;
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=4{return Err("usage: cosmology H0_KM_S_MPC OMEGA_M OMEGA_R REDSHIFT".into());}
    let h:f64=a[0].parse()?;let m:f64=a[1].parse()?;let r:f64=a[2].parse()?;let z:f64=a[3].parse()?;
    let s=FlatFlrw::new(h,m,r)?.sample(z)?;
    println!(r#"{{"schema":"phimatrix.flrw/1","classification":"MODERN_REFERENCE","h0_km_s_mpc":{},"omega_m0":{},"omega_r0":{},"omega_lambda0":{},"redshift":{},"scale_factor":{},"hubble_km_s_mpc":{},"age_gyr":{},"lookback_gyr":{},"comoving_mpc":{},"angular_mpc":{},"luminosity_mpc":{},"omega_m_z":{},"omega_r_z":{},"omega_lambda_z":{},"quadrature_panels":8192}}"#,h,m,r,1.-(m+r),z,s.scale_factor,s.hubble_km_s_mpc,s.age_gyr,s.lookback_gyr,s.comoving_mpc,s.angular_mpc,s.luminosity_mpc,s.omega_m_z,s.omega_r_z,s.omega_lambda_z);
    Ok(())
}
