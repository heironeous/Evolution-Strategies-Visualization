use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{
    Align, Color32, ComboBox, Frame, Key, Layout, Margin, RichText, ScrollArea, Sense, Slider,
    Stroke, Ui, ViewportCommand,
};

use crate::es::{
    AdaptationMode, DomainBounds, EsEngine, Organism, PointType, RecombinationMode, SelectionMode,
};
use crate::functions::TestFunctionType;
use crate::gui::chart::draw_fitness_chart;
use crate::spatial::{Point3D, RgbColor};
use crate::surface::{
    PlotColor, PlotType, Projector, SurfaceModel, SurfaceOverlays, build_scene, export_png,
    export_svg, render_to_egui,
};

/// Playback speed presets for continuous auto-play animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedPreset {
    Slow,
    Normal,
    Fast,
}

impl SpeedPreset {
    pub const ALL: [SpeedPreset; 3] = [SpeedPreset::Slow, SpeedPreset::Normal, SpeedPreset::Fast];

    pub fn label(self) -> &'static str {
        match self {
            Self::Slow => "Slow (600 ms)",
            Self::Normal => "Normal (250 ms)",
            Self::Fast => "Fast (80 ms)",
        }
    }

    pub fn delay(self) -> Duration {
        match self {
            Self::Slow => Duration::from_millis(600),
            Self::Normal => Duration::from_millis(250),
            Self::Fast => Duration::from_millis(80),
        }
    }
}

/// Optional startup parameters (e.g. for automated screenshot generation or preselecting a benchmark).
#[derive(Debug, Clone, Default)]
pub struct AppLaunchOptions {
    pub initial_function: Option<TestFunctionType>,
    pub auto_run_generations: usize,
    pub fixed_seed: Option<u64>,
    pub screenshot_path: Option<PathBuf>,
}

/// Main `eframe` desktop application state for Evolution Strategies Visualization.
pub struct EsVisApp {
    engine: EsEngine,
    surface_model: SurfaceModel,
    projector: Projector,
    overlays: SurfaceOverlays,

    // Playback & UI state
    playing: bool,
    speed: SpeedPreset,
    last_step_time: Instant,
    show_previous: bool,
    show_plot_options: bool,
    log_scale: bool,
    detail_slider: usize,
    bounds_slider: i32,
    selected_inspector_indices: HashSet<usize>,
    status_message: Option<(String, Instant)>,

    // Optional automated screenshot capture state
    screenshot_path: Option<PathBuf>,
    screenshot_frame_counter: u32,
    screenshot_requested: bool,
}

impl EsVisApp {
    pub fn new(options: AppLaunchOptions) -> Self {
        let initial_fn = options
            .initial_function
            .unwrap_or(TestFunctionType::Griewangk);
        let rec_bound = initial_fn.recommended_bound();

        let mut engine = EsEngine::new(initial_fn);
        engine.set_bounds(DomainBounds::symmetric(rec_bound as f64));
        if let Some(seed) = options.fixed_seed {
            engine.config.fixed_seed_enabled = true;
            engine.config.random_seed = seed;
        }

        let mut surface_model = SurfaceModel::new(rec_bound as f32, 50);
        surface_model.recompute(initial_fn);

        let mut app = Self {
            engine,
            surface_model,
            projector: Projector::default(),
            overlays: SurfaceOverlays::default(),
            playing: false,
            speed: SpeedPreset::Normal,
            last_step_time: Instant::now(),
            show_previous: true,
            show_plot_options: false,
            log_scale: false,
            detail_slider: 50,
            bounds_slider: rec_bound,
            selected_inspector_indices: HashSet::new(),
            status_message: None,
            screenshot_path: options.screenshot_path,
            screenshot_frame_counter: 0,
            screenshot_requested: false,
        };

        app.refresh_optimum_markers();

        if options.auto_run_generations > 0 {
            for _ in 0..options.auto_run_generations {
                app.engine.step_generation();
            }
            app.sync_overlays_from_engine();
        }

        app
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some((msg.into(), Instant::now()));
    }

    fn stop_auto_run(&mut self) {
        self.playing = false;
    }

