use std::cmp::Ordering;
use std::fmt;

use crate::functions::TestFunctionType;
use crate::spatial::{Point3D, RgbColor};

/// Visual classification of an organism in the Evolution Strategies lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PointType {
    Previous,
    Current,
    Parent,
    Best,
}

impl PointType {
    pub fn default_color(self) -> RgbColor {
        match self {
            Self::Previous => RgbColor::GRAY,
            Self::Current => RgbColor::BLACK,
            Self::Parent => RgbColor::PINK,
            Self::Best => RgbColor::BEST_GREEN,
        }
    }

    pub fn draw_radius(self) -> f32 {
        match self {
            Self::Previous => 3.3,
            Self::Current => 4.8,
            Self::Parent => 6.5,
            Self::Best => 8.0,
        }
    }
}

/// Represents a single candidate solution in the 2D search space, with fitness
/// stored in `z = f(x, y)` (lower is better) and optional parent origin for lineage overlays.
#[derive(Debug, Clone, PartialEq)]
pub struct Organism {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    point_type: PointType,
    pub color: RgbColor,
    pub draw_radius: f32,
    pub parent_origin: Option<Point3D>,
}

impl Organism {
    /// Creates a new `Current` organism at `(x, y)` evaluated on `func`.
    pub fn new(x: f64, y: f64, func: TestFunctionType) -> Self {
        let z = func.evaluate(x, y);
        let point_type = PointType::Current;
        Self {
            x,
            y,
            z,
            point_type,
            color: point_type.default_color(),
            draw_radius: point_type.draw_radius(),
            parent_origin: None,
        }
    }

    pub fn point_type(&self) -> PointType {
        self.point_type
    }

    pub fn set_point_type(&mut self, pt: PointType) {
        self.point_type = pt;
        self.draw_radius = pt.draw_radius();
        self.color = pt.default_color();
    }

    pub fn organism_color(&self) -> RgbColor {
        self.point_type.default_color()
    }

    pub fn set_default_type_color(&mut self) {
        self.color = self.point_type.default_color();
    }

    /// Re-evaluates fitness `z` (and `parent_origin.z` if present) against `func`.
    pub fn recompute_z(&mut self, func: TestFunctionType) {
        self.z = func.evaluate(self.x, self.y);
        if let Some(origin) = self.parent_origin.as_mut() {
            origin.z = func.evaluate(origin.x, origin.y);
        }
    }

    /// Produces a mutated offspring shifted by `(dx, dy)` and records this organism as its lineage origin.
    pub fn move_organism(&self, dx: f64, dy: f64, func: TestFunctionType) -> Self {
        let mut child = Self::new(self.x + dx, self.y + dy, func);
        child.parent_origin = Some(Point3D::new(self.x, self.y, self.z));
        child
    }

    /// Produces a mutated offspring clamped to `[min_x, max_x] x [min_y, max_y]`.
    #[allow(clippy::too_many_arguments)]
    pub fn move_organism_clamped(
        &self,
        dx: f64,
        dy: f64,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
        func: TestFunctionType,
    ) -> Self {
        let nx = (self.x + dx).clamp(min_x, max_x);
        let ny = (self.y + dy).clamp(min_y, max_y);
        let mut child = Self::new(nx, ny, func);
        child.parent_origin = Some(Point3D::new(self.x, self.y, self.z));
        child
    }

    /// Converts this organism into a styled [`Point3D`] for rendering/spatial indexing.
    pub fn to_point3d(&self) -> Point3D {
        Point3D::with_style(self.x, self.y, self.z, self.color, self.draw_radius)
    }
}

impl Eq for Organism {}

impl PartialOrd for Organism {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Organism {
    fn cmp(&self, other: &Self) -> Ordering {
        self.z.total_cmp(&other.z)
    }
}

impl fmt::Display for Organism {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "X:{:6.2}  Y:{:6.2}  Z:{:8.3}", self.x, self.y, self.z)
    }
}
