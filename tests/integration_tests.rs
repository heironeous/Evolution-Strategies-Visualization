use std::fs;

use es_vis::es::{
    AdaptationMode, DomainBounds, EsEngine, Organism, PointType, Population, RecombinationMode,
    SelectionMode,
};
use es_vis::functions::{TestFunctionType, ZBoundsTracker};
use es_vis::gui::{AppLaunchOptions, EsVisApp, compute_chart_layout};
use es_vis::rng::EsRng;
use es_vis::spatial::{Point3D, PointKdTree, RgbColor};
use es_vis::surface::{
    PlotColor, PlotType, Projector, SurfaceModel, SurfaceOverlays, build_scene, export_png,
    export_svg,
};
use tempfile::tempdir;

// ============================================================================
// Benchmark Test Functions (ported from TestFunctionControlTest.java)
// ============================================================================

#[test]
fn sphere_global_minimum_at_origin() {
    let f = TestFunctionType::Sphere;
    assert!((f.evaluate(0.0, 0.0) - 0.0).abs() < 1e-6);
    assert!((f.evaluate(2.0, -3.0) - 13.0).abs() < 1e-6);
}

#[test]
fn rosenbrock_global_minimum_at_one_one() {
    let f = TestFunctionType::Rosenbrock;
    assert!((f.evaluate(1.0, 1.0) - 0.0).abs() < 1e-6);
    assert!((f.evaluate(0.0, 0.0) - 1.0).abs() < 1e-6);
}

#[test]
fn rastrigin_global_minimum_at_origin() {
    let f = TestFunctionType::Rastrigin;
    assert!((f.evaluate(0.0, 0.0) - 0.0).abs() < 1e-5);
    assert!(f.evaluate(0.5, 0.5) > 0.0);
}

#[test]
fn griewangk_global_minimum_at_origin() {
    let f = TestFunctionType::Griewangk;
    assert!((f.evaluate(0.0, 0.0) - 0.0).abs() < 1e-6);
    assert!(f.evaluate(1.5, -2.5) > 0.0);
}

#[test]
fn schaffer_global_minimum_at_origin() {
    let f = TestFunctionType::Schaffer;
    assert!((f.evaluate(0.0, 0.0) - 0.0).abs() < 1e-6);
    assert!(f.evaluate(1.0, 2.0) >= 0.0);
}

#[test]
fn ackley_global_minimum_at_origin() {
    let f = TestFunctionType::Ackley;
    assert!((f.evaluate(0.0, 0.0) - 0.0).abs() < 1e-6);
    assert!(f.evaluate(2.0, -2.0) > 0.0);
}

#[test]
fn himmelblau_four_global_minima() {
    let f = TestFunctionType::Himmelblau;
    assert!((f.evaluate(3.0, 2.0) - 0.0).abs() < 1e-6);
    assert!((f.evaluate(-2.805118, 3.131312) - 0.0).abs() < 1e-4);
    assert!((f.evaluate(-3.779310, -3.283186) - 0.0).abs() < 1e-4);
    assert!((f.evaluate(3.584428, -1.848126) - 0.0).abs() < 1e-4);
}

#[test]
fn styblinski_tang_negative_global_minimum_and_negative_max_tracking() {
    let f = TestFunctionType::StyblinskiTang;
    let min_z = f.evaluate(-2.903534, -2.903534);
    assert!((min_z - (-78.33233)).abs() < 1e-3);

    let mut tracker = ZBoundsTracker::new();
    tracker.compute(f, -2.9, -2.9);
    assert!(tracker.max_value() < 0.0);
    assert!(tracker.min_value() < 0.0);
}

#[test]
fn metadata_is_populated_for_all_functions() {
    assert_eq!(TestFunctionType::ALL.len(), 8);
    for func in TestFunctionType::ALL {
        assert!(!func.display_name().trim().is_empty());
        assert!(!func.formula().trim().is_empty());
        assert!(!func.optimum_info().trim().is_empty());
        assert!(func.recommended_bound() > 0);
        assert!(!func.global_minima().is_empty());
    }
}

