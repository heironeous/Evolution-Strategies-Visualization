use std::cmp::Ordering;

/// Lightweight RGBA color representation shared across core ES logic, 3D/2D rendering, and export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbColor {
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const GRAY: Self = Self::rgb(128, 128, 128);
    pub const DARK_GRAY: Self = Self::rgb(64, 64, 64);
    pub const PINK: Self = Self::rgb(255, 175, 175);
    pub const MAGENTA: Self = Self::rgb(255, 0, 255);
    pub const BEST_GREEN: Self = Self::rgb(0, 180, 70);
    pub const TRAJECTORY_GREEN: Self = Self::rgb(0, 175, 70);
    pub const GOLD: Self = Self::rgb(255, 210, 0);
    pub const ORANGE: Self = Self::rgb(255, 165, 0);
    pub const BLUE: Self = Self::rgb(50, 115, 220);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_egui(self) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(self.r, self.g, self.b, self.a)
    }

    pub fn to_skia(self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }

    pub fn to_svg_rgb(self) -> String {
        format!("rgb({},{},{})", self.r, self.g, self.b)
    }

    pub fn alpha_f32(self) -> f32 {
        self.a as f32 / 255.0
    }
}

/// 3D point with display color and marker radius for surface overlays.
#[derive(Debug, Clone, PartialEq)]
pub struct Point3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub color: RgbColor,
    pub draw_radius: f32,
}

impl Point3D {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self {
            x,
            y,
            z,
            color: RgbColor::BLACK,
            draw_radius: 6.0,
        }
    }

    pub fn with_style(x: f64, y: f64, z: f64, color: RgbColor, draw_radius: f32) -> Self {
        Self {
            x,
            y,
            z,
            color,
            draw_radius,
        }
    }
}

#[derive(Debug, Clone)]
struct KdNode {
    x: f64,
    y: f64,
    points: Vec<Point3D>,
    left: Option<Box<KdNode>>,
    right: Option<Box<KdNode>>,
}

impl KdNode {
    fn new(point: Point3D) -> Self {
        Self {
            x: point.x,
            y: point.y,
            points: vec![point],
            left: None,
            right: None,
        }
    }
}

/// Lightweight 2D KD-Tree spatial index for [`Point3D`] instances indexed by `(x, y)`.
///
/// Safely handles duplicate `(x, y)` coordinates, exact lookup, range queries,
/// color updates, and point or coordinate deletion.
#[derive(Debug, Clone, Default)]
pub struct PointKdTree {
    root: Option<Box<KdNode>>,
    size: usize,
}

impl PointKdTree {
    pub fn new() -> Self {
        Self {
            root: None,
            size: 0,
        }
    }

    /// Inserts a point into the spatial index.
    pub fn insert(&mut self, point: Point3D) {
        Self::insert_into(&mut self.root, point, 0);
        self.size += 1;
    }

    fn insert_into(slot: &mut Option<Box<KdNode>>, point: Point3D, depth: usize) {
        let Some(node) = slot.as_mut() else {
            *slot = Some(Box::new(KdNode::new(point)));
            return;
        };

        if node.x.total_cmp(&point.x) == Ordering::Equal
            && node.y.total_cmp(&point.y) == Ordering::Equal
        {
            node.points.push(point);
            return;
        }

        let split_x = depth.is_multiple_of(2);
        let cmp = if split_x {
            point.x.total_cmp(&node.x)
        } else {
            point.y.total_cmp(&node.y)
        };

        if cmp == Ordering::Less {
            Self::insert_into(&mut node.left, point, depth + 1);
        } else {
            Self::insert_into(&mut node.right, point, depth + 1);
        }
    }

    /// Returns the most recently inserted point at exact `(x, y)` coordinates, if any.
    pub fn search(&self, x: f64, y: f64) -> Option<&Point3D> {
        let node = Self::find_node(self.root.as_deref(), x, y, 0)?;
        node.points.last()
    }

    /// Returns all points stored at the exact `(x, y)` coordinates.
    pub fn search_all(&self, x: f64, y: f64) -> Vec<&Point3D> {
        match Self::find_node(self.root.as_deref(), x, y, 0) {
            Some(node) => node.points.iter().collect(),
            None => Vec::new(),
        }
    }

