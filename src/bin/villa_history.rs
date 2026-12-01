use phimatrix::villa::{catalog::read_catalog,coordinates::Location,historical::{HistoricalInstant,compare},time::{Calendar,Date}};
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=15 {return Err("usage: villa_history FILE gregorian|julian LAT LON HIST_YEAR MONTH DAY LMT_SECONDS DELTA_T REF_YEAR MONTH DAY LMT_SECONDS REF_DELTA_T HIST_DELTA_T_SPAN".into());}
    let cal=match a[1].as_str(){"gregorian"=>Calendar::Gregorian,"julian"=>Calendar::Julian,_=>return Err("invalid calendar".into())};
    let site=Location::new(a[2].parse()?,a[3].parse()?)?;
    let instant=|i:usize|->Result<HistoricalInstant,Box<dyn std::error::Error>>{
        Ok(HistoricalInstant::from_local_mean(Date::new(a[i].parse()?,a[i+1].parse()?,a[i+2].parse()?,cal)?,a[i+3].parse()?,site,a[i+4].parse()?)?)
    };
    let h=instant(4)?; let r=instant(9)?; let span:f64=a[14].parse()?;
    let stars=read_catalog(std::fs::File::open(&a[0])?)?;
    eprintln!("MODERN_APPROXIMATION; catalog unverified; calendar={cal:?}; LMT=UT1+longitude*240s; historical UT1 JD={:.12}; TT JD={:.12}; Delta T={}s; reference UT1 JD={:.12}; TT JD={:.12}; Delta T={}s; sensitivity endpoints +/-{}s, not bounds",h.ut1.value(),h.tt.value(),h.delta_t_seconds,r.ut1.value(),r.tt.value(),r.delta_t_seconds,span);
    // Prepare all rows before publication so invalid dates do not produce partial output.
    let results=stars.iter().map(|s|compare(s,h,r,span)).collect::<Result<Vec<_>,_>>()?;
    println!("id\tname\thistorical_alt_deg\treference_alt_deg\thistorical_hour_deg\treference_hour_deg\tcommon_frame_motion_deg\thistorical_alt_low_dt_deg\thistorical_alt_high_dt_deg");
    for (s,c) in stars.iter().zip(results){
        println!("{}\t{}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}",s.id,s.name,c.historical.horizontal.altitude_deg,c.reference.horizontal.altitude_deg,c.historical.hour_angle_deg,c.reference.hour_angle_deg,c.common_frame_displacement_deg,c.delta_t_endpoint_altitudes_deg[0],c.delta_t_endpoint_altitudes_deg[1]);
    }
    Ok(())
}
