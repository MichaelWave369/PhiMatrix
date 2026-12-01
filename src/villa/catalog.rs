//! Reader for the normalized, explicitly approximate HYG v4.1 catalog subset.
//! HYG equinox/epoch 2000 is treated as mean J2000 for this low precision mode.
use super::{coordinates::Location, stellar::{Equatorial, StellarMotion, Observation, observe_mean}, time::JulianDate, Error};
use std::collections::HashSet;
use std::io::{self, Read};
pub const HEADER: &str = "id\tname\tra_deg\tdec_deg\tpm_ra_cosdec_mas_yr\tpm_dec_mas_yr\tmag\tconstellation";
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_STARS: usize = 20_000;
#[derive(Debug)]
pub enum CatalogError { Io(io::Error), Invalid(usize), TooLarge, Geometry(Error) }
impl std::fmt::Display for CatalogError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"stellar catalog: {self:?}") }
}
impl std::error::Error for CatalogError {}
#[derive(Debug, Clone)]
pub struct Star { pub id:u32, pub name:String, pub magnitude:f64, pub constellation:String, motion:StellarMotion }
impl Star {
    pub fn position(&self,tt:JulianDate)->Result<Equatorial,Error> { self.motion.mean_of_date(tt) }
    pub fn observe(&self,tt:JulianDate,site:Location,gmst:f64)->Result<Observation,Error> { observe_mean(self.position(tt)?,site,gmst) }
}
pub fn read_catalog(input:impl Read)->Result<Vec<Star>,CatalogError> {
    let mut bytes=Vec::new();
    input.take((MAX_BYTES+1) as u64).read_to_end(&mut bytes).map_err(CatalogError::Io)?;
    if bytes.len()>MAX_BYTES { return Err(CatalogError::TooLarge); }
    let text=std::str::from_utf8(&bytes).map_err(|_|CatalogError::Invalid(1))?;
    let mut lines=text.lines();
    if lines.next()!=Some(HEADER) { return Err(CatalogError::Invalid(1)); }
    let mut seen=HashSet::new();
    let mut stars=Vec::new();
    let epoch=JulianDate::from_f64(2451545.).map_err(CatalogError::Geometry)?;
    for (i,line) in lines.enumerate() {
        if stars.len()>=MAX_STARS { return Err(CatalogError::TooLarge); }
        let err=||CatalogError::Invalid(i+2);
        let c:Vec<_>=line.split('\t').collect();
        if c.len()!=8 || c[1].len()>160 || c[1].chars().any(char::is_control) || c[7].len()!=3 || !c[7].bytes().all(|b|b.is_ascii_alphabetic()) { return Err(err()); }
        let id=c[0].parse::<u32>().map_err(|_|err())?;
        if id==0 || !seen.insert(id) { return Err(err()); }
        let num=|n:usize|c[n].parse::<f64>().map_err(|_|err());
        let ra=num(2)?; let dec=num(3)?; let pmra=num(4)?; let pmdec=num(5)?; let mag=num(6)?;
        if !(0.0..360.0).contains(&ra) || !(-10.0..=6.5).contains(&mag) || pmra.abs()==9999.99 || pmdec.abs()==9999.99 { return Err(err()); }
        let motion=StellarMotion::new(Equatorial::new(ra,dec).map_err(|_|err())?,epoch,pmra,pmdec).map_err(|_|err())?;
        stars.push(Star{id,name:c[1].to_owned(),magnitude:mag,constellation:c[7].to_owned(),motion});
    }
    if stars.is_empty() { return Err(CatalogError::Invalid(2)); }
    stars.sort_by_key(|s|s.id);
    Ok(stars)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn parse(rows:&str)->Result<Vec<Star>,CatalogError> { read_catalog(format!("{HEADER}\n{rows}").as_bytes()) }
    #[test] fn strict_and_sorted() {
        let rows="2\tSynthetic B\t30\t0\t0\t0\t1\tOri\n1\tSynthetic A\t0\t20\t1\t2\t2\tAnd\n";
        let s=parse(rows).unwrap(); assert_eq!(s.iter().map(|s|s.id).collect::<Vec<_>>(),vec![1,2]);
        let p=s[1].position(JulianDate::from_f64(2451545.).unwrap()).unwrap(); assert!((p.ra_deg()-30.).abs()<1e-10);
        assert!(parse(&(rows.to_owned()+rows)).is_err());
        for row in ["0\tSun\t0\t0\t0\t0\t0\tOri","1\tA\t360\t0\t0\t0\t1\tOri","1\tA\t0\tNaN\t0\t0\t1\tOri","1\tA\t0\t0\t9999.99\t0\t1\tOri","1\tA\t0\t0\t0\t0\t7\tOri","1\tA\t0\t0\t0\t0\t1\tXX"] { assert!(parse(row).is_err(),"{row}"); }
        assert!(parse("").is_err());
        assert!(matches!(read_catalog(io::repeat(b'x')),Err(CatalogError::TooLarge)));
    }
}
