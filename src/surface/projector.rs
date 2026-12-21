use std::f32::consts::PI;

const DEG_TO_RAD: f32 = PI / 180.0;

/// 3D perspective projector supporting interactive rotation, elevation, zoom, and pan.
#[derive(Debug, Clone)]
pub struct Projector {
    scale_x: f32,
    scale_y: f32,
    scale_z: f32,
    distance: f32,
    scale_2d: f32,
    rotation: f32,
    elevation: f32,
    sin_rot: f32,
    cos_rot: f32,
    sin_elev: f32,
    cos_elev: f32,
    trans_x_2d: f32,
    trans_y_2d: f32,
    center_x: f32,
    center_y: f32,
    trans_x: f32,
    trans_y: f32,
    factor: f32,
    sx_cos: f32,
    sx_sin: f32,
    sy_cos: f32,
    sy_sin: f32,
    sz_cos: f32,
    sz_sin: f32,
    pub z_min: f32,
    pub z_max: f32,
}

impl Default for Projector {
    fn default() -> Self {
        let mut p = Self {
            scale_x: 1.0,
            scale_y: 1.0,
            scale_z: 0.72,
            distance: 70.0,
            scale_2d: 14.5,
            rotation: 125.0,
            elevation: 25.0,
            sin_rot: 0.0,
            cos_rot: 1.0,
            sin_elev: 0.0,
            cos_elev: 1.0,
            trans_x_2d: 0.0,
            trans_y_2d: 0.0,
            center_x: 300.0,
            center_y: 250.0,
            trans_x: 300.0,
            trans_y: 250.0,
            factor: 0.0,
            sx_cos: 0.0,
            sx_sin: 0.0,
            sy_cos: 0.0,
            sy_sin: 0.0,
            sz_cos: 0.0,
            sz_sin: 0.0,
            z_min: 0.0,
            z_max: 1.0,
        };
        p.recompute_trig();
        p
    }
}

impl Projector {
    pub fn reset_view(&mut self) {
        self.rotation = 125.0;
        self.elevation = 25.0;
        self.scale_2d = 14.5;
        self.trans_x_2d = 0.0;
        self.trans_y_2d = 0.0;
        self.recompute_trig();
    }

    pub fn set_projection_area(&mut self, width: f32, height: f32) {
        self.center_x = width * 0.5;
        self.center_y = height * 0.52;
        self.trans_x = self.center_x + self.trans_x_2d;
        self.trans_y = self.center_y + self.trans_y_2d;
        // Adapt perspective factor gracefully to viewport size while respecting user zoom
        let base_fit = width.min(height) / 560.0;
        self.factor = self.distance * self.scale_2d * base_fit.max(0.35);
    }

    pub fn rotation_angle(&self) -> f32 {
        self.rotation
    }

    pub fn set_rotation_angle(&mut self, mut angle: f32) {
        while angle >= 360.0 {
            angle -= 360.0;
        }
        while angle < 0.0 {
            angle += 360.0;
        }
        self.rotation = angle;
        self.recompute_trig();
    }

    pub fn elevation_angle(&self) -> f32 {
        self.elevation
    }

    pub fn set_elevation_angle(&mut self, angle: f32) {
        self.elevation = angle.clamp(0.0, 90.0);
        self.recompute_trig();
    }

    pub fn scale_2d(&self) -> f32 {
        self.scale_2d
    }

    pub fn set_scale_2d(&mut self, scale: f32) {
        self.scale_2d = scale.clamp(3.0, 55.0);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.trans_x_2d += dx;
        self.trans_y_2d += dy;
        self.trans_x = self.center_x + self.trans_x_2d;
        self.trans_y = self.center_y + self.trans_y_2d;
    }

    pub fn set_z_range(&mut self, z_min: f32, z_max: f32) {
        self.z_min = z_min;
        self.z_max = z_max;
    }

    /// Projects normalized 3D coordinates `[-10, 10]^3` into 2D screen coordinates `(px, py)`
    /// along with a camera depth value (larger depth = farther from camera).
    pub fn project_with_depth(&self, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let rx = x * self.sx_cos + y * self.sy_sin;
        let ry = x * self.sx_sin + y * self.sy_cos;

        let depth = ry * self.cos_elev - z * self.sz_sin + self.distance;
        let safe_depth = depth.max(1.0);
        let persp = self.factor / safe_depth;

        let px = rx * persp + self.trans_x;
        let py = (ry * self.sin_elev + z * self.sz_cos) * -persp + self.trans_y;
        (px, py, depth)
    }

    /// Projects normalized 3D coordinates `[-10, 10]^3` into 2D screen coordinates `(px, py)`.
    pub fn project(&self, x: f32, y: f32, z: f32) -> (f32, f32) {
        let (px, py, _) = self.project_with_depth(x, y, z);
        (px, py)
    }

    fn recompute_trig(&mut self) {
        self.sin_rot = (self.rotation * DEG_TO_RAD).sin();
        self.cos_rot = (self.rotation * DEG_TO_RAD).cos();
        self.sin_elev = (self.elevation * DEG_TO_RAD).sin();
        self.cos_elev = (self.elevation * DEG_TO_RAD).cos();

        self.sx_cos = -self.scale_x * self.cos_rot;
        self.sx_sin = -self.scale_x * self.sin_rot;
        self.sy_cos = -self.scale_y * self.cos_rot;
        self.sy_sin = self.scale_y * self.sin_rot;
        self.sz_cos = self.scale_z * self.cos_elev;
        self.sz_sin = self.scale_z * self.sin_elev;
        self.trans_x = self.center_x + self.trans_x_2d;
        self.trans_y = self.center_y + self.trans_y_2d;
    }
}
