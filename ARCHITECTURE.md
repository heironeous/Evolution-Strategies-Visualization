# Architecture Overview

This document describes the module layout, control flow, Evolution Strategies state machine, and unified 3D/2D rendering subsystem of the Rust **Evolution Strategies Visualization** application.

---

## High-Level Component Architecture

```mermaid
flowchart TD
    Main["main.rs (eframe Entry Point & CLI)"] --> App["gui::app::EsVisApp (eframe::App)"]
    App --> Engine["es::engine::EsEngine (ES State Machine)"]
    App --> Chart["gui::chart (Linear & Log Y Convergence Chart)"]
    App --> SurfaceModel["surface::model::SurfaceModel (Grid & Options)"]
    App --> Projector["surface::projector::Projector (3D Camera)"]
    Engine --> Population["es::population::Population"]
    Engine --> Rng["rng::EsRng (Uniform & Box-Muller Gaussian)"]
    Population --> Organism["es::organism::Organism"]
    Organism --> Functions["functions::TestFunctionType (8 Benchmarks)"]
    SurfaceModel --> Functions
    App --> Renderer["surface::renderer::build_scene -> PlotScene"]
    Renderer --> KdTree["spatial::PointKdTree (2D Spatial Index)"]
    Renderer --> EguiMesh["render_to_egui (Batched GPU Mesh & Painter)"]
    Renderer --> PngExport["export_png (tiny-skia Offscreen Rasterizer)"]
    Renderer --> SvgExport["export_svg (Pure-Rust UTF-8 SVG Writer)"]
```

---

## Module Breakdown

### Core Engine & Math (`src/`)

| Module | Key Types | Responsibility |
| :--- | :--- | :--- |
| `main` | `main`, `parse_cli_args` | Parses optional CLI flags (`--function`, `--generations`, `--seed`, `--screenshot`) and launches the native `eframe` window in light mode. |
| `lib` | `es_vis` | Exposes all modules as a reusable library crate so tests can exercise every subsystem in parallel with zero global mutable state. |
| `rng` | `EsRng` | Wraps `rand::rngs::StdRng` for OS-entropy or fixed-seed reproducible runs, providing uniform and cached Box-Muller Gaussian sampling. |
| `functions` | `TestFunctionType`, `ZBoundsTracker` | Evaluates all 8 benchmark functions (`Griewangk`, `Rastrigin`, `Rosenbrock`, `Schaffer`, `Sphere`, `Ackley`, `Himmelblau`, `StyblinskiTang`), provides formula/optimum/recommended-bound/global-minima metadata, and tracks finite surface Z-bounds (including all-negative ranges). |
| `spatial` | `RgbColor`, `Point3D`, `PointKdTree` | Shared RGBA color type, styled 3D point model, and self-contained 2D KD-Tree spatial index supporting range queries, exact lookup, duplicate `(x, y)` coordinates, color updates, and deletion. |
| `es::organism` | `Organism`, `PointType` | Candidate solution ordered by ascending fitness `z = f(x, y)` with `PointType` (`Previous`, `Current`, `Parent`, `Best`) colors/radii, optional `parent_origin` for lineage vectors, and clamped/unclamped mutation helpers. |
| `es::population` | `Population` | Manages `organisms`, `parents`, capped `prev_organisms` archive (`600`), and `best`; implements sorting, elitist / roulette-wheel / tournament (`k=3`) selection, none / intermediate centroid / discrete recombination, Gaussian mutation, and per-generation mutation success rate tracking. |
| `es::engine` | `EsEngine`, `EsConfig`, `EsState`, `SelectionMode`, `RecombinationMode`, `AdaptationMode`, `GenerationRecord`, `DomainBounds` | Owns the 4-state ES lifecycle, hyperparameters, adaptive $\sigma$ control (**Rechenberg 1/5th Success Rule**, **Exponential Decay**, **Fixed**), convergence & trajectory history (capped at `500`), and UTF-8 CSV telemetry export. |

### 3D/2D Surface Plotter & Export (`src/surface/`)

