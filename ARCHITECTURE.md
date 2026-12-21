# Architecture Overview

This document describes the package layout, control flow, Evolution Strategies state machine, and 3D rendering subsystem of **Evolution Strategies Visualization**.

---

## High-Level Component Architecture

```mermaid
flowchart TD
    Main["Main (EDT Entry Point)"] --> Control["Control (Application Facade)"]
    Control --> GUIControl["GUIControl (Swing JFrame & Controls)"]
    Control --> ESControl["ESControl (ES State Machine)"]
    ESControl --> Population["Population (Selection & Repopulation)"]
    Population --> Organism["Organism extends Point3D"]
    Population --> Tools["Tools (Uniform & Gaussian RNG)"]
    Organism --> TestFunctionControl["TestFunctionControl (5 Benchmark Functions)"]
    GUIControl --> TestFunctionControl
    GUIControl --> JSurfacePanel["JSurfacePanel + DefaultSurfaceModel"]
    JSurfacePanel --> JSurface["JSurface (3D Renderer)"]
    JSurface --> PointKDTree["PointKDTree (2D Spatial Index)"]
    JSurface --> Batik["Apache Batik SVGGraphics2D (SVG Export)"]
```

---

## Package Breakdown

### Application Packages (`ch.eth.chab.modlab.esvis`)

| Package | Class | Responsibility |
| :--- | :--- | :--- |
| `main` | `Main` | Launches `Control.initialize()` on the Swing Event Dispatch Thread (`SwingUtilities.invokeLater`). |
| `control` | `Control` | Coordinates actions between `GUIControl` and `ESControl` (`initialize`, `popInitialize`, `step`, `clear`, `reset`). |
| `es` | `ESControl` | Static controller holding ES hyperparameters (`popSize`, `noParents`, `mutationStrength`, `selectionMode`, `recombinationMode`, `adaptationMode`, `keepParents`, `clampToBounds`, `fixedSeed`), generation counters, trajectory & CSV history records, and the 4-state execution cycle. |
| `es` | `Population` | Manages `organisms` (current), `parents`, `prevOrganisms` (capped archive), and `best` organism; implements sorting, elitist / roulette-wheel / tournament selection, none / intermediate / discrete recombination, Gaussian mutation with optional bounds clamping, and per-generation mutation success rate tracking. |
| `es` | `Organism` | Extends `Point3D` and implements `Comparable<Organism>` (ordered by ascending `z`). Evaluates its own `z` via `TestFunctionControl.evaluate(...)`, tracks optional parent origin for lineage rendering, and maps `PointType` (`BEST`, `PARENT`, `CURRENT`, `PREVIOUS`) to display colors and marker sizes. |
| `function` | `TestFunctionControl` | Evaluates the active `TestFunctionType` (`Griewangk`, `Rastrigin`, `Rosenbrock`, `Schaffer`, `Sphere`, `Ackley`, `Himmelblau`, `StyblinskiTang`), provides formula/optimum/recommended-bound/global-minima metadata, and tracks surface Z-bounds. |
| `gui` | `GUIControl` | Builds the `JFrame` with native system Look & Feel: toolbar with Play/Pause, 3D/2D View switcher & PNG/SVG/CSV Export + overlay bar (`NORTH`), ranked `Population Inspector` (`WEST`), `JSurfacePanel` (`CENTER`), scrollable ES Parameters + Live Telemetry + Convergence Chart (`EAST`), and function selector + sliders (`SOUTH`). |
| `gui` | `FitnessChartPanel` | Anti-aliased Swing `JPanel` plotting Best and Mean fitness convergence curves across generations with both Linear and Logarithmic (`Log Y`) scaling. |
| `utils` | `Tools` | Shared RNG utility supporting both non-deterministic and reproducible fixed-seed experiments. |

### Vendored 3D Surface Plotter (`net.ericaro.surfaceplotter`)

The application embeds and customizes `net.ericaro:surfaceplotter:2.0.1` so `JSurface` can overlay `Point3D` organisms directly on top of the projected 3D surface:

