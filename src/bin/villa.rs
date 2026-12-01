use phimatrix::villa::{coordinates::Location, instrument::Snapshot, time::JulianDate};
fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 5 || args[0] != "snapshot" {
        return Err(
            "usage: villa snapshot UT1_JD LATITUDE_DEG EAST_LONGITUDE_DEG TT_MINUS_UT1_SECONDS"
                .into(),
        );
    }
    let jd = JulianDate::from_f64(args[1].parse()?)?;
    let observer = Location::new(args[2].parse()?, args[3].parse()?)?;
    let snapshot = Snapshot::new(jd, observer, args[4].parse()?)?;
    println!("{}", snapshot.to_json());
    Ok(())
}
