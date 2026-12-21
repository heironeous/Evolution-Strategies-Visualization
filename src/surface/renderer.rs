use std::cmp::Ordering;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use egui::{Align2, FontId, Painter, Pos2, Rect, Shape, Stroke};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke as SkiaStroke, Transform};

use crate::spatial::{Point3D, PointKdTree, RgbColor};
use crate::surface::model::{PlotType, SurfaceModel};
use crate::surface::projector::Projector;

/// Overlay layers drawn on top of the 3D or 2D surface plot.
#[derive(Debug, Clone)]
pub struct SurfaceOverlays {
    pub points: PointKdTree,
    pub trajectory: Vec<Point3D>,
    pub optimum_markers: Vec<Point3D>,
    pub lineage_segments: Vec<(Point3D, Point3D)>,
    pub show_trajectory: bool,
    pub show_optimum_markers: bool,
    pub show_lineage: bool,
    pub show_coords: bool,
}

impl Default for SurfaceOverlays {
    fn default() -> Self {
        Self {
            points: PointKdTree::new(),
            trajectory: Vec::new(),
            optimum_markers: Vec::new(),
            lineage_segments: Vec::new(),
            show_trajectory: true,
            show_optimum_markers: true,
            show_lineage: false,
            show_coords: false,
        }
    }
}

/// Text horizontal alignment for vector scene commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// Renderer-agnostic 2D drawing primitive produced by [`build_scene`].
#[derive(Debug, Clone)]
pub enum DrawCmd {
    FillPolygon {
        points: Vec<(f32, f32)>,
        fill: RgbColor,
        stroke: Option<(RgbColor, f32)>,
    },
    Line {
        p0: (f32, f32),
        p1: (f32, f32),
        color: RgbColor,
        width: f32,
    },
    Polyline {
        points: Vec<(f32, f32)>,
        color: RgbColor,
        width: f32,
    },
    Circle {
        center: (f32, f32),
        radius: f32,
        fill: RgbColor,
        stroke: Option<(RgbColor, f32)>,
    },
    Text {
        pos: (f32, f32),
        text: String,
        color: RgbColor,
        size: f32,
        align: TextAlign,
        bold: bool,
    },
}

/// Complete vector scene representing one rendered frame of the surface plot and overlays.
#[derive(Debug, Clone)]
pub struct PlotScene {
    pub width: f32,
    pub height: f32,
    pub background: RgbColor,
    pub commands: Vec<DrawCmd>,
}

/// Layout rectangle for 2D contour and density plots.
#[derive(Debug, Clone, Copy)]
struct ContourLayout {
    left: f32,
    top: f32,
    size: f32,
}

impl ContourLayout {
    fn compute(width: f32, height: f32) -> Self {
        let pad_top = 42.0;
        let pad_bottom = 42.0;
        let pad_left = 58.0;
        let pad_right = 92.0;
        let avail_w = (width - pad_left - pad_right).max(40.0);
        let avail_h = (height - pad_top - pad_bottom).max(40.0);
        let size = avail_w.min(avail_h);
        let left = pad_left + (avail_w - size) * 0.5;
        let top = pad_top + (avail_h - size) * 0.5;
        Self { left, top, size }
    }

    fn map_norm(&self, nx: f32, ny: f32) -> (f32, f32) {
        let fx = (nx + 10.0) / 20.0;
        let fy = (ny + 10.0) / 20.0;
        let px = self.left + fx * self.size;
        let py = self.top + (1.0 - fy) * self.size;
        (px, py)
    }
}

/// Projects a world `(x, y, z)` coordinate onto screen space for either 3D or 2D plot types.
pub fn project_world_point(
    model: &SurfaceModel,
    projector: &Projector,
    width: f32,
    height: f32,
    x: f64,
    y: f64,
    z: f64,
) -> Option<(f32, f32)> {
    let x_span = (model.x_max - model.x_min) as f64;
    let y_span = (model.y_max - model.y_min) as f64;
    if x_span.abs() < 1e-12 || y_span.abs() < 1e-12 || !z.is_finite() {
        return None;
    }

    let nx = (((x - model.x_min as f64) / x_span) * 20.0 - 10.0) as f32;
    let ny = (((y - model.y_min as f64) / y_span) * 20.0 - 10.0) as f32;

    if model.options.plot_type.is_3d() {
        let nz = model.normalize_z(z as f32);
        Some(projector.project(nx, ny, nz))
    } else {
        let layout = ContourLayout::compute(width, height);
        Some(layout.map_norm(nx, ny))
    }
}

/// Builds the complete vector [`PlotScene`] for the current surface model, camera, and overlays.
pub fn build_scene(
    model: &SurfaceModel,
    projector: &Projector,
    overlays: &SurfaceOverlays,
    title: &str,
    width: f32,
    height: f32,
) -> PlotScene {
    let mut proj = projector.clone();
    proj.set_projection_area(width, height);
    proj.set_z_range(model.z_min, model.z_max);

    let mut commands = Vec::with_capacity(4096);

    if model.is_data_available() {
        match model.options.plot_type {
            PlotType::Surface | PlotType::Wireframe => {
                build_3d_surface(model, &proj, &mut commands);
            }
            PlotType::Density => {
                build_2d_density(model, width, height, &mut commands);
            }
            PlotType::Contour => {
                build_2d_contour(model, width, height, &mut commands);
            }
        }
    }

    // Unified overlays (lineage -> best trajectory -> organisms -> global optima)
    append_overlays(model, &proj, overlays, width, height, &mut commands);

    // Centered benchmark title at top
    if !title.is_empty() {
        commands.push(DrawCmd::Text {
            pos: (width * 0.5, 16.0),
            text: title.to_string(),
            color: RgbColor::rgb(35, 42, 55),
            size: 16.0,
            align: TextAlign::Center,
            bold: true,
        });
    }

    PlotScene {
        width,
        height,
        background: RgbColor::WHITE,
        commands,
    }
}

