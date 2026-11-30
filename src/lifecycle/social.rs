//! Bounded local interactions; no omniscient agent observation or automatic consent.
use super::{Lifecycle, Body};
use crate::{ObservationMode, AGENTS};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { Unknown, Same, Unbound, NotAdjacent, Refused, Energy }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Status { pub id:u32,pub generation:u32,pub energy:u64 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Transfer { pub tick:u32,pub donor:u32,pub recipient:u32,pub amount:u64 }
impl Lifecycle {
    fn social_pair(&self,a:u32,b:u32)->Result<(usize,usize,&Body,&Body),Error> {
        if a==b { return Err(Error::Same); }
        let i=self.index(a).map_err(|_|Error::Unknown)?;
        let j=self.index(b).map_err(|_|Error::Unknown)?;
        let x=self.identities[i].body.as_ref().ok_or(Error::Unbound)?;
        let y=self.identities[j].body.as_ref().ok_or(Error::Unbound)?;
        if (0..3).map(|d|x.position.0[d].abs_diff(y.position.0[d])).sum::<usize>()!=1 { return Err(Error::NotAdjacent); }
        Ok((i,j,x,y))
    }
    /// A typed, synchronous local status response; no hidden state or message queue.
    pub fn request_status(&self,requester:u32,responder:u32,share:bool)->Result<Status,Error> {
        let (_,_,_,b)=self.social_pair(requester,responder)?;
        if !share { return Err(Error::Refused); }
        Ok(Status{id:responder,generation:b.generation,energy:b.energy})
    }
    /// Execute one bilateral decision under the host's authority, preserving donor viability.
    /// The booleans are modeled policy decisions, not authenticated real-world consent.
    pub fn transfer(&mut self,donor:u32,recipient:u32,amount:u64,donor_agrees:bool,recipient_agrees:bool)->Result<Transfer,Error> {
        let (i,j,x,y)=self.social_pair(donor,recipient)?;
        if !donor_agrees || !recipient_agrees { return Err(Error::Refused); }
        if amount==0 || amount>=x.energy || y.energy.checked_add(amount).is_none() { return Err(Error::Energy); }
        self.identities[i].body.as_mut().unwrap().energy-=amount;
        self.identities[j].body.as_mut().unwrap().energy+=amount;
        Ok(Transfer{tick:self.tick,donor,recipient,amount})
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Policy { Isolated, StatusOnly, Sharing }
impl Policy {
    pub fn label(self)->&'static str { match self { Self::Isolated=>"isolated",Self::StatusOnly=>"status",Self::Sharing=>"sharing" } }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Outcome {
    pub bound:usize,pub energy:u64,pub harvested:u64,pub dissipated:u64,
    pub status_responses:u64,pub transfers:u64,pub transferred:u64,
    pub alive_agent_ticks:u64,pub energy_gap_sum:u64,
}
/// Fixed 36-tick protocol; no rebinding. Rotating priority and one donor transfer per turn.
/// Gap is the cumulative sum of absolute pairwise post-tick energy differences, treating unbound identities as zero.
pub fn experiment(seed:u64,policy:Policy)->Outcome {
    let mut w=Lifecycle::new(seed,ObservationMode::Local,0,36).unwrap();
    let (mut status_responses,mut transfers,mut transferred,mut alive_agent_ticks)=(0,0,0,0);
    let mut energy_gap_sum=0;
    for tick in 0..36 {
        if policy!=Policy::Isolated {
            for order in 0..AGENTS {
                let donor=((order+tick)%AGENTS) as u32;
                for offset in 1..AGENTS {
                    let recipient=((donor as usize+offset)%AGENTS) as u32;
                    let Ok(status)=w.request_status(donor,recipient,true) else { continue; };
                    status_responses+=1;
                    let energy=w.identities[donor as usize].body.as_ref().unwrap().energy;
                    if policy==Policy::Sharing && energy>=4 && status.energy<=2 {
                        if let Ok(t)=w.transfer(donor,recipient,1,true,true) {
                            transfers+=1; transferred+=t.amount; break;
                        }
                    }
                }
            }
        }
        w.step().unwrap();
        alive_agent_ticks+=w.ledger().bound as u64;
        assert!(w.validate_checkpoint().is_ok());
        let energies:Vec<_>=w.identities().iter().map(|s|s.body.as_ref().map_or(0,|b|b.energy)).collect();
        for i in 0..AGENTS { for j in i+1..AGENTS { energy_gap_sum+=energies[i].abs_diff(energies[j]); }}
    }
    let l=w.ledger();
    Outcome{bound:l.bound,energy:l.vessel_energy+l.reserve,harvested:w.identities().iter().map(|s|s.lifetime_harvest).sum(),dissipated:l.dissipated,status_responses,transfers,transferred,alive_agent_ticks,energy_gap_sum}
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Position,CELLS,experiment::SEEDS};
    fn adjacent()->Lifecycle {
        let mut w=Lifecycle::new(369,ObservationMode::Local,0,36).unwrap();
        for id in 0..AGENTS as u32 { w.retire(id).unwrap(); }
        w.bind(0,Position([0,0,0]),12).unwrap();
        w.bind(1,Position([1,0,0]),2).unwrap();
        w.bind(2,Position([5,5,5]),3).unwrap();
        w
    }
    #[test]
    fn bilateral_transfer_preserves_energy_and_checkpoint() {
        let mut w=adjacent();
        let before=w.ledger();
        assert_eq!(w.request_status(0,1,true).unwrap().energy,2);
        assert_eq!(w.transfer(0,1,3,true,true).unwrap().amount,3);
        assert_eq!(w.request_status(1,0,true).unwrap().energy,9);
        assert_eq!(w.request_status(0,1,true).unwrap().energy,5);
        assert_eq!(before,w.ledger());
        assert_eq!(Lifecycle::decode_lifecycle(&w.encode_lifecycle().unwrap()).unwrap(),w);
    }
    #[test]
    fn denied_interactions_do_not_mutate() {
        let mut w=adjacent(); let before=w.clone();
        assert_eq!(w.request_status(0,1,false),Err(Error::Refused));
        for (a,b,n,x,y,e) in [(0,1,1,false,true,Error::Refused),(0,1,1,true,false,Error::Refused),
            (0,1,12,true,true,Error::Energy),(0,1,0,true,true,Error::Energy),
            (0,0,1,true,true,Error::Same),(0,2,1,true,true,Error::NotAdjacent),
            (0,3,1,true,true,Error::Unbound),(0,99,1,true,true,Error::Unknown)] {
            assert_eq!(w.transfer(a,b,n,x,y),Err(e));
            assert_eq!(w,before);
        }
        assert_eq!(w.resources().len(),CELLS);
    }
    #[test]
    fn status_only_is_negative_control_and_sharing_replays() {
        for seed in SEEDS {
            let a=experiment(seed,Policy::Isolated);
            let b=experiment(seed,Policy::StatusOnly);
            assert_eq!((a.bound,a.energy,a.harvested,a.dissipated,a.alive_agent_ticks,a.energy_gap_sum),(b.bound,b.energy,b.harvested,b.dissipated,b.alive_agent_ticks,b.energy_gap_sum));
            assert_eq!(b.transfers,0);
            let c=experiment(seed,Policy::Sharing);
            assert_eq!(c,experiment(seed,Policy::Sharing));
            assert_eq!(c.transfers,c.transferred);
        }
    }
}
