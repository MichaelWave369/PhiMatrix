//! Experimental lifecycle engine. Legacy World and PHIMX001 remain unchanged.
use crate::{Matrix666, Observation, ObservationMode, Position, World, AGENTS, CELLS, DIRECTIONS, MAX_TICKS, SIDE};

pub mod checkpoint;
pub mod social;

pub const MAX_LIFESPAN: u32 = MAX_TICKS;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Lifespan, UnknownSpark, AlreadyBound, Unbound, Position, Occupied, Energy, TickLimit, Generation }
impl std::fmt::Display for Error {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"lifecycle error: {:?}",self) }
}
impl std::error::Error for Error {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Body {
    pub position: Position,
    pub energy: u64,
    pub born: u32,
    pub generation: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub id: u32,
    pub generations: u32,
    pub lifetime_moves: u64,
    pub lifetime_harvest: u64,
    pub body: Option<Body>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lifecycle {
    resources: [u8; CELLS],
    identities: Vec<Identity>,
    matrix: Matrix666,
    mode: ObservationMode,
    strength: u16,
    lifespan: u32,
    tick: u32,
    reserve: u64,
    dissipated: u64,
    initial: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    pub tick: u32,
    pub bound: usize,
    pub resources: u64,
    pub vessel_energy: u64,
    pub reserve: u64,
    pub dissipated: u64,
    pub initial: u64,
}
impl Lifecycle {
    pub fn new(seed:u64,mode:ObservationMode,strength:u16,lifespan:u32)->Result<Self,Error> {
        if !(1..=MAX_LIFESPAN).contains(&lifespan) { return Err(Error::Lifespan); }
        let w=World::new(seed);
        let identities=w.agents.into_iter().map(|a| Identity {
            id:a.spark.id,generations:1,lifetime_moves:0,lifetime_harvest:0,
            body:Some(Body { position:a.vessel.position,energy:a.vessel.energy,born:0,generation:1 })
        }).collect();
        Ok(Self { resources:w.resources,identities,matrix:w.matrix,mode,strength,lifespan,tick:0,reserve:0,dissipated:0,initial:w.initial_energy })
    }
    pub fn identities(&self)->&[Identity] { &self.identities }
    pub fn resources(&self)->&[u8;CELLS] { &self.resources }
    pub fn ledger(&self)->Ledger {
        Ledger { tick:self.tick,bound:self.identities.iter().filter(|s|s.body.is_some()).count(),
            resources:self.resources.iter().map(|&x|u64::from(x)).sum(),
            vessel_energy:self.identities.iter().filter_map(|s|s.body.as_ref()).map(|b|b.energy).sum(),
            reserve:self.reserve,dissipated:self.dissipated,initial:self.initial }
    }
    fn index(&self,id:u32)->Result<usize,Error> {
        self.identities.iter().position(|s|s.id==id).ok_or(Error::UnknownSpark)
    }
    fn occupied(&self,p:Position)->bool {
        self.identities.iter().any(|s|s.body.as_ref().map_or(false,|b|b.position==p))
    }
    /// Host retirement: remove a body, preserve its identity and return remaining energy to reserve.
    pub fn retire(&mut self,id:u32)->Result<(),Error> {
        let i=self.index(id)?;
        let b=self.identities[i].body.take().ok_or(Error::Unbound)?;
        self.reserve+=b.energy;
        Ok(())
    }
    /// Host binding: validate the full request before modifying state. No automatic revival.
    pub fn bind(&mut self,id:u32,p:Position,energy:u64)->Result<(),Error> {
        let i=self.index(id)?;
        if self.identities[i].body.is_some() { return Err(Error::AlreadyBound); }
        if p.0.iter().any(|&x|x>=SIDE) { return Err(Error::Position); }
        if self.occupied(p) { return Err(Error::Occupied); }
        if energy==0 || energy>self.reserve { return Err(Error::Energy); }
        let generation=self.identities[i].generations.checked_add(1).ok_or(Error::Generation)?;
        self.reserve-=energy;
        self.identities[i].generations=generation;
        self.identities[i].body=Some(Body { position:p,energy,born:self.tick,generation });
        Ok(())
    }
    fn observe(&self,p:Position)->Observation {
        let distance=|a:Position,b:Position| (0..3).map(|i|a.0[i].abs_diff(b.0[i])).sum::<usize>();
        let target=if self.mode==ObservationMode::GlobalCue {
            (0..CELLS).filter(|&i|self.resources[i]>0)
                .max_by_key(|&i|(self.resources[i],std::cmp::Reverse(distance(p,Position::from_index(i))),std::cmp::Reverse(i)))
                .map(Position::from_index)
        } else { None };
        let mut o=Observation { neighbors:[None;DIRECTIONS],cue:[false;DIRECTIONS] };
        for d in 0..DIRECTIONS {
            if let Some(n)=p.neighbor(d) {
                if self.occupied(n) { continue; }
                o.neighbors[d]=Some(self.resources[n.index()]);
                if let Some(t)=target { o.cue[d]=distance(n,t)<distance(p,t); }
            }
        }
        o
    }
    pub fn step(&mut self)->Result<(),Error> {
        if self.tick>=MAX_TICKS { return Err(Error::TickLimit); }
        for order in 0..AGENTS {
            let i=(order+self.tick as usize)%AGENTS;
            let Some(mut b)=self.identities[i].body.clone() else { continue; };
            if b.energy==0 { continue; }
            let o=self.observe(b.position);
            if let Some(d)=o.choose_with_cue(&self.matrix,self.tick as usize+i,self.strength) {
                b.position=b.position.neighbor(d).expect("legal direction");
                b.energy-=1;
                self.dissipated+=1;
                self.identities[i].lifetime_moves+=1;
            }
            let cell=b.position.index();
            if self.resources[cell]>0 {
                self.resources[cell]-=1;
                b.energy+=1;
                self.identities[i].lifetime_harvest+=1;
            }
            self.identities[i].body=Some(b);
        }
        self.tick+=1;
        // Expiration occurs at the end of the tick, after all movement.
        for s in &mut self.identities {
            let expired=s.body.as_ref().map_or(false,|b|b.energy==0 || self.tick-b.born>=self.lifespan);
            if expired { self.reserve+=s.body.take().expect("expired body").energy; }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::{SEEDS,TREATMENTS};
    fn check(w:&Lifecycle) {
        let l=w.ledger();
        assert_eq!(l.resources+l.vessel_energy+l.reserve+l.dissipated,l.initial);
        assert_eq!(w.identities.len(),AGENTS);
        let mut seen=std::collections::HashSet::new();
        for (i,s) in w.identities().iter().enumerate() {
            assert_eq!(s.id,i as u32);
            if let Some(b)=&s.body {
                assert!(seen.insert(b.position.index()));
                assert_eq!(b.generation,s.generations);
            }
        }
        assert_eq!(w.identities.iter().map(|s|s.lifetime_moves).sum::<u64>(),l.dissipated);
    }
    #[test]
    fn identity_and_history_survive_expiry_and_rebinding() {
        let mut w=Lifecycle::new(369,ObservationMode::Local,0,1).unwrap();
        w.step().unwrap();
        assert_eq!(w.ledger().bound,0);
        let prior=w.identities()[0].clone();
        assert!(prior.lifetime_moves>0);
        w.bind(0,Position([0,0,0]),1).unwrap();
        let s=&w.identities()[0];
        assert_eq!(s.id,prior.id);
        assert_eq!(s.lifetime_moves,prior.lifetime_moves);
        assert_eq!(s.lifetime_harvest,prior.lifetime_harvest);
        assert_eq!(s.generations,2);
        assert_eq!(s.body.as_ref().unwrap().generation,2);
        check(&w);
    }
    #[test]
    fn denied_transitions_are_nonmutating() {
        let mut w=Lifecycle::new(1,ObservationMode::Local,0,12).unwrap();
        let p=w.identities()[1].body.as_ref().unwrap().position;
        let before=w.clone();
        assert_eq!(w.bind(0,p,1),Err(Error::AlreadyBound));
        assert_eq!(w.retire(999),Err(Error::UnknownSpark));
        assert_eq!(w,before);
        w.retire(0).unwrap();
        let before=w.clone();
        for (pos,energy,error) in [(p,1,Error::Occupied),(Position([SIDE,0,0]),1,Error::Position),(Position([0,0,0]),0,Error::Energy)] {
            // Energy check requires an unoccupied valid position.
            let pos=if energy==0 { (0..CELLS).map(Position::from_index).find(|&x|!w.occupied(x)).unwrap() } else { pos };
            assert_eq!(w.bind(0,pos,energy),Err(error));
            assert_eq!(w,before);
        }
        let free=(0..CELLS).map(Position::from_index).find(|&x|!w.occupied(x)).unwrap();
        assert_eq!(w.bind(0,free,w.ledger().reserve+1),Err(Error::Energy));
        assert_eq!(w.retire(0),Err(Error::Unbound));
        assert_eq!(w,before);
    }
    #[test]
    fn unbound_sparks_do_not_act_and_release_occupancy() {
        let mut w=Lifecycle::new(6,ObservationMode::Local,0,1).unwrap();
        w.step().unwrap();
        let before=w.identities.clone();
        let l=w.ledger();
        w.step().unwrap();
        assert_eq!(w.identities,before);
        assert_eq!(w.ledger().resources,l.resources);
        assert_eq!(w.ledger().dissipated,l.dissipated);
        assert_eq!(w.ledger().reserve,l.reserve);
        w.bind(0,Position([0,0,0]),1).unwrap();
        check(&w);
    }
    #[test]
    fn conserve_and_replay_across_all_treatments() {
        for seed in SEEDS { for (mode,strength) in TREATMENTS {
            let mut a=Lifecycle::new(seed,mode,strength,6).unwrap();
            let mut b=a.clone();
            for _ in 0..36 {
                for w in [&mut a,&mut b] {
                    w.step().unwrap();
                    for id in 0..AGENTS as u32 {
                        if w.identities[id as usize].body.is_none() && w.reserve>=3 {
                            let p=(0..CELLS).map(Position::from_index).find(|&p|!w.occupied(p)).unwrap();
                            w.bind(id,p,3).unwrap();
                        }
                    }
                    check(w);
                }
                assert_eq!(a,b);
            }
        }}
    }
    #[test]
    fn initial_trajectory_matches_legacy_before_expiration() {
        let mut old=World::new(369);
        let mut new=Lifecycle::new(369,ObservationMode::GlobalCue,16,36).unwrap();
        for _ in 0..6 {
            old.step_with_cue(ObservationMode::GlobalCue,16);
            new.step().unwrap();
            assert_eq!(old.resources,*new.resources());
            for (a,s) in old.agents.iter().zip(new.identities()) {
                let b=s.body.as_ref().unwrap();
                assert_eq!(a.vessel.position,b.position);
                assert_eq!(a.vessel.energy,b.energy);
            }
        }
    }
    #[test]
    fn lifespan_bounds_and_tick_limit() {
        assert_eq!(Lifecycle::new(0,ObservationMode::Local,0,0),Err(Error::Lifespan));
        assert_eq!(Lifecycle::new(0,ObservationMode::Local,0,MAX_LIFESPAN+1),Err(Error::Lifespan));
        let mut w=Lifecycle::new(0,ObservationMode::Local,0,1).unwrap();
        w.tick=MAX_TICKS;
        let before=w.clone();
        assert_eq!(w.step(),Err(Error::TickLimit));
        assert_eq!(w,before);
    }
    #[test]
    fn depletion_releases_body_without_creating_energy() {
        let mut w=Lifecycle::new(9,ObservationMode::Local,0,36).unwrap();
        // Transfer all resources and vessel energy to reserve except one unit in Spark 0.
        w.reserve=w.initial-1;
        w.resources=[0;CELLS];
        for s in &mut w.identities { s.body.as_mut().unwrap().energy=if s.id==0 {1} else {0}; }
        w.step().unwrap();
        assert_eq!(w.ledger().bound,0);
        assert_eq!(w.ledger().dissipated,1);
        check(&w);
    }
}