fn build_3d_surface(model: &SurfaceModel, proj: &Projector, commands: &mut Vec<DrawCmd>) {
    let box_fill = RgbColor::rgb(245, 247, 250);
    let box_line = RgbColor::rgb(130, 138, 150);
    let grid_line = RgbColor::rgb(212, 218, 226);

    // 8 cube corners in normalized [-10, 10]^3
    let corners = [
        (-10.0, -10.0, -10.0), // 0
        (10.0, -10.0, -10.0),  // 1
        (10.0, 10.0, -10.0),   // 2
        (-10.0, 10.0, -10.0),  // 3
        (-10.0, -10.0, 10.0),  // 4
        (10.0, -10.0, 10.0),   // 5
        (10.0, 10.0, 10.0),    // 6
        (-10.0, 10.0, 10.0),   // 7
    ];

    let projected_corners: Vec<(f32, f32, f32)> = corners
        .iter()
        .map(|&(x, y, z)| proj.project_with_depth(x, y, z))
        .collect();

    // Find the farthest bottom corner to determine which 3 walls are back-facing
    let back_bottom_idx = (0..4)
        .max_by(|&a, &b| projected_corners[a].2.total_cmp(&projected_corners[b].2))
        .unwrap_or(0);

    let bx_sign = if corners[back_bottom_idx].0 < 0.0 {
        -10.0_f32
    } else {
        10.0_f32
    };
    let by_sign = if corners[back_bottom_idx].1 < 0.0 {
        -10.0_f32
    } else {
        10.0_f32
    };

    if model.options.boxed {
        // Floor face (z = -10)
        let floor = vec![
            (projected_corners[0].0, projected_corners[0].1),
            (projected_corners[1].0, projected_corners[1].1),
            (projected_corners[2].0, projected_corners[2].1),
            (projected_corners[3].0, projected_corners[3].1),
        ];
        commands.push(DrawCmd::FillPolygon {
            points: floor,
            fill: box_fill,
            stroke: Some((box_line, 1.0)),
        });

        // Back X wall (x = bx_sign)
        let x_wall = [
            proj.project(bx_sign, -10.0, -10.0),
            proj.project(bx_sign, 10.0, -10.0),
            proj.project(bx_sign, 10.0, 10.0),
            proj.project(bx_sign, -10.0, 10.0),
        ];
        commands.push(DrawCmd::FillPolygon {
            points: x_wall.to_vec(),
            fill: RgbColor::rgb(249, 250, 252),
            stroke: Some((box_line, 1.0)),
        });

        // Back Y wall (y = by_sign)
        let y_wall = [
            proj.project(-10.0, by_sign, -10.0),
            proj.project(10.0, by_sign, -10.0),
            proj.project(10.0, by_sign, 10.0),
            proj.project(-10.0, by_sign, 10.0),
        ];
        commands.push(DrawCmd::FillPolygon {
            points: y_wall.to_vec(),
            fill: RgbColor::rgb(249, 250, 252),
            stroke: Some((box_line, 1.0)),
        });

        if model.options.display_grids {
            let steps = 4;
            for k in 1..steps {
                let t = -10.0 + 20.0 * (k as f32 / steps as f32);
                // Floor grid
                commands.push(DrawCmd::Line {
                    p0: proj.project(t, -10.0, -10.0),
                    p1: proj.project(t, 10.0, -10.0),
                    color: grid_line,
                    width: 0.8,
                });
                commands.push(DrawCmd::Line {
                    p0: proj.project(-10.0, t, -10.0),
                    p1: proj.project(10.0, t, -10.0),
                    color: grid_line,
                    width: 0.8,
                });
                // Vertical & horizontal grid lines on back walls
                commands.push(DrawCmd::Line {
                    p0: proj.project(bx_sign, -10.0, t),
                    p1: proj.project(bx_sign, 10.0, t),
                    color: grid_line,
                    width: 0.8,
                });
                commands.push(DrawCmd::Line {
                    p0: proj.project(bx_sign, t, -10.0),
                    p1: proj.project(bx_sign, t, 10.0),
                    color: grid_line,
                    width: 0.8,
                });
                commands.push(DrawCmd::Line {
                    p0: proj.project(-10.0, by_sign, t),
                    p1: proj.project(10.0, by_sign, t),
                    color: grid_line,
                    width: 0.8,
                });
                commands.push(DrawCmd::Line {
                    p0: proj.project(t, by_sign, -10.0),
                    p1: proj.project(t, by_sign, 10.0),
                    color: grid_line,
                    width: 0.8,
                });
            }
        }
    }

    struct ProjectedQuad {
        depth: f32,
        points: [(f32, f32); 4],
        z_norm: f32,
    }

    // Collect surface quads with depth for exact painter's algorithm sorting
    let divs = model.calc_divisions;
    let mut quads: Vec<ProjectedQuad> = Vec::with_capacity(divs * divs);

    for i in 0..divs {
        for j in 0..divs {
            let v00 = model.vertex(i, j);
            let v10 = model.vertex(i + 1, j);
            let v11 = model.vertex(i + 1, j + 1);
            let v01 = model.vertex(i, j + 1);
            if !(v00.z.is_finite() && v10.z.is_finite() && v11.z.is_finite() && v01.z.is_finite())
            {
                continue;
            }

            let p0 = proj.project_with_depth(v00.nx, v00.ny, model.normalize_z(v00.z));
            let p1 = proj.project_with_depth(v10.nx, v10.ny, model.normalize_z(v10.z));
            let p2 = proj.project_with_depth(v11.nx, v11.ny, model.normalize_z(v11.z));
            let p3 = proj.project_with_depth(v01.nx, v01.ny, model.normalize_z(v01.z));

            let avg_depth = (p0.2 + p1.2 + p2.2 + p3.2) * 0.25;
            let avg_z = (v00.z + v10.z + v11.z + v01.z) * 0.25;
            let z_norm = model.normalize_z_unit(avg_z);

            quads.push(ProjectedQuad {
                depth: avg_depth,
                points: [(p0.0, p0.1), (p1.0, p1.1), (p2.0, p2.1), (p3.0, p3.1)],
                z_norm,
            });
        }
    }

    // Painter's algorithm: farthest quads first (descending depth)
    quads.sort_unstable_by(|a, b| b.depth.total_cmp(&a.depth));

    let is_wireframe = model.options.plot_type == PlotType::Wireframe;
    let show_mesh = model.options.mesh;

    for quad in quads {
        let color = model
            .options
            .plot_color
            .polygon_color(model.options.plot_type, quad.z_norm);
        let [p0, p1, p2, p3] = quad.points;
        if is_wireframe {
            commands.push(DrawCmd::FillPolygon {
                points: vec![p0, p1, p2],
                fill: RgbColor::rgba(255, 255, 255, 200),
                stroke: None,
            });
            commands.push(DrawCmd::FillPolygon {
                points: vec![p0, p2, p3],
                fill: RgbColor::rgba(255, 255, 255, 200),
                stroke: None,
            });
            for &(a, b) in &[(p0, p1), (p1, p2), (p2, p3), (p3, p0)] {
                commands.push(DrawCmd::Line {
                    p0: a,
                    p1: b,
                    color,
                    width: 1.0,
                });
            }
        } else {
            // Split each quad into two guaranteed-convex triangles to prevent concave folds & miter spikes
            commands.push(DrawCmd::FillPolygon {
                points: vec![p0, p1, p2],
                fill: color,
                stroke: None,
            });
            commands.push(DrawCmd::FillPolygon {
                points: vec![p0, p2, p3],
                fill: color,
                stroke: None,
            });
            if show_mesh {
                let mesh_col = RgbColor::rgba(35, 35, 42, 145);
                for &(a, b) in &[(p0, p1), (p1, p2), (p2, p3), (p3, p0)] {
                    commands.push(DrawCmd::Line {
                        p0: a,
                        p1: b,
                        color: mesh_col,
                        width: 0.7,
                    });
                }
            }
        }
    }

    // Axis ticks and labels on the front edges of the floor and left-most vertical edge
    if model.options.boxed && (model.options.display_xy || model.options.display_z) {
        let label_color = RgbColor::rgb(65, 75, 90);
        let front_x = -bx_sign;
        let front_y = -by_sign;

        if model.options.display_xy {
            // X-axis labels along y = front_y, z = -10
            let ticks = [0.0_f32, 0.5, 1.0];
            for &f in &ticks {
                let nx = -10.0 + 20.0 * f;
                let wx = model.x_min + (model.x_max - model.x_min) * f;
                let (px, py) = proj.project(nx, front_y * 1.12, -10.0);
                commands.push(DrawCmd::Text {
                    pos: (px, py + 8.0),
                    text: format_axis_val(wx),
                    color: label_color,
                    size: 10.5,
                    align: TextAlign::Center,
                    bold: false,
                });
            }
            let (lx, ly) = proj.project(0.0, front_y * 1.28, -10.0);
            commands.push(DrawCmd::Text {
                pos: (lx, ly + 14.0),
                text: "X".to_string(),
                color: RgbColor::rgb(35, 42, 55),
                size: 11.5,
                align: TextAlign::Center,
                bold: true,
            });

            // Y-axis labels along x = front_x, z = -10
            for &f in &ticks {
                let ny = -10.0 + 20.0 * f;
                let wy = model.y_min + (model.y_max - model.y_min) * f;
                let (px, py) = proj.project(front_x * 1.12, ny, -10.0);
                commands.push(DrawCmd::Text {
                    pos: (px, py + 8.0),
                    text: format_axis_val(wy),
                    color: label_color,
                    size: 10.5,
                    align: TextAlign::Center,
                    bold: false,
                });
            }
            let (yx, yy) = proj.project(front_x * 1.28, 0.0, -10.0);
            commands.push(DrawCmd::Text {
                pos: (yx, yy + 14.0),
                text: "Y".to_string(),
                color: RgbColor::rgb(35, 42, 55),
                size: 11.5,
                align: TextAlign::Center,
                bold: true,
            });
        }

        if model.options.display_z {
            // Find leftmost vertical corner of the bounding box for clean Z ticks
            let left_idx = (0..4)
                .min_by(|&a, &b| projected_corners[a].0.total_cmp(&projected_corners[b].0))
                .unwrap_or(0);
            let (zx_c, zy_c, _) = corners[left_idx];

            for &f in &[0.0_f32, 0.5, 1.0] {
                let nz = -10.0 + 20.0 * f;
                let wz = model.z_min + (model.z_max - model.z_min) * f;
                let (px, py) = proj.project(zx_c, zy_c, nz);
                commands.push(DrawCmd::Line {
                    p0: (px - 4.0, py),
                    p1: (px, py),
                    color: box_line,
                    width: 1.0,
                });
                commands.push(DrawCmd::Text {
                    pos: (px - 7.0, py),
                    text: format_axis_val(wz),
                    color: label_color,
                    size: 10.5,
                    align: TextAlign::Right,
                    bold: false,
                });
            }
            let (ztop_x, ztop_y) = proj.project(zx_c, zy_c, 10.0);
            commands.push(DrawCmd::Text {
                pos: (ztop_x - 8.0, ztop_y - 18.0),
                text: "Z".to_string(),
                color: RgbColor::rgb(35, 42, 55),
                size: 11.5,
                align: TextAlign::Right,
                bold: true,
            });
        }
    }
}

