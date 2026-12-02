//! Scale-independent linear pressureless matter growth in expanding matter/curvature/Lambda FLRW.
//! Radiation, neutrino free streaming, nonlinear scales and modified gravity excluded.
use super::Error;
const START_A:f64=1e-6;
const MAX_Z:f64=20.;
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct GrowthModel{m:f64,k:f64,l:f64}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct GrowthSample{pub z:f64,pub scale_factor:f64,pub growth:f64,pub growth_rate:f64}
impl GrowthModel{
    pub fn new(m:f64,k:f64)->Result<Self,Error>{
        if !m.is_finite()||!k.is_finite(){return Err(Error::NonFinite);}
        let l=1.-(m+k);
        if !(0.05..=1.5).contains(&m)||!(-0.5..=0.5).contains(&k)||k< -m/2.||l<0.{return Err(Error::Range);}
        Ok(Self{m,k,l})
    }
    // Integrate g=D/a with x=ln(a), avoiding the tiny early D amplitude.
    fn rhs(self,x:f64,y:[f64;2])->[f64;2]{
        let a=x.exp();
        let q=self.m+self.k*a+self.l*a.powi(3);
        let om=self.m/q;
        let h=-(3.*self.m+2.*self.k*a)/(2.*q);
        [y[1],-(4.+h)*y[1]-(3.+h-1.5*om)*y[0]]
    }
    fn evolve(self,end:f64,max_step:f64)->[f64;2]{
        let start=START_A.ln();
        let n=((end-start)/max_step).ceil() as usize;
        let dt=(end-start)/n as f64;
        let mut y=[1.,0.];
        let add=|y:[f64;2],k:[f64;2],h:f64|[y[0]+h*k[0],y[1]+h*k[1]];
        for i in 0..n{
            let x=start+i as f64*dt;
            let k1=self.rhs(x,y);
            let k2=self.rhs(x+dt/2.,add(y,k1,dt/2.));
            let k3=self.rhs(x+dt/2.,add(y,k2,dt/2.));
            let k4=self.rhs(x+dt,add(y,k3,dt));
            for j in 0..2{y[j]+=dt*(k1[j]+2.*k2[j]+2.*k3[j]+k4[j])/6.;}
        }
        y
    }
    pub fn sample(self,z:f64)->Result<GrowthSample,Error>{self.sample_step(z,0.005)}
    fn sample_step(self,z:f64,step:f64)->Result<GrowthSample,Error>{
        if !z.is_finite(){return Err(Error::NonFinite);}
        if !(0.0..=MAX_Z).contains(&z){return Err(Error::Range);}
        let a=1./(1.+z);
        let y=self.evolve(a.ln(),step);
        let today=self.evolve(0.,step)[0];
        Ok(GrowthSample{z,scale_factor:a,growth:a*y[0]/today,growth_rate:1.+y[1]/y[0]})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn near(a:f64,b:f64,t:f64){assert!((a-b).abs()<=t*b.abs().max(1e-10),"{a} != {b}");}
    #[test]fn heath_integral_reference(){
        for row in include_str!("../../tests/fixtures/flrw-growth-mpmath.csv").lines().skip(1){
            let v:Vec<f64>=row.split(',').map(|x|x.parse().unwrap()).collect();
            assert_eq!(v.len(),5);
            let model=GrowthModel::new(v[0],v[1]).unwrap();let s=model.sample(v[2]).unwrap();
            near(s.growth,v[3],1e-7);near(s.growth_rate,v[4],1e-7);
            let fine=model.sample_step(v[2],0.0025).unwrap();
            near(s.growth,fine.growth,1e-8);near(s.growth_rate,fine.growth_rate,1e-8);
            assert_eq!(s,model.sample(v[2]).unwrap());
        }
    }
    #[test]fn matter_only_exact(){
        let m=GrowthModel::new(1.,0.).unwrap();
        for z in [0.,0.1,1.,5.,20.]{
            let s=m.sample(z).unwrap();near(s.growth,s.scale_factor,1e-12);near(s.growth_rate,1.,1e-12);
        }
    }
    #[test]fn rejection_and_normalization(){
        assert!(GrowthModel::new(0.,0.).is_err());
        assert!(GrowthModel::new(0.3,-0.2).is_err());
        assert!(GrowthModel::new(0.9,0.2).is_err());
        assert!(GrowthModel::new(f64::NAN,0.).is_err());
        let m=GrowthModel::new(0.315,0.).unwrap();
        assert_eq!(m.sample(0.).unwrap().growth,1.);
        assert!(m.sample(21.).is_err());assert!(m.sample(-1.).is_err());assert!(m.sample(f64::INFINITY).is_err());
        assert!(m.sample(5.).unwrap().growth<m.sample(1.).unwrap().growth);
    }
}