#[test]
fn z_bounds_tracker_tracks_min_max_and_resets() {
    let mut tracker = ZBoundsTracker::new();
    let f = TestFunctionType::Sphere;
    tracker.compute(f, 1.0, 0.0); // 1
    tracker.compute(f, 3.0, 4.0); // 25
    tracker.compute(f, 0.0, 0.0); // 0

    assert!((tracker.min_value() - 0.0).abs() < 1e-6);
    assert!((tracker.max_value() - 25.0).abs() < 1e-6);

    // evaluate() must not alter tracker bounds
    let _ = f.evaluate(100.0, 100.0);
    assert!((tracker.max_value() - 25.0).abs() < 1e-6);

    tracker.reset();
    tracker.compute(f, 2.0, 0.0); // 4
    assert!((tracker.min_value() - 4.0).abs() < 1e-6);
    assert!((tracker.max_value() - 4.0).abs() < 1e-6);
}

// ============================================================================
// Evolution Strategies Engine & Population (ported from ESControlAndPopulationTest.java)
// ============================================================================

fn configured_sphere_engine() -> EsEngine {
    let mut engine = EsEngine::new(TestFunctionType::Sphere);
    engine.set_pop_size(20);
    engine.set_no_parents(3);
    engine.set_mutation_strength(1.0);
    engine.config.keep_parents = true;
    engine.set_adaptation_mode(AdaptationMode::Decay);
    engine.config.recombination_mode = RecombinationMode::None;
    engine.config.fixed_seed_enabled = false;
    engine.config.clamp_to_bounds = true;
    engine.config.selection_mode = SelectionMode::Elitist;
    engine.set_bounds(DomainBounds::symmetric(10.0));
    engine
}

#[test]
fn organism_ordering_colors_and_movement() {
    let f = TestFunctionType::Sphere;
    let mut closer = Organism::new(1.0, 0.0, f);
    let farther = Organism::new(3.0, 4.0, f);
    assert!(closer < farther);
    assert!(farther > closer);
    assert_eq!(closer.cmp(&Organism::new(0.0, 1.0, f)), std::cmp::Ordering::Equal);

    closer.set_point_type(PointType::Current);
    assert_eq!(closer.organism_color(), RgbColor::BLACK);
    closer.set_point_type(PointType::Parent);
    assert_eq!(closer.organism_color(), RgbColor::PINK);
    closer.set_point_type(PointType::Previous);
    assert_eq!(closer.organism_color(), RgbColor::GRAY);
    closer.set_point_type(PointType::Best);
    assert_eq!(closer.organism_color(), RgbColor::BEST_GREEN);

    let moved = closer.move_organism(2.0, 4.0, f);
    assert!((moved.x - 3.0).abs() < 1e-6);
    assert!((moved.y - 4.0).abs() < 1e-6);
    assert!((moved.z - 25.0).abs() < 1e-6);

    let clamped = closer.move_organism_clamped(100.0, -100.0, -10.0, -10.0, 10.0, 10.0, f);
    assert!((clamped.x - 10.0).abs() < 1e-6);
    assert!((clamped.y - (-10.0)).abs() < 1e-6);
}

#[test]
fn elitist_lifecycle_progresses_through_states_and_preserves_point_types() {
    let mut engine = configured_sphere_engine();

    // INITIALIZE
    engine.step();
    assert_eq!(engine.generation(), 1);
    assert_eq!(engine.current_organisms().len(), 20);
    assert!(engine.parents().is_empty());

    // SORT
    engine.step();
    let sorted = engine.current_organisms();
    for pair in sorted.windows(2) {
        assert!(pair[0].z <= pair[1].z);
    }

    // SELECT (elitist)
    engine.step();
    assert_eq!(engine.parents().len(), 3);
    assert_eq!(engine.current_organisms().len(), 17);

    // REPOPULATE (keep_parents = true -> 3 kept parents + 20 offspring)
    engine.step();
    assert_eq!(engine.generation(), 2);
    assert_eq!(engine.current_organisms().len(), 23);
    assert!(engine.parents().is_empty());
    assert!(!engine.prev_organisms().is_empty());

    for prev in engine.prev_organisms() {
        assert_eq!(prev.point_type(), PointType::Previous);
    }
    for cur in engine.current_organisms() {
        assert_eq!(cur.point_type(), PointType::Current);
        assert!((-10.0..=10.0).contains(&cur.x));
        assert!((-10.0..=10.0).contains(&cur.y));
    }
}

