use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::es::organism::Organism;
use crate::es::population::Population;
use crate::functions::TestFunctionType;
use crate::rng::EsRng;
use crate::spatial::Point3D;

const ADAPTIVE_DECAY: f64 = 0.94;
const RECHENBERG_FACTOR: f64 = 0.85;
const MIN_ADAPTIVE_SIGMA: f64 = 0.005;
const MAX_ADAPTIVE_SIGMA: f64 = 50.0;
const MAX_HISTORY: usize = 500;

/// Four-phase Evolution Strategies state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EsState {
    Initialize,
    Sort,
    Select,
    Repopulate,
}

impl EsState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initialize => "INITIALIZE",
            Self::Sort => "SORT",
            Self::Select => "SELECT",
            Self::Repopulate => "REPOPULATE",
        }
    }
}

impl fmt::Display for EsState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Parent selection strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    Elitist,
    RouletteWheel,
    Tournament,
}

impl SelectionMode {
    pub const ALL: [SelectionMode; 3] = [
        SelectionMode::Elitist,
        SelectionMode::RouletteWheel,
        SelectionMode::Tournament,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Elitist => "Elitist (μ Best)",
            Self::RouletteWheel => "Roulette Wheel",
            Self::Tournament => "Tournament (k=3)",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Elitist => "ELITIST",
            Self::RouletteWheel => "ROULETTE_WHEEL",
            Self::Tournament => "TOURNAMENT",
        }
    }
}

/// Offspring recombination operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecombinationMode {
    None,
    Intermediate,
    Discrete,
}

impl RecombinationMode {
    pub const ALL: [RecombinationMode; 3] = [
        RecombinationMode::None,
        RecombinationMode::Intermediate,
        RecombinationMode::Discrete,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None (Asexual)",
            Self::Intermediate => "Intermediate (Centroid)",
            Self::Discrete => "Discrete (Coordinate)",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Intermediate => "INTERMEDIATE",
            Self::Discrete => "DISCRETE",
        }
    }
}

/// Mutation step-size (sigma) adaptation strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptationMode {
    Rechenberg1Fifth,
    Decay,
    Fixed,
}

impl AdaptationMode {
    pub const ALL: [AdaptationMode; 3] = [
        AdaptationMode::Rechenberg1Fifth,
        AdaptationMode::Decay,
        AdaptationMode::Fixed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rechenberg1Fifth => "Rechenberg 1/5th Rule",
            Self::Decay => "Exponential Decay",
            Self::Fixed => "Fixed σ",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Rechenberg1Fifth => "RECHENBERG_1_5TH",
            Self::Decay => "DECAY",
            Self::Fixed => "FIXED",
        }
    }
}

/// Rectangular 2D search domain bounds `[x_min, x_max] x [y_min, y_max]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DomainBounds {
    pub x_min: f64,
    pub y_min: f64,
    pub x_max: f64,
    pub y_max: f64,
}

impl DomainBounds {
    pub fn symmetric(bound: f64) -> Self {
        Self {
            x_min: -bound,
            y_min: -bound,
            x_max: bound,
            y_max: bound,
        }
    }
}

/// Snapshot of per-generation optimization metrics for telemetry and CSV export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GenerationRecord {
    pub generation: usize,
    pub best_x: f64,
    pub best_y: f64,
    pub best_z: f64,
    pub mean_z: f64,
    pub sigma: f64,
    pub success_rate: f64,
}

/// Hyperparameter configuration for the Evolution Strategies engine.
#[derive(Debug, Clone, PartialEq)]
pub struct EsConfig {
    pub pop_size: usize,
    pub no_parents: usize,
    pub mutation_strength: f64,
    pub selection_mode: SelectionMode,
    pub recombination_mode: RecombinationMode,
    pub adaptation_mode: AdaptationMode,
    pub keep_parents: bool,
    pub clamp_to_bounds: bool,
    pub fixed_seed_enabled: bool,
    pub random_seed: u64,
}