| Module | Key Types / Functions | Responsibility |
| :--- | :--- | :--- |
| `surface::projector` | `Projector` | 3D perspective camera projecting normalized `[-10, 10]^3` coordinates to 2D screen space with camera depth, interactive rotation, elevation, zoom, pan, and `reset_view()`. |
| `surface::color` | `PlotColor`, `hsb_to_rgb` | Surface color models (`Spectrum`, `DualShade`, `Grayscale`, `Fog`, `Opaque`) with HSB-to-RGB conversion. |
| `surface::model` | `SurfaceModel`, `SurfaceOptions`, `PlotType`, `SurfaceVertex` | Evaluates and caches the `(calc_divisions + 1)^2` function grid, auto-scales Z bounds, and holds plot configuration flags. |
| `surface::renderer` | `PlotScene`, `DrawCmd`, `SurfaceOverlays`, `build_scene`, `render_to_egui`, `export_png`, `export_svg` | Builds a renderer-agnostic vector `PlotScene` for 3D Surface, 3D Wireframe, 2D Contour (marching squares), and 2D Density modes with unified overlay projection; renders interactively via batched `egui::Mesh` GPU triangles and exports identical PNG (`tiny-skia`) and SVG files. |

### Desktop GUI (`src/gui/`)

| Module | Key Types / Functions | Responsibility |
| :--- | :--- | :--- |
| `gui::chart` | `ChartSeriesLayout`, `compute_chart_layout`, `draw_fitness_chart` | Plots Best and Mean fitness convergence across generations with linear and logarithmic (`Log Y Scale`) axes, auto-shifting negative/zero minima safely. |
| `gui::app` | `EsVisApp`, `AppLaunchOptions`, `SpeedPreset` | Builds the full desktop layout: toolbar & overlay bar (`Top`), ranked `Population Inspector` (`Left`), interactive 3D/2D canvas (`Center`), scrollable ES Parameters / Live Telemetry / Convergence Chart (`Right`), toggleable `Surface Options` panel, and benchmark selector + sliders (`Bottom`). |

---

## Evolution Strategies State Machine

Each press of **Step Phase** (`S`) advances `EsEngine` by one state transition, while **Step Gen** (`Right Arrow`) or **Play** (`Space`) completes a full generation cycle and leaves organisms sorted:

```mermaid
stateDiagram-v2
    [*] --> Initialize
    Initialize --> Sort: Generate random population in XY bounds
    Sort --> Select: Sort organisms by ascending fitness z
    Select --> Repopulate: Select parents (Elitist, Roulette Wheel, or Tournament k=3)
    Repopulate --> Sort: Archive previous gen, retain parents if mu+lambda, recombine & mutate
    Sort --> Initialize: Reset / Clear
    Select --> Initialize: Reset / Clear
    Repopulate --> Initialize: Reset / Clear
```

### Selection, Recombination & $\sigma$ Adaptation

- **Selection**:
  - **Elitist (`SelectionMode::Elitist`)**: Selects the top $\mu$ lowest-$z$ organisms.
  - **Roulette Wheel (`SelectionMode::RouletteWheel`)**: Inverse-fitness sampling with automatic positive shifting when $\min(z) \le 0$.
  - **Tournament (`SelectionMode::Tournament`)**: $k = 3$ random-subset tournaments without replacement.
- **Recombination**:
  - **None**: Round-robin asexual cloning from selected parents.
  - **Intermediate (Centroid)**: Global centroid $(\bar{x}, \bar{y})$ of selected parents.
  - **Discrete (Coordinate)**: Picks $x$ and $y$ independently from randomly chosen parents.
- **$\sigma$ Adaptation**:
  - **Rechenberg 1/5th Rule**: Increases $\sigma$ by $1/0.85$ when $> 20\%$ of mutations improve fitness, and shrinks $\sigma$ by $0.85$ when $< 20\%$ improve (clamped to `[0.005, 50.0]`).
  - **Exponential Decay**: Multiplies $\sigma$ by `0.94` each generation.
  - **Fixed $\sigma$**: Keeps $\sigma$ constant.

---

## Unified 3D/2D Rendering & Export Pipeline

1. **Painter's Algorithm 3D Triangulation**: In 3D Surface and Wireframe modes, `build_scene` sorts every grid quad back-to-front by perspective depth and splits each quad into two guaranteed-convex triangles.
2. **Batched GPU Mesh Rendering**: `render_to_egui` batches consecutive filled triangles into `egui::Mesh` buffers, avoiding CPU polygon-feathering miter artifacts on edge-on facets while maintaining smooth interactive rotation even at high grid resolutions (`Detail Level = 150`).
3. **Unified Overlay Projection**: `project_world_point` maps world `(x, y, z)` coordinates seamlessly onto either the 3D perspective camera or the 2D contour/density viewport rectangle, rendering Parent -> Child lineage vectors, the emerald Best Path polyline, size-ordered KD-Tree organism markers, and gold diamond Global Optimum crosshairs identically across interactive rendering, PNG export, and SVG export.
