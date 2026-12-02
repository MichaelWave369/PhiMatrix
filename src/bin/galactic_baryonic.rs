use phimatrix::galactic::{baryonic,Components,StellarRatios};
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=6{return Err("usage: galactic_baryonic R_KPC V_GAS V_DISK V_BULGE UPSILON_DISK UPSILON_BULGE".into());}
    let v:Vec<f64>=a.iter().map(|s|s.parse()).collect::<Result<_,_>>()?;
    let p=baryonic(Components{radius_kpc:v[0],gas_km_s:v[1],disk_km_s:v[2],bulge_km_s:v[3]},StellarRatios::new(v[4],v[5])?)?;
    let speed=p.circular_km_s.map_or("null".into(),|x|x.to_string());
    let state=if p.total_v2<0.{"OUTWARD_NET_FORCE"}else if p.total_v2==0.{"ZERO_NET_FORCE"}else{"INWARD_NET_FORCE"};
    println!(r#"{{"schema":"phimatrix.baryonic/1","classification":"MODERN_REFERENCE","radius_kpc":{},"vgas_km_s":{},"vdisk_km_s":{},"vbul_km_s":{},"upsilon_disk":{},"upsilon_bulge":{},"gas_v2_km2_s2":{},"disk_v2_km2_s2":{},"bulge_v2_km2_s2":{},"total_v2_km2_s2":{},"inward_accel_m_s2":{},"circular_km_s":{},"force_state":"{}"}}"#,v[0],v[1],v[2],v[3],v[4],v[5],p.gas_v2,p.disk_v2,p.bulge_v2,p.total_v2,p.inward_accel_m_s2,speed,state);
    Ok(())
}
