# Evolution Strategies Visualization

An interactive Java Swing desktop application for visualizing **Evolution Strategies (ES)** optimization on classic two-dimensional mathematical benchmark landscapes rendered in 3D.

Originally developed at ETH Zurich (CHAB / ModLab), this repository has been modernized to build and run locally as a self-contained executable JAR on current Java LTS releases (Java 21 / Java 25) using Apache Maven and the Maven Wrapper.

---

## Features

- **Unified 3D & 2D Surface Plotter**: Instant toolbar switching between **3D Surface**, **3D Wireframe**, **2D Contour**, and **2D Density** views—with accurate organism, trajectory, lineage, and global optimum overlays in both 3D and 2D modes.
- **Play / Pause, Stepping & Keyboard Shortcuts**: Continuously animate optimization (**Slow / Normal / Fast**), step a full generation (**Step Gen** / `→`), step individual ES phases (**Step Phase** / `S`), toggle Play/Pause (`Space`), reset (`R`), or reset the 3D camera (**Reset Cam**).
- **Rich Evolution Strategies Engine**: Configure population size ($\lambda$), parent count ($\mu$), initial $\sigma$, **Selection** (**Elitist**, **Roulette Wheel**, **Tournament $k=3$**), **Recombination** (**None**, **Intermediate Centroid**, **Discrete**), **$\sigma$ Adaptation** (**Rechenberg 1/5th Success Rule**, **Exponential Decay**, **Fixed**), $(\mu + \lambda)$ parent retention, **XY Bounds Clamping**, and **Fixed Random Seed** for reproducible experiments.
- **Visual Overlays**: Toggle **Best Path** trajectory trail, **Global Optimum** gold crosshair markers, **Parent→Child Lineage** mutation vectors, **Previous Gen** archive, and coordinate labels.
- **Live Telemetry & Log/Linear Convergence Chart**: Displays Generation, Next Phase, Active $\sigma$, Mutation Success Rate (%), Best $z$ & $(x, y)$, Mean $z$, and a convergence chart with **Log Y Scale** support.
- **Eight Classic Optimization Benchmarks**: **Griewangk**, **Rastrigin**, **Rosenbrock**, **Schaffer**, **Sphere**, **Ackley**, **Himmelblau**, and **Styblinski-Tang**, with live formula display and recommended XY bounds.
- **One-Click PNG, SVG & CSV Export**: Export plots with overlays as PNG or Apache Batik SVG, and export full per-generation telemetry to CSV.
- **Self-Contained Local Executable JAR**: Packages all runtime dependencies into a single runnable JAR via `maven-shade-plugin`.

---

## Prerequisites

- **Java 21 or newer** (JDK 21 LTS or JDK 25 LTS recommended — verified on Eclipse Temurin JDK 25 LTS).
- **No separate Maven installation required**: The included Maven Wrapper (`mvnw` / `mvnw.cmd`) automatically downloads and uses Apache Maven 3.9.9.

Verify your Java installation:

```bash
java -version
```

---

## Quick Start

### Windows PowerShell Helper (`build.ps1`)

Use the included PowerShell script to build and launch the application in one command (it automatically locates JDK 21+ if not yet on `PATH`):

```powershell
# Build executable JAR and launch the application
.\build.ps1

# Build only (skip tests with -SkipTests)
.\build.ps1 build

# Run the packaged JAR (builds first if missing)
.\build.ps1 run

# Run unit tests, generate Javadoc, or clean build artifacts
.\build.ps1 test
.\build.ps1 javadoc
.\build.ps1 clean
```

> **Note:** If PowerShell script execution is restricted on your system, run:
> `powershell -ExecutionPolicy Bypass -File .\build.ps1`

### 1. Build the Executable JAR (Maven Wrapper)

**Windows (PowerShell / CMD):**
```powershell
.\mvnw.cmd clean package
```

**macOS / Linux:**
```bash
./mvnw clean package
```

This compiles the code, runs the JUnit 5 test suite, and produces the runnable fat JAR at:
```text
target/evolution-strategies-visualization-1.0.0.jar
```

### 2. Run Locally

```bash
java -jar target/evolution-strategies-visualization-1.0.0.jar
```

Alternatively, launch directly via Maven without manually invoking `java -jar`:

```powershell
# Windows
.\mvnw.cmd compile exec:java

# macOS / Linux
./mvnw compile exec:java
```

---

## User Guide

### Toolbar Controls

