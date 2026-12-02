//! Modern linear transverse ideal-MHD reference, NOT Villa's historical theory.
//! Periodic unit-length domain; dimensionless velocity u and magnetic perturbation b
//! in velocity units. Uniform background, constant density, small perturbations only.
use super::{checked, Error};
pub const MAX_CELLS:usize=4096;
pub const MAX_STEPS:usize=100_000;
pub const MAX_CELL_STEPS:usize=20_000_000;
#[derive(Debug,Clone,PartialEq)]
pub struct Wave {
    plus:Vec<f64>,
    minus:Vec<f64>,
    speed:f64,
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Diagnostics { pub mean_u:f64, pub mean_b:f64, pub energy:f64 }
impl Wave {
    /// u_t = c b_x, b_t = c u_x. z+ = u+b moves left, z- = u-b right.
    pub fn new(u:&[f64],b:&[f64],speed:f64)->Result<Self,Error>{
        checked(speed,0.,1000.)?;
        if u.len()!=b.len() || !(8..=MAX_CELLS).contains(&u.len()) {return Err(Error::Range);}
        let mut plus=Vec::with_capacity(u.len());
        let mut minus=Vec::with_capacity(u.len());
        for (&u,&b) in u.iter().zip(b){
            checked(u,-1.,1.)?; checked(b,-1.,1.)?;
            plus.push(u+b); minus.push(u-b);
        }
        Ok(Self{plus,minus,speed})
    }
    pub fn cells(&self)->usize{self.plus.len()}
    pub fn sample(&self,i:usize)->Option<(f64,f64)>{
        Some(((self.plus.get(i)?+self.minus.get(i)?)*0.5,(self.plus.get(i)?-self.minus.get(i)?)*0.5))
    }
    pub fn diagnostics(&self)->Diagnostics{
        let mut d=Diagnostics{mean_u:0.,mean_b:0.,energy:0.};
        for i in 0..self.cells(){
            let (u,b)=self.sample(i).unwrap();
            d.mean_u+=u;d.mean_b+=b;d.energy+=0.5*(u*u+b*b);
        }
        let n=self.cells() as f64;
        d.mean_u/=n; d.mean_b/=n;d.energy/=n;d
    }
    /// Conservative first-order upwind update, CFL <= 1. Numerical diffusion is
    /// expected for CFL < 1. Reject excessive work before mutating state.
    pub fn advance(&mut self,dt:f64,steps:usize)->Result<(),Error>{
        checked(dt,0.,1.)?;
        let n=self.cells();
        if steps>MAX_STEPS || n.checked_mul(steps).ok_or(Error::Overflow)?>MAX_CELL_STEPS {return Err(Error::Range);}
        let cfl=self.speed*dt*n as f64;
        checked(cfl,0.,1.)?;
        let mut p=vec![0.;n];let mut m=vec![0.;n];
        for _ in 0..steps{
            for i in 0..n{
                p[i]=(1.-cfl)*self.plus[i]+cfl*self.plus[(i+1)%n];
                m[i]=(1.-cfl)*self.minus[i]+cfl*self.minus[(i+n-1)%n];
            }
            std::mem::swap(&mut p,&mut self.plus);
            std::mem::swap(&mut m,&mut self.minus);
        }
        Ok(())
    }
}
/// Manufactured periodic initial conditions, not measured plasma or astronomical data.
pub fn sine_wave(n:usize,speed:f64)->Result<Wave,Error>{
    if !(8..=MAX_CELLS).contains(&n){return Err(Error::Range);}
    let u:Vec<_>=(0..n).map(|i|0.1*(std::f64::consts::TAU*i as f64/n as f64).sin()).collect();
    Wave::new(&u,&u,speed)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn near(a:f64,b:f64,t:f64){assert!((a-b).abs()<t,"{a} != {b}");}
    #[test] fn both_characteristic_directions(){
        let n=32;
        let mut u=vec![0.;n];let mut b=vec![0.;n];
        u[4]=0.2;b[4]=0.2;u[20]=0.3;b[20]=-0.3;
        let mut w=Wave::new(&u,&b,1.).unwrap();
        let d=w.diagnostics();
        w.advance(1./n as f64,1).unwrap();
        assert_eq!(w.sample(3),Some((0.2,0.2)));
        assert_eq!(w.sample(21),Some((0.3,-0.3)));
        near(w.diagnostics().energy,d.energy,1e-14);
        w.advance(1./n as f64,n-1).unwrap();
        for i in 0..n{assert_eq!(w.sample(i),Some((u[i],b[i])));}
    }
    fn error_at_resolution(n:usize)->f64{
        let mut w=sine_wave(n,1.).unwrap();
        let d=w.diagnostics();
        w.advance(0.5/n as f64,n/2).unwrap();
        let after=w.diagnostics();
        near(after.mean_u,d.mean_u,1e-14);
        near(after.mean_b,d.mean_b,1e-14);
        assert!(after.energy<d.energy);
        let mut e=0.;
        for i in 0..n{
            let exact=0.1*(std::f64::consts::TAU*(i as f64/n as f64+0.25)).sin();
            let (u,b)=w.sample(i).unwrap();
            near(u,b,1e-14);e+=(u-exact).powi(2);
        }
        (e/n as f64).sqrt()
    }
    #[test] fn manufactured_wave_converges(){
        let a=error_at_resolution(32);let b=error_at_resolution(64);let c=error_at_resolution(128);
        assert!(a/b>1.8 && b/c>1.8);
    }
    #[test] fn invalid_steps_atomic_and_zero_speed(){
        let mut w=sine_wave(64,1.).unwrap();let original=w.clone();
        assert_eq!(w.advance(1.,1),Err(Error::Range));
        assert_eq!(w.advance(f64::NAN,1),Err(Error::NonFinite));
        assert_eq!(w.advance(0.,MAX_STEPS+1),Err(Error::Range));
        assert_eq!(w,original);
        let mut z=sine_wave(64,0.).unwrap();let before=z.clone();
        z.advance(1.,20).unwrap();assert_eq!(z,before);
        assert!(Wave::new(&[0.;8],&[f64::NAN;8],1.).is_err());
    }
}
