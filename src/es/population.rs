use crate::es::engine::{DomainBounds, RecombinationMode};
use crate::es::organism::{Organism, PointType};
use crate::functions::TestFunctionType;
use crate::rng::EsRng;

const MAX_PREVIOUS_ARCHIVE: usize = 600;
const TOURNAMENT_SIZE: usize = 3;

/// Manages the active population, selected parents, capped previous-generation archive,
/// and evolutionary selection, recombination, and mutation operators.
#[derive(Debug, Clone)]
pub struct Population {
    best: Option<Organism>,
    prev_organisms: Vec<Organism>,
    organisms: Vec<Organism>,
    parents: Vec<Organism>,
    pop_size: usize,
    last_success_rate: f64,
}

impl Population {
    pub fn new(pop_size: usize) -> Self {
        let pop_size = pop_size.max(1);
        Self {
            best: None,
            prev_organisms: Vec::with_capacity(pop_size),
            organisms: Vec::with_capacity(pop_size),
            parents: Vec::new(),
            pop_size,
            last_success_rate: 0.0,
        }
    }

    /// Generates `pop_size` uniformly distributed organisms inside `bounds`.
    pub fn generate_random_organisms(
        &mut self,
        bounds: DomainBounds,
        func: TestFunctionType,
        rng: &mut EsRng,
    ) {
        self.organisms.clear();
        self.parents.clear();
        self.prev_organisms.clear();
        self.best = None;
        self.last_success_rate = 0.0;

        for _ in 0..self.pop_size {
            let x = rng.uniform_range(bounds.x_min, bounds.x_max);
            let y = rng.uniform_range(bounds.y_min, bounds.y_max);
            self.add_to_current(Organism::new(x, y, func));
        }
        self.update_best_from_current();
    }

    /// Sorts the active population by ascending fitness `z`.
    pub fn sort_organisms(&mut self) {
        self.organisms.sort();
        if let Some(first) = self.organisms.first().cloned() {
            self.set_best_organism(&first);
        }
    }

    /// Selects the top `no_parents` lowest-`z` organisms as parents.
    pub fn elitist_selection(&mut self, no_parents: usize) {
        self.parents.clear();
        if self.organisms.is_empty() {
            return;
        }
        self.sort_organisms();
        let count = no_parents.max(1).min(self.organisms.len());
        let selected: Vec<Organism> = self.organisms.drain(0..count).collect();
        for org in selected {
            self.add_to_parents(org);
        }
        self.update_best_from_parents();
    }

    /// Selects `no_parents` parents via inverse-fitness roulette-wheel sampling
    /// (with automatic positive shifting when any `z <= 0`).
    pub fn roulette_wheel_selection(&mut self, no_parents: usize, rng: &mut EsRng) {
        self.parents.clear();
        if self.organisms.is_empty() {
            return;
        }

        let min_z = self
            .organisms
            .iter()
            .map(|o| o.z)
            .fold(f64::INFINITY, f64::min);
        let offset = if min_z <= 0.0 { -min_z + 1e-6 } else { 0.0 };

        let sum: f64 = self.organisms.iter().map(|o| 1.0 / (o.z + offset)).sum();
        let mut cumulative = Vec::with_capacity(self.organisms.len());
        let mut running = 0.0_f64;
        for o in &self.organisms {
            running += (1.0 / (o.z + offset)) / sum;
            cumulative.push(Some(running));
        }

        let count = no_parents.max(1).min(self.organisms.len());
        let mut chosen_indices = Vec::with_capacity(count);
        for _ in 0..count {
            let pick = rng.uniform_unit();
            let mut last_available = None;
            let mut chosen = None;
            for (j, prob_opt) in cumulative.iter().enumerate() {
                if let Some(prob) = *prob_opt {
                    last_available = Some(j);
                    if pick <= prob {
                        chosen = Some(j);
                        break;
                    }
                }
            }
            if let Some(idx) = chosen.or(last_available) {
                cumulative[idx] = None;
                chosen_indices.push(idx);
            }
        }

        chosen_indices.sort_unstable();
        let mut selected = Vec::with_capacity(chosen_indices.len());
        for &idx in chosen_indices.iter().rev() {
            selected.push(self.organisms.remove(idx));
        }
        selected.reverse();
        for org in selected {
            self.add_to_parents(org);
        }
        self.update_best_from_parents();
    }

    /// Selects `no_parents` parents using `k = 3` random-subset tournaments without replacement.
    pub fn tournament_selection(&mut self, no_parents: usize, rng: &mut EsRng) {
        self.parents.clear();
        if self.organisms.is_empty() {
            return;
        }
        let count = no_parents.max(1).min(self.organisms.len());
        for _ in 0..count {
            let k = TOURNAMENT_SIZE.min(self.organisms.len());
            let mut winner_idx = rng.next_usize(self.organisms.len());
            for _ in 1..k {
                let candidate_idx = rng.next_usize(self.organisms.len());
                if self.organisms[candidate_idx] < self.organisms[winner_idx] {
                    winner_idx = candidate_idx;
                }
            }
            let winner = self.organisms.remove(winner_idx);
            self.add_to_parents(winner);
        }
        self.update_best_from_parents();
    }