fn build_2d_density(
    model: &SurfaceModel,
    width: f32,
    height: f32,
    commands: &mut Vec<DrawCmd>,
) {
    let layout = ContourLayout::compute(width, height);
    let divs = model.calc_divisions;
    let cell = layout.size / divs as f32;

    for i in 0..divs {
        for j in 0..divs {
            let v00 = model.vertex(i, j);
            let v10 = model.vertex(i + 1, j);
            let v11 = model.vertex(i + 1, j + 1);
            let v01 = model.vertex(i, j + 1);
            if !(v00.z.is_finite() && v10.z.is_finite() && v11.z.is_finite() && v01.z.is_finite())
            {
                continue;
            }
            let avg_z = (v00.z + v10.z + v11.z + v01.z) * 0.25;
            let z_norm = model.normalize_z_unit(avg_z);
            let color = model
                .options
                .plot_color
                .polygon_color(PlotType::Density, z_norm);

            let x0 = layout.left + i as f32 * cell;
            let y0 = layout.top + (divs - 1 - j) as f32 * cell;
            let x1 = x0 + cell + 0.5;
            let y1 = y0 + cell + 0.5;

            let stroke = if model.options.mesh {
                Some((RgbColor::rgba(35, 35, 40, 120), 0.6))
            } else {
                None
            };
            commands.push(DrawCmd::FillPolygon {
                points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
                fill: color,
                stroke,
            });
        }
    }

    append_2d_frame_and_legend(model, layout, commands);
}

