//! Versioned, bounded checkpoints for deterministic world continuation.
use crate::{Agent, Matrix666, ObservationMode, Position, Spark, Vessel, World,
    AGENTS, CELLS, COEFFICIENTS, FEATURES, MAX_TICKS, SIDE};

const MAGIC: &[u8; 8] = b"PHIMX001";
pub const CHECKPOINT_BYTES: usize = 8 + 1 + 2 + 4 + 4*8 + CELLS + AGENTS*(4+3+8) + COEFFICIENTS*2 + 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub world: World,
    pub mode: ObservationMode,
    pub strength: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Length, Version, Checksum, Mode, Invariant, TickLimit }
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "checkpoint error: {:?}", self)
    }
}
impl std::error::Error for Error {}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, &b|
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
}
impl Session {
    pub fn new(seed: u64, mode: ObservationMode, strength: u16) -> Self {
        Self { world: World::new(seed), mode, strength }
    }
    pub fn advance(&mut self, ticks: u32) -> Result<(), Error> {
        self.validate()?;
        if ticks > MAX_TICKS - self.world.tick { return Err(Error::TickLimit); }
        for _ in 0..ticks { self.world.step_with_cue(self.mode, self.strength); }
        Ok(())
    }
    pub fn validate(&self) -> Result<(), Error> {
        let w = &self.world;
        let max_resources = (CELLS * 7) as u64;
        let starting_vessels = (AGENTS * 12) as u64;
        if w.tick > MAX_TICKS || w.agents.len() != AGENTS ||
            w.resources.iter().any(|&r| r > 7) ||
            w.initial_energy < starting_vessels || w.initial_energy > max_resources + starting_vessels ||
            w.harvested > max_resources || w.moves > u64::from(w.tick) * AGENTS as u64 ||
            w.harvested > u64::from(w.tick) * AGENTS as u64 || w.dissipated != w.moves {
            return Err(Error::Invariant);
        }
        let mut occupied = [false; CELLS];
        let mut energy = 0u64;
        for (i, a) in w.agents.iter().enumerate() {
            if a.spark.id != i as u32 || a.vessel.position.0.iter().any(|&p| p >= SIDE) ||
                a.vessel.energy > w.initial_energy { return Err(Error::Invariant); }
            let p = a.vessel.position.index();
            if occupied[p] { return Err(Error::Invariant); }
            occupied[p] = true;
            energy += a.vessel.energy;
        }
        let remaining: u64 = w.resources.iter().map(|&r| u64::from(r)).sum();
        if remaining + w.harvested + starting_vessels != w.initial_energy ||
            remaining + energy + w.dissipated != w.initial_energy {
            return Err(Error::Invariant);
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        let w = &self.world;
        let mut out = Vec::with_capacity(CHECKPOINT_BYTES);
        out.extend_from_slice(MAGIC);
        out.push(match self.mode { ObservationMode::Local => 0, ObservationMode::GlobalCue => 1 });
        out.extend_from_slice(&self.strength.to_le_bytes());
        out.extend_from_slice(&w.tick.to_le_bytes());
        for n in [w.harvested, w.dissipated, w.moves, w.initial_energy] { out.extend_from_slice(&n.to_le_bytes()); }
        out.extend_from_slice(&w.resources);
        for a in &w.agents {
            out.extend_from_slice(&a.spark.id.to_le_bytes());
            for p in a.vessel.position.0 { out.push(p as u8); }
            out.extend_from_slice(&a.vessel.energy.to_le_bytes());
        }
        for a in 0..FEATURES { for b in a..FEATURES {
            out.extend_from_slice(&w.matrix.get(a,b).to_le_bytes());
        }}
        let tag = checksum(&out);
        out.extend_from_slice(&tag.to_le_bytes());
        debug_assert_eq!(out.len(), CHECKPOINT_BYTES);
        Ok(out)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != CHECKPOINT_BYTES { return Err(Error::Length); }
        if &bytes[..8] != MAGIC { return Err(Error::Version); }
        let end = bytes.len()-8;
        let tag = u64::from_le_bytes(bytes[end..].try_into().unwrap());
        if checksum(&bytes[..end]) != tag { return Err(Error::Checksum); }
        // Exact format length checked above. Cursor advances through fixed-size fields only.
        let mut cursor = 8;
        fn read<const N: usize>(bytes: &[u8], cursor: &mut usize) -> [u8; N] {
            let start = *cursor;
            *cursor += N;
            bytes[start..*cursor].try_into().unwrap()
        }
        let mode = match read::<1>(bytes,&mut cursor)[0] {
            0 => ObservationMode::Local, 1 => ObservationMode::GlobalCue, _ => return Err(Error::Mode)
        };
        let strength = u16::from_le_bytes(read(bytes,&mut cursor));
        let tick = u32::from_le_bytes(read(bytes,&mut cursor));
        let harvested = u64::from_le_bytes(read(bytes,&mut cursor));
        let dissipated = u64::from_le_bytes(read(bytes,&mut cursor));
        let moves = u64::from_le_bytes(read(bytes,&mut cursor));
        let initial_energy = u64::from_le_bytes(read(bytes,&mut cursor));
        let resources = read::<CELLS>(bytes,&mut cursor);
        let mut agents = Vec::with_capacity(AGENTS);
        for _ in 0..AGENTS {
            let id = u32::from_le_bytes(read(bytes,&mut cursor));
            let position = Position(read::<3>(bytes,&mut cursor).map(usize::from));
            let energy = u64::from_le_bytes(read(bytes,&mut cursor));
            agents.push(Agent { spark: Spark { id }, vessel: Vessel { position, energy } });
        }
        let mut matrix = Matrix666::default();
        for a in 0..FEATURES { for b in a..FEATURES {
            matrix.set(a,b,i16::from_le_bytes(read(bytes,&mut cursor)));
        }}
        debug_assert_eq!(cursor,end);
        let s = Self { world: World { resources, agents, tick, harvested, dissipated, moves, matrix, initial_energy }, mode, strength };
        s.validate()?;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiment::{SEEDS, TREATMENTS, fingerprint};
    #[test]
    fn exact_roundtrip_including_coefficients() {
        let mut s = Session::new(369, ObservationMode::GlobalCue, 16);
        s.world.matrix.set(0,35,-321);
        s.advance(6).unwrap();
        let b = s.encode().unwrap();
        assert_eq!(b.len(), CHECKPOINT_BYTES);
        let restored = Session::decode(&b).unwrap();
        assert_eq!(s,restored);
        assert_eq!(b,restored.encode().unwrap());
    }
    #[test]
    fn interrupted_and_uninterrupted_trajectories_match() {
        for seed in SEEDS { for (mode,strength) in TREATMENTS {
            let mut direct = Session::new(seed,mode,strength);
            let mut restored = direct.clone();
            restored.advance(9).unwrap();
            restored = Session::decode(&restored.encode().unwrap()).unwrap();
            for tick in 0..36 {
                direct.advance(1).unwrap();
                if tick >= 9 {
                    restored.advance(1).unwrap();
                    assert_eq!(direct,restored);
                    assert_eq!(fingerprint(&direct.world),fingerprint(&restored.world));
                }
            }
            assert_eq!(direct.encode().unwrap(),restored.encode().unwrap());
        }}
    }
    #[test]
    fn rejects_truncation_extension_and_corruption() {
        let b = Session::new(0,ObservationMode::Local,0).encode().unwrap();
        for n in 0..b.len() { assert_eq!(Session::decode(&b[..n]),Err(Error::Length)); }
        let mut extra=b.clone(); extra.push(0);
        assert_eq!(Session::decode(&extra),Err(Error::Length));
        let mut bad=b.clone(); bad[50]^=1;
        assert_eq!(Session::decode(&bad),Err(Error::Checksum));
        let mut version=b; version[7]=b'2';
        assert_eq!(Session::decode(&version),Err(Error::Version));
    }
    fn retag(bytes: &mut [u8]) {
        let end=bytes.len()-8;
        let tag=checksum(&bytes[..end]);
        bytes[end..].copy_from_slice(&tag.to_le_bytes());
    }
    #[test]
    fn checksum_valid_but_invalid_fields_are_rejected() {
        let b = Session::new(0,ObservationMode::Local,0).encode().unwrap();
        let mut mode=b.clone(); mode[8]=2; retag(&mut mode);
        assert_eq!(Session::decode(&mode),Err(Error::Mode));
        for (index,value) in [(13,255),(15,255),(47,8),(267,255)] {
            let mut bad=b.clone(); bad[index]=value; retag(&mut bad);
            assert_eq!(Session::decode(&bad),Err(Error::Invariant));
        }
    }
    #[test]
    fn rejects_invalid_in_memory_states() {
        let s=Session::new(0,ObservationMode::Local,0);
        let mut bad=s.clone();
        bad.world.agents[1].vessel.position=bad.world.agents[0].vessel.position;
        assert_eq!(bad.encode(),Err(Error::Invariant));
        let mut bad=s.clone(); bad.world.agents[1].spark.id=0;
        assert_eq!(bad.encode(),Err(Error::Invariant));
        let mut bad=s.clone(); bad.world.agents[0].vessel.energy=u64::MAX;
        assert_eq!(bad.encode(),Err(Error::Invariant));
        let mut bad=s; bad.world.agents.clear();
        assert_eq!(bad.encode(),Err(Error::Invariant));
    }
    #[test]
    fn tick_limit_rejects_without_mutating() {
        let mut s=Session::new(0,ObservationMode::Local,0);
        let old=s.clone();
        assert_eq!(s.advance(MAX_TICKS+1),Err(Error::TickLimit));
        assert_eq!(s,old);
    }
}