#[test]
fn roulette_wheel_and_tournament_selection_work_safely() {
    let f = TestFunctionType::Sphere;
    let bounds = DomainBounds::symmetric(5.0);
    let mut rng = EsRng::from_seed(7);

    let mut pop = Population::new(10);
    pop.generate_random_organisms(bounds, f, &mut rng);
    // Include organism right at (0, 0) where Sphere evaluates to 0.0
    pop.current_organisms_mut()[0] = Organism::new(0.0, 0.0, f);
    pop.roulette_wheel_selection(3, &mut rng);
    assert_eq!(pop.parents().len(), 3);

    let mut pop2 = Population::new(10);
    pop2.generate_random_organisms(bounds, f, &mut rng);
    pop2.tournament_selection(4, &mut rng);
    assert_eq!(pop2.parents().len(), 4);
}

#[test]
fn step_generation_tracks_history_decays_sigma_and_converges_on_sphere() {
    let mut engine = configured_sphere_engine();
    engine.set_pop_size(40);
    engine.set_no_parents(5);
    engine.set_mutation_strength(2.0);
    engine.config.fixed_seed_enabled = true;
    engine.config.random_seed = 99;

    let initial_sigma = engine.effective_mutation_strength();
    for _ in 0..15 {
        engine.step_generation();
    }

    assert_eq!(engine.generation(), 15);
    assert_eq!(engine.best_history().len(), 15);
    assert_eq!(engine.mean_history().len(), 15);
    assert!(engine.effective_mutation_strength() < initial_sigma);

    let best = engine.best_organism().expect("best organism exists");
    assert!(best.z <= engine.best_history()[0]);
    assert!(
        best.z < 1.0,
        "Expected Sphere best fitness < 1.0 after 15 generations, got {}",
        best.z
    );
}

#[test]
fn population_best_organism_reset_and_recompute() {
    let f = TestFunctionType::Sphere;
    let mut pop = Population::new(5);
    let o1 = Organism::new(3.0, 4.0, f); // z = 25
    let o2 = Organism::new(1.0, 1.0, f); // z = 2
    pop.set_best_organism(&o1);
    assert!((pop.best_organism().unwrap().z - 25.0).abs() < 1e-6);
    pop.set_best_organism(&o2);
    assert!((pop.best_organism().unwrap().z - 2.0).abs() < 1e-6);

    let mut engine = configured_sphere_engine();
    engine.step();
    engine.step();
    engine.reset();
    assert_eq!(engine.current_organisms().len(), 20);

    engine.set_function(TestFunctionType::Rastrigin);
    assert!(engine.best_organism().is_some());
}

#[test]
fn fixed_seed_produces_reproducible_runs_and_exports_csv() {
    let temp = tempdir().unwrap();
    let mut engine = configured_sphere_engine();
    engine.config.fixed_seed_enabled = true;
    engine.config.random_seed = 12345;
    engine.config.recombination_mode = RecombinationMode::Intermediate;
    engine.set_adaptation_mode(AdaptationMode::Rechenberg1Fifth);

    for _ in 0..8 {
        engine.step_generation();
    }
    let run1_best = engine.best_organism().unwrap().clone();
    assert!(!engine.best_trajectory().is_empty());
    assert_eq!(engine.history_records().len(), 8);

    let csv_path = temp.path().join("run.csv");
    engine.export_history_csv(&csv_path).unwrap();
    let content = fs::read_to_string(&csv_path).unwrap();
    let lines: Vec<&str> = content.lines().collect();
    assert!(lines.len() >= 10); // comment + header + 8 generations
    assert!(lines[1].starts_with("generation,best_x,best_y,best_z"));

    // Repeat with same seed and verify identical result
    engine.clear();
    for _ in 0..8 {
        engine.step_generation();
    }
    let run2_best = engine.best_organism().unwrap();
    assert!((run1_best.x - run2_best.x).abs() < 1e-9);
    assert!((run1_best.y - run2_best.y).abs() < 1e-9);
    assert!((run1_best.z - run2_best.z).abs() < 1e-9);
}

