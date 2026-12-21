use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::f64::consts::TAU;

/// Random number generator supporting both non-deterministic and reproducible seeded runs.
#[derive(Debug, Clone)]
pub struct EsRng {
    rng: StdRng,
    spare_gaussian: Option<f64>,
}

impl Default for EsRng {
    fn default() -> Self {
        Self::new_random()
    }
}

impl EsRng {
    /// Creates a new non-deterministic random number generator seeded from OS entropy.
    pub fn new_random() -> Self {
        Self {
            rng: StdRng::from_entropy(),
            spare_gaussian: None,
        }
    }

    /// Creates a deterministic generator seeded with `seed` for reproducible experiments.
    pub fn from_seed(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
            spare_gaussian: None,
        }
    }

    /// Re-seeds this generator deterministically.
    pub fn set_seed(&mut self, seed: u64) {
        self.rng = StdRng::seed_from_u64(seed);
        self.spare_gaussian = None;
    }

    /// Resets this generator to a fresh non-deterministic seed.
    pub fn reset_random_seed(&mut self) {
        self.rng = StdRng::from_entropy();
        self.spare_gaussian = None;
    }

    /// Returns a uniform random `f64` in `[0.0, 1.0)`.
    pub fn uniform_unit(&mut self) -> f64 {
        self.rng.gen::<f64>()
    }

    /// Returns a uniform random `f64` in `[low, high)`.
    pub fn uniform_range(&mut self, low: f64, high: f64) -> f64 {
        self.uniform_unit() * (high - low) + low
    }

    /// Returns a uniform random index in `0..bound`.
    pub fn next_usize(&mut self, bound: usize) -> usize {
        self.rng.gen_range(0..bound)
    }

    /// Samples from a normal distribution N(mean, std^2) using the Box-Muller transform.
    pub fn gaussian(&mut self, mean: f64, std: f64) -> f64 {
        if let Some(spare) = self.spare_gaussian.take() {
            return spare * std + mean;
        }
        let u1 = self.uniform_unit().max(f64::MIN_POSITIVE);
        let u2 = self.uniform_unit();
        let mag = (-2.0 * u1.ln()).sqrt();
        let angle = TAU * u2;
        let z0 = mag * angle.cos();
        let z1 = mag * angle.sin();
        self.spare_gaussian = Some(z1);
        z0 * std + mean
    }
}
