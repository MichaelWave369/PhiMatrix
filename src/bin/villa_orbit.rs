use phimatrix::villa::{
    orbit::{snapshot_json, venus_alignment_near},
    time::JulianDate,
};
fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().skip(1).collect();
    if a.len() != 2 {
        return Err("usage: villa_orbit snapshot|venus TDB_JULIAN_DATE".into());
    }
    let tdb = JulianDate::from_f64(a[1].parse()?)?;
    match a[0].as_str() {
        "snapshot" => println!("{}", snapshot_json(tdb)?),
        "venus" => {
            let m = venus_alignment_near(tdb)?;
            println!("{{\"schema\":\"phimatrix.villa.alignment/1\",\"model\":\"JPL fitted Kepler approximation, EMB observer, no light time\",\"tdb_jd\":{:.12},\"separation_deg\":{:.9},\"foreground\":{}}}",m.tdb.value(),m.separation_deg,m.foreground);
        }
        _ => return Err("expected snapshot or venus".into()),
    }
    Ok(())
}