#[test]
fn discrete_recombination_tracks_parent_origins() {
    let mut engine = configured_sphere_engine();
    engine.config.recombination_mode = RecombinationMode::Discrete;
    engine.config.keep_parents = false;
    engine.step_generation();
    engine.step_generation();

    let with_origin = engine
        .current_organisms()
        .iter()
        .filter(|o| o.parent_origin.is_some())
        .count();
    assert_eq!(with_origin, engine.current_organisms().len());
    assert_eq!(engine.lineage_segments().len(), engine.current_organisms().len());
}

#[test]
fn all_eight_functions_evaluate_and_step_cleanly_in_es_engine() {
    for func in TestFunctionType::ALL {
        let mut engine = EsEngine::new(func);
        engine.set_pop_size(30);
        engine.set_no_parents(4);
        engine.config.fixed_seed_enabled = true;
        engine.config.random_seed = 42;
        for _ in 0..5 {
            engine.step_generation();
        }
        let best = engine.best_organism().expect("best organism");
        assert!(best.z.is_finite(), "Non-finite fitness on {func}");
        assert_eq!(engine.generation(), 5);
    }
}

// ============================================================================
// PointKDTree Spatial Index (ported from PointKDTreeTest.java)
// ============================================================================

#[test]
fn kd_tree_insert_search_range_and_delete() {
    let mut tree = PointKdTree::new();
    assert!(tree.is_empty());

    let p1 = Point3D::with_style(-5.0, -5.0, 50.0, RgbColor::BLACK, 6.0);
    let p2 = Point3D::with_style(0.0, 0.0, 0.0, RgbColor::PINK, 8.0);
    let p3 = Point3D::with_style(4.0, 3.0, 25.0, RgbColor::GRAY, 5.0);
    let p4 = Point3D::with_style(20.0, 20.0, 800.0, RgbColor::ORANGE, 6.0);

    tree.insert(p1.clone());
    tree.insert(p2.clone());
    tree.insert(p3.clone());
    tree.insert(p4);
    assert_eq!(tree.len(), 4);

    assert_eq!(tree.search(0.0, 0.0), Some(&p2));
    assert_eq!(tree.search(99.0, 99.0), None);

    let in_box = tree.range(-6.0, -6.0, 5.0, 5.0);
    assert_eq!(in_box.len(), 3);
    assert!(in_box.contains(&&p1));
    assert!(in_box.contains(&&p2));
    assert!(in_box.contains(&&p3));

    assert!(tree.delete_point(&p2));
    assert_eq!(tree.len(), 3);
    assert_eq!(tree.search(0.0, 0.0), None);

    tree.delete_coords(4.0, 3.0);
    assert_eq!(tree.len(), 2);

    tree.clear();
    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
}

#[test]
fn kd_tree_handles_duplicate_coordinates_safely() {
    let mut tree = PointKdTree::new();
    let first = Point3D::with_style(1.0, 2.0, 5.0, RgbColor::BLACK, 6.0);
    let second = Point3D::with_style(1.0, 2.0, 5.0, RgbColor::PINK, 8.0);

    tree.insert(first.clone());
    tree.insert(second.clone());
    assert_eq!(tree.len(), 2);
    assert!(tree.search(1.0, 2.0).is_some());
    assert_eq!(tree.search_all(1.0, 2.0).len(), 2);
    assert_eq!(tree.range(0.0, 0.0, 5.0, 5.0).len(), 2);

    assert!(tree.delete_point(&first));
    assert_eq!(tree.len(), 1);
    assert_eq!(tree.search(1.0, 2.0), Some(&second));
}

// ============================================================================
// Surface Plotter, Overlays, Offscreen Export & Chart (ported from SurfacePlotterSmokeTest.java)
// ============================================================================

