//! Bounded expanding matter/radiation/Lambda FLRW with signed curvature.
//! Curvature is a geometric Friedmann term, not a material energy component.
use super::{integrate, Error, C_KM_S, MPC_KM, GYR_SECONDS, MAX_REDSHIFT, PANELS};
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct CurvedFlrw{h0:f64,m:f64,r:f64,k:f64,l:f64}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct CurvedSample{
    pub z:f64,pub scale_factor:f64,pub hubble_km_s_mpc:f64,
    pub age_gyr:f64,pub lookback_gyr:f64,pub radial_mpc:f64,pub transverse_mpc:f64,
    pub angular_mpc:f64,pub luminosity_mpc:f64,
    pub omega_m:f64,pub omega_r:f64,pub omega_k:f64,pub omega_lambda:f64,
}
impl CurvedFlrw{
    pub fn new(h0:f64,m:f64,r:f64,k:f64)->Result<Self,Error>{
        if ![h0,m,r,k].iter().all(|x|x.is_finite()){return Err(Error::NonFinite);}
        let l=1.-(m+r+k);
        // Sufficient positivity bound on Q(a) for 0<a<=1, not the full FLRW domain.
        if !(30.0..=120.).contains(&h0) || m<0. || r<0. || m+r<0.01 || l<0.
            || !(-0.5..=0.5).contains(&k) || k< -m/2. {return Err(Error::Range);}
        Ok(Self{h0,m,r,k,l})
    }
    fn q(self,a:f64)->f64{self.r+self.m*a+self.k*a*a+self.l*a.powi(4)}
    fn age_integrand(self,s:f64)->f64{if s==0.{0.}else{2.*s.powi(3)/self.q(s*s).sqrt()}}
    fn distance_integrand(self,s:f64)->f64{
        if s==0.{if self.r==0.{2./self.m.sqrt()}else{0.}}else{2.*s/self.q(s*s).sqrt()}
    }
    pub fn sample(self,z:f64)->Result<CurvedSample,Error>{self.sample_panels(z,PANELS)}
    fn sample_panels(self,z:f64,n:usize)->Result<CurvedSample,Error>{
        if !z.is_finite(){return Err(Error::NonFinite);}
        if !(0.0..=MAX_REDSHIFT).contains(&z){return Err(Error::Range);}
        let a=1./(1.+z);let s=a.sqrt();let q=self.q(a);
        let t=MPC_KM/self.h0/GYR_SECONDS;
        let age=t*integrate(|x|self.age_integrand(x),0.,s,n);
        let lookback=t*integrate(|x|self.age_integrand(x),s,1.,n);
        let chi=integrate(|x|self.distance_integrand(x),s,1.,n);
        let root=self.k.abs().sqrt();let angle=root*chi;
        if self.k<0. && angle>=std::f64::consts::PI{return Err(Error::Range);}
        // Stable near-flat limit: S_k(chi)=chi*(1+k*chi^2/6+...).
        let u=self.k*chi*chi;
        let dm=if angle<1e-4{chi*(1.+u/6.+u*u/120.)}
            else if self.k>0.{angle.sinh()/root}else{angle.sin()/root};
        let dh=C_KM_S/self.h0;
        Ok(CurvedSample{z,scale_factor:a,hubble_km_s_mpc:self.h0*q.sqrt()/a.powi(2),
            age_gyr:age,lookback_gyr:lookback,radial_mpc:dh*chi,transverse_mpc:dh*dm,
            angular_mpc:dh*dm*a,luminosity_mpc:dh*dm/a,omega_m:self.m*a/q,
            omega_r:self.r/q,omega_k:self.k*a*a/q,omega_lambda:self.l*a.powi(4)/q})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn near(a:f64,b:f64,t:f64){assert!((a-b).abs()<=t*b.abs().max(1e-10),"{a} != {b}");}
    #[test]fn independent_curvature_fixtures(){
        for row in include_str!("../../tests/fixtures/flrw-curvature-mpmath.csv").lines().skip(1){
            let v:Vec<f64>=row.split(',').map(|x|x.parse().unwrap()).collect();
            let model=CurvedFlrw::new(v[0],v[1],v[2],v[3]).unwrap();let s=model.sample(v[4]).unwrap();
            for (a,b) in [s.hubble_km_s_mpc,s.age_gyr,s.lookback_gyr,s.radial_mpc,s.transverse_mpc,s.angular_mpc,s.luminosity_mpc].iter().zip(&v[5..]){near(*a,*b,1e-7);}
            near(s.omega_m+s.omega_r+s.omega_k+s.omega_lambda,1.,1e-12);
            near(s.luminosity_mpc,s.angular_mpc*(1.+s.z).powi(2),1e-12);
            let coarse=model.sample_panels(v[4],4096).unwrap();
            near(s.radial_mpc,coarse.radial_mpc,1e-7);
            assert_eq!(s,model.sample(v[4]).unwrap());
        }
    }
    #[test]fn flat_and_near_flat(){
        for z in [0.,1.,1100.,10000.]{
            let f=super::super::FlatFlrw::new(67.4,0.315,0.000092).unwrap().sample(z).unwrap();
            for k in [-1e-12,0.,1e-12]{
                let c=CurvedFlrw::new(67.4,0.315,0.000092,k).unwrap().sample(z).unwrap();
                near(c.transverse_mpc,f.comoving_mpc,1e-10);
                near(c.age_gyr,f.age_gyr,1e-10);
            }
        }
    }
    #[test]fn geometry_and_rejections(){
        let o=CurvedFlrw::new(70.,0.3,0.,0.1).unwrap().sample(2.).unwrap();
        let c=CurvedFlrw::new(70.,0.3,0.,-0.1).unwrap().sample(2.).unwrap();
        assert!(o.transverse_mpc>o.radial_mpc && c.transverse_mpc<c.radial_mpc);
        assert!(CurvedFlrw::new(70.,0.1,0.,-0.2).is_err());
        assert!(CurvedFlrw::new(70.,0.9,0.,0.3).is_err());
        assert!(CurvedFlrw::new(70.,0.3,0.,f64::NAN).is_err());
        assert!(CurvedFlrw::new(70.,0.3,0.,0.1).unwrap().sample(-1.).is_err());
    }
}
