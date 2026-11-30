use phimatrix::{continuity::{Session,CHECKPOINT_BYTES},experiment::fingerprint,ObservationMode};
use std::{fs::{File,OpenOptions},io::{Read,Write},error::Error};
fn load(path: &str) -> Result<Session,Box<dyn Error>> {
    let mut data=Vec::new();
    File::open(path)?.take((CHECKPOINT_BYTES+1) as u64).read_to_end(&mut data)?;
    Ok(Session::decode(&data)?)
}
fn save(path: &str,s: &Session) -> Result<(),Box<dyn Error>> {
    let bytes=s.encode()?;
    // Never overwrite an existing checkpoint. A failed write may leave an invalid new file.
    let mut file=OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(())
}
fn main() {
    if let Err(e)=run() { eprintln!("{e}"); std::process::exit(1); }
}
fn run() -> Result<(),Box<dyn Error>> {
    let args: Vec<String>=std::env::args().skip(1).collect();
    let s=match args.as_slice() {
        [cmd,seed,mode,strength,ticks,out] if cmd=="create" => {
            let mode=match mode.as_str() {
                "local"=>ObservationMode::Local,"global"=>ObservationMode::GlobalCue,
                _=>return Err("mode must be local or global".into()),
            };
            let mut s=Session::new(seed.parse()?,mode,strength.parse()?);
            s.advance(ticks.parse()?)?;
            save(out,&s)?;
            s
        }
        [cmd,input,ticks,out] if cmd=="resume" => {
            let mut s=load(input)?;
            s.advance(ticks.parse()?)?;
            save(out,&s)?;
            s
        }
        [cmd,input] if cmd=="inspect" => load(input)?,
        [cmd,a,b] if cmd=="compare" => {
            if load(a)? != load(b)? { return Err("checkpoint states differ".into()); }
            println!("identical checkpoint states");
            return Ok(());
        }
        _=>return Err("Usage: continuity create SEED local|global STRENGTH TICKS NEW_FILE | resume INPUT TICKS NEW_FILE | inspect INPUT | compare A B".into())
    };
    println!("tick={} mode={} strength={} state={:016x}",s.world.tick,s.mode.label(),s.strength,fingerprint(&s.world));
    Ok(())
}