impl Default for EsConfig {
    fn default() -> Self {
        Self {
            pop_size: 100,
            no_parents: 5,
            mutation_strength: 2.5,
            selection_mode: SelectionMode::Elitist,
            recombination_mode: RecombinationMode::Intermediate,
            adaptation_mode: AdaptationMode::Rechenberg1Fifth,
            keep_parents: true,
            clamp_to_bounds: true,
            fixed_seed_enabled: false,
            random_seed: 42,
        }
    }
}

/// Coordinates the Evolution Strategies state machine, hyperparameters,
/// selection/recombination/adaptation strategies, generation history, and CSV export.
#[derive(Debug, Clone)]
pub struct EsEngine {
    pub config: EsConfig,
    function: TestFunctionType,
    bounds: DomainBounds,
    next_state: EsState,
    population: Option<Population>,
    effective_sigma: f64,
    generation: usize,
    best_history: Vec<f64>,
    mean_history: Vec<f64>,
    best_trajectory: Vec<Point3D>,
    history_records: Vec<GenerationRecord>,
    rng: EsRng,
}

impl Default for EsEngine {
    fn default() -> Self {
        Self::new(TestFunctionType::Griewangk)
    }
}

impl EsEngine {
    pub fn new(function: TestFunctionType) -> Self {
        let config = EsConfig::default();
        let bound = function.recommended_bound() as f64;
        Self {
            effective_sigma: config.mutation_strength,
            config,
            function,
            bounds: DomainBounds::symmetric(bound),
            next_state: EsState::Initialize,
            population: None,
            generation: 0,
            best_history: Vec::new(),
            mean_history: Vec::new(),
            best_trajectory: Vec::new(),
            history_records: Vec::new(),
            rng: EsRng::new_random(),
        }
    }

    pub fn function(&self) -> TestFunctionType {
        self.function
    }

    pub fn set_function(&mut self, function: TestFunctionType) {
        self.function = function;
        if self.population.is_some() {
            self.recompute_for_current_function();
        }
    }

    pub fn bounds(&self) -> DomainBounds {
        self.bounds
    }

    pub fn set_bounds(&mut self, bounds: DomainBounds) {
        self.bounds = bounds;
    }

    pub fn set_pop_size(&mut self, pop_size: usize) {
        self.config.pop_size = pop_size.max(2);
    }

    pub fn set_no_parents(&mut self, no_parents: usize) {
        self.config.no_parents = no_parents.max(1);
    }

    pub fn set_mutation_strength(&mut self, sigma: f64) {
        self.config.mutation_strength = sigma.max(0.01);
        self.effective_sigma = self.config.mutation_strength;
    }

    pub fn set_adaptation_mode(&mut self, mode: AdaptationMode) {
        self.config.adaptation_mode = mode;
        if mode == AdaptationMode::Fixed {
            self.effective_sigma = self.config.mutation_strength;
        }
    }

    pub fn effective_mutation_strength(&self) -> f64 {
        if self.config.adaptation_mode == AdaptationMode::Fixed {
            self.config.mutation_strength
        } else {
            self.effective_sigma
        }
    }

    pub fn generation(&self) -> usize {
        self.generation
    }

    pub fn next_state(&self) -> EsState {
        self.next_state
    }

    pub fn is_initialized(&self) -> bool {
        self.population.is_some()
    }

    pub fn best_organism(&self) -> Option<&Organism> {
        self.population.as_ref().and_then(|p| p.best_organism())
    }

    pub fn mean_fitness(&self) -> f64 {
        self.population
            .as_ref()
            .map_or(f64::NAN, |p| p.mean_fitness())
    }

    pub fn last_success_rate(&self) -> f64 {
        self.population
            .as_ref()
            .map_or(0.0, |p| p.last_success_rate())
    }