    /// Archives the previous generation, optionally retains parents (`(mu + lambda)`),
    /// applies recombination + Gaussian mutation with `mut_strength`, and updates success rate.
    #[allow(clippy::too_many_arguments)]
    pub fn repopulate(
        &mut self,
        mut_strength: f64,
        keep_parents: bool,
        clamp_to_bounds: bool,
        recombination_mode: RecombinationMode,
        bounds: DomainBounds,
        func: TestFunctionType,
        rng: &mut EsRng,
    ) {
        if self.parents.is_empty() {
            return;
        }

        // Archive isolated clones so PointTypes never alias across generations
        for o in &self.organisms {
            let mut archived = o.clone();
            archived.parent_origin = None;
            archived.set_point_type(PointType::Previous);
            self.prev_organisms.push(archived);
        }
        for p in &self.parents {
            let mut archived = p.clone();
            archived.parent_origin = None;
            archived.set_point_type(PointType::Previous);
            self.prev_organisms.push(archived);
        }
        self.trim_previous_archive();

        self.organisms.clear();

        if keep_parents {
            let retained: Vec<Organism> = self
                .parents
                .iter()
                .map(|p| {
                    let mut kept = p.clone();
                    kept.parent_origin = None;
                    kept
                })
                .collect();
            for kept in retained {
                self.add_to_current(kept);
            }
        }

        let centroid = if recombination_mode == RecombinationMode::Intermediate {
            let n = self.parents.len() as f64;
            let sum_x: f64 = self.parents.iter().map(|p| p.x).sum();
            let sum_y: f64 = self.parents.iter().map(|p| p.y).sum();
            Some(Organism::new(sum_x / n, sum_y / n, func))
        } else {
            None
        };

        let mut successful_mutations = 0usize;
        let num_parents = self.parents.len();
        let mut offspring_batch = Vec::with_capacity(self.pop_size);

        for i in 0..self.pop_size {
            let base: Organism = match recombination_mode {
                RecombinationMode::Intermediate => centroid.clone().unwrap(),
                RecombinationMode::Discrete => {
                    let px = &self.parents[rng.next_usize(num_parents)];
                    let py = &self.parents[rng.next_usize(num_parents)];
                    Organism::new(px.x, py.y, func)
                }
                RecombinationMode::None => self.parents[i % num_parents].clone(),
            };

            let dx = rng.gaussian(0.0, mut_strength);
            let dy = rng.gaussian(0.0, mut_strength);
            let offspring = if clamp_to_bounds {
                base.move_organism_clamped(
                    dx,
                    dy,
                    bounds.x_min,
                    bounds.y_min,
                    bounds.x_max,
                    bounds.y_max,
                    func,
                )
            } else {
                base.move_organism(dx, dy, func)
            };

            if offspring.z < base.z {
                successful_mutations += 1;
            }
            offspring_batch.push(offspring);
        }

        for offspring in offspring_batch {
            self.add_to_current(offspring);
        }

        self.last_success_rate = successful_mutations as f64 / self.pop_size as f64;
        self.parents.clear();
        self.update_best_from_current();
    }

    /// Re-evaluates all organisms against `func` when switching benchmarks.
    pub fn recompute_fitness(&mut self, func: TestFunctionType) {
        self.best = None;
        for o in &mut self.organisms {
            o.recompute_z(func);
        }
        for o in &mut self.parents {
            o.recompute_z(func);
        }
        for o in &mut self.prev_organisms {
            o.recompute_z(func);
        }
        self.update_best_from_current();
        self.update_best_from_parents();
    }

    pub fn best_organism(&self) -> Option<&Organism> {
        self.best.as_ref()
    }

    pub fn set_best_organism(&mut self, o: &Organism) {
        if self.best.as_ref().is_none_or(|b| o.z < b.z) {
            let mut copy = o.clone();
            copy.set_point_type(PointType::Best);
            self.best = Some(copy);
        }
    }

    pub fn last_success_rate(&self) -> f64 {
        self.last_success_rate
    }

    pub fn mean_fitness(&self) -> f64 {
        let count = self.organisms.len() + self.parents.len();
        if count == 0 {
            return f64::NAN;
        }
        let sum: f64 = self
            .organisms
            .iter()
            .chain(self.parents.iter())
            .map(|o| o.z)
            .sum();
        sum / count as f64
    }

    pub fn current_best_fitness(&self) -> f64 {
        self.organisms
            .iter()
            .chain(self.parents.iter())
            .map(|o| o.z)
            .min_by(|a, b| a.total_cmp(b))
            .unwrap_or(f64::NAN)
    }

    pub fn current_organisms(&self) -> &[Organism] {
        &self.organisms
    }

    pub fn current_organisms_mut(&mut self) -> &mut [Organism] {
        &mut self.organisms
    }

    pub fn prev_organisms(&self) -> &[Organism] {
        &self.prev_organisms
    }

    pub fn parents(&self) -> &[Organism] {
        &self.parents
    }

    fn trim_previous_archive(&mut self) {
        if self.prev_organisms.len() > MAX_PREVIOUS_ARCHIVE {
            let excess = self.prev_organisms.len() - MAX_PREVIOUS_ARCHIVE;
            self.prev_organisms.drain(0..excess);
        }
    }

    fn update_best_from_current(&mut self) {
        if let Some(best_cur) = self.organisms.iter().min().cloned() {
            self.set_best_organism(&best_cur);
        }
    }

    fn update_best_from_parents(&mut self) {
        if let Some(best_par) = self.parents.iter().min().cloned() {
            self.set_best_organism(&best_par);
        }
    }

    fn add_to_current(&mut self, mut o: Organism) {
        o.set_point_type(PointType::Current);
        self.organisms.push(o);
    }

    fn add_to_parents(&mut self, mut o: Organism) {
        o.set_point_type(PointType::Parent);
        self.parents.push(o);
    }
}