| Subpackage | Key Classes | Role |
| :--- | :--- | :--- |
| `surfaceplotter` | `JSurfacePanel`, `DefaultSurfaceModel`, `Mapper` | Swing surface plot panel, asynchronous/synchronous vertex grid calculation, and function mapping interface. |
| `surfaceplotter.point` | `Point3D`, `PointKDTree` | Custom 3D point model and lightweight pure-Java 2D KD-Tree spatial index supporting range queries, exact lookup, duplicate coordinates, and deletion. |
| `surfaceplotter.surface` | `JSurface`, `AbstractSurfaceModel`, `SurfaceModel`, `Projector`, `SurfaceVertex`, `ColorModel`, `ColorModelSet`, `SurfaceColor`, `LineAccumulator`, `VerticalConfigurationPanel` | Core 3D projection, painter's algorithm surface/wireframe/contour/density rendering, point overlay rendering, PNG/SVG export, and sidebar configuration UI. |
| `surfaceplotter.beans` | `BeanProperty`, `ModelBindedBeanProperty`, `ModelSource`, `JBindedCheckBox`, `JBindedRadioButton`, `JEnumComboBox`, `JGridBagScrollPane`, `JScrollablePanel`, `JPlotColorComboBox`, `JPlotTypeComboBox` | JavaBeans property-binding Swing widgets powering `VerticalConfigurationPanel`. |

Resource bundles live under `src/main/resources/`:
- `net/ericaro/surfaceplotter/JSurfacePanel.properties`
- `net/ericaro/surfaceplotter/surface/VerticalConfigurationPanel.properties`

---

## Evolution Strategies State Machine

Each press of **Step Process** advances `ESControl` by one state transition, allowing users to inspect each phase visually on the 3D landscape:

```mermaid
stateDiagram-v2
    [*] --> INITIALIZE
    INITIALIZE --> SORT: Generate random population in XY bounds
    SORT --> SELECT: Sort organisms by ascending fitness z
    SELECT --> REPOPULATE: Select parents (elitist or roulette-wheel)
    REPOPULATE --> SORT: Archive previous gen, optionally keep parents, mutate offspring
    SORT --> INITIALIZE: Reset / Clear
    SELECT --> INITIALIZE: Reset / Clear
    REPOPULATE --> INITIALIZE: Reset / Clear
```

### Selection Modes

- **Elitist Selection** (`SelectionMode.ELITIST`, default): Selects the top `noParents` lowest-`z` organisms after sorting.
- **Roulette-Wheel Selection** (`SelectionMode.ROULETTE_WHEEL`): Assigns inverse-fitness selection probabilities (with safe positive shifting when `z <= 0`) and samples `noParents` parents probabilistically.
- **Tournament Selection** (`SelectionMode.TOURNAMENT`): Runs `k = 3` random-subset tournaments without replacement to pick `noParents` parents.

### Repopulation

1. Existing `organisms` and `parents` are archived into `prevOrganisms` (`PointType.PREVIOUS`, gray).
2. If `keepParents` is enabled (`true` by default), parents are retained in the new generation.
3. `popSize` new offspring are generated round-robin from `parents` by adding independent Gaussian perturbations $\mathcal{N}(0, \sigma^2)$ (where $\sigma =$ `mutationStrength`) to both $x$ and $y$, then recomputing $z = f(x, y)$.

---

## 3D & 2D Point Rendering, Overlays & Spatial Index

- `JSurface` maintains a `PointKDTree` indexing all active `Point3D` / `Organism` objects by `(x, y)`.
- `JSurface.projectWorldPoint(x, y, z)` unifies projection across all four plot modes:
  - **3D Surface / 3D Wireframe**: projects normalized coordinates into 3D perspective via `Projector`.
  - **2D Contour / 2D Density**: maps normalized $(x, y)$ directly onto the 2D contour rectangle via `contourConvertX`/`contourConvertY`.
- Renders layered overlays on top of the surface (and in exported PNG/SVG files): parent→child lineage lines, emerald **Best Path** trajectory polyline, size-ordered outlined organism markers, and gold diamond **Global Optimum** crosshairs.
- Replacing the legacy JavaML `KDTree` with `PointKDTree` eliminated six outdated ML/math JARs while adding safe handling of duplicate `(x, y)` coordinates and missing-key color lookups.
