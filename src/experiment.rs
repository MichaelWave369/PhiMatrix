//! Reproducible paired treatments and per-vessel accounting.
use crate::{Metrics, ObservationMode, World, FEATURES, MAX_TICKS};

pub const SEEDS: [u64; 9] = [0, 1, 3, 6, 9, 36, 369, 666, 12345];
pub const TREATMENTS: [(ObservationMode, u16); 4] = [
    (ObservationMode::Local, 0),
    (ObservationMode::GlobalCue, 0),
    (ObservationMode::GlobalCue, 16),
    (ObservationMode::GlobalCue, 64),
];

/// FNV-1a, versioned canonical little-endian state encoding. Not cryptographic.
pub fn fingerprint(w: &World) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    let mut add = |bytes: &[u8]| {
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    add(b"PhiMatrix-state-v1");
    add(&w.tick.to_le_bytes());
    for v in [w.harvested, w.dissipated, w.moves, w.initial_energy] {
        add(&v.to_le_bytes());
    }
    add(&w.resources);
    add(&(w.agents.len() as u64).to_le_bytes());
    for a in &w.agents {
        add(&a.spark.id.to_le_bytes());
        for p in a.vessel.position.0 {
            add(&(p as u64).to_le_bytes());
        }
        add(&a.vessel.energy.to_le_bytes());
    }
    for a in 0..FEATURES {
        for b in a..FEATURES {
            add(&w.matrix.get(a, b).to_le_bytes());
        }
    }
    h
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    pub tick: u32,
    pub id: u32,
    pub position: [usize; 3],
    pub energy: u64,
    pub moved: bool,
    pub harvested: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub seed: u64,
    pub mode: ObservationMode,
    pub strength: u16,
    pub initial_hash: u64,
    pub final_hash: u64,
    pub metrics: Metrics,
    pub trace_hashes: Vec<u64>,
    pub history: Vec<Sample>,
}

pub fn run(seed: u64, ticks: u32, mode: ObservationMode, strength: u16) -> Run {
    let mut w = World::new(seed);
    let initial_hash = fingerprint(&w);
    let mut trace_hashes = vec![initial_hash];
    let mut history = Vec::new();
    for a in &w.agents {
        history.push(Sample { tick: 0, id: a.spark.id, position: a.vessel.position.0,
            energy: a.vessel.energy, moved: false, harvested: 0 });
    }
    for _ in 0..ticks.min(MAX_TICKS) {
        let before = w.agents.clone();
        w.step_with_cue(mode, strength);
        for (old, new) in before.iter().zip(&w.agents) {
            let moved = old.vessel.position != new.vessel.position;
            // R0.1 accounting: one energy per move, one unit per harvest.
            let harvested = new.vessel.energy + u64::from(moved) - old.vessel.energy;
            history.push(Sample { tick: w.tick, id: new.spark.id, position: new.vessel.position.0,
                energy: new.vessel.energy, moved, harvested });
        }
        trace_hashes.push(fingerprint(&w));
    }
    Run { seed, mode, strength, initial_hash, final_hash: *trace_hashes.last().unwrap(),
        metrics: w.metrics(), trace_hashes, history }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{paired, AGENTS};
    #[test]
    fn replay_matches_every_tick_and_sample() {
        let a = run(369, 36, ObservationMode::GlobalCue, 16);
        assert_eq!(a, run(369, 36, ObservationMode::GlobalCue, 16));
        assert_eq!(a.trace_hashes.len(), 37);
        assert_eq!(a.history.len(), 37 * AGENTS);
    }
    #[test]
    fn zero_cue_is_negative_control() {
        for seed in SEEDS {
            let a = run(seed, 36, ObservationMode::Local, 0);
            let b = run(seed, 36, ObservationMode::GlobalCue, 0);
            assert_eq!(a.trace_hashes, b.trace_hashes);
            assert_eq!(a.history, b.history);
        }
    }
    #[test]
    fn legacy_default_is_unchanged() {
        let (a,b) = paired(369,36);
        assert_eq!(a, run(369,36,ObservationMode::Local,0).metrics);
        assert_eq!(b, run(369,36,ObservationMode::GlobalCue,64).metrics);
    }
    #[test]
    fn individual_accounting_matches_world_totals() {
        for seed in SEEDS {
            for (mode,strength) in TREATMENTS {
                let r = run(seed,36,mode,strength);
                assert_eq!(r.history.iter().map(|s|s.harvested).sum::<u64>(),r.metrics.harvested);
                assert_eq!(r.history.iter().filter(|s|s.moved).count() as u64,r.metrics.moves);
                assert_eq!(r.history.iter().filter(|s|s.tick==36).map(|s|s.energy).sum::<u64>(),r.metrics.vessel_energy);
            }
        }
    }
    #[test]
    fn all_treatments_share_initial_state() {
        for seed in SEEDS {
            let expected = fingerprint(&World::new(seed));
            for (mode,strength) in TREATMENTS {
                let r = run(seed,0,mode,strength);
                assert_eq!(r.initial_hash,expected);
                assert_eq!(r.final_hash,expected);
                assert_eq!(r.history.len(), AGENTS);
            }
        }
    }
    #[test]
    fn fingerprint_covers_matrix_resources_and_identity() {
        let w = World::new(9);
        let mut a = w.clone();
        a.matrix.set(0,35,-1);
        assert_ne!(fingerprint(&w),fingerprint(&a));
        let mut a = w.clone();
        a.resources[0] ^= 1;
        assert_ne!(fingerprint(&w),fingerprint(&a));
        let mut a = w.clone();
        a.agents[0].spark.id += 100;
        assert_ne!(fingerprint(&w),fingerprint(&a));
    }
}
