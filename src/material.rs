//! Carbon-inspired mechanical abstraction, not atomic or molecular physics.
use crate::{Matrix666, Observation, Position, World, AGENTS, CELLS, DIRECTIONS, MAX_TICKS};

pub const BONDS: usize=12;
pub const MAX_INTEGRITY:u8=6;
pub const REPAIR_COST:u64=2;
// Octahedral graph: six vertices, opposite pairs (0,1), (2,3), (4,5).
// Each vertex has degree four. This is a toy structural topology, not a molecule.
pub const EDGES:[(usize,usize);BONDS]=[
    (0,2),(0,3),(0,4),(0,5),(1,2),(1,3),(1,4),(1,5),(2,4),(2,5),(3,4),(3,5)
];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Policy { Rigid, Wear, Repair }
impl Policy {
    pub fn label(self)->&'static str {
        match self { Self::Rigid=>"rigid",Self::Wear=>"wear",Self::Repair=>"repair" }
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Structure { bonds:[u8;BONDS] }
impl Default for Structure {
    fn default()->Self { Self{bonds:[MAX_INTEGRITY;BONDS]} }
}
impl Structure {
    pub fn bonds(&self)->&[u8;BONDS] { &self.bonds }
    pub fn integrity(&self)->u64 { self.bonds.iter().map(|&v|u64::from(v)).sum() }
    pub fn connected(&self)->bool {
        let mut reached=[false;DIRECTIONS]; reached[0]=true;
        for _ in 0..DIRECTIONS {
            for (i,&(a,b)) in EDGES.iter().enumerate() {
                if self.bonds[i]>0 && (reached[a] || reached[b]) { reached[a]=true; reached[b]=true; }
            }
        }
        reached.iter().all(|&v|v)
    }
    /// A sensor at vertex d has one point of strength per intact incident bond.
    pub fn sensor(&self,d:usize)->u8 {
        EDGES.iter().enumerate().filter(|(i, edge)| (edge.0==d || edge.1==d) && self.bonds[*i]>0).count() as u8
    }
    fn wear(&mut self,d:usize,amount:u8) {
        for (i,&(a,b)) in EDGES.iter().enumerate() {
            if a==d || b==d { self.bonds[i]=self.bonds[i].saturating_sub(amount); }
        }
    }
    fn repair(&mut self,energy:&mut u64)->bool {
        if *energy<=REPAIR_COST { return false; }
        let i=(0..BONDS).min_by_key(|&i|(self.bonds[i],i)).unwrap();
        if self.bonds[i]==MAX_INTEGRITY { return false; }
        self.bonds[i]+=1;
        *energy-=REPAIR_COST;
        true
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Body {
    pub position:Position,pub energy:u64,pub structure:Structure,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Identity {
    pub id:u32,pub body:Option<Body>,pub moves:u64,pub harvest:u64,pub repairs:u64,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct MaterialWorld {
    resources:[u8;CELLS],hazards:[u8;CELLS],identities:Vec<Identity>,matrix:Matrix666,
    policy:Policy,tick:u32,initial:u64,reserve:u64,motion_cost:u64,repair_cost:u64,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Metrics {
    pub tick:u32,pub bound:usize,pub resources:u64,pub energy:u64,pub reserve:u64,
    pub motion_cost:u64,pub repair_cost:u64,pub initial:u64,pub integrity:u64,
    pub harvest:u64,pub repairs:u64,pub moves:u64,
}
impl MaterialWorld {
    pub fn new(seed:u64,policy:Policy)->Self {
        let w=World::new(seed);
        // Deterministic terrain severity, independently derived from cell coordinates and seed.
        let hazards=std::array::from_fn(|i| {
            let x=(i as u64).wrapping_add(seed).wrapping_mul(0x9e3779b97f4a7c15);
            ((x^(x>>32))%3) as u8
        });
        let identities=w.agents.into_iter().map(|a|Identity{id:a.spark.id,
            body:Some(Body{position:a.vessel.position,energy:a.vessel.energy,structure:Structure::default()}),
            moves:0,harvest:0,repairs:0}).collect();
        Self{resources:w.resources,hazards,identities,matrix:w.matrix,policy,tick:0,initial:w.initial_energy,
            reserve:0,motion_cost:0,repair_cost:0}
    }
    pub fn identities(&self)->&[Identity] { &self.identities }
    pub fn hazards(&self)->&[u8;CELLS] { &self.hazards }
    pub fn metrics(&self)->Metrics {
        Metrics{tick:self.tick,bound:self.identities.iter().filter(|s|s.body.is_some()).count(),
            resources:self.resources.iter().map(|&v|u64::from(v)).sum(),
            energy:self.identities.iter().filter_map(|s|s.body.as_ref()).map(|b|b.energy).sum(),
            reserve:self.reserve,motion_cost:self.motion_cost,repair_cost:self.repair_cost,initial:self.initial,
            integrity:self.identities.iter().filter_map(|s|s.body.as_ref()).map(|b|b.structure.integrity()).sum(),
            harvest:self.identities.iter().map(|s|s.harvest).sum(),
            repairs:self.identities.iter().map(|s|s.repairs).sum(),
            moves:self.identities.iter().map(|s|s.moves).sum()}
    }
    fn occupied(&self,p:Position)->bool {
        self.identities.iter().any(|s|s.body.as_ref().map_or(false,|b|b.position==p))
    }
    /// Sensor loss attenuates observed resource counts; zero strength disables that direction.
    /// Occupancy and boundaries remain authoritative irrespective of sensor condition.
    fn observe(&self,b:&Body)->Observation {
        let mut o=Observation{neighbors:[None;DIRECTIONS],cue:[false;DIRECTIONS]};
        for d in 0..DIRECTIONS {
            if let Some(p)=b.position.neighbor(d) {
                let strength=b.structure.sensor(d);
                if self.occupied(p) || strength==0 { continue; }
                o.neighbors[d]=Some(self.resources[p.index()]*strength/4);
            }
        }
        o
    }
    /// Returns false at the tick limit, with no mutation.
    pub fn step(&mut self)->bool {
        if self.tick>=MAX_TICKS { return false; }
        for order in 0..AGENTS {
            let i=(order+self.tick as usize)%AGENTS;
            let Some(mut b)=self.identities[i].body.clone() else { continue; };
            if self.policy==Policy::Repair && b.structure.repair(&mut b.energy) {
                self.repair_cost+=REPAIR_COST;
                self.identities[i].repairs+=1;
            }
            let o=self.observe(&b);
            if let Some(d)=o.choose_with_cue(&self.matrix,self.tick as usize+i,0) {
                b.position=b.position.neighbor(d).expect("legal direction");
                b.energy-=1;
                self.motion_cost+=1;
                self.identities[i].moves+=1;
                if self.policy!=Policy::Rigid {
                    b.structure.wear(d,self.hazards[b.position.index()]);
                }
            }
            let cell=b.position.index();
            if self.resources[cell]>0 {
                self.resources[cell]-=1;
                b.energy+=1;
                self.identities[i].harvest+=1;
            }
            if b.energy==0 || !b.structure.connected() {
                self.reserve+=b.energy;
                self.identities[i].body=None;
            } else { self.identities[i].body=Some(b); }
        }
        self.tick+=1;
        true
    }
    pub fn valid(&self)->bool {
        let m=self.metrics();
        if m.resources+m.energy+m.reserve+m.motion_cost+m.repair_cost!=m.initial ||
            m.resources+m.harvest+AGENTS as u64*12!=m.initial ||
            m.moves!=m.motion_cost || m.repairs*REPAIR_COST!=m.repair_cost { return false; }
        let mut occupied=[false;CELLS];
        self.identities.iter().enumerate().all(|(i,s)| {
            if s.id!=i as u32 {return false;}
            if let Some(b)=&s.body {
                let p=b.position.index();
                if occupied[p] || b.energy==0 || !b.structure.connected() || b.structure.bonds.iter().any(|&v|v>MAX_INTEGRITY) {return false;}
                occupied[p]=true;
            }
            true
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{experiment::SEEDS,ObservationMode,lifecycle::Lifecycle};
    #[test]
    fn topology_has_twelve_bonds_four_per_vertex() {
        let s=Structure::default();
        assert_eq!(s.integrity(),72);
        assert!(s.connected());
        for d in 0..DIRECTIONS { assert_eq!(s.sensor(d),4); }
        let mut edges=std::collections::HashSet::new();
        for (a,b) in EDGES { assert!(a<b && b<DIRECTIONS && a/2!=b/2); assert!(edges.insert((a,b))); }
    }
    #[test]
    fn directional_wear_disconnects_only_after_bonds_break() {
        let mut s=Structure::default();
        s.wear(0,5);
        assert_eq!(s.sensor(0),4);
        assert!(s.connected());
        s.wear(0,1);
        assert_eq!(s.sensor(0),0);
        assert!(!s.connected());
        assert_eq!(s.integrity(),48);
    }
    #[test]
    fn repair_has_exact_cost_and_preserves_viability() {
        let mut s=Structure::default(); let mut e=6;
        assert!(!s.repair(&mut e));
        s.wear(0,2);
        let old=s.integrity();
        assert!(s.repair(&mut e)); assert_eq!(e,4); assert_eq!(s.integrity(),old+1);
        assert!(s.repair(&mut e)); assert_eq!(e,2);
        let before=s.clone();
        assert!(!s.repair(&mut e)); assert_eq!(s,before); assert_eq!(e,2);
    }
    #[test]
    fn sensors_respect_damage_and_authoritative_occupancy() {
        let mut w=MaterialWorld::new(369,Policy::Wear);
        w.identities[0].body.as_mut().unwrap().position=Position([0,0,0]);
        w.identities[1].body.as_mut().unwrap().position=Position([0,1,0]);
        let mut b=w.identities[0].body.clone().unwrap();
        b.structure.wear(0,6);
        let o=w.observe(&b);
        assert_eq!(o.neighbors[0],None);
        assert_eq!(o.neighbors[1],None);
        assert_eq!(o.neighbors[2],None);
    }
    #[test]
    fn same_genesis_for_all_treatments() {
        let a=MaterialWorld::new(369,Policy::Rigid);
        let b=MaterialWorld::new(369,Policy::Wear);
        let c=MaterialWorld::new(369,Policy::Repair);
        assert_eq!(a.identities,b.identities); assert_eq!(b.identities,c.identities);
        assert_eq!(a.resources,b.resources); assert_eq!(b.resources,c.resources);
        assert_eq!(a.hazards,b.hazards); assert_eq!(b.hazards,c.hazards);
    }
    #[test]
    fn rigid_matches_legacy_before_expiration() {
        let mut a=MaterialWorld::new(369,Policy::Rigid);
        let mut b=Lifecycle::new(369,ObservationMode::Local,0,MAX_TICKS).unwrap();
        for _ in 0..9 {
            a.step(); b.step().unwrap();
            assert_eq!(a.resources,*b.resources());
            for (x,y) in a.identities.iter().zip(b.identities()) {
                assert_eq!(x.body.as_ref().map(|b|(b.position,b.energy)),y.body.as_ref().map(|b|(b.position,b.energy)));
            }
        }
    }
    #[test]
    fn deterministic_conservation_across_seeds_and_policies() {
        for seed in SEEDS { for p in [Policy::Rigid,Policy::Wear,Policy::Repair] {
            let mut a=MaterialWorld::new(seed,p); let mut b=a.clone();
            for _ in 0..36 {
                assert!(a.step()); assert!(b.step());
                assert_eq!(a,b); assert!(a.valid());
            }
            if p!=Policy::Repair { assert_eq!(a.metrics().repair_cost,0); }
        }}
    }
    #[test]
    fn disconnected_vessel_retires_identity_remains() {
        let mut w=MaterialWorld::new(0,Policy::Wear);
        let b=w.identities[0].body.as_mut().unwrap();
        b.structure.wear(0,6);
        let id=w.identities[0].id;
        assert!(w.step()); assert_eq!(w.identities[0].id,id);
        assert!(w.identities[0].body.is_none()); assert!(w.valid());
    }
}
