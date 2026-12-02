use phimatrix::villa::{coordinates::Location,mechanical::{dial_reference,ideal_train,Mesh},time::JulianDate,Daylight};
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(2);}}
fn run()->Result<(),Box<dyn std::error::Error>>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    match a.first().map(String::as_str){
        Some("dial") if a.len()==5=>{
            let d=dial_reference(JulianDate::from_f64(a[1].parse()?)?,Location::new(a[2].parse()?,a[3].parse()?)?,a[4].parse()?)?;
            let daylight=match d.daylight{
                Daylight::Normal{rise_hour,set_hour}=>format!(r#"{{"state":"Normal","rise_apparent_hours":{},"set_apparent_hours":{}}}"#,rise_hour,set_hour),
                x=>format!(r#"{{"state":"{:?}"}}"#,x)
            };
            println!(r#"{{"schema":"phimatrix.villa.mechanical/1","classification":"MODERN_FUNCTIONAL_REFERENCE","mean_24h_deg":{},"apparent_24h_deg":{},"mean_12h_deg":{},"declination_deg":{},"daylight":{}}}"#,d.mean_hour_deg,d.apparent_hour_deg,d.mean_twelve_hour_deg,d.declination_deg,daylight);
        }
        Some("train") if a.len()>=3 && a.len()<=19=>{
            let mut meshes=Vec::new();
            for item in &a[3..]{
                let p:Vec<_>=item.split(':').collect();
                if p.len()!=3 {return Err("mesh syntax DRIVER:DRIVEN:external|internal".into());}
                let internal=match p[2]{"external"=>false,"internal"=>true,_=>return Err("invalid mesh type".into())};
                meshes.push(Mesh{driver_teeth:p[0].parse()?,driven_teeth:p[1].parse()?,internal});
            }
            let r=ideal_train(&meshes)?;
            let (n,d)=r.phase(a[1].parse()?,a[2].parse()?)?;
            println!(r#"{{"schema":"phimatrix.villa.gear-reference/1","classification":"GENERIC_IDEAL_KINEMATICS","ratio_numerator":"{}","ratio_denominator":"{}","phase_numerator":"{}","phase_denominator":"{}"}}"#,r.numerator(),r.denominator(),n,d);
        }
        _=>return Err("usage: villa_mechanical dial UT1_JD LAT LON HORIZON_DEG | train TICK TICKS_PER_TURN [DRIVER:DRIVEN:external|internal ...]".into())
    }
    Ok(())
}