#[test]
fn surface_model_plots_all_modes_and_exports_png_and_svg() {
    let temp = tempdir().unwrap();

    let mut model = SurfaceModel::new(5.0, 12);
    model.recompute(TestFunctionType::Sphere);
    assert!(model.is_data_available());
    assert_eq!(model.vertices().len(), 13 * 13);

    let mut overlays = SurfaceOverlays::default();
    let pt = Point3D::with_style(1.0, 2.0, 5.0, RgbColor::MAGENTA, 7.0);
    overlays.points.insert(pt.clone());
    assert!(overlays.points.set_color(1.0, 2.0, RgbColor::PINK));
    assert!(!overlays.points.set_color(999.0, 999.0, RgbColor::ORANGE)); // missing point safe
    overlays.trajectory = vec![
        Point3D::new(3.0, 3.0, 18.0),
        Point3D::new(1.0, 1.0, 2.0),
        Point3D::new(0.1, 0.1, 0.02),
    ];
    overlays.optimum_markers = vec![Point3D::new(0.0, 0.0, 0.0)];
    overlays.show_lineage = true;
    overlays.lineage_segments = vec![(Point3D::new(2.0, 2.0, 8.0), pt.clone())];

    let projector = Projector::default();

    // Render all 4 plot modes & all color modes without panicking
    for plot_type in PlotType::ALL {
        model.options.plot_type = plot_type;
        for color_mode in PlotColor::ALL {
            model.options.plot_color = color_mode;
            let scene = build_scene(&model, &projector, &overlays, "Sphere", 400.0, 300.0);
            assert!(!scene.commands.is_empty());
        }
    }

    // Export PNG & SVG in default 3D Surface Spectrum mode
    model.options.plot_type = PlotType::Surface;
    model.options.plot_color = PlotColor::Spectrum;
    let scene = build_scene(&model, &projector, &overlays, "Sphere", 480.0, 360.0);

    let png_path = temp.path().join("surface-test.png");
    export_png(&scene, &png_path).unwrap();
    assert!(png_path.exists());
    assert!(fs::metadata(&png_path).unwrap().len() > 0);

    let svg_path = temp.path().join("surface-test.svg");
    export_svg(&scene, &svg_path).unwrap();
    assert!(svg_path.exists());
    let svg_content = fs::read_to_string(&svg_path).unwrap();
    assert!(svg_content.contains("<svg"));
    assert!(svg_content.contains("</svg>"));

    overlays.points.delete_point(&pt);
    overlays.points.clear();
    assert!(overlays.points.is_empty());
}

#[test]
fn fitness_chart_handles_empty_linear_log_and_negative_series() {
    assert!(compute_chart_layout(&[], &[], false, 280.0, 180.0).is_none());

    let best = vec![42.0, 18.5, 4.2, 0.35, 0.02];
    let mean = vec![80.0, 45.0, 15.0, 4.1, 1.2];
    let linear = compute_chart_layout(&best, &mean, false, 280.0, 180.0).unwrap();
    assert_eq!(linear.best_points.len(), 5);
    assert_eq!(linear.mean_points.len(), 5);

    let log_pos = compute_chart_layout(&best, &mean, true, 280.0, 180.0).unwrap();
    assert_eq!(log_pos.best_points.len(), 5);

    // Negative fitness series (e.g., Styblinski-Tang) in log mode must produce finite coordinates
    let neg_best = vec![-10.0, -45.0, -72.0, -78.3];
    let neg_mean = vec![5.0, -20.0, -55.0, -70.0];
    let log_neg = compute_chart_layout(&neg_best, &neg_mean, true, 280.0, 180.0).unwrap();
    for &(x, y) in log_neg
        .best_points
        .iter()
        .chain(log_neg.mean_points.iter())
    {
        assert!(x.is_finite() && y.is_finite());
    }
}

#[test]
fn gui_renders_all_eight_functions_and_evaluates_es_without_panicking() {
    let ctx = egui::Context::default();
    let mut app = EsVisApp::new(AppLaunchOptions {
        initial_function: Some(TestFunctionType::Griewangk),
        auto_run_generations: 6,
        fixed_seed: Some(42),
        screenshot_path: None,
    });

    for func in TestFunctionType::ALL {
        app.select_function(func);
        assert_eq!(app.engine().function(), func);
        assert!(app.engine().best_organism().is_some());

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 840.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(raw_input, |ctx| {
            app.render_ui(ctx);
        });
        assert!(!output.shapes.is_empty(), "Expected rendered GUI shapes for {func}");
    }
}
