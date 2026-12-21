# Evolution Strategies Visualization

An interactive **Rust** desktop application (`eframe` / `egui`) for visualizing **Evolution Strategies (ES)** optimization on classic two-dimensional mathematical benchmark landscapes rendered in 3D and 2D.

Originally developed at ETH Zurich (CHAB / ModLab) in Java, this repository has been migrated to idiomatic Rust as a fast, self-contained native desktop executable with GPU-accelerated 3D/2D rendering, full test coverage, and zero JVM runtime requirements.

![Evolution Strategies Visualization GUI](assets/screenshot.png)

---

## Features

- **Unified 3D & 2D Surface Plotter**: Instant toolbar switching between **3D Surface**, **3D Wireframe**, **2D Contour** (marching squares), and **2D Density** views—with accurate organism, trajectory, lineage, and global optimum overlays in both 3D and 2D modes.
- **Play / Pause, Stepping & Keyboard Shortcuts**: Continuously animate optimization (**Slow / Normal / Fast**), step a full generation (**Step Gen** / `Right Arrow`), step individual ES phases (**Step Phase** / `S`), toggle Play/Pause (`Space`), reset (`R`), or reset the 3D camera (**Reset Cam**).
- **Rich Evolution Strategies Engine**: Configure population size ($\lambda$), parent count ($\mu$), initial $\sigma$, **Selection** (**Elitist**, **Roulette Wheel**, **Tournament $k=3$**), **Recombination** (**None**, **Intermediate Centroid**, **Discrete**), **$\sigma$ Adaptation** (**Rechenberg 1/5th Success Rule**, **Exponential Decay**, **Fixed**), $(\mu + \lambda)$ parent retention, **XY Bounds Clamping**, and **Fixed Random Seed** for reproducible experiments.
- **Visual Overlays**: Toggle **Previous Gen** archive, **Best Path** emerald trajectory trail, **Global Optimum** gold diamond crosshairs, **Parent -> Child Lineage** mutation vectors, and coordinate labels.
- **Live Telemetry & Log/Linear Convergence Chart**: Displays Generation, Next Phase, Active $\sigma$, Mutation Success Rate (%), Best $z$ & $(x, y)$, Mean $z$, and an anti-aliased convergence chart with **Log Y Scale** support (including automatic positive shifting for negative-minimum functions).
- **Eight Classic Optimization Benchmarks**: **Griewangk**, **Rastrigin**, **Rosenbrock**, **Schaffer**, **Sphere**, **Ackley**, **Himmelblau**, and **Styblinski-Tang**, with live formula display and recommended XY bounds.
- **One-Click PNG, SVG & CSV Export**: Export plots with overlays as anti-aliased PNG (`tiny-skia`) or pure-Rust UTF-8 SVG vector graphics, and export full per-generation telemetry to CSV.
- **Native Single-Binary Executable**: Compiles to a fast standalone native binary via `cargo build --release`.

---

## Prerequisites