    pub fn select_function(&mut self, func: TestFunctionType) {
        if self.engine.function() == func {
            return;
        }
        let rec_bound = func.recommended_bound();
        self.bounds_slider = rec_bound;
        self.surface_model.set_symmetric_bounds(rec_bound as f32);
        self.surface_model.recompute(func);

        self.engine
            .set_bounds(DomainBounds::symmetric(rec_bound as f64));
        self.engine.set_function(func);
        self.selected_inspector_indices.clear();
        self.refresh_optimum_markers();
        self.sync_overlays_from_engine();
    }

    fn refresh_optimum_markers(&mut self) {
        let func = self.engine.function();
        self.overlays.optimum_markers = func
            .global_minima()
            .iter()
            .map(|&(x, y)| Point3D::new(x, y, func.evaluate(x, y)))
            .collect();
    }

    fn active_inspector_organisms(&self) -> Vec<Organism> {
        let mut list = Vec::with_capacity(
            self.engine.parents().len() + self.engine.current_organisms().len(),
        );
        list.extend(self.engine.parents().iter().cloned());
        list.extend(self.engine.current_organisms().iter().cloned());
        list
    }

    fn sync_overlays_from_engine(&mut self) {
        self.overlays.points.clear();

        if self.show_previous {
            for o in self.engine.prev_organisms() {
                self.overlays.points.insert(o.to_point3d());
            }
        }

        let inspector = self.active_inspector_organisms();
        for (idx, o) in inspector.iter().enumerate() {
            let mut pt = o.to_point3d();
            if self.selected_inspector_indices.contains(&idx) {
                pt.color = RgbColor::MAGENTA;
                pt.draw_radius = pt.draw_radius.max(7.0);
            }
            self.overlays.points.insert(pt);
        }

        if let Some(best) = self.engine.best_organism() {
            let mut pt = best.to_point3d();
            pt.color = PointType::Best.default_color();
            pt.draw_radius = PointType::Best.draw_radius();
            self.overlays.points.insert(pt);
        }

        self.overlays.trajectory = self.engine.best_trajectory().to_vec();
        self.overlays.lineage_segments = self.engine.lineage_segments();
    }

    fn action_initialize_or_reset(&mut self) {
        self.stop_auto_run();
        self.selected_inspector_indices.clear();
        self.engine
            .set_bounds(DomainBounds::symmetric(self.bounds_slider as f64));
        self.engine.reset();
        self.sync_overlays_from_engine();
    }

    fn action_step_phase(&mut self) {
        self.stop_auto_run();
        self.selected_inspector_indices.clear();
        self.engine
            .set_bounds(DomainBounds::symmetric(self.bounds_slider as f64));
        self.engine.step();
        self.sync_overlays_from_engine();
    }

    fn action_step_generation(&mut self) {
        self.selected_inspector_indices.clear();
        self.engine
            .set_bounds(DomainBounds::symmetric(self.bounds_slider as f64));
        self.engine.step_generation();
        self.sync_overlays_from_engine();
    }

    fn action_clear(&mut self) {
        self.stop_auto_run();
        self.selected_inspector_indices.clear();
        self.engine.clear();
        self.overlays.points.clear();
        self.overlays.trajectory.clear();
        self.overlays.lineage_segments.clear();
    }

    fn action_toggle_play(&mut self) {
        self.playing = !self.playing;
        if self.playing {
            if !self.engine.is_initialized() {
                self.engine
                    .set_bounds(DomainBounds::symmetric(self.bounds_slider as f64));
                self.engine.reset();
                self.sync_overlays_from_engine();
            }
            self.last_step_time = Instant::now();
        }
    }

