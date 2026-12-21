use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};

const BG_COLOR: Color32 = Color32::WHITE;
const GRID_COLOR: Color32 = Color32::from_rgb(230, 234, 240);
const AXIS_COLOR: Color32 = Color32::from_rgb(130, 140, 155);
const BEST_LINE_COLOR: Color32 = Color32::from_rgb(0, 165, 65);
const MEAN_LINE_COLOR: Color32 = Color32::from_rgb(50, 115, 220);
const LOG_EPSILON: f64 = 1e-7;

/// Precomputed layout data for the fitness convergence chart (testable headlessly).
#[derive(Debug, Clone)]
pub struct ChartSeriesLayout {
    pub y_ticks: [(f32, String); 3],
    pub best_points: Vec<(f32, f32)>,
    pub mean_points: Vec<(f32, f32)>,
    pub count: usize,
}

fn transform(raw: f64, shift: f64, log_scale: bool) -> f64 {
    if !log_scale {
        raw
    } else {
        (raw + shift).max(LOG_EPSILON).log10()
    }
}

fn inverse_transform(transformed: f64, shift: f64, log_scale: bool) -> f64 {
    if !log_scale {
        transformed
    } else {
        10.0_f64.powf(transformed) - shift
    }
}

fn format_compact(value: f64) -> String {
    let abs = value.abs();
    if abs < 1e-12 {
        "0".to_string()
    } else if !(0.01..10_000.0).contains(&abs) {
        format!("{value:.1e}")
    } else if abs >= 100.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

/// Computes plot coordinates and tick labels for Best and Mean fitness histories.
/// Returns `None` if no finite samples exist.
pub fn compute_chart_layout(
    best_history: &[f64],
    mean_history: &[f64],
    log_scale: bool,
    width: f32,
    height: f32,
) -> Option<ChartSeriesLayout> {
    if best_history.is_empty() {
        return None;
    }

    let mut raw_min = f64::INFINITY;
    let mut raw_max = f64::NEG_INFINITY;
    for &v in best_history.iter().chain(mean_history.iter()) {
        if v.is_finite() {
            raw_min = raw_min.min(v);
            raw_max = raw_max.max(v);
        }
    }
    if !raw_min.is_finite() || !raw_max.is_finite() {
        return None;
    }

    let pad_left = 48.0_f32;
    let pad_right = 12.0_f32;
    let pad_top = 22.0_f32;
    let pad_bottom = 22.0_f32;
    let plot_w = (width - pad_left - pad_right).max(10.0);
    let plot_h = (height - pad_top - pad_bottom).max(10.0);

    let shift = if log_scale && raw_min <= 0.0 {
        -raw_min + LOG_EPSILON
    } else {
        0.0
    };
    let t_min = transform(raw_min, shift, log_scale);
    let mut t_max = transform(raw_max, shift, log_scale);
    if (t_max - t_min).abs() < 1e-9 {
        t_max = t_min + 1.0;
    }

    let to_y = |v: f64| -> f32 {
        let tv = transform(v, shift, log_scale);
        let norm = ((tv - t_min) / (t_max - t_min)).clamp(0.0, 1.0) as f32;
        pad_top + plot_h - norm * plot_h
    };

    let build_series = |values: &[f64]| -> Vec<(f32, f32)> {
        let n = values.len();
        if n == 0 {
            return Vec::new();
        }
        if n == 1 {
            return vec![(pad_left + plot_w * 0.5, to_y(values[0]))];
        }
        values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = pad_left + (i as f32 / (n - 1) as f32) * plot_w;
                (x, to_y(v))
            })
            .collect()
    };

    let make_tick = |i: usize| -> (f32, String) {
        let frac = 1.0 - (i as f64 / 2.0);
        let tv = t_min + frac * (t_max - t_min);
        let orig = inverse_transform(tv, shift, log_scale);
        let y = pad_top + plot_h * (i as f32 / 2.0);
        (y, format_compact(orig))
    };

    Some(ChartSeriesLayout {
        y_ticks: [make_tick(0), make_tick(1), make_tick(2)],
        best_points: build_series(best_history),
        mean_points: build_series(mean_history),
        count: best_history.len(),
    })
}