    /// Updates the display color of the most recently inserted point at `(x, y)`.
    /// Returns `true` if a matching point was found.
    pub fn set_color(&mut self, x: f64, y: f64, color: RgbColor) -> bool {
        if let Some(node) = Self::find_node_mut(self.root.as_deref_mut(), x, y, 0) {
            if let Some(pt) = node.points.last_mut() {
                pt.color = color;
                return true;
            }
        }
        false
    }

    fn find_node(mut node: Option<&KdNode>, x: f64, y: f64, mut depth: usize) -> Option<&KdNode> {
        while let Some(cur) = node {
            if cur.x.total_cmp(&x) == Ordering::Equal && cur.y.total_cmp(&y) == Ordering::Equal {
                return Some(cur);
            }
            let split_x = depth.is_multiple_of(2);
            let cmp = if split_x {
                x.total_cmp(&cur.x)
            } else {
                y.total_cmp(&cur.y)
            };
            node = if cmp == Ordering::Less {
                cur.left.as_deref()
            } else {
                cur.right.as_deref()
            };
            depth += 1;
        }
        None
    }

    fn find_node_mut(
        mut node: Option<&mut KdNode>,
        x: f64,
        y: f64,
        mut depth: usize,
    ) -> Option<&mut KdNode> {
        while let Some(cur) = node {
            if cur.x.total_cmp(&x) == Ordering::Equal && cur.y.total_cmp(&y) == Ordering::Equal {
                return Some(cur);
            }
            let split_x = depth.is_multiple_of(2);
            let cmp = if split_x {
                x.total_cmp(&cur.x)
            } else {
                y.total_cmp(&cur.y)
            };
            node = if cmp == Ordering::Less {
                cur.left.as_deref_mut()
            } else {
                cur.right.as_deref_mut()
            };
            depth += 1;
        }
        None
    }

    /// Removes all points located at exact `(x, y)` coordinates.
    pub fn delete_coords(&mut self, x: f64, y: f64) {
        if let Some(node) = Self::find_node_mut(self.root.as_deref_mut(), x, y, 0) {
            self.size = self.size.saturating_sub(node.points.len());
            node.points.clear();
        }
    }

    /// Removes the first matching point equal to `point`.
    pub fn delete_point(&mut self, point: &Point3D) -> bool {
        if let Some(node) = Self::find_node_mut(self.root.as_deref_mut(), point.x, point.y, 0) {
            if let Some(pos) = node.points.iter().position(|p| p == point) {
                node.points.remove(pos);
                self.size = self.size.saturating_sub(1);
                return true;
            }
        }
        false
    }

    /// Returns all points within the inclusive rectangle `[min_x, max_x] x [min_y, max_y]`.
    pub fn range(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<&Point3D> {
        let mut results = Vec::new();
        Self::range_rec(
            self.root.as_deref(),
            min_x,
            min_y,
            max_x,
            max_y,
            0,
            &mut results,
        );
        results
    }

    fn range_rec<'a>(
        node: Option<&'a KdNode>,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
        depth: usize,
        results: &mut Vec<&'a Point3D>,
    ) {
        let Some(node) = node else {
            return;
        };

        if !node.points.is_empty()
            && node.x >= min_x
            && node.x <= max_x
            && node.y >= min_y
            && node.y <= max_y
        {
            results.extend(node.points.iter());
        }

        let split_x = depth.is_multiple_of(2);
        let (split_val, low, high) = if split_x {
            (node.x, min_x, max_x)
        } else {
            (node.y, min_y, max_y)
        };

        if low < split_val {
            Self::range_rec(
                node.left.as_deref(),
                min_x,
                min_y,
                max_x,
                max_y,
                depth + 1,
                results,
            );
        }
        if high >= split_val {
            Self::range_rec(
                node.right.as_deref(),
                min_x,
                min_y,
                max_x,
                max_y,
                depth + 1,
                results,
            );
        }
    }

    /// Removes all points from the index.
    pub fn clear(&mut self) {
        self.root = None;
        self.size = 0;
    }

    /// Returns the number of stored points.
    pub fn len(&self) -> usize {
        self.size
    }

    /// Returns `true` if no points are stored.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
}
