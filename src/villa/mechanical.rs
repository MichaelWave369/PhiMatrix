//! Modern functional reference inspired by documented world-clock indications.
//! Generic ideal gear kinematics are NOT recovered Villa gearing, dimensions or construction.
use super::{checked, coordinates::Location, solar::{solar_position, daylight_at_altitude}, time::JulianDate, Daylight, Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio { numerator: i128, denominator: i128 }
fn gcd(mut a:u128, mut b:u128)->u128 { while b!=0 { let r=a%b; a=b; b=r; } a }
impl Ratio {
    pub fn identity()->Self { Self{numerator:1,denominator:1} }
    pub fn numerator(self)->i128 { self.numerator }
    pub fn denominator(self)->i128 { self.denominator }
    fn multiply(self,n:i128,d:i128)->Result<Self,Error>{
        // Reduce the incoming mesh first, then cross-cancel two canonical fractions.
        // This preserves a positive denominator and coprime numerator/denominator.
        let g=gcd(n.unsigned_abs(),d as u128) as i128;
        let (n,d)=(n/g,d/g);
        let a=gcd(self.numerator.unsigned_abs(),d as u128) as i128;
        let b=gcd(n.unsigned_abs(),self.denominator as u128) as i128;
        let numerator=(self.numerator/a).checked_mul(n/b).ok_or(Error::Overflow)?;
        let denominator=(self.denominator/b).checked_mul(d/a).ok_or(Error::Overflow)?;
        Ok(Self{numerator,denominator})
    }
    /// Exact output turn phase at a signed integral input tick, zero initial alignment.
    /// Returns a reduced fraction in [0,1); no floating-point drift or accumulating state.
    pub fn phase(self,tick:i64,ticks_per_turn:u32)->Result<(i128,i128),Error>{
        if ticks_per_turn==0 { return Err(Error::Range); }
        let n=self.numerator.checked_mul(i128::from(tick)).ok_or(Error::Overflow)?;
        let d=self.denominator.checked_mul(i128::from(ticks_per_turn)).ok_or(Error::Overflow)?;
        let remainder=n.rem_euclid(d);
        let g=gcd(remainder as u128,d as u128) as i128;
        Ok((remainder/g,d/g))
    }
}
#[derive(Debug,Clone,Copy)]
pub struct Mesh { pub driver_teeth:u32, pub driven_teeth:u32, pub internal:bool }
/// Independent stages; the output of one stage drives the next at the same shaft speed.
/// External meshes reverse direction; internal meshes preserve direction.
/// Teeth counts alone do not establish physical feasibility, pitch or interference.
pub fn ideal_train(meshes:&[Mesh])->Result<Ratio,Error>{
    if meshes.len()>16 { return Err(Error::Range); }
    let mut ratio=Ratio::identity();
    for m in meshes {
        if !(1..=10_000).contains(&m.driver_teeth) || !(1..=10_000).contains(&m.driven_teeth) { return Err(Error::Range); }
        if m.internal && m.driven_teeth<=m.driver_teeth {
            // This convention models a driver pinion meshing into a larger ring.
            return Err(Error::Range);
        }
        let n=i128::from(m.driver_teeth)*if m.internal {1} else {-1};
        ratio=ratio.multiply(n,i128::from(m.driven_teeth))?;
    }
    Ok(ratio)
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct DialReference {
    pub longitude_deg:f64,
    pub mean_hour_deg:f64,
    pub apparent_hour_deg:f64,
    pub mean_twelve_hour_deg:f64,
    pub apparent_solar_hours:f64,
    pub declination_deg:f64,
    /// Fixed declination approximation, local apparent hours, not civil timestamps.
    pub daylight:Daylight,
}
/// Clockwise dial angles with midnight at zero on 24h dial, 12h hand at zero at noon/midnight.
/// Longitude east positive. Solar reference uses existing approximate ephemeris.
pub fn dial_reference(ut1:JulianDate,site:Location,horizon_deg:f64)->Result<DialReference,Error>{
    checked(horizon_deg,-18.,0.)?;
    let sun=solar_position(ut1,site)?;
    Ok(DialReference{
        longitude_deg:site.longitude_deg(),
        mean_hour_deg:sun.local_mean_solar_hours*15.,
        apparent_hour_deg:sun.local_apparent_solar_hours*15.,
        mean_twelve_hour_deg:(sun.local_mean_solar_hours*30.).rem_euclid(360.),
        apparent_solar_hours:sun.local_apparent_solar_hours,
        declination_deg:sun.coordinates.declination_deg,
        daylight:daylight_at_altitude(site.latitude_deg(),sun.coordinates.declination_deg,horizon_deg)?,
    })
}

#[cfg(test)]
mod tests{
    use super::*;
    fn mesh(a:u32,b:u32,internal:bool)->Mesh{Mesh{driver_teeth:a,driven_teeth:b,internal}}
    fn near(a:f64,b:f64){assert!((a-b).abs()<1e-8,"{a} != {b}");}
    #[test] fn exact_ratios_and_reverse(){
        let r=ideal_train(&[mesh(12,48,false),mesh(20,60,false)]).unwrap();
        assert_eq!((r.numerator(),r.denominator()),(1,12));
        assert_eq!(r.phase(12,1),Ok((0,1)));
        assert_eq!(r.phase(1,1),Ok((1,12)));
        assert_eq!(r.phase(-1,1),Ok((11,12)));
        let reverse=ideal_train(&[mesh(12,48,false)]).unwrap();
        assert_eq!(reverse.phase(1,1),Ok((3,4)));
        let internal=ideal_train(&[mesh(12,48,true)]).unwrap();
        assert_eq!(internal.phase(1,1),Ok((1,4)));
        assert_eq!(Ratio::identity().phase(i64::MIN,1),Ok((0,1)));
    }
    #[test] fn canonical_mesh_and_compound_invariants(){
        for driver in 1..=36 {
            for driven in 1..=48 {
                for internal in [false,true] {
                    if internal && driven<=driver { continue; }
                    let r=ideal_train(&[mesh(driver,driven,internal)]).unwrap();
                    assert!(r.denominator()>0);
                    assert_eq!(gcd(r.numerator().unsigned_abs(),r.denominator() as u128),1);
                    let signed=i128::from(driver)*if internal {1} else {-1};
                    assert_eq!(r.numerator()*i128::from(driven),signed*r.denominator());
                    let two=ideal_train(&[mesh(driver,driven,internal),mesh(driven,driver,false)]).unwrap();
                    assert_eq!((two.numerator(),two.denominator()),(if internal {-1} else {1},1));
                }
            }
        }
        assert_eq!(ideal_train(&[mesh(10000,10000,false);16]),Ok(Ratio::identity()));
    }
    #[test] fn validation_and_overflow(){
        assert_eq!(ideal_train(&[mesh(0,10,false)]),Err(Error::Range));
        assert_eq!(ideal_train(&[mesh(20,10,true)]),Err(Error::Range));
        assert_eq!(ideal_train(&[mesh(1,1,false);17]),Err(Error::Range));
        assert_eq!(ideal_train(&[mesh(9999,1,false);16]),Err(Error::Overflow));
        assert_eq!(Ratio::identity().phase(0,0),Err(Error::Range));
    }
    #[test] fn solar_dial_longitude_and_polar_state(){
        let j=JulianDate::from_f64(2451545.).unwrap();
        let a=dial_reference(j,Location::new(0.,0.).unwrap(),0.).unwrap();
        let b=dial_reference(j,Location::new(0.,15.).unwrap(),0.).unwrap();
        near(a.mean_hour_deg,180.);
        near(b.mean_hour_deg,195.);
        near(b.mean_twelve_hour_deg,30.);
        near((b.apparent_hour_deg-a.apparent_hour_deg).rem_euclid(360.),15.);
        let polar=dial_reference(j,Location::new(89.,0.).unwrap(),0.).unwrap();
        assert_eq!(polar.daylight,Daylight::AlwaysBelow);
        assert_eq!(dial_reference(j,Location::new(0.,0.).unwrap(),1.),Err(Error::Range));
    }
}
