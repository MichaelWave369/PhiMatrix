//! Bounded parent-child world topology with independent rational clocks.
use crate::{lifecycle::{Lifecycle,Ledger},ObservationMode,MAX_TICKS};

pub const MAX_WORLDS:usize=36;
pub const MAX_DEPTH:u8=6;
pub const MAX_RATE:u8=3;
pub const MAX_WORK:u32=369;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { Unknown, Topology, Rate, Capacity, Depth, Frozen, Denied, NotAdjacent, WorkLimit, TickLimit, Engine }
impl std::fmt::Display for Error {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"nested engine: {:?}",self) }
}
impl std::error::Error for Error {}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Boundary {
    pub parent_reads_child:bool,
    pub child_reads_parent:bool,
}
impl Boundary {
    pub const CLOSED:Self=Self{parent_reads_child:false,child_reads_parent:false};
    pub const OPEN:Self=Self{parent_reads_child:true,child_reads_parent:true};
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Rate { numerator:u8, denominator:u8 }
impl Rate {
    pub fn new(numerator:u8,denominator:u8)->Result<Self,Error> {
        if !(1..=MAX_RATE).contains(&numerator) || !(1..=MAX_RATE).contains(&denominator) { return Err(Error::Rate); }
        Ok(Self{numerator,denominator})
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Node {
    parent:Option<usize>, depth:u8, rate:Rate, phase:u32,
    boundary:Boundary, world:Lifecycle,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Nested { nodes:Vec<Node> }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct View {
    pub world:usize,pub parent:Option<usize>,pub depth:u8,
    pub tick:u32,pub bound:usize,pub resources:u64,pub vessel_energy:u64,
}
impl Nested {
    pub fn new(seed:u64)->Self {
        Self{nodes:vec![Node{parent:None,depth:0,rate:Rate{numerator:1,denominator:1},
            phase:0,boundary:Boundary::CLOSED,world:Lifecycle::new(seed,ObservationMode::Local,0,MAX_TICKS).expect("valid lifespan")}]}
    }
    /// Only genesis may allocate new, independent world budgets. No mid-run minting.
    pub fn add(&mut self,parent:usize,seed:u64,rate:Rate,boundary:Boundary)->Result<usize,Error> {
        if self.nodes[0].world.ledger().tick!=0 { return Err(Error::Frozen); }
        let p=self.nodes.get(parent).ok_or(Error::Unknown)?;
        if self.nodes.len()>=MAX_WORLDS { return Err(Error::Capacity); }
        if p.depth>=MAX_DEPTH { return Err(Error::Depth); }
        let id=self.nodes.len();
        self.nodes.push(Node{parent:Some(parent),depth:p.depth+1,rate,phase:0,boundary,
            world:Lifecycle::new(seed,ObservationMode::Local,0,MAX_TICKS).map_err(|_|Error::Engine)?});
        Ok(id)
    }
    pub fn len(&self)->usize { self.nodes.len() }
    pub fn is_empty(&self)->bool { self.nodes.is_empty() }
    /// Trusted host diagnostics, not an agent-facing observation API.
    pub fn ledger(&self,id:usize)->Result<Ledger,Error> {
        Ok(self.nodes.get(id).ok_or(Error::Unknown)?.world.ledger())
    }
    pub fn view(&self,id:usize)->Result<View,Error> {
        let n=self.nodes.get(id).ok_or(Error::Unknown)?;
        let l=n.world.ledger();
        Ok(View{world:id,parent:n.parent,depth:n.depth,tick:l.tick,bound:l.bound,resources:l.resources,vessel_energy:l.vessel_energy})
    }
    /// A read-only, typed boundary response; no cross-world energy or agent movement.
    pub fn request(&self,from:usize,to:usize)->Result<View,Error> {
        let a=self.nodes.get(from).ok_or(Error::Unknown)?;
        let b=self.nodes.get(to).ok_or(Error::Unknown)?;
        let allowed=if b.parent==Some(from) { b.boundary.parent_reads_child }
            else if a.parent==Some(to) { a.boundary.child_reads_parent }
            else { return Err(Error::NotAdjacent); };
        if !allowed { return Err(Error::Denied); }
        self.view(to)
    }
    /// One root tick. Topological batches are equivalent to interleaving while worlds
    /// have no cross-world writes or in-tick messaging. Preflight before mutation.
    pub fn step(&mut self)->Result<u32,Error> {
        let mut counts=vec![0u32;self.nodes.len()];
        let mut phases=vec![0u32;self.nodes.len()];
        let mut work=0u32;
        for (i,n) in self.nodes.iter().enumerate() {
            if i==0 { counts[i]=1; }
            else {
                let p=n.parent.ok_or(Error::Topology)?;
                if p>=i { return Err(Error::Topology); }
                let total=n.phase+counts[p]*u32::from(n.rate.numerator);
                counts[i]=total/u32::from(n.rate.denominator);
                phases[i]=total%u32::from(n.rate.denominator);
            }
            if counts[i]>MAX_TICKS-n.world.ledger().tick { return Err(Error::TickLimit); }
            work+=counts[i];
            if work>MAX_WORK { return Err(Error::WorkLimit); }
        }
        // Stage all updates; errors never leave a partially advanced hierarchy.
        let mut next=self.clone();
        for (i,n) in next.nodes.iter_mut().enumerate() {
            for _ in 0..counts[i] { n.world.step().map_err(|_|Error::Engine)?; }
            n.phase=phases[i];
            n.world.validate_checkpoint().map_err(|_|Error::Engine)?;
        }
        *self=next;
        Ok(work)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rate(n:u8,d:u8)->Rate { Rate::new(n,d).unwrap() }
    #[test]
    fn three_levels_follow_parent_clock_not_wall_clock() {
        let mut w=Nested::new(369);
        let slow=w.add(0,6,rate(1,3),Boundary::CLOSED).unwrap();
        let fast=w.add(slow,9,rate(3,1),Boundary::OPEN).unwrap();
        for _ in 0..10 { w.step().unwrap(); }
        assert_eq!(w.ledger(0).unwrap().tick,10);
        assert_eq!(w.ledger(slow).unwrap().tick,3);
        assert_eq!(w.ledger(fast).unwrap().tick,9);
    }
    #[test]
    fn fractional_phase_accumulates_exactly() {
        let mut w=Nested::new(1);
        let child=w.add(0,2,rate(2,3),Boundary::CLOSED).unwrap();
        for tick in 1..=9 {
            w.step().unwrap();
            assert_eq!(w.ledger(child).unwrap().tick,tick*2/3);
        }
    }
    #[test]
    fn directional_permissions_and_no_transitive_access() {
        let mut w=Nested::new(0);
        let a=w.add(0,1,rate(1,1),Boundary{parent_reads_child:true,child_reads_parent:false}).unwrap();
        let b=w.add(a,2,rate(1,1),Boundary::OPEN).unwrap();
        let c=w.add(0,3,rate(1,1),Boundary::CLOSED).unwrap();
        let before=w.clone();
        assert_eq!(w.request(0,a).unwrap(),w.view(a).unwrap());
        assert_eq!(w.request(a,0),Err(Error::Denied));
        assert_eq!(w.request(a,b).unwrap().world,b);
        assert_eq!(w.request(b,a).unwrap().world,a);
        assert_eq!(w.request(0,b),Err(Error::NotAdjacent));
        assert_eq!(w.request(a,c),Err(Error::NotAdjacent));
        assert_eq!(w.request(0,c),Err(Error::Denied));
        assert_eq!(w.request(a,a),Err(Error::NotAdjacent));
        assert_eq!(w.request(0,999),Err(Error::Unknown));
        assert_eq!(w,before);
    }
    #[test]
    fn every_world_conserves_its_own_budget_and_replays() {
        let mut a=Nested::new(369);
        a.add(0,6,rate(1,2),Boundary::CLOSED).unwrap();
        a.add(0,9,rate(3,1),Boundary::OPEN).unwrap();
        a.add(1,36,rate(2,1),Boundary::OPEN).unwrap();
        let mut b=a.clone();
        for _ in 0..18 {
            assert_eq!(a.step(),b.step());
            assert_eq!(a,b);
            for id in 0..a.len() {
                let l=a.ledger(id).unwrap();
                assert_eq!(l.resources+l.vessel_energy+l.reserve+l.dissipated,l.initial);
            }
        }
    }
    #[test]
    fn root_matches_standalone_world() {
        let mut w=Nested::new(369);
        w.add(0,6,rate(3,1),Boundary::OPEN).unwrap();
        let mut standalone=Lifecycle::new(369,ObservationMode::Local,0,MAX_TICKS).unwrap();
        for _ in 0..9 { w.step().unwrap(); standalone.step().unwrap(); }
        assert_eq!(w.nodes[0].world,standalone);
    }
    #[test]
    fn bounded_topology_and_frozen_genesis() {
        assert_eq!(Rate::new(0,1),Err(Error::Rate));
        assert_eq!(Rate::new(1,4),Err(Error::Rate));
        let mut w=Nested::new(0);
        assert_eq!(w.add(999,0,rate(1,1),Boundary::CLOSED),Err(Error::Unknown));
        let mut p=0;
        for _ in 0..MAX_DEPTH { p=w.add(p,0,rate(1,1),Boundary::CLOSED).unwrap(); }
        assert_eq!(w.add(p,0,rate(1,1),Boundary::CLOSED),Err(Error::Depth));
        while w.len()<MAX_WORLDS { w.add(0,0,rate(1,1),Boundary::CLOSED).unwrap(); }
        assert_eq!(w.add(0,0,rate(1,1),Boundary::CLOSED),Err(Error::Capacity));
        w.step().unwrap();
        let before=w.clone();
        assert_eq!(w.add(0,0,rate(1,1),Boundary::CLOSED),Err(Error::Frozen));
        assert_eq!(w,before);
    }
    #[test]
    fn excessive_work_is_rejected_atomically() {
        let mut w=Nested::new(0);
        let mut p=0;
        for _ in 0..MAX_DEPTH { p=w.add(p,0,rate(3,1),Boundary::CLOSED).unwrap(); }
        let before=w.clone();
        assert_eq!(w.step(),Err(Error::WorkLimit));
        assert_eq!(w,before);
    }
}