    pub fn best_history(&self) -> &[f64] {
        &self.best_history
    }

    pub fn mean_history(&self) -> &[f64] {
        &self.mean_history
    }

    pub fn best_trajectory(&self) -> &[Point3D] {
        &self.best_trajectory
    }

    pub fn history_records(&self) -> &[GenerationRecord] {
        &self.history_records
    }

    pub fn current_organisms(&self) -> &[Organism] {
        self.population
            .as_ref()
            .map_or(&[], |p| p.current_organisms())
    }

    pub fn prev_organisms(&self) -> &[Organism] {
        self.population.as_ref().map_or(&[], |p| p.prev_organisms())
    }

    pub fn parents(&self) -> &[Organism] {
        self.population.as_ref().map_or(&[], |p| p.parents())
    }

    /// Returns parent -> child segments for all current organisms that have a recorded parent origin.
    pub fn lineage_segments(&self) -> Vec<(Point3D, Point3D)> {
        self.current_organisms()
            .iter()
            .filter_map(|o| {
                o.parent_origin
                    .as_ref()
                    .map(|origin| (origin.clone(), o.to_point3d()))
            })
            .collect()
    }

    /// Clears all organisms, history, and resets the engine back to `Initialize`.
    pub fn clear(&mut self) {
        self.population = None;
        self.next_state = EsState::Initialize;
        self.generation = 0;
        self.effective_sigma = self.config.mutation_strength;
        self.best_history.clear();
        self.mean_history.clear();
        self.best_trajectory.clear();
        self.history_records.clear();
    }

    /// Resets and immediately initializes a fresh population.
    pub fn reset(&mut self) {
        self.next_state = EsState::Initialize;
        self.step();
    }

    /// Advances the ES state machine by a single phase.
    pub fn step(&mut self) {
        match self.next_state {
            EsState::Initialize => {
                if self.config.fixed_seed_enabled {
                    self.rng.set_seed(self.config.random_seed);
                } else {
                    self.rng.reset_random_seed();
                }
                let mut pop = Population::new(self.config.pop_size);
                pop.generate_random_organisms(self.bounds, self.function, &mut self.rng);
                self.population = Some(pop);
                self.generation = 1;
                self.effective_sigma = self.config.mutation_strength;
                self.best_history.clear();
                self.mean_history.clear();
                self.best_trajectory.clear();
                self.history_records.clear();
                self.record_history();
                self.next_state = EsState::Sort;
            }
            EsState::Sort => {
                let Some(pop) = self.population.as_mut() else {
                    self.next_state = EsState::Initialize;
                    self.step();
                    return;
                };
                pop.sort_organisms();
                self.next_state = EsState::Select;
            }
            EsState::Select => {
                let Some(pop) = self.population.as_mut() else {
                    self.next_state = EsState::Initialize;
                    self.step();
                    return;
                };
                match self.config.selection_mode {
                    SelectionMode::Elitist => pop.elitist_selection(self.config.no_parents),
                    SelectionMode::RouletteWheel => {
                        pop.roulette_wheel_selection(self.config.no_parents, &mut self.rng);
                    }
                    SelectionMode::Tournament => {
                        pop.tournament_selection(self.config.no_parents, &mut self.rng);
                    }
                }
                self.next_state = EsState::Repopulate;
            }
            EsState::Repopulate => {
                let sigma = self.effective_mutation_strength();
                let Some(pop) = self.population.as_mut() else {
                    self.next_state = EsState::Initialize;
                    self.step();
                    return;
                };
                pop.repopulate(
                    sigma,
                    self.config.keep_parents,
                    self.config.clamp_to_bounds,
                    self.config.recombination_mode,
                    self.bounds,
                    self.function,
                    &mut self.rng,
                );
                let success_rate = pop.last_success_rate();
                self.generation += 1;
                self.update_sigma(success_rate);
                self.record_history();
                self.next_state = EsState::Sort;
            }
        }
    }