fn build_2d_contour(
    model: &SurfaceModel,
    width: f32,
    height: f32,
    commands: &mut Vec<DrawCmd>,
) {
    let layout = ContourLayout::compute(width, height);
    let divs = model.calc_divisions;
    let cell = layout.size / divs as f32;

    // Soft tinted density background so contour valleys & peaks are immediately legible
    for i in 0..divs {
        for j in 0..divs {
            let v00 = model.vertex(i, j);
            let v10 = model.vertex(i + 1, j);
            let v11 = model.vertex(i + 1, j + 1);
            let v01 = model.vertex(i, j + 1);
            if !(v00.z.is_finite() && v10.z.is_finite() && v11.z.is_finite() && v01.z.is_finite())
            {
                continue;
            }
            let avg_z = (v00.z + v10.z + v11.z + v01.z) * 0.25;
            let z_norm = model.normalize_z_unit(avg_z);
            let base = model
                .options
                .plot_color
                .polygon_color(PlotType::Contour, z_norm);
            // Blend 35% with white for clean contour contrast
            let soft = RgbColor::rgb(
                ((base.r as u16 * 65 + 255 * 35) / 100) as u8,
                ((base.g as u16 * 65 + 255 * 35) / 100) as u8,
                ((base.b as u16 * 65 + 255 * 35) / 100) as u8,
            );
            let x0 = layout.left + i as f32 * cell;
            let y0 = layout.top + (divs - 1 - j) as f32 * cell;
            let x1 = x0 + cell + 0.5;
            let y1 = y0 + cell + 0.5;
            commands.push(DrawCmd::FillPolygon {
                points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
                fill: soft,
                stroke: None,
            });
        }
    }

    // Marching-squares isoline extraction across `contour_lines` elevation levels
    let levels = model.options.contour_lines.max(2);
    let span = model.z_max - model.z_min;
    if span.abs() > 1e-12 {
        for lvl in 1..=levels {
            let frac = lvl as f32 / (levels + 1) as f32;
            let iso = model.z_min + frac * span;
            let line_col = RgbColor::rgba(30, 38, 52, 200);

            for i in 0..divs {
                for j in 0..divs {
                    let v00 = model.vertex(i, j);
                    let v10 = model.vertex(i + 1, j);
                    let v11 = model.vertex(i + 1, j + 1);
                    let v01 = model.vertex(i, j + 1);

                    let p00 = layout.map_norm(v00.nx, v00.ny);
                    let p10 = layout.map_norm(v10.nx, v10.ny);
                    let p11 = layout.map_norm(v11.nx, v11.ny);
                    let p01 = layout.map_norm(v01.nx, v01.ny);

                    let edges = [
                        (p00, v00.z, p10, v10.z),
                        (p10, v10.z, p11, v11.z),
                        (p11, v11.z, p01, v01.z),
                        (p01, v01.z, p00, v00.z),
                    ];
                    let mut crossings = [(0.0_f32, 0.0_f32); 4];
                    let mut count = 0usize;
                    for (pa, za, pb, zb) in edges {
                        if (za < iso && zb >= iso) || (zb < iso && za >= iso) {
                            let denom = zb - za;
                            if denom.abs() > 1e-12 {
                                let t = ((iso - za) / denom).clamp(0.0, 1.0);
                                crossings[count] =
                                    (pa.0 + t * (pb.0 - pa.0), pa.1 + t * (pb.1 - pa.1));
                                count += 1;
                            }
                        }
                    }
                    if count == 2 {
                        commands.push(DrawCmd::Line {
                            p0: crossings[0],
                            p1: crossings[1],
                            color: line_col,
                            width: 1.0,
                        });
                    } else if count == 4 {
                        commands.push(DrawCmd::Line {
                            p0: crossings[0],
                            p1: crossings[1],
                            color: line_col,
                            width: 1.0,
                        });
                        commands.push(DrawCmd::Line {
                            p0: crossings[2],
                            p1: crossings[3],
                            color: line_col,
                            width: 1.0,
                        });
                    }
                }
            }
        }
    }

    append_2d_frame_and_legend(model, layout, commands);
}