/// Draws the anti-aliased Best/Mean fitness convergence chart into `painter` inside `rect`.
pub fn draw_fitness_chart(
    painter: &Painter,
    rect: Rect,
    best_history: &[f64],
    mean_history: &[f64],
    log_scale: bool,
) {
    painter.rect_filled(rect, 2.0, BG_COLOR);

    let origin = rect.min;
    let w = rect.width();
    let h = rect.height();
    let pad_left = 48.0_f32;
    let pad_right = 12.0_f32;
    let pad_top = 22.0_f32;
    let pad_bottom = 22.0_f32;
    let plot_w = (w - pad_left - pad_right).max(10.0);
    let plot_h = (h - pad_top - pad_bottom).max(10.0);

    let to_pos = |x: f32, y: f32| Pos2::new(origin.x + x, origin.y + y);

    // Legend
    draw_legend_item(painter, origin, pad_left, 11.0, BEST_LINE_COLOR, "Best z");
    draw_legend_item(painter, origin, pad_left + 58.0, 11.0, MEAN_LINE_COLOR, "Mean z");
    if log_scale {
        painter.text(
            to_pos(pad_left + 124.0, 11.0),
            Align2::LEFT_CENTER,
            "(log10)",
            FontId::proportional(10.0),
            AXIS_COLOR,
        );
    }

    // Gridlines & border
    for i in 0..=4 {
        let gy = pad_top + plot_h * (i as f32 / 4.0);
        painter.line_segment(
            [to_pos(pad_left, gy), to_pos(pad_left + plot_w, gy)],
            Stroke::new(1.0_f32, GRID_COLOR),
        );
    }
    let plot_rect = Rect::from_min_size(to_pos(pad_left, pad_top), egui::vec2(plot_w, plot_h));
    painter.rect_stroke(plot_rect, 0.0, Stroke::new(1.0_f32, AXIS_COLOR), egui::StrokeKind::Inside);

    let Some(layout) = compute_chart_layout(best_history, mean_history, log_scale, w, h) else {
        painter.text(
            plot_rect.center(),
            Align2::CENTER_CENTER,
            "Initialize or Play to view convergence",
            FontId::proportional(10.5),
            AXIS_COLOR,
        );
        return;
    };

    // Y-axis ticks
    for (y, label) in &layout.y_ticks {
        painter.text(
            to_pos(pad_left - 4.0, *y),
            Align2::RIGHT_CENTER,
            label,
            FontId::proportional(9.5),
            AXIS_COLOR,
        );
    }

    // X-axis generation labels
    painter.text(
        to_pos(pad_left, h - 9.0),
        Align2::LEFT_CENTER,
        "1",
        FontId::proportional(9.5),
        AXIS_COLOR,
    );
    painter.text(
        to_pos(pad_left + plot_w, h - 9.0),
        Align2::RIGHT_CENTER,
        format!("Gen {}", layout.count),
        FontId::proportional(9.5),
        AXIS_COLOR,
    );

    // Series curves
    draw_series(painter, origin, &layout.mean_points, MEAN_LINE_COLOR, 1.5);
    draw_series(painter, origin, &layout.best_points, BEST_LINE_COLOR, 2.2);
}

fn draw_legend_item(
    painter: &Painter,
    origin: Pos2,
    x: f32,
    y: f32,
    color: Color32,
    label: &str,
) {
    let swatch = Rect::from_min_size(Pos2::new(origin.x + x, origin.y + y - 2.0), egui::vec2(10.0, 4.0));
    painter.rect_filled(swatch, 1.0, color);
    painter.text(
        Pos2::new(origin.x + x + 14.0, origin.y + y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(10.0),
        Color32::from_rgb(60, 65, 75),
    );
}

fn draw_series(
    painter: &Painter,
    origin: Pos2,
    points: &[(f32, f32)],
    color: Color32,
    width: f32,
) {
    if points.is_empty() {
        return;
    }
    if points.len() == 1 {
        let p = Pos2::new(origin.x + points[0].0, origin.y + points[0].1);
        painter.circle_filled(p, 3.0, color);
        return;
    }
    let pts: Vec<Pos2> = points
        .iter()
        .map(|&(x, y)| Pos2::new(origin.x + x, origin.y + y))
        .collect();
    painter.add(Shape::line(pts, Stroke::new(width, color)));
}
