use std::f64::consts::{E, PI, SQRT_2};
use std::fmt;

/// Supported 2D minimization benchmark functions with display metadata,
/// recommended domain bounds, and theoretical global minima coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TestFunctionType {
    Griewangk,
    Rastrigin,
    Rosenbrock,
    Schaffer,
    Sphere,
    Ackley,
    Himmelblau,
    StyblinskiTang,
}

const ORIGIN_MIN: &[(f64, f64)] = &[(0.0, 0.0)];
const ROSENBROCK_MIN: &[(f64, f64)] = &[(1.0, 1.0)];
const HIMMELBLAU_MIN: &[(f64, f64)] = &[
    (3.0, 2.0),
    (-2.805118, 3.131312),
    (-3.779310, -3.283186),
    (3.584428, -1.848126),
];
const STYBLINSKI_TANG_MIN: &[(f64, f64)] = &[(-2.903534, -2.903534)];

impl TestFunctionType {
    /// All supported benchmark functions in UI display order.
    pub const ALL: [TestFunctionType; 8] = [
        TestFunctionType::Griewangk,
        TestFunctionType::Rastrigin,
        TestFunctionType::Rosenbrock,
        TestFunctionType::Schaffer,
        TestFunctionType::Sphere,
        TestFunctionType::Ackley,
        TestFunctionType::Himmelblau,
        TestFunctionType::StyblinskiTang,
    ];

