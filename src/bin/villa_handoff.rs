use phimatrix::villa::{handoff::{ExactTick,Mapping},time::JulianDate};
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    if a.len()!=5{return Err("usage: villa_handoff EPOCH_UT1_JD SECONDS_NUM SECONDS_DEN TICK_NUM TICK_DEN".into());}
    let epoch=JulianDate::from_f64(a[0].parse()?)?;
    let m=Mapping::new(epoch,a[1].parse()?,a[2].parse()?)?;
    let t=ExactTick::new(a[3].parse()?,a[4].parse()?)?;
    let (n,d)=m.offset_seconds(t);
    let jd=m.map(t)?;
    println!(r#"{{"schema":"phimatrix.villa.clock-handoff/1","authority":"NONE","classification":"SYNTHETIC_ASSIGNED_EPOCH","tick_floor":"{}","offset_num_seconds":"{}","offset_den_seconds":"{}","epoch_ut1_jd":{:.12},"mapped_ut1_jd":{:.12},"mapped_offset_seconds":{:.12}}}"#,t.floor(),n,d,epoch.value(),jd.value(),jd.seconds_since(epoch));
    Ok(())
}
