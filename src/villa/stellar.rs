//! Bounded mean-equator/equinox stellar reference, IAU 1976 precession.
//! No frame bias, nutation, aberration, parallax, radial velocity or refraction.
use super::{checked, coordinates::{equatorial_to_horizontal, signed_degrees, Horizontal, Location}, time::JulianDate, Error};
type Vec3 = [f64; 3];
type Matrix = [[f64; 3]; 3];
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Equatorial { ra_deg: f64, dec_deg: f64 }
impl Equatorial {
    pub fn new(ra_deg: f64, dec_deg: f64) -> Result<Self, Error> {
        Ok(Self { ra_deg: checked(ra_deg, 0., 360.)?.rem_euclid(360.), dec_deg: checked(dec_deg, -90., 90.)? })
    }
    pub fn ra_deg(self) -> f64 { self.ra_deg }
    pub fn dec_deg(self) -> f64 { self.dec_deg }
    fn vector(self) -> Vec3 {
        let (sa, ca) = self.ra_deg.to_radians().sin_cos();
        let (sd, cd) = self.dec_deg.to_radians().sin_cos();
        [cd*ca, cd*sa, sd]
    }
    fn from_vector(v: Vec3) -> Result<Self, Error> {
        let r = v[0].hypot(v[1]);
        if r < 1e-14 { return Err(Error::Singular); }
        Self::new(v[1].atan2(v[0]).to_degrees().rem_euclid(360.), v[2].atan2(r).to_degrees())
    }
}
fn epoch(jd: JulianDate) -> Result<f64, Error> {
    let t = jd.days_since_j2000()/36525.;
    if !(-2.0..=2.0).contains(&t) { return Err(Error::UnsupportedDate); }
    Ok(t)
}
fn apply(m: Matrix, v: Vec3) -> Vec3 {
    m.map(|r| r[0]*v[0]+r[1]*v[1]+r[2]*v[2])
}
fn transpose(m: Matrix) -> Matrix {
    std::array::from_fn(|i| std::array::from_fn(|j| m[j][i]))
}
/// J2000 mean equator/equinox to mean equator/equinox of supplied TT date.
/// Legacy IAU 1976 model; deliberately limited to +/- two Julian centuries.
pub fn precession_matrix(tt: JulianDate) -> Result<Matrix, Error> {
    let t = epoch(tt)?;
    let arc = |a: f64| (a/3600.).to_radians();
    let (szeta, czeta) = arc(t*(2306.2181+t*(0.30188+t*0.017998))).sin_cos();
    let (sz, cz) = arc(t*(2306.2181+t*(1.09468+t*0.018203))).sin_cos();
    let (st, ct) = arc(t*(2004.3109+t*(-0.42665-t*0.041833))).sin_cos();
    Ok([
        [cz*ct*czeta-sz*szeta, -cz*ct*szeta-sz*czeta, -cz*st],
        [sz*ct*czeta+cz*szeta, -sz*ct*szeta+cz*czeta, -sz*st],
        [st*czeta, -st*szeta, ct],
    ])
}
/// Equinox transformation only, not propagation of a moving star.
pub fn precess(position: Equatorial, from_tt: JulianDate, to_tt: JulianDate) -> Result<Equatorial, Error> {
    let from = precession_matrix(from_tt)?;
    let to = precession_matrix(to_tt)?;
    Equatorial::from_vector(apply(to, apply(transpose(from), position.vector())))
}
/// Catalog direction expressed in J2000 mean axes, at an explicit observation epoch.
/// Proper motions are mu_alpha*cos(delta) and mu_delta in mas per Julian year.
/// Constant rectilinear tangential approximation; no perspective acceleration.
#[derive(Debug, Clone, Copy)]
pub struct StellarMotion {
    position: Equatorial,
    epoch_tt: JulianDate,
    pm_ra_cosdec: f64,
    pm_dec: f64,
}
impl StellarMotion {
    pub fn new(position: Equatorial, epoch_tt: JulianDate, pm_ra_cosdec: f64, pm_dec: f64) -> Result<Self, Error> {
        epoch(epoch_tt)?;
        if position.dec_deg.abs() == 90. { return Err(Error::Singular); }
        Ok(Self { position, epoch_tt, pm_ra_cosdec: checked(pm_ra_cosdec,-100_000.,100_000.)?, pm_dec: checked(pm_dec,-100_000.,100_000.)? })
    }
    pub fn mean_of_date(self, tt: JulianDate) -> Result<Equatorial, Error> {
        let p = precession_matrix(tt)?;
        let dt = tt.seconds_since(self.epoch_tt)/(86400.*365.25);
        let (sa,ca) = self.position.ra_deg.to_radians().sin_cos();
        let (sd,cd) = self.position.dec_deg.to_radians().sin_cos();
        let u = self.position.vector();
        let east = [-sa,ca,0.];
        let north = [-ca*sd,-sa*sd,cd];
        let scale = (1./3_600_000_f64).to_radians()*dt;
        let v = std::array::from_fn(|i| u[i]+scale*(self.pm_ra_cosdec*east[i]+self.pm_dec*north[i]));
        Equatorial::from_vector(apply(p,v))
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    pub hour_angle_deg: f64,
    pub horizontal: Horizontal,
    /// Positive angle until the next upper meridian crossing (0..360), not an event timestamp.
    pub next_upper_crossing_deg: f64,
}
/// Input position and GMST must both use mean equinox of the same date.
pub fn observe_mean(position: Equatorial, site: Location, gmst_deg: f64) -> Result<Observation, Error> {
    let g = checked(gmst_deg,0.,360.)?;
    if position.dec_deg.abs() == 90. { return Err(Error::Singular); }
    let h = signed_degrees(g+site.longitude_deg()-position.ra_deg);
    Ok(Observation {
        hour_angle_deg:h,
        horizontal:equatorial_to_horizontal(site.latitude_deg(),h,position.dec_deg)?,
        next_upper_crossing_deg: (-h).rem_euclid(360.),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn jd(x:f64)->JulianDate { JulianDate::from_f64(x).unwrap() }
    fn near(a:f64,b:f64,e:f64) { assert!((a-b).abs()<e,"{a} != {b}"); }
    #[test] fn erfa_pmat76_reference() {
        // ERFA t_pmat76 published expected values at MJD 50123.9999.
        let m=precession_matrix(JulianDate::new(2_400_000,50124.4999).unwrap()).unwrap();
        let expected=[
            [0.9999995504328351,0.0008696632209480961,0.00037791534749598883],
            [-0.0008696632209485112,0.9999996218428561,-0.00000016432847761118864],
            [-0.0003779153474950335,-0.0000001643306746147367,0.9999999285899790],
        ];
        for i in 0..3 { for j in 0..3 { near(m[i][j],expected[i][j],1e-12); } }
    }
    #[test] fn roundtrips_and_bounds() {
        let j=jd(2451545.);
        for ra in [0.,30.,180.,359.9] { for dec in [-89.,0.,89.] {
            let a=Equatorial::new(ra,dec).unwrap();
            let b=precess(a,j,jd(2400000.5)).unwrap();
            let c=precess(b,jd(2400000.5),j).unwrap();
            near(signed_degrees(c.ra_deg()-ra),0.,1e-9);
            near(c.dec_deg(),dec,1e-9);
        }}
        assert_eq!(precession_matrix(jd(2300000.)),Err(Error::UnsupportedDate));
        assert_eq!(Equatorial::new(f64::NAN,0.),Err(Error::NonFinite));
    }
    #[test] fn motion_and_zero_motion() {
        let j=jd(2451545.);
        let s=Equatorial::new(12.,60.).unwrap();
        let t=jd(2451545.+365.25*50.);
        let a=StellarMotion::new(s,j,0.,0.).unwrap().mean_of_date(t).unwrap();
        let b=precess(s,j,t).unwrap();
        near(a.ra_deg(),b.ra_deg(),1e-10);
        near(a.dec_deg(),b.dec_deg(),1e-10);
        let moved=StellarMotion::new(s,j,1000.,0.).unwrap().mean_of_date(t).unwrap();
        let back=precess(moved,t,j).unwrap();
        // 50 arcsec east at dec=60 means approximately 100 arcsec RA.
        near(signed_degrees(back.ra_deg()-12.),100./3600.,1e-7);
        assert!(StellarMotion::new(s,j,f64::INFINITY,0.).is_err());
    }
    #[test] fn observer_crossings() {
        let s=Equatorial::new(30.,0.).unwrap();
        let site=Location::new(0.,10.).unwrap();
        let o=observe_mean(s,site,20.).unwrap();
        near(o.hour_angle_deg,0.,1e-12); near(o.horizontal.altitude_deg,90.,1e-12);
        assert_eq!(o.horizontal.azimuth_deg,None);
        let e=observe_mean(s,site,290.).unwrap();
        near(e.hour_angle_deg,-90.,1e-12); near(e.next_upper_crossing_deg,90.,1e-12);
        near(e.horizontal.azimuth_deg.unwrap(),90.,1e-12);
    }
}
