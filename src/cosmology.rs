//! Bounded flat FLRW background with matter, radiation and cosmological constant.
//! Model inputs are supplied parameters, not an observational fit.
pub mod curvature;
pub mod growth;
pub const C_KM_S:f64=299_792.458;
pub const MPC_KM:f64=3.0856775814913673e19;
pub const GYR_SECONDS:f64=31_557_600_000_000_000.;
pub const MAX_REDSHIFT:f64=10_000.;
const PANELS:usize=8192;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error{Range,NonFinite}
impl std::fmt::Display for Error{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"FLRW reference: {self:?}")}}
impl std::error::Error for Error{}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct FlatFlrw{h0:f64,matter:f64,radiation:f64,lambda:f64}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Sample{
    pub z:f64,pub scale_factor:f64,pub hubble_km_s_mpc:f64,
    pub age_gyr:f64,pub lookback_gyr:f64,pub comoving_mpc:f64,
    pub angular_mpc:f64,pub luminosity_mpc:f64,
    pub omega_m_z:f64,pub omega_r_z:f64,pub omega_lambda_z:f64,
}
fn integrate(f:impl Fn(f64)->f64,lo:f64,hi:f64,n:usize)->f64{
    if lo==hi{return 0.;}
    let h=(hi-lo)/n as f64;
    let mut sum=f(lo)+f(hi);
    for i in 1..n{sum+=if i%2==0{2.}else{4.}*f(lo+h*i as f64);}
    sum*h/3.
}
impl FlatFlrw{
    pub fn new(h0:f64,matter:f64,radiation:f64)->Result<Self,Error>{
        if ![h0,matter,radiation].iter().all(|x|x.is_finite()){return Err(Error::NonFinite);}
        if !(30.0..=120.).contains(&h0) || matter<0. || radiation<0. || matter+radiation>1. || matter+radiation<0.01{return Err(Error::Range);}
        Ok(Self{h0,matter,radiation,lambda:1.-(matter+radiation)})
    }
    fn q(self,a:f64)->f64{self.radiation+self.matter*a+self.lambda*a.powi(4)}
    fn age_integrand(self,s:f64)->f64{
        if s==0.{return 0.;}
        2.*s.powi(3)/self.q(s*s).sqrt()
    }
    fn distance_integrand(self,s:f64)->f64{
        if s==0.{return if self.radiation==0.{2./self.matter.sqrt()}else{0.};}
        2.*s/self.q(s*s).sqrt()
    }
    pub fn sample(self,z:f64)->Result<Sample,Error>{self.sample_panels(z,PANELS)}
    fn sample_panels(self,z:f64,n:usize)->Result<Sample,Error>{
        if !z.is_finite(){return Err(Error::NonFinite);}
        if !(0.0..=MAX_REDSHIFT).contains(&z){return Err(Error::Range);}
        let a=1./(1.+z);let s=a.sqrt();let q=self.q(a);
        let time=MPC_KM/self.h0/GYR_SECONDS;
        let age=time*integrate(|x|self.age_integrand(x),0.,s,n);
        let lookback=time*integrate(|x|self.age_integrand(x),s,1.,n);
        let d=C_KM_S/self.h0*integrate(|x|self.distance_integrand(x),s,1.,n);
        Ok(Sample{z,scale_factor:a,hubble_km_s_mpc:self.h0*q.sqrt()/a.powi(2),
            age_gyr:age,lookback_gyr:lookback,comoving_mpc:d,angular_mpc:a*d,luminosity_mpc:d/a,
            omega_m_z:self.matter*a/q,omega_r_z:self.radiation/q,omega_lambda_z:self.lambda*a.powi(4)/q})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn near(a:f64,b:f64,t:f64){assert!((a-b).abs()<=t*b.abs().max(1e-10),"{a} != {b}");}
    #[test]fn exact_limits(){
        for (m,r,p) in [(1.,0.,1.5),(0.,1.,2.)]{
            let model=FlatFlrw::new(70.,m,r).unwrap();let t=MPC_KM/70./GYR_SECONDS;
            for z in [0.,1.,3.,1100.,10000.]{
                let s=model.sample(z).unwrap();let a=s.scale_factor;
                near(s.hubble_km_s_mpc,70.*a.powf(-p),1e-12);
                near(s.age_gyr,t*a.powf(p)/p,1e-9);
                near(s.comoving_mpc,C_KM_S/70.*(1.-a.powf(p-1.))/(p-1.),1e-9);
                near(s.omega_m_z+s.omega_r_z+s.omega_lambda_z,1.,1e-12);
            }
        }
    }
    #[test]fn fixture_oracle(){
        for row in include_str!("../tests/fixtures/flrw-mpmath.csv").lines().skip(1){
            let v:Vec<f64>=row.split(',').map(|x|x.parse().unwrap()).collect();
            let m=FlatFlrw::new(v[0],v[1],v[2]).unwrap();let s=m.sample(v[3]).unwrap();
            for (x,y) in [s.hubble_km_s_mpc,s.age_gyr,s.lookback_gyr,s.comoving_mpc,s.angular_mpc,s.luminosity_mpc].iter().zip(&v[4..]){near(*x,*y,1e-7);}
            let coarse=m.sample_panels(v[3],4096).unwrap();
            near(s.age_gyr,coarse.age_gyr,1e-7);near(s.comoving_mpc,coarse.comoving_mpc,1e-7);
            assert_eq!(s,m.sample(v[3]).unwrap());
        }
    }
    #[test]fn reject_invalid(){
        for (h,m,r) in [(0.,0.3,0.),(70.,-0.1,0.),(70.,0.9,0.2),(70.,0.,0.)]{assert_eq!(FlatFlrw::new(h,m,r),Err(Error::Range));}
        assert_eq!(FlatFlrw::new(f64::NAN,0.3,0.),Err(Error::NonFinite));
        let m=FlatFlrw::new(70.,0.3,0.).unwrap();
        assert_eq!(m.sample(-1.),Err(Error::Range));assert_eq!(m.sample(10001.),Err(Error::Range));assert_eq!(m.sample(f64::INFINITY),Err(Error::NonFinite));
    }
}