- **Rust toolchain (Cargo + rustc)** — install via [rustup](https://rustup.rs/).
- **Windows**: Visual Studio Build Tools with the *Desktop development with C++* (MSVC linker `link.exe`) workload.
- **macOS / Linux**: Standard system C/OpenGL development libraries required by `eframe`/`winit`.

Verify your Rust installation:

```bash
rustc --version
cargo --version
```

---

## Quick Start

### Windows PowerShell Helper (`build.ps1`)

Use the included PowerShell script to build and launch the application in one command (it automatically locates Visual Studio Build Tools `vcvars64.bat` if `link.exe` is not on `PATH`):

```powershell
# Build release binary and launch the GUI
.\build.ps1

# Build release binary only
.\build.ps1 build

# Launch the compiled binary (builds first if missing)
.\build.ps1 run

# Run unit & integration tests, Clippy lints, rustdoc, or clean
.\build.ps1 test
.\build.ps1 clippy
.\build.ps1 doc
.\build.ps1 clean
```

> **Note:** If PowerShell script execution is restricted on your system, run:
> `powershell -ExecutionPolicy Bypass -File .\build.ps1`

### Direct Cargo Commands (Windows / macOS / Linux)

```bash
# Build and launch the GUI in release mode
cargo run --release

# Run the full test suite
cargo test

# Run Clippy static analysis
cargo clippy --all-targets -- -D warnings

# Generate HTML API documentation
cargo doc --no-deps --open
```

### Optional CLI Arguments

You can pre-configure the initial benchmark, fixed seed, number of generations, or capture a GUI screenshot directly from the command line:

```bash
# Launch on Ackley with seed 42 pre-stepped to generation 16
cargo run --release -- --function ackley --generations 16 --seed 42

# Regenerate the README screenshot from the live GUI window
cargo run --release -- --function ackley --generations 16 --seed 42 --screenshot assets/screenshot.png
```

---

## User Guide

### Toolbar Controls

| Control | Description |
| :--- | :--- |
| **Initialize / Reset** | Creates a new random initial population within the current XY bounds (switches label to **Reset** after initialization). |
| **Play / Pause** + **Speed** | Continuously steps generations at **Slow (600 ms)**, **Normal (250 ms)**, or **Fast (80 ms)**. |
| **Step Gen** | Runs one complete generation cycle (`Sort -> Select -> Repopulate -> Sort`) in a single click. |
| **Step Phase** | Advances the ES state machine by one individual phase (`INITIALIZE -> SORT -> SELECT -> REPOPULATE -> ...`). |
| **Clear** | Clears all organisms, trajectory, convergence history, and resets the ES engine. |
| **View** | Switches immediately between **3D Surface**, **3D Wireframe**, **2D Contour**, and **2D Density**. |
| **Reset Cam** | Resets 3D rotation, elevation, zoom, and pan to default camera settings. |
| **Plot Options** | Toggles the surface rendering options sidebar (shortcut: `F2` or double-click the canvas). |
| **Export PNG / SVG / CSV** | Saves the plot + overlays as `.png`/`.svg`, or exports per-generation metrics to `.csv`. |

### Overlay Toggles & Keyboard Shortcuts

- **Overlays**: Toggle **Previous Gen**, **Best Path** (emerald trajectory), **Global Optimum** (gold diamond crosshair), **Parent -> Child Lineage** (mutation vectors), and **Coordinates**.
- **Keyboard Shortcuts**: `Space` (Play/Pause), `Right Arrow` (Step Gen), `S` (Step Phase), `R` (Reset), `F2` (Plot Options).

### Organism Color Legend

| Color | Meaning |
| :--- | :--- |
| **Gold Diamond** | True theoretical global minimum(a) of the active benchmark |
| **Green (largest)** | Best organism found so far (connected by the emerald **Best Path**) |
| **Pink** | Selected parent organisms |
| **Black** | Current generation organisms |
| **Gray** | Previous generation organisms |
| **Magenta** | Organisms selected in the **Population Inspector** list (click or Ctrl+click) |

### 3D Plot Navigation

- **Left-drag**: Rotate and adjust elevation angle
- **Shift + Left-drag** or **Mouse Wheel**: Zoom in / out
- **Ctrl + Left-drag** (or **Middle / Right-drag**): Pan the 3D plot
- **F2** or **Double-click** on the surface: Toggle the surface options sidebar (plot type, color modes: Spectrum / Dual Shade / Grayscale / Fog / Hidden Surface, bounding box, grids, axis labels, mesh, contour line count)

### Bottom Controls

- **Functions**: Radio buttons to switch between all **8 benchmark functions** (automatically applies each function's recommended XY bounds and re-evaluates any active population).
- **Detail Level**: Adjusts the surface calculation grid resolution (`2` to `150`).
- **XY Bounds**: Adjusts the symmetric plot domain `[-bound, +bound]` on both X and Y axes (`1` to `150`).

---

## Benchmark Test Functions

All functions are minimized (`z = f(x, y)`):

| Function | Formula | Global Minimum | Default Bounds |
| :--- | :--- | :--- | :--- |
| **Griewangk** | $\frac{x^2 + y^2}{4000} - \cos(x)\cos\left(\frac{y}{\sqrt{2}}\right) + 1$ | $f(0, 0) = 0$ | $\pm 25$ |
| **Rastrigin** | $20 + x^2 - 10\cos(2\pi x) + y^2 - 10\cos(2\pi y)$ | $f(0, 0) = 0$ | $\pm 5$ |
| **Rosenbrock** | $100(y - x^2)^2 + (1 - x)^2$ | $f(1, 1) = 0$ | $\pm 3$ |
| **Schaffer** | $0.5 + \frac{\sin^2(x^2 - y^2) - 0.5}{(1 + 0.001(x^2 + y^2))^2}$ | $f(0, 0) = 0$ | $\pm 25$ |
| **Sphere** | $x^2 + y^2$ | $f(0, 0) = 0$ | $\pm 10$ |
| **Ackley** | $-20\exp(-0.2\sqrt{0.5(x^2+y^2)}) - \exp(0.5(\cos 2\pi x + \cos 2\pi y)) + e + 20$ | $f(0, 0) = 0$ | $\pm 10$ |
| **Himmelblau** | $(x^2 + y - 11)^2 + (x + y^2 - 7)^2$ | 4 minima $= 0$, e.g. $(3, 2)$ | $\pm 6$ |
| **Styblinski-Tang** | $0.5\big((x^4 - 16x^2 + 5x) + (y^4 - 16y^2 + 5y)\big)$ | $f(-2.904, -2.904) \approx -78.332$ | $\pm 5$ |

---

## Project Structure

```text
.
├── .github/
│   └── workflows/
│       └── release.yml                # GitHub Actions CI, tagging & Windows EXE release pipeline
├── Cargo.toml                         # Rust crate manifest & dependencies
├── Cargo.lock                         # Locked dependency versions
├── build.ps1                          # Windows PowerShell build, test, lint & run helper
├── assets/
│   └── screenshot.png                 # Native GUI screenshot
├── src/
│   ├── lib.rs                         # Library root exposing core & rendering modules
│   ├── main.rs                        # Desktop application entry point & CLI options
│   ├── rng.rs                         # Reproducible & non-deterministic Uniform/Gaussian RNG
│   ├── functions.rs                   # Eight 2D benchmark functions, metadata & Z-bound tracker
│   ├── spatial.rs                     # RgbColor, Point3D & 2D PointKdTree spatial index
│   ├── es/
│   │   ├── mod.rs
│   │   ├── organism.rs                # Candidate solution, PointType styling & lineage origin
│   │   ├── population.rs              # Selection, recombination, Gaussian mutation & archive
│   │   └── engine.rs                  # ES state machine, sigma adaptation, history & CSV export
│   ├── surface/
│   │   ├── mod.rs
│   │   ├── projector.rs               # 3D perspective camera projection (rotate, zoom, pan)
│   │   ├── color.rs                   # Surface color maps (Spectrum, DualShade, Grayscale, Fog, Opaque)
│   │   ├── model.rs                   # Function grid evaluation & plot configuration
│   │   └── renderer.rs                # Unified PlotScene builder, egui GPU mesh renderer, PNG & SVG export
│   └── gui/
│       ├── mod.rs
│       ├── chart.rs                   # Anti-aliased Best/Mean convergence chart (Linear & Log Y)
│       └── app.rs                     # Main eframe::App desktop interface
├── tests/
│   └── integration_tests.rs           # 23 unit, rendering, export & headless GUI integration tests
├── ARCHITECTURE.md                    # System architecture, ES state machine & rendering pipeline
├── CHANGELOG.md                       # Version history including Rust 2.0.0 migration
├── CONTRIBUTING.md                    # Developer setup & extension guide
└── THIRD-PARTY-NOTICES.md             # Open-source crate licenses and attributions
```

---

## Further Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — System design, ES state machine, and 3D/2D rendering pipeline
- [CHANGELOG.md](CHANGELOG.md) — Version history and Rust migration notes
- [CONTRIBUTING.md](CONTRIBUTING.md) — Development workflow and guidelines
- [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) — Open-source attributions and license information

---

## License

This project is licensed under the **MIT License** — see [LICENSE](LICENSE) for details. Third-party crate licenses and historical attributions are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