fn append_2d_frame_and_legend(
    model: &SurfaceModel,
    layout: ContourLayout,
    commands: &mut Vec<DrawCmd>,
) {
    let border_col = RgbColor::rgb(70, 78, 92);
    let label_col = RgbColor::rgb(60, 68, 82);

    // Outer frame
    let x0 = layout.left;
    let y0 = layout.top;
    let x1 = layout.left + layout.size;
    let y1 = layout.top + layout.size;
    commands.push(DrawCmd::Polyline {
        points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)],
        color: border_col,
        width: 1.2,
    });

    // X and Y ticks
    for &f in &[0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let tx = x0 + f * layout.size;
        let wx = model.x_min + f * (model.x_max - model.x_min);
        commands.push(DrawCmd::Line {
            p0: (tx, y1),
            p1: (tx, y1 + 4.0),
            color: border_col,
            width: 1.0,
        });
        commands.push(DrawCmd::Text {
            pos: (tx, y1 + 14.0),
            text: format_axis_val(wx),
            color: label_col,
            size: 10.5,
            align: TextAlign::Center,
            bold: false,
        });

        let ty = y1 - f * layout.size;
        let wy = model.y_min + f * (model.y_max - model.y_min);
        commands.push(DrawCmd::Line {
            p0: (x0 - 4.0, ty),
            p1: (x0, ty),
            color: border_col,
            width: 1.0,
        });
        commands.push(DrawCmd::Text {
            pos: (x0 - 8.0, ty),
            text: format_axis_val(wy),
            color: label_col,
            size: 10.5,
            align: TextAlign::Right,
            bold: false,
        });
    }

    commands.push(DrawCmd::Text {
        pos: (x0 + layout.size * 0.5, y1 + 29.0),
        text: "X".to_string(),
        color: RgbColor::rgb(35, 42, 55),
        size: 11.5,
        align: TextAlign::Center,
        bold: true,
    });
    commands.push(DrawCmd::Text {
        pos: (x0 - 40.0, y0 + layout.size * 0.5),
        text: "Y".to_string(),
        color: RgbColor::rgb(35, 42, 55),
        size: 11.5,
        align: TextAlign::Center,
        bold: true,
    });

    // Color scale bar on right
    let bar_x = x1 + 16.0;
    let bar_w = 14.0;
    let bands = 24;
    let band_h = layout.size / bands as f32;
    for k in 0..bands {
        let z_norm = 1.0 - (k as f32 + 0.5) / bands as f32;
        let col = model
            .options
            .plot_color
            .polygon_color(model.options.plot_type, z_norm);
        let by0 = y0 + k as f32 * band_h;
        let by1 = by0 + band_h + 0.5;
        commands.push(DrawCmd::FillPolygon {
            points: vec![
                (bar_x, by0),
                (bar_x + bar_w, by0),
                (bar_x + bar_w, by1),
                (bar_x, by1),
            ],
            fill: col,
            stroke: None,
        });
    }
    commands.push(DrawCmd::Polyline {
        points: vec![
            (bar_x, y0),
            (bar_x + bar_w, y0),
            (bar_x + bar_w, y1),
            (bar_x, y1),
            (bar_x, y0),
        ],
        color: border_col,
        width: 1.0,
    });
    for &f in &[0.0_f32, 0.5, 1.0] {
        let ty = y1 - f * layout.size;
        let wz = model.z_min + f * (model.z_max - model.z_min);
        commands.push(DrawCmd::Text {
            pos: (bar_x + bar_w + 5.0, ty),
            text: format_axis_val(wz),
            color: label_col,
            size: 10.0,
            align: TextAlign::Left,
            bold: false,
        });
    }
}

