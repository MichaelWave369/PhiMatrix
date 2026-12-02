#![forbid(unsafe_code)]
pub mod experiment;
pub mod continuity;
pub mod lifecycle;
pub mod nested;
pub mod material;
pub mod villa;
pub mod cosmology;
pub mod galactic;
pub const SIDE: usize = 6;
pub const CELLS: usize = SIDE * SIDE * SIDE;
pub const DIRECTIONS: usize = 6;
pub const FEATURES: usize = DIRECTIONS * DIRECTIONS;
pub const COEFFICIENTS: usize = FEATURES * (FEATURES + 1) / 2;
pub const AGENTS: usize = 6;
pub const MAX_TICKS: u32 = 10_000;
pub const CARBON12: [u8; 3] = [6, 6, 6];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix666 {
    weights: [i16; COEFFICIENTS],
}
impl Default for Matrix666 {
    fn default() -> Self {
        let mut matrix = Self { weights: [0; COEFFICIENTS] };
        for d in 0..DIRECTIONS {
            matrix.set(d * DIRECTIONS + d, d * DIRECTIONS + d, 1);
        }
        matrix
    }
}
impl Matrix666 {
    pub fn index(a: usize, b: usize) -> usize {
        assert!(a < FEATURES && b < FEATURES);
        let (lo, hi) = (a.min(b), a.max(b));
        hi * (hi + 1) / 2 + lo
    }
    pub fn set(&mut self, a: usize, b: usize, value: i16) {
        self.weights[Self::index(a, b)] = value;
    }
    pub fn get(&self, a: usize, b: usize) -> i16 {
        self.weights[Self::index(a, b)]
    }
    pub fn score(&self, x: &[u8; FEATURES]) -> i64 {
        let mut total = 0i64;
        for a in 0..FEATURES {
            for b in a..FEATURES {
                let factor = if a == b { 1 } else { 2 };
                total += factor * i64::from(self.get(a, b)) * i64::from(x[a]) * i64::from(x[b]);
            }
        }
        total
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position(pub [usize; 3]);
impl Position {
    pub fn index(self) -> usize {
        let [x, y, z] = self.0;
        assert!(x < SIDE && y < SIDE && z < SIDE);
        x + SIDE * (y + SIDE * z)
    }
    pub fn from_index(index: usize) -> Self {
        assert!(index < CELLS);
        Self([index % SIDE, (index / SIDE) % SIDE, index / (SIDE * SIDE)])
    }
    pub fn neighbor(self, direction: usize) -> Option<Self> {
        assert!(direction < DIRECTIONS);
        let mut p = self.0;
        let axis = direction / 2;
        if direction % 2 == 0 {
            if p[axis] + 1 == SIDE { return None; }
            p[axis] += 1;
        } else {
            if p[axis] == 0 { return None; }
            p[axis] -= 1;
        }
        Some(Self(p))
    }
    fn distance(self, other: Self) -> usize {
        (0..3).map(|i| self.0[i].abs_diff(other.0[i])).sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationMode { Local, GlobalCue }
impl ObservationMode {
    pub fn label(self) -> &'static str {
        match self { Self::Local => "local", Self::GlobalCue => "global_cue" }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spark { pub id: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vessel { pub position: Position, pub energy: u64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent { pub spark: Spark, pub vessel: Vessel }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub neighbors: [Option<u8>; DIRECTIONS],
    pub cue: [bool; DIRECTIONS],
}
impl Observation {
    pub fn features(&self, candidate: usize) -> [u8; FEATURES] {
        assert!(candidate < DIRECTIONS);
        let mut x = [0; FEATURES];
        for (d, value) in self.neighbors.iter().enumerate() {
            x[candidate * DIRECTIONS + d] = value.unwrap_or(0);
        }
        x
    }
    pub fn choose(&self, matrix: &Matrix666, offset: usize) -> Option<usize> {
        self.choose_with_cue(matrix, offset, 64)
    }
    pub fn choose_with_cue(&self, matrix: &Matrix666, offset: usize, cue_strength: u16) -> Option<usize> {
        let mut best: Option<(i64, usize)> = None;
        for i in 0..DIRECTIONS {
            let d = (offset + i) % DIRECTIONS;
            if self.neighbors[d].is_none() { continue; }
            let score = matrix.score(&self.features(d)) + if self.cue[d] { i64::from(cue_strength) } else { 0 };
            if best.map_or(true, |(s, _)| score > s) { best = Some((score, d)); }
        }
        best.map(|(_, d)| d)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub resources: [u8; CELLS],
    pub agents: Vec<Agent>,
    pub tick: u32,
    pub harvested: u64,
    pub dissipated: u64,
    pub moves: u64,
    pub matrix: Matrix666,
    pub initial_energy: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub ticks: u32,
    pub harvested: u64,
    pub remaining: u64,
    pub vessel_energy: u64,
    pub dissipated: u64,
    pub moves: u64,
}
fn random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
impl World {
    pub fn new(seed: u64) -> Self {
        let mut rng = seed;
        let mut resources = [0; CELLS];
        for value in &mut resources { *value = (random(&mut rng) % 8) as u8; }
        let mut agents = Vec::new();
        for id in 0..AGENTS {
            let mut position = Position::from_index((random(&mut rng) % CELLS as u64) as usize);
            while agents.iter().any(|a: &Agent| a.vessel.position == position) {
                position = Position::from_index((position.index() + 1) % CELLS);
            }
            agents.push(Agent { spark: Spark { id: id as u32 }, vessel: Vessel { position, energy: 12 } });
        }
        let initial_energy = resources.iter().map(|&r| u64::from(r)).sum::<u64>() + (AGENTS as u64 * 12);
        Self { resources, agents, tick: 0, harvested: 0, dissipated: 0, moves: 0, matrix: Matrix666::default(), initial_energy }
    }
    pub fn observe(&self, index: usize, mode: ObservationMode) -> Observation {
        let position = self.agents[index].vessel.position;
        let mut neighbors = [None; DIRECTIONS];
        let mut cue = [false; DIRECTIONS];
        let target = if mode == ObservationMode::GlobalCue {
            (0..CELLS).filter(|&i| self.resources[i] > 0)
                .max_by_key(|&i| (self.resources[i], std::cmp::Reverse(position.distance(Position::from_index(i))), std::cmp::Reverse(i)))
                .map(Position::from_index)
        } else { None };
        for d in 0..DIRECTIONS {
            if let Some(p) = position.neighbor(d) {
                if self.agents.iter().any(|a| a.vessel.position == p) { continue; }
                neighbors[d] = Some(self.resources[p.index()]);
                if let Some(t) = target { cue[d] = p.distance(t) < position.distance(t); }
            }
        }
        Observation { neighbors, cue }
    }
    pub fn step(&mut self, mode: ObservationMode) {
        self.step_with_cue(mode, 64);
    }
    pub fn step_with_cue(&mut self, mode: ObservationMode, cue_strength: u16) {
        if self.tick >= MAX_TICKS { return; }
        // Rotate priority each tick; updates are sequential and occupancy is authoritative.
        for order in 0..self.agents.len() {
            let i = (order + self.tick as usize) % self.agents.len();
            if self.agents[i].vessel.energy == 0 { continue; }
            let observation = self.observe(i, mode);
            if let Some(d) = observation.choose_with_cue(&self.matrix, self.tick as usize + i, cue_strength) {
                let position = self.agents[i].vessel.position.neighbor(d).expect("legal observation");
                self.agents[i].vessel.position = position;
                self.agents[i].vessel.energy -= 1;
                self.dissipated += 1;
                self.moves += 1;
            }
            let cell = self.agents[i].vessel.position.index();
            if self.resources[cell] > 0 {
                self.resources[cell] -= 1;
                self.agents[i].vessel.energy += 1;
                self.harvested += 1;
            }
        }
        self.tick += 1;
    }
    pub fn metrics(&self) -> Metrics {
        Metrics { ticks: self.tick, harvested: self.harvested,
            remaining: self.resources.iter().map(|&r| u64::from(r)).sum(),
            vessel_energy: self.agents.iter().map(|a| a.vessel.energy).sum(),
            dissipated: self.dissipated, moves: self.moves }
    }
}
pub fn paired(seed: u64, ticks: u32) -> (Metrics, Metrics) {
    let mut a = World::new(seed);
    let mut b = a.clone();
    for _ in 0..ticks.min(MAX_TICKS) {
        a.step(ObservationMode::Local);
        b.step(ObservationMode::GlobalCue);
    }
    (a.metrics(), b.metrics())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn packed_matrix_is_complete_and_symmetric() {
        assert_eq!(COEFFICIENTS, 666);
        let mut seen = HashSet::new();
        for a in 0..FEATURES { for b in a..FEATURES {
            assert!(seen.insert(Matrix666::index(a,b)));
            assert_eq!(Matrix666::index(a,b), Matrix666::index(b,a));
        }}
        assert_eq!(seen.len(), 666);
        assert_eq!(*seen.iter().max().unwrap(), 665);
    }
    #[test]
    fn quadratic_counts_off_diagonal_twice() {
        let mut m = Matrix666 { weights: [0; COEFFICIENTS] };
        m.set(1, 2, -3);
        let mut x = [0; FEATURES];
        x[1] = 2; x[2] = 4;
        assert_eq!(m.score(&x), -48);
        assert_eq!(m.get(2, 1), -3);
    }
    #[test]
    fn bounded_geometry_roundtrips() {
        for i in 0..CELLS {
            let p = Position::from_index(i);
            assert_eq!(p.index(), i);
            for d in 0..DIRECTIONS {
                if let Some(n) = p.neighbor(d) {
                    assert_eq!(n.neighbor(d ^ 1), Some(p));
                }
            }
        }
        assert_eq!(Position([0,0,0]).neighbor(1), None);
    }
    #[test]
    fn initial_conditions_match_and_observation_is_only_difference() {
        let a = World::new(369);
        let b = World::new(369);
        assert_eq!(a,b);
        for i in 0..AGENTS {
            let local = a.observe(i, ObservationMode::Local);
            let global = a.observe(i, ObservationMode::GlobalCue);
            assert_eq!(local.neighbors, global.neighbors);
            assert_eq!(local.cue, [false; DIRECTIONS]);
        }
    }
    #[test]
    fn cue_changes_decision_in_controlled_case() {
        let local = Observation { neighbors: [Some(2), Some(1), None, None, None, None], cue: [false; DIRECTIONS] };
        let mut global = local.clone();
        global.cue[1] = true;
        assert_eq!(local.choose(&Matrix666::default(),0),Some(0));
        assert_eq!(global.choose(&Matrix666::default(),0),Some(1));
    }
    #[test]
    fn conservation_occupancy_and_identity() {
        for seed in [0, 1, 369, u64::MAX] {
            for mode in [ObservationMode::Local, ObservationMode::GlobalCue] {
                let mut w = World::new(seed);
                let initial = w.metrics().remaining;
                for _ in 0..72 {
                    w.step(mode);
                    let m = w.metrics();
                    assert_eq!(m.remaining + m.harvested, initial);
                    assert_eq!(m.remaining + m.vessel_energy + m.dissipated, w.initial_energy);
                    assert_eq!(m.moves, m.dissipated);
                    assert_eq!(w.agents.iter().map(|a| a.vessel.position.index()).collect::<HashSet<_>>().len(), AGENTS);
                    assert!(w.agents.iter().enumerate().all(|(i,a)| a.spark.id == i as u32));
                }
            }
        }
    }
    #[test]
    fn replay_and_zero_tick_pair() {
        assert_eq!(paired(369,36), paired(369,36));
        let (a,b) = paired(369,0);
        assert_eq!(a,b);
        assert_eq!(a.ticks,0);
        assert_eq!(a.moves,0);
    }
    #[test]
    fn zero_energy_agent_cannot_act() {
        let mut w = World::new(0);
        w.agents[0].vessel.energy = 0;
        let before = w.agents[0].clone();
        w.step(ObservationMode::GlobalCue);
        assert_eq!(w.agents[0], before);
    }
}
