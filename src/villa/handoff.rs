//! Read-only, explicitly synthetic clock handoff; no physical synchronization authority.
use super::{time::JulianDate, coordinates::Location, instrument::Snapshot, Error};
use crate::nested::Nested;
pub const MAX_TICK:i64=1_000_000_000;
pub const MAX_DEN:u32=256;
pub const MAX_SECONDS_PER_TICK:i64=86400;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ExactTick { numerator:i64, denominator:u32 }
fn gcd(mut a:u64,mut b:u64)->u64{while b!=0{let t=a%b;a=b;b=t;}a}
impl ExactTick {
    /// Canonical fraction representing a continuous synthetic tick, NOT a timestamp.
    pub fn new(numerator:i64,denominator:u32)->Result<Self,Error>{
        if denominator==0 || denominator>MAX_DEN || numerator.unsigned_abs()>MAX_TICK as u64*u64::from(denominator) || gcd(numerator.unsigned_abs(),u64::from(denominator))!=1 {return Err(Error::Range);}
        Ok(Self{numerator,denominator})
    }
    pub fn numerator(self)->i64{self.numerator}
    pub fn denominator(self)->u32{self.denominator}
    pub fn floor(self)->i64{self.numerator.div_euclid(i64::from(self.denominator))}
}
#[derive(Debug,Clone,Copy)]
pub struct Mapping { epoch_ut1:JulianDate, seconds_num:i64, seconds_den:u32 }
impl Mapping {
    /// Caller assigns an artificial UT1 epoch and scale. It is never measured Earth time.
    pub fn new(epoch_ut1:JulianDate,seconds_num:i64,seconds_den:u32)->Result<Self,Error>{
        if seconds_den==0 || seconds_den>MAX_DEN || seconds_num.unsigned_abs()>MAX_SECONDS_PER_TICK as u64*u64::from(seconds_den) || gcd(seconds_num.unsigned_abs(),u64::from(seconds_den))!=1 {return Err(Error::Range);}
        Ok(Self{epoch_ut1,seconds_num,seconds_den})
    }
    pub fn offset_seconds(self,tick:ExactTick)->(i128,i128){
        let n=i128::from(tick.numerator)*i128::from(self.seconds_num);
        let d=i128::from(tick.denominator)*i128::from(self.seconds_den);
        // Both denominators are <=256, so the divisor is <=65536.
        let g=gcd(n.rem_euclid(d) as u64,d as u64) as i128;
        (n/g,d/g)
    }
    pub fn map(self,tick:ExactTick)->Result<JulianDate,Error>{
        let (n,d)=self.offset_seconds(tick);
        // Bound the mapped duration before floating conversion. Retain exact offset separately.
        if n.unsigned_abs()> (86_400_000_000u128)*(d as u128){return Err(Error::Range);}
        self.epoch_ut1.shift_seconds(n.div_euclid(d) as f64+n.rem_euclid(d) as f64/d as f64)
    }
}
#[derive(Debug)]
pub enum BoundaryError { Access(crate::nested::Error), Reference(Error) }
impl std::fmt::Display for BoundaryError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"Villa handoff: {self:?}")}
}
impl std::error::Error for BoundaryError{}
/// Use the agent-facing adjacency/permission check, not trusted host diagnostics.
/// Returns an astronomical snapshot of an assigned synthetic epoch, not authority over either world.
pub fn from_nested(world:&Nested,from:usize,to:usize,mapping:Mapping,observer:Location,delta_t:f64)->Result<Snapshot,BoundaryError>{
    let view=world.request(from,to).map_err(BoundaryError::Access)?;
    let tick=ExactTick::new(i64::from(view.tick),1).map_err(BoundaryError::Reference)?;
    let ut1=mapping.map(tick).map_err(BoundaryError::Reference)?;
    Snapshot::new(ut1,observer,delta_t).map_err(BoundaryError::Reference)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::nested::{Boundary,Rate};
    #[test]fn fractional_and_signed(){
        let j=JulianDate::from_f64(2451545.).unwrap();
        let m=Mapping::new(j,3,2).unwrap();
        let t=ExactTick::new(-1,3).unwrap();
        assert_eq!(t.floor(),-1);
        assert_eq!(m.offset_seconds(t),(-1,2));
        assert!((m.map(t).unwrap().seconds_since(j)+0.5).abs()<1e-8);
        assert!(ExactTick::new(2,4).is_err());
        assert!(ExactTick::new(1,257).is_err());
        assert!(Mapping::new(j,2,4).is_err());
        assert!(ExactTick::new(i64::MIN,1).is_err());
        assert_eq!(Mapping::new(j,0,1).unwrap().offset_seconds(t),(0,1));
    }
    #[test]fn nested_permission_and_replay(){
        let mut w=Nested::new(369);
        let open=w.add(0,6,Rate::new(1,3).unwrap(),Boundary::OPEN).unwrap();
        let closed=w.add(0,9,Rate::new(1,1).unwrap(),Boundary::CLOSED).unwrap();
        let grand=w.add(open,36,Rate::new(3,1).unwrap(),Boundary::OPEN).unwrap();
        for _ in 0..10{w.step().unwrap();}
        let before=w.clone();
        let j=JulianDate::from_f64(2451545.).unwrap();
        let m=Mapping::new(j,60,1).unwrap();
        let site=Location::new(43.77,11.25).unwrap();
        assert!(matches!(from_nested(&w,0,closed,m,site,64.),Err(BoundaryError::Access(crate::nested::Error::Denied))));
        assert!(matches!(from_nested(&w,0,grand,m,site,64.),Err(BoundaryError::Access(crate::nested::Error::NotAdjacent))));
        let a=from_nested(&w,0,open,m,site,64.).unwrap();
        assert!((a.ut1.seconds_since(j)-180.).abs()<1e-7);
        assert_eq!(a,from_nested(&w,0,open,m,site,64.).unwrap());
        assert_eq!(w,before);
    }
}