fn append_overlays(
    model: &SurfaceModel,
    proj: &Projector,
    overlays: &SurfaceOverlays,
    width: f32,
    height: f32,
    commands: &mut Vec<DrawCmd>,
) {
    // 1. Parent -> Child lineage mutation vectors
    if overlays.show_lineage {
        let lineage_col = RgbColor::rgba(235, 110, 20, 175);
        for (origin, child) in &overlays.lineage_segments {
            if let (Some(p0), Some(p1)) = (
                project_world_point(model, proj, width, height, origin.x, origin.y, origin.z),
                project_world_point(model, proj, width, height, child.x, child.y, child.z),
            ) {
                commands.push(DrawCmd::Line {
                    p0,
                    p1,
                    color: lineage_col,
                    width: 1.2,
                });
            }
        }
    }

    // 2. Emerald Best Path trajectory polyline
    if overlays.show_trajectory && overlays.trajectory.len() >= 2 {
        let pts: Vec<(f32, f32)> = overlays
            .trajectory
            .iter()
            .filter_map(|tp| project_world_point(model, proj, width, height, tp.x, tp.y, tp.z))
            .collect();
        if pts.len() >= 2 {
            commands.push(DrawCmd::Polyline {
                points: pts.clone(),
                color: RgbColor::rgba(255, 255, 255, 205),
                width: 4.2,
            });
            commands.push(DrawCmd::Polyline {
                points: pts,
                color: RgbColor::TRAJECTORY_GREEN,
                width: 2.3,
            });
        }
    }

    // 3. Organisms indexed in KD-Tree, sorted by ascending draw_radius so Parent & Best draw on top
    let mut visible_pts: Vec<&Point3D> = overlays.points.range(
        model.x_min as f64,
        model.y_min as f64,
        model.x_max as f64,
        model.y_max as f64,
    );
    visible_pts.sort_by(|a, b| {
        a.draw_radius
            .partial_cmp(&b.draw_radius)
            .unwrap_or(Ordering::Equal)
    });

    for pt in visible_pts {
        if let Some((px, py)) = project_world_point(model, proj, width, height, pt.x, pt.y, pt.z) {
            let r = pt.draw_radius.max(3.0);
            let is_prev = pt.color == RgbColor::GRAY && r <= 4.0;
            let fill = if is_prev {
                RgbColor::rgba(128, 134, 144, 150)
            } else {
                pt.color
            };
            let (outline, stroke_w) = if is_prev {
                (RgbColor::rgba(50, 54, 62, 140), 0.8)
            } else if pt.color == RgbColor::BLACK {
                (RgbColor::WHITE, 1.3)
            } else {
                (RgbColor::rgb(25, 25, 30), 1.3)
            };
            commands.push(DrawCmd::Circle {
                center: (px, py),
                radius: r,
                fill,
                stroke: Some((outline, stroke_w)),
            });

            if overlays.show_coords && r >= 5.0 {
                commands.push(DrawCmd::Text {
                    pos: (px + r + 3.0, py - 2.0),
                    text: format!("({:.2}, {:.2}, {:.2})", pt.x, pt.y, pt.z),
                    color: RgbColor::rgb(20, 24, 32),
                    size: 9.5,
                    align: TextAlign::Left,
                    bold: false,
                });
            }
        }
    }

    // 4. Global Optimum gold diamond crosshairs
    if overlays.show_optimum_markers {
        for opt in &overlays.optimum_markers {
            if opt.x < model.x_min as f64
                || opt.x > model.x_max as f64
                || opt.y < model.y_min as f64
                || opt.y > model.y_max as f64
            {
                continue;
            }
            if let Some((px, py)) =
                project_world_point(model, proj, width, height, opt.x, opt.y, opt.z)
            {
                let r = 7.0_f32;
                let diamond = vec![(px, py - r), (px + r, py), (px, py + r), (px - r, py)];
                commands.push(DrawCmd::FillPolygon {
                    points: diamond,
                    fill: RgbColor::GOLD,
                    stroke: Some((RgbColor::BLACK, 1.5)),
                });
                commands.push(DrawCmd::Line {
                    p0: (px - r - 3.5, py),
                    p1: (px + r + 3.5, py),
                    color: RgbColor::BLACK,
                    width: 1.4,
                });
                commands.push(DrawCmd::Line {
                    p0: (px, py - r - 3.5),
                    p1: (px, py + r + 3.5),
                    color: RgbColor::BLACK,
                    width: 1.4,
                });
            }
        }
    }
}

