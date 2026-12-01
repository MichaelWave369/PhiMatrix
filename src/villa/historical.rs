//! Modern back-projection of catalog directions; not an attested Villa observation.
//! Local mean solar time (LMT) is represented by UT1 + east longitude / 15 h.
//! Calendar, Delta T and sensitivity interval are explicit, never inferred from a historical clock.
use super::{checked, coordinates::Location, stellar::{observe_mean, Equatorial, Observation}, catalog::Star, time::{Calendar, Date, JulianDate, sidereal_time}, Error};
#[derive(Debug, Clone, Copy)]
pub struct HistoricalInstant {
    pub ut1: JulianDate,
    pub tt: JulianDate,
    pub observer: Location,
    pub delta_t_seconds: f64,
    pub gmst_deg: f64,
}
impl HistoricalInstant {
    pub fn from_local_mean(date: Date, seconds: f64, observer: Location, delta_t_seconds: f64) -> Result<Self, Error> {
        checked(delta_t_seconds,-1000.,1000.)?;
        let local=JulianDate::from_calendar(date,seconds)?;
        let ut1=local.shift_seconds(-observer.longitude_deg()*240.)?;
        let tt=ut1.shift_seconds(delta_t_seconds)?;
        // Enforce actual stellar model range, rather than accepting a date the model cannot represent.
        super::stellar::precession_matrix(tt)?;
        let gmst_deg=sidereal_time(ut1,tt)?.mean_deg;
        Ok(Self{ut1,tt,observer,delta_t_seconds,gmst_deg})
    }
    pub fn local_mean(self, calendar: Calendar) -> Result<(Date,f64),Error> {
        self.ut1.shift_seconds(self.observer.longitude_deg()*240.)?.to_calendar(calendar)
    }
    pub fn observe(self,star:&Star)->Result<Observation,Error> {
        star.observe(self.tt,self.observer,self.gmst_deg)
    }
    /// Alternate TT offset at fixed UT1; this is sensitivity, not a confidence interval.
    pub fn with_delta_t(self, delta_t_seconds:f64)->Result<Self,Error>{
        checked(delta_t_seconds,-1000.,1000.)?;
        let tt=self.ut1.shift_seconds(delta_t_seconds)?;
        super::stellar::precession_matrix(tt)?;
        Ok(Self{tt,delta_t_seconds,gmst_deg:sidereal_time(self.ut1,tt)?.mean_deg,..self})
    }
}
/// Stable small-angle separation between two directions in the SAME mean coordinate frame.
pub fn separation_deg(a:Equatorial,b:Equatorial)->f64{
    let (p,q)=(a.dec_deg().to_radians(),b.dec_deg().to_radians());
    let dl=(a.ra_deg()-b.ra_deg()).to_radians();
    let x=(q.cos()*dl.sin()).hypot(p.cos()*q.sin()-p.sin()*q.cos()*dl.cos());
    let y=p.sin()*q.sin()+p.cos()*q.cos()*dl.cos();
    x.atan2(y).to_degrees()
}
#[derive(Debug,Clone,Copy)]
pub struct SkyComparison {
    pub historical:Observation,
    pub reference:Observation,
    /// Proper-motion displacement after expressing both positions in common J2000 mean axes.
    pub common_frame_displacement_deg:f64,
    /// Altitudes at the two supplied Delta T endpoints, not a guaranteed extremum or confidence bound.
    pub delta_t_endpoint_altitudes_deg:[f64;2],
}
pub fn compare(star:&Star,historical:HistoricalInstant,reference:HistoricalInstant,delta_t_span_seconds:f64)->Result<SkyComparison,Error>{
    checked(delta_t_span_seconds,0.,1000.)?;
    let j=JulianDate::from_f64(2451545.)?;
    let a=super::stellar::precess(star.position(historical.tt)?,historical.tt,j)?;
    let b=super::stellar::precess(star.position(reference.tt)?,reference.tt,j)?;
    let low=historical.with_delta_t(historical.delta_t_seconds-delta_t_span_seconds)?.observe(star)?;
    let high=historical.with_delta_t(historical.delta_t_seconds+delta_t_span_seconds)?.observe(star)?;
    Ok(SkyComparison{historical:historical.observe(star)?,reference:reference.observe(star)?,common_frame_displacement_deg:separation_deg(a,b),delta_t_endpoint_altitudes_deg:[low.horizontal.altitude_deg,high.horizontal.altitude_deg]})
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::catalog::{read_catalog,HEADER};
    fn near(a:f64,b:f64,e:f64){assert!((a-b).abs()<e,"{a} != {b}");}
    fn date(y:i32,m:u8,d:u8)->Date{Date::new(y,m,d,Calendar::Gregorian).unwrap()}
    #[test] fn local_mean_and_rollover(){
        let site=Location::new(43.77,15.).unwrap();
        let a=HistoricalInstant::from_local_mean(date(1858,1,2),0.,site,7.).unwrap();
        let (d,s)=a.ut1.to_calendar(Calendar::Gregorian).unwrap();
        assert_eq!(d,date(1858,1,1)); near(s,82800.,1e-6);
        near(a.tt.seconds_since(a.ut1),7.,1e-7);
        let (d,s)=a.local_mean(Calendar::Gregorian).unwrap();
        // Floating-point day boundary may round to the final fraction of the previous day.
        near(d.midnight().shift_seconds(s).unwrap().seconds_since(date(1858,1,2).midnight()),0.,1e-6);
        let west=HistoricalInstant::from_local_mean(date(1858,1,1),23.*3600.,Location::new(0.,-30.).unwrap(),0.).unwrap();
        let (d,s)=west.ut1.to_calendar(Calendar::Gregorian).unwrap();
        assert_eq!(d,date(1858,1,2)); near(s,3600.,1e-6);
    }
    #[test] fn explicit_calendars_and_limits(){
        let site=Location::new(0.,0.).unwrap();
        let a=HistoricalInstant::from_local_mean(date(1858,1,14),43200.,site,0.).unwrap();
        let b=HistoricalInstant::from_local_mean(Date::new(1858,1,2,Calendar::Julian).unwrap(),43200.,site,0.).unwrap();
        near(a.ut1.seconds_since(b.ut1),0.,1e-7);
        assert!(HistoricalInstant::from_local_mean(date(1700,1,1),0.,site,0.).is_err());
        assert!(HistoricalInstant::from_local_mean(date(1858,1,1),86400.,site,0.).is_err());
        assert!(HistoricalInstant::from_local_mean(date(1858,1,1),0.,site,f64::NAN).is_err());
    }
    #[test] fn common_frame_and_sensitivity(){
        let input=format!("{HEADER}\n1\tSynthetic A\t30\t0\t0\t0\t1\tOri\n2\tSynthetic B\t30\t0\t1000\t0\t1\tOri\n");
        let stars=read_catalog(input.as_bytes()).unwrap();
        let site=Location::new(43.77,11.25).unwrap();
        let a=HistoricalInstant::from_local_mean(date(1858,1,1),43200.,site,7.).unwrap();
        let b=HistoricalInstant::from_local_mean(date(2000,1,1),43200.,site,64.).unwrap();
        let zero=compare(&stars[0],a,b,0.).unwrap();
        near(zero.common_frame_displacement_deg,0.,1e-10);
        near(zero.delta_t_endpoint_altitudes_deg[0],zero.historical.horizontal.altitude_deg,1e-10);
        let motion=compare(&stars[1],a,b,10.).unwrap();
        near(motion.common_frame_displacement_deg,142./3600.,0.00001);
        near(a.with_delta_t(17.).unwrap().ut1.seconds_since(a.ut1),0.,1e-7);
        assert!(compare(&stars[1],a,b,-1.).is_err());
    }
    #[test] fn separation_reference(){
        let a=Equatorial::new(359.,0.).unwrap();
        near(separation_deg(a,Equatorial::new(1.,0.).unwrap()),2.,1e-12);
        near(separation_deg(a,Equatorial::new(179.,0.).unwrap()),180.,1e-12);
    }
}
