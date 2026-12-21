# Changelog

All notable changes to **Evolution Strategies Visualization** are documented in this file.

## [2.0.0] - 2026-12-21

### Full Migration to Rust
- **Native Rust Desktop Application**: Migrated the entire project from Java 21 / Swing / Apache Maven to an idiomatic Rust crate (`evolution-strategies-visualization`, library `es_vis`) powered by `eframe` / `egui` (`0.31`), compiling to a fast standalone native executable with zero JVM dependency.
- **Modular, Stateless Core Engine**: Replaced Java static singletons (`ESControl`, `TestFunctionControl`, `Tools`) with clean, parallel-testable Rust structs (`EsEngine`, `EsConfig`, `Population`, `Organism`, `TestFunctionType`, `ZBoundsTracker`, `EsRng`, `PointKdTree`).
- **Unified 3D/2D `PlotScene` Rendering & Export Pipeline**:
  - Ported perspective camera projection (`Projector`), color maps (`Spectrum`, `DualShade`, `Grayscale`, `Fog`, `Opaque`), painter's-algorithm 3D Surface and 3D Wireframe modes, marching-squares 2D Contour plots, 2D Density heatmaps with Z-scale color bars, and unified 3D/2D overlays (Best Path trajectory, Global Optimum gold diamond crosshairs, Parent -> Child lineage vectors, KD-Tree organism markers, and coordinates).
  - Implemented batched GPU triangle mesh rendering (`egui::Mesh`) for smooth high-detail 3D interaction with zero edge-on AA miter artifacts.
  - Replaced Apache Batik with a zero-dependency pure-Rust UTF-8 SVG serializer (`export_svg`) and `tiny-skia` anti-aliased offscreen PNG rasterizer (`export_png`), alongside UTF-8 CSV telemetry export (`export_history_csv`) and native OS Save dialogs (`rfd`).
- **Interactive Desktop GUI & CLI Support**:
  - Full feature parity in `EsVisApp`: toolbar controls, Play/Pause with Slow/Normal/Fast presets, Step Gen, Step Phase, View switcher, Reset Cam, toggleable Plot Options sidebar, overlay checkboxes, keyboard shortcuts (`Space`, `Right Arrow`, `S`, `R`, `F2`), ranked `Population Inspector` with Magenta selection highlighting, ES Parameters, Live Telemetry, Linear/Log Y `FitnessChart`, all 8 benchmark functions with formula bar, and Detail Level / XY Bounds sliders.
  - Added optional CLI flags (`--function`, `--generations`, `--seed`, `--screenshot`) and generated a high-DPI GUI screenshot (`assets/screenshot.png`) embedded in `README.md`.
- **Testing & Tooling**:
  - Ported and expanded the full test suite to 23 Rust integration tests covering all 8 benchmark functions, ES lifecycle/selection/recombination/adaptation, reproducibility & CSV export, `PointKdTree`, all 4 plot modes x 5 color modes, PNG/SVG export, Linear/Log/negative fitness chart layouts, and headless `egui` GUI rendering across all 8 functions.
  - Replaced Maven build tooling with `Cargo.toml` and an updated Windows PowerShell helper (`build.ps1`) with automatic MSVC Build Tools discovery.

## [1.2.0] - 2026-12-21

### Algorithm, Visualization & UX Enhancements
- **Unified 2D & 3D Projection in `JSurface`**: Fixed organism and overlay projection in **2D Contour** and **2D Density** modes (`contourConvertX`/`contourConvertY`), and added a 1-click **View** switcher (`3D Surface`, `3D Wireframe`, `2D Contour`, `2D Density`) plus **Reset Cam** button in the toolbar.
- **Recombination & Rechenberg's 1/5th Success Rule**: Added **Intermediate (Centroid)** and **Discrete** recombination modes plus **Rechenberg 1/5th Rule** adaptive $\sigma$ control (with live **Success Rate %** telemetry), alongside Exponential Decay and Fixed $\sigma$.
- **Rich Visual Overlays**: Added toggleable **Best Path** (emerald best-so-far trajectory polyline), **Global Optimum** gold diamond crosshairs at exact benchmark minima, and **Parent->Child Lineage** mutation vectors.
- **Log-Scale Convergence Chart**: Added a **Log Y Scale** toggle to `FitnessChartPanel` with automatic positive shifting for functions with zero or negative minima.
- **Reproducible Seeded Runs & CSV Export**: Added optional **Fixed Seed** controls in the ES Parameters panel (`Tools.setSeed`) and **Export CSV** (`ESControl.exportHistoryCsv`) for exporting per-generation metrics.
- **Styblinski-Tang Benchmark & Keyboard Shortcuts**: Added the negative-minimum **Styblinski-Tang** benchmark (8 benchmarks total) and keyboard shortcuts (`Space`, `Right`, `S`, `R`, `F2`).

## [1.1.0] - 2026-12-21

### Features & UX Improvements
- **Auto-Play & Stepping**: Added **Play / Pause** animation with selectable speeds (**Slow / Normal / Fast**), plus **Step Gen** alongside **Step Phase**.
- **Interactive ES Parameter Panel**: Exposed live controls for Population Size ($\lambda$), Parents ($\mu$), Mutation Strength ($\sigma$), Selection Strategy (**Elitist**, **Roulette Wheel**, **Tournament**), **Keep Parents ($\mu + \lambda$)**, **Adaptive $\sigma$ Decay**, and **Clamp Offspring to Bounds**.
- **Live Telemetry & Convergence Chart**: Added real-time telemetry and a custom anti-aliased `FitnessChartPanel`.
- **Additional Benchmark Functions**: Added **Ackley** and **Himmelblau** (7 benchmarks total) with recommended XY bounds and formula display.

## [1.0.0] - 2026-12-21

### Legacy Java Modernization
- Migrated the original ETH Zurich Eclipse JavaSE-1.7 project to Apache Maven / Java 21 LTS, replaced legacy JavaML with a standalone `PointKDTree`, updated Apache Batik, fixed EDT/aliasing bugs, and introduced the initial JUnit 5 test suite.