/// Renders a [`PlotScene`] into an interactive `egui::Painter` inside `rect`.
pub fn render_to_egui(scene: &PlotScene, painter: &Painter, rect: Rect) {
    let origin = rect.min;
    painter.rect_filled(rect, 0.0, scene.background.to_egui());

    let to_pos = |pt: (f32, f32)| Pos2::new(origin.x + pt.0, origin.y + pt.1);

    // Batch consecutive filled polygons into GPU triangle meshes (eliminates epaint AA miter spikes
    // on thin edge-on 3D triangles and dramatically accelerates high-detail surface rendering).
    let mut pending_mesh = egui::Mesh::default();
    let flush_mesh = |mesh: &mut egui::Mesh, painter: &Painter| {
        if !mesh.indices.is_empty() {
            painter.add(Shape::mesh(std::mem::take(mesh)));
        }
    };

    for cmd in &scene.commands {
        match cmd {
            DrawCmd::FillPolygon {
                points,
                fill,
                stroke,
            } => {
                if points.len() >= 3 {
                    let color = fill.to_egui();
                    let base = pending_mesh.vertices.len() as u32;
                    for &pt in points {
                        pending_mesh.colored_vertex(to_pos(pt), color);
                    }
                    for i in 1..(points.len() - 1) {
                        pending_mesh.add_triangle(base, base + i as u32, base + (i + 1) as u32);
                    }
                    if let Some((sc, sw)) = stroke {
                        flush_mesh(&mut pending_mesh, painter);
                        let egui_stroke = Stroke::new(*sw, sc.to_egui());
                        for idx in 0..points.len() {
                            let next = (idx + 1) % points.len();
                            painter.line_segment(
                                [to_pos(points[idx]), to_pos(points[next])],
                                egui_stroke,
                            );
                        }
                    }
                }
            }
            DrawCmd::Line {
                p0,
                p1,
                color,
                width,
            } => {
                flush_mesh(&mut pending_mesh, painter);
                painter.line_segment([to_pos(*p0), to_pos(*p1)], Stroke::new(*width, color.to_egui()));
            }
            DrawCmd::Polyline {
                points,
                color,
                width,
            } => {
                flush_mesh(&mut pending_mesh, painter);
                if points.len() >= 2 {
                    let egui_pts: Vec<Pos2> = points.iter().copied().map(to_pos).collect();
                    painter.add(Shape::line(egui_pts, Stroke::new(*width, color.to_egui())));
                }
            }
            DrawCmd::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                flush_mesh(&mut pending_mesh, painter);
                let c = to_pos(*center);
                painter.circle_filled(c, *radius, fill.to_egui());
                if let Some((sc, sw)) = stroke {
                    painter.circle_stroke(c, *radius, Stroke::new(*sw, sc.to_egui()));
                }
            }
            DrawCmd::Text {
                pos,
                text,
                color,
                size,
                align,
                bold: _,
            } => {
                flush_mesh(&mut pending_mesh, painter);
                let anchor = match align {
                    TextAlign::Left => Align2::LEFT_CENTER,
                    TextAlign::Center => Align2::CENTER_CENTER,
                    TextAlign::Right => Align2::RIGHT_CENTER,
                };
                painter.text(
                    to_pos(*pos),
                    anchor,
                    text,
                    FontId::proportional(*size),
                    color.to_egui(),
                );
            }
        }
    }

    flush_mesh(&mut pending_mesh, painter);
}

/// Rasterizes a [`PlotScene`] offscreen via `tiny-skia` and saves it as a PNG file.
pub fn export_png(scene: &PlotScene, path: &Path) -> io::Result<()> {
    let w = (scene.width.round() as u32).max(16);
    let h = (scene.height.round() as u32).max(16);
    let mut pixmap = Pixmap::new(w, h)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid PNG dimensions"))?;
    pixmap.fill(scene.background.to_skia());

    for cmd in &scene.commands {
        match cmd {
            DrawCmd::FillPolygon {
                points,
                fill,
                stroke,
            } => {
                if points.len() >= 3 {
                    let mut pb = PathBuilder::new();
                    pb.move_to(points[0].0, points[0].1);
                    for &(x, y) in &points[1..] {
                        pb.line_to(x, y);
                    }
                    pb.close();
                    if let Some(path) = pb.finish() {
                        let mut paint = Paint::default();
                        paint.set_color(fill.to_skia());
                        paint.anti_alias = true;
                        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

                        if let Some((sc, sw)) = stroke {
                            let mut spaint = Paint::default();
                            spaint.set_color(sc.to_skia());
                            spaint.anti_alias = true;
                            let sk_stroke = SkiaStroke {
                                width: *sw,
                                line_cap: LineCap::Round,
                                line_join: LineJoin::Round,
                                ..Default::default()
                            };
                            pixmap.stroke_path(
                                &path,
                                &spaint,
                                &sk_stroke,
                                Transform::identity(),
                                None,
                            );
                        }
                    }
                }
            }
            DrawCmd::Line {
                p0,
                p1,
                color,
                width,
            } => {
                let mut pb = PathBuilder::new();
                pb.move_to(p0.0, p0.1);
                pb.line_to(p1.0, p1.1);
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color(color.to_skia());
                    paint.anti_alias = true;
                    let sk_stroke = SkiaStroke {
                        width: *width,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    };
                    pixmap.stroke_path(&path, &paint, &sk_stroke, Transform::identity(), None);
                }
            }
            DrawCmd::Polyline {
                points,
                color,
                width,
            } => {
                if points.len() >= 2 {
                    let mut pb = PathBuilder::new();
                    pb.move_to(points[0].0, points[0].1);
                    for &(x, y) in &points[1..] {
                        pb.line_to(x, y);
                    }
                    if let Some(path) = pb.finish() {
                        let mut paint = Paint::default();
                        paint.set_color(color.to_skia());
                        paint.anti_alias = true;
                        let sk_stroke = SkiaStroke {
                            width: *width,
                            line_cap: LineCap::Round,
                            line_join: LineJoin::Round,
                            ..Default::default()
                        };
                        pixmap.stroke_path(&path, &paint, &sk_stroke, Transform::identity(), None);
                    }
                }
            }
            DrawCmd::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                if let Some(path) = PathBuilder::from_circle(center.0, center.1, *radius) {
                    let mut paint = Paint::default();
                    paint.set_color(fill.to_skia());
                    paint.anti_alias = true;
                    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                    if let Some((sc, sw)) = stroke {
                        let mut spaint = Paint::default();
                        spaint.set_color(sc.to_skia());
                        spaint.anti_alias = true;
                        let sk_stroke = SkiaStroke {
                            width: *sw,
                            ..Default::default()
                        };
                        pixmap.stroke_path(
                            &path,
                            &spaint,
                            &sk_stroke,
                            Transform::identity(),
                            None,
                        );
                    }
                }
            }
            DrawCmd::Text { .. } => {
                // Geometry and overlays are rasterized cleanly; vector SVG preserves full text labels.
            }
        }
    }

    pixmap
        .save_png(path)
        .map_err(|e| io::Error::other(format!("Failed to write PNG: {e}")))
}

