use crate::functions::{TestFunctionType, ZBoundsTracker};

/// Supported 3D and 2D surface visualization modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotType {
    Surface,
    Wireframe,
    Contour,
    Density,
}

impl PlotType {
    pub const ALL: [PlotType; 4] = [
        PlotType::Surface,
        PlotType::Wireframe,
        PlotType::Contour,
        PlotType::Density,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Surface => "3D Surface",
            Self::Wireframe => "3D Wireframe",
            Self::Contour => "2D Contour",
            Self::Density => "2D Density",
        }
    }

    pub fn is_3d(self) -> bool {
        matches!(self, Self::Surface | Self::Wireframe)
    }
}

/// Rendering configuration flags for the surface plotter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceOptions {
    pub plot_type: PlotType,
    pub plot_color: crate::surface::color::PlotColor,
    pub boxed: bool,
    pub display_xy: bool,
    pub display_z: bool,
    pub display_grids: bool,
    pub mesh: bool,
    pub contour_lines: usize,
}

impl Default for SurfaceOptions {
    fn default() -> Self {
        Self {
            plot_type: PlotType::Surface,
            plot_color: crate::surface::color::PlotColor::Spectrum,
            boxed: true,
            display_xy: true,
            display_z: true,
            display_grids: true,
            mesh: false,
            contour_lines: 12,
        }
    }
}

/// Precomputed surface grid vertex in both world `(x, y, z)` and normalized `[-10, 10]` space.
#[derive(Debug, Clone, Copy)]
pub struct SurfaceVertex {
    pub nx: f32,
    pub ny: f32,
    pub world_x: f32,
    pub world_y: f32,
    pub z: f32,
}

/// Evaluates and caches the 2D mathematical function grid for 3D/2D surface rendering.
#[derive(Debug, Clone)]
pub struct SurfaceModel {
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub z_min: f32,
    pub z_max: f32,
    pub calc_divisions: usize,
    pub options: SurfaceOptions,
    vertices: Vec<SurfaceVertex>,
    data_available: bool,
}

impl Default for SurfaceModel {
    fn default() -> Self {
        Self::new(25.0, 50)
    }
}

impl SurfaceModel {
    pub const MIN_DETAIL: usize = 2;
    pub const MAX_DETAIL: usize = 150;
    pub const MIN_BOUND: i32 = 1;
    pub const MAX_BOUND: i32 = 150;

    pub fn new(symmetric_bound: f32, calc_divisions: usize) -> Self {
        Self {
            x_min: -symmetric_bound,
            x_max: symmetric_bound,
            y_min: -symmetric_bound,
            y_max: symmetric_bound,
            z_min: 0.0,
            z_max: 1.0,
            calc_divisions: calc_divisions.clamp(Self::MIN_DETAIL, Self::MAX_DETAIL),
            options: SurfaceOptions::default(),
            vertices: Vec::new(),
            data_available: false,
        }
    }

    pub fn set_symmetric_bounds(&mut self, bound: f32) {
        let b = bound.max(Self::MIN_BOUND as f32);
        self.x_min = -b;
        self.x_max = b;
        self.y_min = -b;
        self.y_max = b;
    }

    pub fn set_calc_divisions(&mut self, divisions: usize) {
        self.calc_divisions = divisions.clamp(Self::MIN_DETAIL, Self::MAX_DETAIL);
    }

    /// Evaluates `func` across the `(calc_divisions + 1)^2` grid and updates Z bounds.
    pub fn recompute(&mut self, func: TestFunctionType) {
        let divs = self.calc_divisions.clamp(Self::MIN_DETAIL, Self::MAX_DETAIL);
        let side = divs + 1;
        let mut verts = Vec::with_capacity(side * side);
        let mut tracker = ZBoundsTracker::new();

        let dx = (self.x_max - self.x_min) / divs as f32;
        let dy = (self.y_max - self.y_min) / divs as f32;

        for i in 0..side {
            let frac_x = i as f32 / divs as f32;
            let world_x = self.x_min + i as f32 * dx;
            let nx = -10.0 + 20.0 * frac_x;
            for j in 0..side {
                let frac_y = j as f32 / divs as f32;
                let world_y = self.y_min + j as f32 * dy;
                let ny = -10.0 + 20.0 * frac_y;
                let z = tracker.compute(func, world_x, world_y);
                verts.push(SurfaceVertex {
                    nx,
                    ny,
                    world_x,
                    world_y,
                    z,
                });
            }
        }

        if tracker.has_valid_range() {
            self.z_min = tracker.min_value();
            self.z_max = tracker.max_value();
        } else if tracker.min_value().is_finite() {
            self.z_min = tracker.min_value() - 0.5;
            self.z_max = tracker.min_value() + 0.5;
        } else {
            self.z_min = 0.0;
            self.z_max = 1.0;
        }

        self.vertices = verts;
        self.data_available = true;
    }

    pub fn is_data_available(&self) -> bool {
        self.data_available && !self.vertices.is_empty()
    }

    pub fn vertices(&self) -> &[SurfaceVertex] {
        &self.vertices
    }

    #[inline]
    pub fn vertex(&self, i: usize, j: usize) -> SurfaceVertex {
        let side = self.calc_divisions + 1;
        self.vertices[i * side + j]
    }

    /// Normalizes a world `z` coordinate into `[-10.0, 10.0]` for 3D projection.
    pub fn normalize_z(&self, z: f32) -> f32 {
        let span = self.z_max - self.z_min;
        if span.abs() < 1e-12 {
            0.0
        } else {
            ((z - self.z_min) / span).clamp(0.0, 1.0) * 20.0 - 10.0
        }
    }

    /// Normalizes a world `z` coordinate into `[0.0, 1.0]` for color mapping.
    pub fn normalize_z_unit(&self, z: f32) -> f32 {
        let span = self.z_max - self.z_min;
        if span.abs() < 1e-12 {
            0.5
        } else {
            ((z - self.z_min) / span).clamp(0.0, 1.0)
        }
    }
}
