//! Newtonian baryonic radial-force reference for supplied rotation-curve components.
//! No halo, distance rescaling, observational fitting or modified gravity.
pub const KPC_METERS:f64=3.0856775814913673e19;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error{Range,NonFinite}
impl std::fmt::Display for Error{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"baryonic reference: {self:?}")}
}
impl std::error::Error for Error{}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Components{
    pub radius_kpc:f64,pub gas_km_s:f64,pub disk_km_s:f64,pub bulge_km_s:f64,
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct StellarRatios{disk:f64,bulge:f64}
impl StellarRatios{
    pub fn new(disk:f64,bulge:f64)->Result<Self,Error>{
        if !disk.is_finite()||!bulge.is_finite(){return Err(Error::NonFinite);}
        if !(0.0..=10.).contains(&disk)||!(0.0..=10.).contains(&bulge){return Err(Error::Range);}
        Ok(Self{disk,bulge})
    }
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Prediction{
    pub gas_v2:f64,pub disk_v2:f64,pub bulge_v2:f64,
    pub total_v2:f64,pub inward_accel_m_s2:f64,
    // None denotes an outward net force: no real circular speed from this model.
    pub circular_km_s:Option<f64>,
}
fn signed_square(v:f64)->f64{v*v.abs()}
pub fn baryonic(c:Components,ratios:StellarRatios)->Result<Prediction,Error>{
    let vs=[c.gas_km_s,c.disk_km_s,c.bulge_km_s];
    if !c.radius_kpc.is_finite()||!vs.iter().all(|v|v.is_finite()){return Err(Error::NonFinite);}
    if !(1e-6..=1e5).contains(&c.radius_kpc)||vs.iter().any(|v|v.abs()>1e4){return Err(Error::Range);}
    let gas=signed_square(c.gas_km_s);
    let disk=ratios.disk*signed_square(c.disk_km_s);
    let bulge=ratios.bulge*signed_square(c.bulge_km_s);
    let total=gas+disk+bulge;
    Ok(Prediction{gas_v2:gas,disk_v2:disk,bulge_v2:bulge,total_v2:total,
        inward_accel_m_s2:total*1e6/(c.radius_kpc*KPC_METERS),
        circular_km_s:if total<0.{None}else{Some(total.sqrt())}})
}
#[cfg(test)]
mod tests{
    use super::*;
    fn c(r:f64,g:f64,d:f64,b:f64)->Components{Components{radius_kpc:r,gas_km_s:g,disk_km_s:d,bulge_km_s:b}}
    #[test]fn signed_contributions(){
        let p=baryonic(c(2.,-30.,100.,50.),StellarRatios::new(0.5,0.7).unwrap()).unwrap();
        assert_eq!(p.gas_v2,-900.);assert_eq!(p.disk_v2,5000.);assert_eq!(p.bulge_v2,1750.);
        assert_eq!(p.total_v2,5850.);assert_eq!(p.circular_km_s,Some(5850f64.sqrt()));
        assert!(p.inward_accel_m_s2>0.);
        let p=baryonic(c(1.,-10.,-20.,5.),StellarRatios::new(1.,1.).unwrap()).unwrap();
        assert_eq!(p.total_v2,-475.);assert_eq!(p.circular_km_s,None);assert!(p.inward_accel_m_s2<0.);
    }
    #[test]fn cancellation_and_scaling(){
        let p=baryonic(c(2.,-10.,10.,0.),StellarRatios::new(1.,0.).unwrap()).unwrap();
        assert_eq!(p.total_v2,0.);assert_eq!(p.circular_km_s,Some(0.));
        let a=baryonic(c(1.,0.,100.,0.),StellarRatios::new(1.,0.).unwrap()).unwrap();
        let b=baryonic(c(2.,0.,100.,0.),StellarRatios::new(1.,0.).unwrap()).unwrap();
        assert_eq!(a.circular_km_s,b.circular_km_s);assert_eq!(a.inward_accel_m_s2,2.*b.inward_accel_m_s2);
        assert_eq!(a,baryonic(c(1.,0.,100.,0.),StellarRatios::new(1.,0.).unwrap()).unwrap());
    }
    #[test]fn bounds(){
        for (d,b) in [(-1.,1.),(1.,11.)]{assert_eq!(StellarRatios::new(d,b),Err(Error::Range));}
        assert_eq!(StellarRatios::new(f64::NAN,1.),Err(Error::NonFinite));
        let ratios=StellarRatios::new(0.5,0.7).unwrap();
        for x in [c(0.,1.,2.,3.),c(1e6,1.,2.,3.),c(1.,10001.,2.,3.)]{assert_eq!(baryonic(x,ratios),Err(Error::Range));}
        assert_eq!(baryonic(c(1.,f64::INFINITY,2.,3.),ratios),Err(Error::NonFinite));
    }
}