| Control | Description |
| :--- | :--- |
| **Initialize / Reset** | Creates a new random initial population within the current XY bounds (switches label to **Reset** after initialization). |
| **Play / Pause** + **Speed** | Continuously steps generations at **Slow (600 ms)**, **Normal (250 ms)**, or **Fast (80 ms)**. |
| **Step Gen** | Runs one complete generation cycle (`Sort → Select → Repopulate → Sort`) in a single click. |
| **Step Phase** | Advances the ES state machine by one individual phase (`INITIALIZE → SORT → SELECT → REPOPULATE → …`). |
| **Clear** | Clears all organisms, trajectory, convergence history, and resets the ES engine. |
| **View** | Switches immediately between **3D Surface**, **3D Wireframe**, **2D Contour**, and **2D Density**. |
| **Reset Cam** | Resets 3D rotation, elevation, zoom, and pan to default camera settings. |
| **Plot Options** | Toggles the 3D surface rendering configuration sidebar (shortcut: `F2`). |
| **Export PNG / SVG / CSV** | Saves the plot + overlays as `.png`/`.svg`, or exports per-generation metrics to `.csv`. |

### Overlay Toggles & Keyboard Shortcuts

- **Overlays**: Toggle **Previous Gen**, **Best Path** (emerald trajectory), **Global Optimum** (gold diamond crosshair), **Parent→Child Lineage** (mutation vectors), and **Coordinates**.
- **Keyboard Shortcuts**: `Space` (Play/Pause), `→` (Step Gen), `S` (Step Phase), `R` (Reset), `F2` (Plot Options).

### Organism Color Legend

| Color | Meaning |
| :--- | :--- |
| **Gold Diamond** | True theoretical global minimum(a) of the active benchmark |
| **Green (largest)** | Best organism found so far (connected by the emerald **Best Path**) |
| **Pink** | Selected parent organisms |
| **Black** | Current generation organisms |
| **Gray** | Previous generation organisms |
| **Magenta** | Organisms selected in the **Population Inspector** list |

### 3D Plot Navigation

- **Left-drag**: Rotate and adjust elevation angle
- **Shift + Left-drag** or **Mouse Wheel**: Zoom in / out
- **Ctrl + Left-drag**: Pan the 3D plot
- **F2** or **Double-click** on the surface: Toggle the advanced surface configuration sidebar (plot type: 3D Surface / 3D Wireframe / 2D Contour / 2D Density; color modes: Spectrum, Gray Scale, Dual Shade, Fog, Hidden Surface; box/grid/mesh options)

### Bottom Controls

- **Functions**: Radio buttons to switch between the 5 benchmark functions.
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

## Testing & API Documentation

Run the unit test suite:
```bash
./mvnw test
```

Run a full verification build (compile, test, package shaded JAR):
```bash
./mvnw clean verify
```

Generate HTML Javadoc under `target/reports/apidocs/` (or `target/site/apidocs/`):
```bash
./mvnw javadoc:javadoc
```

---

## Project Structure

```text
.
├── pom.xml                                        # Maven build configuration
├── build.ps1                                      # PowerShell build & run helper script
├── mvnw / mvnw.cmd                                # Maven Wrapper scripts
├── .mvn/wrapper/maven-wrapper.properties          # Maven 3.9.9 wrapper config
├── src/
│   ├── main/
│   │   ├── java/
│   │   │   ├── ch/eth/chab/modlab/esvis/          # Application packages (main, control, es, function, gui, utils)
│   │   │   └── net/ericaro/surfaceplotter/        # Vendored & customized 3D surface plotter + Point3D/PointKDTree
│   │   └── resources/
│   │       └── net/ericaro/surfaceplotter/        # Swing UI ResourceBundle .properties files
│   └── test/
│       └── java/                                  # JUnit 5 unit & smoke tests
├── ARCHITECTURE.md                                # Architecture, state machine, and rendering details
├── CHANGELOG.md                                   # Modernization & change history
├── CONTRIBUTING.md                                # Developer guide & extension instructions
└── THIRD-PARTY-NOTICES.md                         # Third-party library licenses and attributions
```

---

## Further Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — System design, ES state machine, and 3D plotting internals
- [CHANGELOG.md](CHANGELOG.md) — Modernization notes (Java 7 → Java 21+, library replacements, bug fixes)
- [CONTRIBUTING.md](CONTRIBUTING.md) — Development workflow and guidelines
- [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) — Open-source attributions and license information