    /// Human-readable display name for UI labels and titles.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Griewangk => "Griewangk",
            Self::Rastrigin => "Rastrigin",
            Self::Rosenbrock => "Rosenbrock",
            Self::Schaffer => "Schaffer",
            Self::Sphere => "Sphere",
            Self::Ackley => "Ackley",
            Self::Himmelblau => "Himmelblau",
            Self::StyblinskiTang => "Styblinski-Tang",
        }
    }

    /// Canonical identifier used in exported filenames and CSV headers.
    pub fn id(self) -> &'static str {
        match self {
            Self::Griewangk => "Griewangk",
            Self::Rastrigin => "Rastrigin",
            Self::Rosenbrock => "Rosenbrock",
            Self::Schaffer => "Schaffer",
            Self::Sphere => "Sphere",
            Self::Ackley => "Ackley",
            Self::Himmelblau => "Himmelblau",
            Self::StyblinskiTang => "StyblinskiTang",
        }
    }

    /// Mathematical formula displayed in the UI.
    pub fn formula(self) -> &'static str {
        match self {
            Self::Griewangk => "f(x,y) = (x² + y²)/4000 - cos(x)·cos(y/√2) + 1",
            Self::Rastrigin => "f(x,y) = 20 + x² - 10·cos(2πx) + y² - 10·cos(2πy)",
            Self::Rosenbrock => "f(x,y) = 100·(y - x²)² + (1 - x)²",
            Self::Schaffer => "f(x,y) = 0.5 + (sin²(x² - y²) - 0.5) / (1 + 0.001·(x² + y²))²",
            Self::Sphere => "f(x,y) = x² + y²",
            Self::Ackley => {
                "f(x,y) = -20·exp(-0.2·√(0.5·(x²+y²))) - exp(0.5·(cos 2πx + cos 2πy)) + e + 20"
            }
            Self::Himmelblau => "f(x,y) = (x² + y - 11)² + (x + y² - 7)²",
            Self::StyblinskiTang => "f(x,y) = 0.5·((x⁴ - 16x² + 5x) + (y⁴ - 16y² + 5y))",
        }
    }

    /// Short description of theoretical global minimum(a).
    pub fn optimum_info(self) -> &'static str {
        match self {
            Self::Griewangk => "Global min: f(0, 0) = 0",
            Self::Rastrigin => "Global min: f(0, 0) = 0",
            Self::Rosenbrock => "Global min: f(1, 1) = 0",
            Self::Schaffer => "Global min: f(0, 0) = 0",
            Self::Sphere => "Global min: f(0, 0) = 0",
            Self::Ackley => "Global min: f(0, 0) = 0",
            Self::Himmelblau => "4 global minima = 0, e.g. (3, 2)",
            Self::StyblinskiTang => "Global min: f(-2.904, -2.904) ≈ -78.332",
        }
    }

    /// Recommended symmetric XY domain bound `[-bound, +bound]`.
    pub fn recommended_bound(self) -> i32 {
        match self {
            Self::Griewangk => 25,
            Self::Rastrigin => 5,
            Self::Rosenbrock => 3,
            Self::Schaffer => 25,
            Self::Sphere => 10,
            Self::Ackley => 10,
            Self::Himmelblau => 6,
            Self::StyblinskiTang => 5,
        }
    }

    /// Known global minima coordinates as `(x, y)` pairs.
    pub fn global_minima(self) -> &'static [(f64, f64)] {
        match self {
            Self::Griewangk
            | Self::Rastrigin
            | Self::Schaffer
            | Self::Sphere
            | Self::Ackley => ORIGIN_MIN,
            Self::Rosenbrock => ROSENBROCK_MIN,
            Self::Himmelblau => HIMMELBLAU_MIN,
            Self::StyblinskiTang => STYBLINSKI_TANG_MIN,
        }
    }

    /// Evaluates `z = f(x, y)` without mutating any bound-tracking state.
    pub fn evaluate(self, x: f64, y: f64) -> f64 {
        match self {
            Self::Griewangk => (x * x + y * y) / 4000.0 - x.cos() * (y / SQRT_2).cos() + 1.0,
            Self::Schaffer => {
                let s = (x * x - y * y).sin();
                let denom = 1.0 + 0.001 * (x * x + y * y);
                0.5 + (s * s - 0.5) / (denom * denom)
            }
            Self::Rastrigin => {
                20.0 + x * x - 10.0 * (2.0 * PI * x).cos() + y * y - 10.0 * (2.0 * PI * y).cos()
            }
            Self::Rosenbrock => 100.0 * (y - x * x).powi(2) + (1.0 - x).powi(2),
            Self::Sphere => x * x + y * y,
            Self::Ackley => {
                let term1 = -20.0 * (-0.2 * (0.5 * (x * x + y * y)).sqrt()).exp();
                let term2 = -(0.5 * ((2.0 * PI * x).cos() + (2.0 * PI * y).cos())).exp();
                term1 + term2 + E + 20.0
            }
            Self::Himmelblau => {
                let a = x * x + y - 11.0;
                let b = x + y * y - 7.0;
                a * a + b * b
            }
            Self::StyblinskiTang => {
                let x2 = x * x;
                let y2 = y * y;
                0.5 * ((x2 * x2 - 16.0 * x2 + 5.0 * x) + (y2 * y2 - 16.0 * y2 + 5.0 * y))
            }
        }
    }
}

impl fmt::Display for TestFunctionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

/// Tracks observed minimum and maximum Z-values across surface grid evaluations.
#[derive(Debug, Clone, Copy)]
pub struct ZBoundsTracker {
    min_value: f32,
    max_value: f32,
}

impl Default for ZBoundsTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl ZBoundsTracker {
    pub fn new() -> Self {
        Self {
            min_value: f32::INFINITY,
            max_value: f32::NEG_INFINITY,
        }
    }

    pub fn reset(&mut self) {
        self.min_value = f32::INFINITY;
        self.max_value = f32::NEG_INFINITY;
    }

    /// Evaluates `func(x, y)` and updates tracked finite Z bounds.
    pub fn compute(&mut self, func: TestFunctionType, x: f32, y: f32) -> f32 {
        let z = func.evaluate(x as f64, y as f64) as f32;
        if z.is_finite() {
            if z < self.min_value {
                self.min_value = z;
            }
            if z > self.max_value {
                self.max_value = z;
            }
        }
        z
    }

    pub fn min_value(&self) -> f32 {
        self.min_value
    }

    pub fn max_value(&self) -> f32 {
        self.max_value
    }

    pub fn has_valid_range(&self) -> bool {
        self.min_value.is_finite() && self.max_value.is_finite() && self.min_value < self.max_value
    }
}
