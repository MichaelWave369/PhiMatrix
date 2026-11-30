//! Fixed-size lifecycle checkpoint. Independent of the legacy PHIMX001 format.
use super::{Body, Identity, Lifecycle, MAX_LIFESPAN};
use crate::{Matrix666, ObservationMode, Position, AGENTS, CELLS, COEFFICIENTS, FEATURES, MAX_TICKS, SIDE};

const MAGIC: &[u8;8]=b"PHILC001";
pub const BYTES: usize=8+1+2+4+4+3*8+CELLS+COEFFICIENTS*2+AGENTS*44+8;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { Length, Version, Checksum, Encoding, Invariant }
impl std::fmt::Display for Error {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"lifecycle checkpoint: {:?}",self) }
}
impl std::error::Error for Error {}
fn checksum(bytes:&[u8])->u64 {
    bytes.iter().fold(0xcbf29ce484222325,|h,&b|(h^u64::from(b)).wrapping_mul(0x100000001b3))
}
impl Lifecycle {
    pub fn validate_checkpoint(&self)->Result<(),Error> {
        let max_resource=(CELLS*7) as u64;
        let start=(AGENTS*12) as u64;
        if self.tick>MAX_TICKS || !(1..=MAX_LIFESPAN).contains(&self.lifespan) ||
            self.identities.len()!=AGENTS || self.resources.iter().any(|&r|r>7) ||
            !(start..=start+max_resource).contains(&self.initial) ||
            self.reserve>self.initial || self.dissipated>self.initial { return Err(Error::Invariant); }
        let mut occupied=[false;CELLS];
        let (mut energy,mut moves,mut harvest)=(0u64,0u64,0u64);
        for (i,s) in self.identities.iter().enumerate() {
            if s.id!=i as u32 || s.generations==0 || s.lifetime_moves>u64::from(self.tick) ||
                s.lifetime_harvest>u64::from(self.tick) { return Err(Error::Invariant); }
            moves+=s.lifetime_moves;
            harvest+=s.lifetime_harvest;
            if let Some(b)=&s.body {
                if b.generation!=s.generations || b.born>self.tick || self.tick-b.born>=self.lifespan ||
                    b.energy==0 || b.energy>self.initial || b.position.0.iter().any(|&p|p>=SIDE) {
                    return Err(Error::Invariant);
                }
                let cell=b.position.index();
                if occupied[cell] { return Err(Error::Invariant); }
                occupied[cell]=true;
                energy+=b.energy;
            }
        }
        let resources=self.resources.iter().map(|&x|u64::from(x)).sum::<u64>();
        if moves!=self.dissipated || resources+harvest+start!=self.initial ||
            resources+energy+self.reserve+self.dissipated!=self.initial { return Err(Error::Invariant); }
        Ok(())
    }
    pub fn encode_lifecycle(&self)->Result<Vec<u8>,Error> {
        self.validate_checkpoint()?;
        let mut out=Vec::with_capacity(BYTES);
        out.extend_from_slice(MAGIC);
        out.push(match self.mode { ObservationMode::Local=>0,ObservationMode::GlobalCue=>1 });
        out.extend_from_slice(&self.strength.to_le_bytes());
        out.extend_from_slice(&self.lifespan.to_le_bytes());
        out.extend_from_slice(&self.tick.to_le_bytes());
        for n in [self.reserve,self.dissipated,self.initial] { out.extend_from_slice(&n.to_le_bytes()); }
        out.extend_from_slice(&self.resources);
        for a in 0..FEATURES { for b in a..FEATURES { out.extend_from_slice(&self.matrix.get(a,b).to_le_bytes()); }}
        for s in &self.identities {
            out.extend_from_slice(&s.id.to_le_bytes());
            out.extend_from_slice(&s.generations.to_le_bytes());
            out.extend_from_slice(&s.lifetime_moves.to_le_bytes());
            out.extend_from_slice(&s.lifetime_harvest.to_le_bytes());
            if let Some(b)=&s.body {
                out.push(1);
                out.extend(b.position.0.map(|p|p as u8));
                out.extend_from_slice(&b.energy.to_le_bytes());
                out.extend_from_slice(&b.born.to_le_bytes());
                out.extend_from_slice(&b.generation.to_le_bytes());
            } else { out.extend_from_slice(&[0;20]); }
        }
        let tag=checksum(&out);
        out.extend_from_slice(&tag.to_le_bytes());
        debug_assert_eq!(out.len(),BYTES);
        Ok(out)
    }
    pub fn decode_lifecycle(bytes:&[u8])->Result<Self,Error> {
        if bytes.len()!=BYTES { return Err(Error::Length); }
        if &bytes[..8]!=MAGIC { return Err(Error::Version); }
        let end=bytes.len()-8;
        if checksum(&bytes[..end])!=u64::from_le_bytes(bytes[end..].try_into().unwrap()) { return Err(Error::Checksum); }
        let mut p=8;
        fn read<const N:usize>(b:&[u8],p:&mut usize)->[u8;N] {
            let start=*p; *p+=N; b[start..*p].try_into().unwrap()
        }
        let mode=match read::<1>(bytes,&mut p)[0] { 0=>ObservationMode::Local,1=>ObservationMode::GlobalCue,_=>return Err(Error::Encoding) };
        let strength=u16::from_le_bytes(read(bytes,&mut p));
        let lifespan=u32::from_le_bytes(read(bytes,&mut p));
        let tick=u32::from_le_bytes(read(bytes,&mut p));
        let reserve=u64::from_le_bytes(read(bytes,&mut p));
        let dissipated=u64::from_le_bytes(read(bytes,&mut p));
        let initial=u64::from_le_bytes(read(bytes,&mut p));
        let resources=read(bytes,&mut p);
        let mut matrix=Matrix666::default();
        for a in 0..FEATURES { for b in a..FEATURES { matrix.set(a,b,i16::from_le_bytes(read(bytes,&mut p))); }}
        let mut identities=Vec::with_capacity(AGENTS);
        for _ in 0..AGENTS {
            let id=u32::from_le_bytes(read(bytes,&mut p));
            let generations=u32::from_le_bytes(read(bytes,&mut p));
            let lifetime_moves=u64::from_le_bytes(read(bytes,&mut p));
            let lifetime_harvest=u64::from_le_bytes(read(bytes,&mut p));
            let flag=read::<1>(bytes,&mut p)[0];
            let position=Position(read::<3>(bytes,&mut p).map(usize::from));
            let energy=u64::from_le_bytes(read(bytes,&mut p));
            let born=u32::from_le_bytes(read(bytes,&mut p));
            let generation=u32::from_le_bytes(read(bytes,&mut p));
            let body=match flag {
                0 if position.0==[0;3] && energy==0 && born==0 && generation==0=>None,
                1=>Some(Body{position,energy,born,generation}),
                _=>return Err(Error::Encoding),
            };
            identities.push(Identity{id,generations,lifetime_moves,lifetime_harvest,body});
        }
        debug_assert_eq!(p,end);
        let w=Self{resources,identities,matrix,mode,strength,lifespan,tick,reserve,dissipated,initial};
        w.validate_checkpoint()?;
        Ok(w)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::{SEEDS,TREATMENTS};
    #[test]
    fn mixed_bound_and_unbound_roundtrip() {
        let mut w=Lifecycle::new(369,ObservationMode::Local,0,6).unwrap();
        w.retire(0).unwrap();
        w.retire(1).unwrap();
        let p=(0..CELLS).map(Position::from_index).find(|&p|!w.occupied(p)).unwrap();
        w.bind(0,p,1).unwrap();
        w.matrix.set(0,35,-123);
        let bytes=w.encode_lifecycle().unwrap();
        assert_eq!(bytes.len(),BYTES);
        let restored=Lifecycle::decode_lifecycle(&bytes).unwrap();
        assert_eq!(restored,w);
        assert_eq!(restored.encode_lifecycle().unwrap(),bytes);
    }
    #[test]
    fn restart_matches_every_tick() {
        for seed in SEEDS { for (mode,strength) in TREATMENTS {
            let mut a=Lifecycle::new(seed,mode,strength,6).unwrap();
            let mut b=a.clone();
            for tick in 0..18 {
                for w in [&mut a,&mut b] {
                    w.step().unwrap();
                    for id in 0..AGENTS as u32 {
                        if w.identities[id as usize].body.is_none() && w.reserve>=3 {
                            let p=(0..CELLS).map(Position::from_index).find(|&p|!w.occupied(p)).unwrap();
                            w.bind(id,p,3).unwrap();
                        }
                    }
                }
                if tick==8 { b=Lifecycle::decode_lifecycle(&b.encode_lifecycle().unwrap()).unwrap(); }
                assert_eq!(a,b);
            }
        }}
    }
    #[test]
    fn corrupt_or_invalid_state_rejected() {
        let w=Lifecycle::new(0,ObservationMode::Local,0,6).unwrap();
        let bytes=w.encode_lifecycle().unwrap();
        assert_eq!(Lifecycle::decode_lifecycle(&bytes[..BYTES-1]),Err(Error::Length));
        let mut b=bytes.clone(); b[50]^=1;
        assert_eq!(Lifecycle::decode_lifecycle(&b),Err(Error::Checksum));
        let mut b=bytes; b[8]=9;
        let tag=checksum(&b[..BYTES-8]); b[BYTES-8..].copy_from_slice(&tag.to_le_bytes());
        assert_eq!(Lifecycle::decode_lifecycle(&b),Err(Error::Encoding));
        let mut bad=w; bad.identities[0].body.as_mut().unwrap().energy=u64::MAX;
        assert_eq!(bad.encode_lifecycle(),Err(Error::Invariant));
    }
}