    fn action_export_plot(&mut self, ext: &str, width: f32, height: f32) {
        self.stop_auto_run();
        let default_name = format!(
            "{}-gen{}.{}",
            self.engine.function().id().to_lowercase(),
            self.engine.generation(),
            ext
        );
        let filter_label = if ext == "png" {
            "PNG Image"
        } else {
            "SVG Vector Graphic"
        };
        if let Some(mut path) = rfd::FileDialog::new()
            .set_title(format!("Export Surface Plot as {}", ext.to_uppercase()))
            .add_filter(filter_label, &[ext])
            .set_file_name(&default_name)
            .save_file()
        {
            if path.extension().and_then(|e| e.to_str()) != Some(ext) {
                path.set_extension(ext);
            }
            let scene = build_scene(
                &self.surface_model,
                &self.projector,
                &self.overlays,
                self.engine.function().display_name(),
                width.max(800.0),
                height.max(600.0),
            );
            let res = if ext == "png" {
                export_png(&scene, &path)
            } else {
                export_svg(&scene, &path)
            };
            match res {
                Ok(()) => self.set_status(format!("Exported plot to {}", path.display())),
                Err(e) => self.set_status(format!("Export failed: {e}")),
            }
        }
    }

    fn action_export_csv(&mut self) {
        self.stop_auto_run();
        if self.engine.history_records().is_empty() {
            self.set_status("No run history yet — Initialize or step first.");
            return;
        }
        let default_name = format!(
            "{}-es-history.csv",
            self.engine.function().id().to_lowercase()
        );
        if let Some(mut path) = rfd::FileDialog::new()
            .set_title("Export Run Telemetry as CSV")
            .add_filter("CSV File", &["csv"])
            .set_file_name(&default_name)
            .save_file()
        {
            if path.extension().and_then(|e| e.to_str()) != Some("csv") {
                path.set_extension("csv");
            }
            match self.engine.export_history_csv(&path) {
                Ok(()) => self.set_status(format!("Exported CSV to {}", path.display())),
                Err(e) => self.set_status(format!("CSV export failed: {e}")),
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                self.action_toggle_play();
            }
            if i.key_pressed(Key::ArrowRight) {
                self.stop_auto_run();
                self.action_step_generation();
            }
            if i.key_pressed(Key::S) {
                self.action_step_phase();
            }
            if i.key_pressed(Key::R) {
                self.action_initialize_or_reset();
            }
            if i.key_pressed(Key::F2) {
                self.show_plot_options = !self.show_plot_options;
            }
        });
    }

    fn handle_screenshot_capture(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot_path.clone() else {
            return;
        };

        // Check if screenshot arrived in input events
        let mut saved = false;
        ctx.input(|i| {
            for event in &i.raw.events {
                if let egui::Event::Screenshot { image, .. } = event {
                    let [w, h] = image.size;
                    let rgba: Vec<u8> = image
                        .pixels
                        .iter()
                        .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                        .collect();
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Err(e) = image::save_buffer(
                        &path,
                        &rgba,
                        w as u32,
                        h as u32,
                        image::ColorType::Rgba8,
                    ) {
                        eprintln!("Failed to save screenshot to {}: {e}", path.display());
                    } else {
                        println!("Saved screenshot to {} ({w}x{h})", path.display());
                    }
                    saved = true;
                }
            }
        });

        if saved {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        // Wait a few frames so fonts and layout settle completely before capturing
        self.screenshot_frame_counter += 1;
        if self.screenshot_frame_counter >= 6 && !self.screenshot_requested {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint();
    }

    fn ui_top_panels(&mut self, ctx: &egui::Context, last_canvas_size: (f32, f32)) {
        egui::TopBottomPanel::top("top_toolbar")
            .frame(
                Frame::default()
                    .fill(Color32::from_rgb(244, 246, 249))
                    .inner_margin(Margin::symmetric(8, 5))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 226))),
            )
            .show(ctx, |ui| {
                // Primary toolbar row
                ui.horizontal_wrapped(|ui| {
                    let reset_label = if self.engine.is_initialized() {
                        "Reset"
                    } else {
                        "Initialize"
                    };
                    if ui
                        .button(RichText::new(reset_label).strong())
                        .on_hover_text("Create a fresh random population (shortcut: R)")
                        .clicked()
                    {
                        self.action_initialize_or_reset();
                    }

                    let play_label = if self.playing { "Pause" } else { "Play" };
                    if ui
                        .selectable_label(self.playing, RichText::new(play_label).strong())
                        .on_hover_text("Continuously advance generations (shortcut: Space)")
                        .clicked()
                    {
                        self.action_toggle_play();
                    }

                    ComboBox::from_id_salt("speed_combo")
                        .width(112.0)
                        .selected_text(self.speed.label())
                        .show_ui(ui, |ui| {
                            for preset in SpeedPreset::ALL {
                                ui.selectable_value(&mut self.speed, preset, preset.label());
                            }
                        });

                    if ui
                        .button("Step Gen")
                        .on_hover_text("Run one complete generation (shortcut: Right Arrow)")
                        .clicked()
                    {
                        self.stop_auto_run();
                        self.action_step_generation();
                    }

                    if ui
                        .button("Step Phase")
                        .on_hover_text("Advance a single ES phase (shortcut: S)")
                        .clicked()
                    {
                        self.action_step_phase();
                    }

                    if ui
                        .button("Clear")
                        .on_hover_text("Clear all organisms and reset the ES engine")
                        .clicked()
                    {
                        self.action_clear();
                    }

                    ui.separator();
                    ui.label("View:");
                    ComboBox::from_id_salt("view_combo")
                        .width(108.0)
                        .selected_text(self.surface_model.options.plot_type.label())
                        .show_ui(ui, |ui| {
                            for pt in PlotType::ALL {
                                ui.selectable_value(
                                    &mut self.surface_model.options.plot_type,
                                    pt,
                                    pt.label(),
                                );
                            }
                        });

                    if ui
                        .button("Reset Cam")
                        .on_hover_text("Reset 3D camera rotation, elevation, zoom, and pan")
                        .clicked()
                    {
                        self.projector.reset_view();
                    }

                    if ui
                        .selectable_label(self.show_plot_options, "Plot Options")
                        .on_hover_text("Toggle the surface rendering options sidebar (shortcut: F2)")
                        .clicked()
                    {
                        self.show_plot_options = !self.show_plot_options;
                    }

                    ui.separator();
                    ui.label("Export:");
                    if ui
                        .button("PNG")
                        .on_hover_text("Export the current plot and overlays as a PNG image")
                        .clicked()
                    {
                        self.action_export_plot("png", last_canvas_size.0, last_canvas_size.1);
                    }
                    if ui
                        .button("SVG")
                        .on_hover_text("Export the current plot and overlays as an SVG vector graphic")
                        .clicked()
                    {
                        self.action_export_plot("svg", last_canvas_size.0, last_canvas_size.1);
                    }
                    if ui
                        .button("CSV")
                        .on_hover_text("Export per-generation convergence telemetry to CSV")
                        .clicked()
                    {
                        self.action_export_csv();
                    }
                });

                ui.add_space(3.0);
                ui.separator();
                ui.add_space(2.0);

                // Secondary overlay toggles + keyboard shortcut hint
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Overlays:").strong().size(11.5));
                    if ui.checkbox(&mut self.show_previous, "Previous Gen").changed() {
                        self.sync_overlays_from_engine();
                    }
                    ui.checkbox(&mut self.overlays.show_trajectory, "Best Path");
                    ui.checkbox(&mut self.overlays.show_optimum_markers, "Global Optimum");
                    ui.checkbox(&mut self.overlays.show_lineage, "Parent -> Child Lineage");
                    ui.checkbox(&mut self.overlays.show_coords, "Coordinates");

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(
                                "Keys: [Space] Play/Pause  [Right] Step Gen  [S] Phase  [R] Reset  [F2] Options",
                            )
                            .size(10.5)
                            .color(Color32::from_rgb(100, 110, 125)),
                        );
                    });
                });
            });
    }

    fn ui_left_inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("population_inspector")
            .default_width(245.0)
            .min_width(215.0)
            .max_width(310.0)
            .frame(
                Frame::default()
                    .fill(Color32::from_rgb(248, 249, 251))
                    .inner_margin(Margin::same(6))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 226))),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Population Inspector").strong().size(13.0));
                    let cur = self.engine.current_organisms().len();
                    let par = self.engine.parents().len();
                    ui.label(
                        RichText::new(format!("{} active  ({} parents)", cur + par, par))
                            .size(11.0)
                            .color(Color32::from_rgb(80, 88, 100)),
                    );
                });

                ui.add_space(4.0);
                // Color legend row
                ui.horizontal_wrapped(|ui| {
                    draw_legend_dot(ui, RgbColor::GOLD, "Opt");
                    draw_legend_dot(ui, RgbColor::BEST_GREEN, "Best");
                    draw_legend_dot(ui, RgbColor::PINK, "Parent");
                    draw_legend_dot(ui, RgbColor::BLACK, "Cur");
                    draw_legend_dot(ui, RgbColor::GRAY, "Prev");
                });
                ui.separator();

                let organisms = self.active_inspector_organisms();
                let mut selection_changed = false;
                let ctrl_held = ui.input(|i| i.modifiers.ctrl || i.modifiers.command);

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (idx, org) in organisms.iter().enumerate() {
                            let is_selected = self.selected_inspector_indices.contains(&idx);
                            let dot_col = if is_selected {
                                RgbColor::MAGENTA
                            } else {
                                org.organism_color()
                            };

                            let row_resp = ui.horizontal(|ui| {
                                let (dot_rect, _) =
                                    ui.allocate_exact_size(egui::vec2(10.0, 14.0), Sense::hover());
                                let p = ui.painter();
                                p.circle_filled(dot_rect.center(), 4.0, dot_col.to_egui());
                                p.circle_stroke(
                                    dot_rect.center(),
                                    4.0,
                                    Stroke::new(0.8_f32, Color32::DARK_GRAY),
                                );
                                let text = format!("#{:<3} {}", idx + 1, org);
                                ui.selectable_label(
                                    is_selected,
                                    RichText::new(text).monospace().size(10.5),
                                )
                            });

                            if row_resp.inner.clicked() {
                                if ctrl_held {
                                    if is_selected {
                                        self.selected_inspector_indices.remove(&idx);
                                    } else {
                                        self.selected_inspector_indices.insert(idx);
                                    }
                                } else if is_selected && self.selected_inspector_indices.len() == 1 {
                                    self.selected_inspector_indices.clear();
                                } else {
                                    self.selected_inspector_indices.clear();
                                    self.selected_inspector_indices.insert(idx);
                                }
                                selection_changed = true;
                            }
                        }
                    });

                if selection_changed {
                    self.sync_overlays_from_engine();
                }
            });
    }

    fn ui_right_controls(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("es_controls_panel")
            .default_width(310.0)
            .min_width(275.0)
            .max_width(360.0)
            .frame(
                Frame::default()
                    .fill(Color32::from_rgb(248, 249, 251))
                    .inner_margin(Margin::same(6))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 226))),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // --- ES Parameters ---
                        section_frame(ui, "ES Parameters", |ui| {
                            egui::Grid::new("es_params_grid")
                                .num_columns(2)
                                .spacing([8.0, 5.0])
                                .show(ui, |ui| {
                                    ui.label("Population (λ):");
                                    let mut pop = self.engine.config.pop_size;
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut pop)
                                                .range(5..=1000)
                                                .speed(2),
                                        )
                                        .changed()
                                    {
                                        self.engine.set_pop_size(pop);
                                    }
                                    ui.end_row();

                                    ui.label("Parents (μ):");
                                    let mut par = self.engine.config.no_parents;
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut par)
                                                .range(1..=100)
                                                .speed(1),
                                        )
                                        .changed()
                                    {
                                        self.engine.set_no_parents(par);
                                    }
                                    ui.end_row();

                                    ui.label("Initial σ:");
                                    let mut sigma = self.engine.config.mutation_strength;
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut sigma)
                                                .range(0.05..=50.0)
                                                .speed(0.05)
                                                .fixed_decimals(2),
                                        )
                                        .changed()
                                    {
                                        self.engine.set_mutation_strength(sigma);
                                    }
                                    ui.end_row();

                                    ui.label("Selection:");
                                    ComboBox::from_id_salt("selection_combo")
                                        .width(165.0)
                                        .selected_text(self.engine.config.selection_mode.label())
                                        .show_ui(ui, |ui| {
                                            for mode in SelectionMode::ALL {
                                                ui.selectable_value(
                                                    &mut self.engine.config.selection_mode,
                                                    mode,
                                                    mode.label(),
                                                );
                                            }
                                        });
                                    ui.end_row();

                                    ui.label("Recomb.:");
                                    ComboBox::from_id_salt("recomb_combo")
                                        .width(165.0)
                                        .selected_text(self.engine.config.recombination_mode.label())
                                        .show_ui(ui, |ui| {
                                            for mode in RecombinationMode::ALL {
                                                ui.selectable_value(
                                                    &mut self.engine.config.recombination_mode,
                                                    mode,
                                                    mode.label(),
                                                );
                                            }
                                        });
                                    ui.end_row();

                                    ui.label("σ Control:");
                                    let mut adapt = self.engine.config.adaptation_mode;
                                    ComboBox::from_id_salt("adapt_combo")
                                        .width(165.0)
                                        .selected_text(adapt.label())
                                        .show_ui(ui, |ui| {
                                            for mode in AdaptationMode::ALL {
                                                ui.selectable_value(&mut adapt, mode, mode.label());
                                            }
                                        });
                                    if adapt != self.engine.config.adaptation_mode {
                                        self.engine.set_adaptation_mode(adapt);
                                    }
                                    ui.end_row();
                                });

                            ui.add_space(4.0);
                            ui.checkbox(
                                &mut self.engine.config.keep_parents,
                                "Keep Parents (μ + λ)",
                            );
                            ui.checkbox(
                                &mut self.engine.config.clamp_to_bounds,
                                "Clamp Offspring to Bounds",
                            );

                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.engine.config.fixed_seed_enabled, "Fixed Seed:")
                                    .on_hover_text(
                                        "Use a fixed random seed for reproducible comparisons",
                                    );
                                ui.add_enabled(
                                    self.engine.config.fixed_seed_enabled,
                                    egui::DragValue::new(&mut self.engine.config.random_seed)
                                        .range(0..=999_999),
                                );
                            });
                        });

                        ui.add_space(6.0);

                        // --- Live Telemetry ---
                        section_frame(ui, "Live Telemetry", |ui| {
                            egui::Grid::new("telemetry_grid")
                                .num_columns(2)
                                .spacing([10.0, 3.0])
                                .show(ui, |ui| {
                                    ui.label("Generation:");
                                    ui.label(RichText::new(self.engine.generation().to_string()).strong());
                                    ui.end_row();

                                    ui.label("Next Phase:");
                                    ui.label(self.engine.next_state().as_str());
                                    ui.end_row();

                                    ui.label("Active σ:");
                                    ui.label(format!("{:.4}", self.engine.effective_mutation_strength()));
                                    ui.end_row();

                                    ui.label("Success Rate:");
                                    let sr = if self.engine.generation() > 1 {
                                        format!("{:.1}%", self.engine.last_success_rate() * 100.0)
                                    } else {
                                        "—".to_string()
                                    };
                                    ui.label(sr);
                                    ui.end_row();

                                    ui.label("Best z:");
                                    let (best_z, best_xy) = match self.engine.best_organism() {
                                        Some(b) => (
                                            format!("{:.5}", b.z),
                                            format!("({:.3}, {:.3})", b.x, b.y),
                                        ),
                                        None => ("—".to_string(), "—".to_string()),
                                    };
                                    ui.label(
                                        RichText::new(best_z)
                                            .strong()
                                            .color(Color32::from_rgb(0, 135, 55)),
                                    );
                                    ui.end_row();

                                    ui.label("Best (x, y):");
                                    ui.label(best_xy);
                                    ui.end_row();

                                    ui.label("Mean z:");
                                    let mean = self.engine.mean_fitness();
                                    let mean_str = if mean.is_finite() {
                                        format!("{mean:.4}")
                                    } else {
                                        "—".to_string()
                                    };
                                    ui.label(mean_str);
                                    ui.end_row();
                                });
                        });

                        ui.add_space(6.0);

                        // --- Fitness Convergence Chart ---
                        section_frame(ui, "Fitness Convergence", |ui| {
                            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                ui.checkbox(&mut self.log_scale, "Log Y Scale").on_hover_text(
                                    "Toggle logarithmic Y-axis to inspect fine convergence",
                                );
                            });
                            let desired = egui::vec2(ui.available_width().max(220.0), 175.0);
                            let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
                            draw_fitness_chart(
                                ui.painter(),
                                rect,
                                self.engine.best_history(),
                                self.engine.mean_history(),
                                self.log_scale,
                            );
                        });
                    });
            });
    }

    fn ui_plot_options_panel(&mut self, ctx: &egui::Context) {
        if !self.show_plot_options {
            return;
        }
        egui::SidePanel::right("plot_options_panel")
            .default_width(185.0)
            .resizable(false)
            .frame(
                Frame::default()
                    .fill(Color32::from_rgb(245, 247, 250))
                    .inner_margin(Margin::same(8))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 226))),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("Surface Options").strong().size(13.0));
                ui.separator();

                ui.label(RichText::new("Plot Type").strong().size(11.5));
                for pt in PlotType::ALL {
                    ui.radio_value(&mut self.surface_model.options.plot_type, pt, pt.label());
                }

                ui.add_space(6.0);
                ui.label(RichText::new("Color Mode").strong().size(11.5));
                for col in PlotColor::ALL {
                    ui.radio_value(&mut self.surface_model.options.plot_color, col, col.label());
                }

                ui.add_space(6.0);
                ui.label(RichText::new("Display").strong().size(11.5));
                ui.checkbox(&mut self.surface_model.options.boxed, "Bounding Box");
                ui.checkbox(&mut self.surface_model.options.display_grids, "Display Grids");
                ui.checkbox(&mut self.surface_model.options.display_xy, "XY Axis Labels");
                ui.checkbox(&mut self.surface_model.options.display_z, "Z Axis Labels");
                ui.checkbox(&mut self.surface_model.options.mesh, "Show Mesh");

                ui.add_space(6.0);
                ui.label(format!(
                    "Contour Lines: {}",
                    self.surface_model.options.contour_lines
                ));
                ui.add(Slider::new(
                    &mut self.surface_model.options.contour_lines,
                    4..=30,
                ));
            });
    }

    fn ui_bottom_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("bottom_controls")
            .frame(
                Frame::default()
                    .fill(Color32::from_rgb(244, 246, 249))
                    .inner_margin(Margin::symmetric(10, 6))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 226))),
            )
            .show(ctx, |ui| {
                // Benchmark function radio selector
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Functions:").strong());
                    let active = self.engine.function();
                    for func in TestFunctionType::ALL {
                        if ui
                            .radio(active == func, func.display_name())
                            .clicked()
                        {
                            self.select_function(func);
                        }
                    }
                });

                // Live formula and global optimum metadata
                let active_fn = self.engine.function();
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}   |   {}",
                            active_fn.formula(),
                            active_fn.optimum_info()
                        ))
                        .size(11.5)
                        .color(Color32::from_rgb(60, 70, 86)),
                    );
                });

                ui.add_space(3.0);

                // Detail Level & XY Bounds sliders
                ui.columns(2, |cols| {
                    cols[0].horizontal(|ui| {
                        ui.label(format!("Detail Level: {:>3}", self.detail_slider));
                        ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(120.0);
                        let resp = ui.add(
                            Slider::new(
                                &mut self.detail_slider,
                                SurfaceModel::MIN_DETAIL..=SurfaceModel::MAX_DETAIL,
                            )
                            .show_value(false),
                        );
                        if resp.changed() {
                            self.surface_model.set_calc_divisions(self.detail_slider);
                            self.surface_model.recompute(self.engine.function());
                        }
                    });

                    cols[1].horizontal(|ui| {
                        ui.label(format!("XY Bounds: ±{:>3}", self.bounds_slider));
                        ui.spacing_mut().slider_width = (ui.available_width() - 16.0).max(120.0);
                        let resp = ui.add(
                            Slider::new(
                                &mut self.bounds_slider,
                                SurfaceModel::MIN_BOUND..=SurfaceModel::MAX_BOUND,
                            )
                            .show_value(false),
                        );
                        if resp.changed() {
                            let b = self.bounds_slider as f32;
                            self.surface_model.set_symmetric_bounds(b);
                            self.surface_model.recompute(self.engine.function());
                            self.engine
                                .set_bounds(DomainBounds::symmetric(self.bounds_slider as f64));
                        }
                    });
                });

                // Transient status message (e.g. export confirmation)
                if let Some((msg, at)) = &self.status_message {
                    if at.elapsed() < Duration::from_secs(6) {
                        ui.label(
                            RichText::new(msg)
                                .size(11.0)
                                .color(Color32::from_rgb(20, 100, 55)),
                        );
                    }
                }
            });
    }

    fn ui_center_canvas(&mut self, ctx: &egui::Context) -> (f32, f32) {
        let mut size_out = (800.0_f32, 600.0_f32);
        egui::CentralPanel::default()
            .frame(Frame::default().fill(Color32::WHITE))
            .show(ctx, |ui| {
                let avail = ui.available_size();
                size_out = (avail.x.max(100.0), avail.y.max(100.0));
                let (rect, response) = ui.allocate_exact_size(avail, Sense::click_and_drag());

                // Double-click toggles Plot Options sidebar
                if response.double_clicked() {
                    self.show_plot_options = !self.show_plot_options;
                }

                // 3D Camera interactions (Left-drag rotate, Shift+drag or wheel zoom, Ctrl/Middle/Right drag pan)
                if self.surface_model.options.plot_type.is_3d() {
                    if response.dragged() {
                        let delta = response.drag_delta();
                        let modifiers = ui.input(|i| i.modifiers);
                        let is_pan = modifiers.ctrl
                            || modifiers.command
                            || response.dragged_by(egui::PointerButton::Middle)
                            || response.dragged_by(egui::PointerButton::Secondary);
                        if is_pan {
                            self.projector.pan(delta.x, delta.y);
                        } else if modifiers.shift {
                            let cur = self.projector.scale_2d();
                            self.projector.set_scale_2d(cur + delta.y * 0.2);
                        } else {
                            let rot = self.projector.rotation_angle() + delta.x * 0.65;
                            let elev = self.projector.elevation_angle() + delta.y * 0.5;
                            self.projector.set_rotation_angle(rot);
                            self.projector.set_elevation_angle(elev);
                        }
                    }

                    if response.hovered() {
                        let scroll = ui.input(|i| i.raw_scroll_delta.y);
                        if scroll.abs() > 0.1 {
                            let cur = self.projector.scale_2d();
                            let factor = 1.0 + (scroll * 0.0025).clamp(-0.25, 0.25);
                            self.projector.set_scale_2d(cur * factor);
                        }
                    }
                }

                let scene = build_scene(
                    &self.surface_model,
                    &self.projector,
                    &self.overlays,
                    self.engine.function().display_name(),
                    rect.width(),
                    rect.height(),
                );
                render_to_egui(&scene, ui.painter(), rect);
            });
        size_out
    }
    pub fn engine(&self) -> &EsEngine {
        &self.engine
    }

    pub fn render_ui(&mut self, ctx: &egui::Context) {
        self.handle_shortcuts(ctx);

        // Auto-play timer tick
        if self.playing {
            let delay = self.speed.delay();
            if self.last_step_time.elapsed() >= delay {
                self.action_step_generation();
                self.last_step_time = Instant::now();
            }
            ctx.request_repaint_after(Duration::from_millis(20));
        }

        // Render outer panels first so CentralPanel takes the exact remaining viewport
        self.ui_top_panels(ctx, (960.0, 680.0));
        self.ui_bottom_panel(ctx);
        self.ui_left_inspector(ctx);
        self.ui_right_controls(ctx);
        self.ui_plot_options_panel(ctx);
        let _canvas_size = self.ui_center_canvas(ctx);

        self.handle_screenshot_capture(ctx);
    }
}

impl eframe::App for EsVisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_ui(ctx);
    }
}

fn section_frame(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    Frame::group(ui.style())
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 226)))
        .inner_margin(Margin::same(7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong().size(12.0));
            ui.add_space(3.0);
            body(ui);
        });
}

fn draw_legend_dot(ui: &mut Ui, color: RgbColor, label: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, 12.0), Sense::hover());
        let p = ui.painter();
        p.circle_filled(rect.center(), 4.0, color.to_egui());
        p.circle_stroke(rect.center(), 4.0, Stroke::new(0.8_f32, Color32::DARK_GRAY));
        ui.label(RichText::new(label).size(10.5));
    });
}