/// Serializes a [`PlotScene`] as a self-contained UTF-8 SVG vector graphic.
pub fn export_svg(scene: &PlotScene, path: &Path) -> io::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    writeln!(
        w,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{:.0}" height="{:.0}" viewBox="0 0 {:.1} {:.1}">"#,
        scene.width, scene.height, scene.width, scene.height
    )?;
    writeln!(
        w,
        r#"  <rect width="100%" height="100%" fill="{}"/>"#,
        scene.background.to_svg_rgb()
    )?;

    for cmd in &scene.commands {
        match cmd {
            DrawCmd::FillPolygon {
                points,
                fill,
                stroke,
            } => {
                if points.len() >= 3 {
                    let pts: Vec<String> = points
                        .iter()
                        .map(|(x, y)| format!("{x:.2},{y:.2}"))
                        .collect();
                    let stroke_attrs = match stroke {
                        Some((sc, sw)) => format!(
                            r#" stroke="{}" stroke-opacity="{:.3}" stroke-width="{:.2}" stroke-linejoin="round""#,
                            sc.to_svg_rgb(),
                            sc.alpha_f32(),
                            sw
                        ),
                        None => r#" stroke="none""#.to_string(),
                    };
                    writeln!(
                        w,
                        r#"  <polygon points="{}" fill="{}" fill-opacity="{:.3}"{}/>"#,
                        pts.join(" "),
                        fill.to_svg_rgb(),
                        fill.alpha_f32(),
                        stroke_attrs
                    )?;
                }
            }
            DrawCmd::Line {
                p0,
                p1,
                color,
                width,
            } => {
                writeln!(
                    w,
                    r#"  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-opacity="{:.3}" stroke-width="{:.2}" stroke-linecap="round"/>"#,
                    p0.0,
                    p0.1,
                    p1.0,
                    p1.1,
                    color.to_svg_rgb(),
                    color.alpha_f32(),
                    width
                )?;
            }
            DrawCmd::Polyline {
                points,
                color,
                width,
            } => {
                if points.len() >= 2 {
                    let pts: Vec<String> = points
                        .iter()
                        .map(|(x, y)| format!("{x:.2},{y:.2}"))
                        .collect();
                    writeln!(
                        w,
                        r#"  <polyline points="{}" fill="none" stroke="{}" stroke-opacity="{:.3}" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                        pts.join(" "),
                        color.to_svg_rgb(),
                        color.alpha_f32(),
                        width
                    )?;
                }
            }
            DrawCmd::Circle {
                center,
                radius,
                fill,
                stroke,
            } => {
                let stroke_attrs = match stroke {
                    Some((sc, sw)) => format!(
                        r#" stroke="{}" stroke-opacity="{:.3}" stroke-width="{:.2}""#,
                        sc.to_svg_rgb(),
                        sc.alpha_f32(),
                        sw
                    ),
                    None => r#" stroke="none""#.to_string(),
                };
                writeln!(
                    w,
                    r#"  <circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{}" fill-opacity="{:.3}"{}/>"#,
                    center.0,
                    center.1,
                    radius,
                    fill.to_svg_rgb(),
                    fill.alpha_f32(),
                    stroke_attrs
                )?;
            }
            DrawCmd::Text {
                pos,
                text,
                color,
                size,
                align,
                bold,
            } => {
                let anchor = match align {
                    TextAlign::Left => "start",
                    TextAlign::Center => "middle",
                    TextAlign::Right => "end",
                };
                let weight = if *bold { "bold" } else { "normal" };
                writeln!(
                    w,
                    r#"  <text x="{:.2}" y="{:.2}" fill="{}" font-family="sans-serif" font-size="{:.1}" font-weight="{}" text-anchor="{}" dominant-baseline="central">{}</text>"#,
                    pos.0,
                    pos.1,
                    color.to_svg_rgb(),
                    size,
                    weight,
                    anchor,
                    escape_xml(text)
                )?;
            }
        }
    }

    writeln!(w, "</svg>")?;
    w.flush()
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn format_axis_val(v: f32) -> String {
    let abs = v.abs();
    if abs < 1e-6 {
        "0".to_string()
    } else if abs >= 1000.0 || abs < 0.01 {
        format!("{v:.1e}")
    } else if (v - v.round()).abs() < 1e-3 {
        format!("{:.0}", v.round())
    } else {
        format!("{v:.1}")
    }
}