    /// Advances the ES engine through one complete generation cycle, leaving organisms sorted.
    pub fn step_generation(&mut self) {
        if self.next_state == EsState::Initialize {
            self.step(); // INITIALIZE
            self.step(); // SORT
            return;
        }
        let start_gen = self.generation;
        let mut guard = 0;
        while self.generation == start_gen && guard < 5 {
            self.step();
            guard += 1;
        }
        if self.next_state == EsState::Sort {
            self.step();
        }
    }

    /// Re-evaluates all active organisms against the currently selected benchmark function.
    pub fn recompute_for_current_function(&mut self) {
        if let Some(pop) = self.population.as_mut() {
            pop.recompute_fitness(self.function);
            self.best_history.clear();
            self.mean_history.clear();
            self.best_trajectory.clear();
            self.history_records.clear();
            self.record_history();
        }
    }

    /// Exports recorded per-generation run telemetry to a UTF-8 CSV file.
    pub fn export_history_csv(&self, path: &Path) -> io::Result<()> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        writeln!(
            writer,
            "# Function={}, Selection={}, Recombination={}, Adaptation={}, PopSize={}, Parents={}",
            self.function.id(),
            self.config.selection_mode.id(),
            self.config.recombination_mode.id(),
            self.config.adaptation_mode.id(),
            self.config.pop_size,
            self.config.no_parents
        )?;
        writeln!(
            writer,
            "generation,best_x,best_y,best_z,mean_z,sigma,success_rate"
        )?;
        for rec in &self.history_records {
            writeln!(
                writer,
                "{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.4}",
                rec.generation,
                rec.best_x,
                rec.best_y,
                rec.best_z,
                rec.mean_z,
                rec.sigma,
                rec.success_rate
            )?;
        }
        writer.flush()
    }

    fn update_sigma(&mut self, success_rate: f64) {
        match self.config.adaptation_mode {
            AdaptationMode::Rechenberg1Fifth => {
                if success_rate > 0.2 {
                    self.effective_sigma =
                        (self.effective_sigma / RECHENBERG_FACTOR).min(MAX_ADAPTIVE_SIGMA);
                } else if success_rate < 0.2 {
                    self.effective_sigma =
                        (self.effective_sigma * RECHENBERG_FACTOR).max(MIN_ADAPTIVE_SIGMA);
                }
            }
            AdaptationMode::Decay => {
                self.effective_sigma =
                    (self.effective_sigma * ADAPTIVE_DECAY).max(MIN_ADAPTIVE_SIGMA);
            }
            AdaptationMode::Fixed => {
                self.effective_sigma = self.config.mutation_strength;
            }
        }
    }

    fn record_history(&mut self) {
        let Some(pop) = self.population.as_ref() else {
            return;
        };
        let best_opt = pop.best_organism().cloned();
        let best_val = best_opt
            .as_ref()
            .map_or_else(|| pop.current_best_fitness(), |b| b.z);
        let mean_val = pop.mean_fitness();

        if best_val.is_finite() && mean_val.is_finite() {
            self.best_history.push(best_val);
            self.mean_history.push(mean_val);
            if let Some(best) = best_opt {
                self.best_trajectory.push(Point3D::new(best.x, best.y, best.z));
                self.history_records.push(GenerationRecord {
                    generation: self.generation,
                    best_x: best.x,
                    best_y: best.y,
                    best_z: best.z,
                    mean_z: mean_val,
                    sigma: self.effective_mutation_strength(),
                    success_rate: pop.last_success_rate(),
                });
            }

            if self.best_history.len() > MAX_HISTORY {
                self.best_history.remove(0);
                self.mean_history.remove(0);
                if !self.best_trajectory.is_empty() {
                    self.best_trajectory.remove(0);
                }
                if !self.history_records.is_empty() {
                    self.history_records.remove(0);
                }
            }
        }
    }
}
