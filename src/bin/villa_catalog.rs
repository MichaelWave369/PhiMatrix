use phimatrix::villa::{catalog::read_catalog,coordinates::Location,time::JulianDate};
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=5{return Err("usage: villa_catalog FILE TT_JD LAT_DEG LON_DEG GMST_DEG".into());}
    let stars=read_catalog(std::fs::File::open(&a[0])?)?;
    let tt=JulianDate::from_f64(a[1].parse()?)?;
    let site=Location::new(a[2].parse()?,a[3].parse()?)?;
    let gmst:f64=a[4].parse()?;
    println!("id\tname\tra_deg\tdec_deg\taltitude_deg\tazimuth_deg\tmag\tconstellation");
    for s in stars {
        let p=s.position(tt)?;
        let o=s.observe(tt,site,gmst)?;
        if o.horizontal.altitude_deg>=0. {
            println!("{}\t{}\t{:.8}\t{:.8}\t{:.8}\t{}\t{}\t{}",s.id,s.name,p.ra_deg(),p.dec_deg(),o.horizontal.altitude_deg,o.horizontal.azimuth_deg.map(|v|format!("{v:.8}")).unwrap_or_default(),s.magnitude,s.constellation);
        }
    }
    Ok(())
}
