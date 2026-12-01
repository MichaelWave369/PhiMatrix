use phimatrix::villa::{stellar::{Equatorial, StellarMotion, observe_mean}, coordinates::Location, time::JulianDate};
fn main() {
    if let Err(e)=run() { eprintln!("{e}"); std::process::exit(2); }
}
fn run()->Result<(),Box<dyn std::error::Error>> {
    let args:Vec<_>=std::env::args().skip(1).collect();
    if args.len()!=9 { return Err("usage: villa_star RA_DEG DEC_DEG EPOCH_TT_JD PM_RA_COSDEC_MAS_YR PM_DEC_MAS_YR TARGET_TT_JD LAT_DEG LON_DEG GMST_DEG".into()); }
    let a:Vec<f64>=args.iter().map(|x|x.parse()).collect::<Result<_,_>>()?;
    let s=StellarMotion::new(Equatorial::new(a[0],a[1])?,JulianDate::from_f64(a[2])?,a[3],a[4])?;
    let p=s.mean_of_date(JulianDate::from_f64(a[5])?)?;
    let o=observe_mean(p,Location::new(a[6],a[7])?,a[8])?;
    let az=o.horizontal.azimuth_deg.map(|x|x.to_string()).unwrap_or_else(||"null".into());
    println!("{{\"schema\":\"phimatrix.villa.star/1\",\"model\":\"IAU1976 mean of date; tangential motion\",\"tt_jd\":{},\"ra_deg\":{},\"dec_deg\":{},\"hour_angle_deg\":{},\"altitude_deg\":{},\"azimuth_deg\":{},\"next_upper_crossing_deg\":{}}}",a[5],p.ra_deg(),p.dec_deg(),o.hour_angle_deg,o.horizontal.altitude_deg,az,o.next_upper_crossing_deg);
    Ok(())
}
