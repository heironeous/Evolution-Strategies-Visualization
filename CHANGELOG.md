# Changelog

All notable changes to **Evolution Strategies Visualization** are documented in this file.

## [1.2.0] - 2026-12-21

### Algorithm, Visualization & UX Enhancements
- **Unified 2D & 3D Projection in `JSurface`**: Fixed organism and overlay projection in **2D Contour** and **2D Density** modes (`contourConvertX`/`contourConvertY`), and added a 1-click **View** switcher (`3D Surface`, `3D Wireframe`, `2D Contour`, `2D Density`) plus **Reset Cam** button in the toolbar.
- **Recombination & Rechenberg's 1/5th Success Rule**: Added **Intermediate (Centroid)** and **Discrete** recombination modes plus **Rechenberg 1/5th Rule** adaptive $\sigma$ control (with live **Success Rate %** telemetry), alongside Exponential Decay and Fixed $\sigma$.
- **Rich Visual Overlays**: Added toggleable **Best Path** (emerald best-so-far trajectory polyline), **Global Optimum** gold diamond crosshairs at exact benchmark minima, and **Parent→Child Lineage** mutation vectors.
- **Log-Scale Convergence Chart**: Added a **Log Y Scale** toggle to `FitnessChartPanel` with automatic positive shifting for functions with zero or negative minima.
- **Reproducible Seeded Runs & CSV Export**: Added optional **Fixed Seed** controls in the ES Parameters panel (`Tools.setSeed`) and **Export CSV** (`ESControl.exportHistoryCsv`) for exporting per-generation metrics.
- **Styblinski-Tang Benchmark & Keyboard Shortcuts**: Added the negative-minimum **Styblinski-Tang** benchmark (8 benchmarks total) and keyboard shortcuts (`Space`, `→`, `S`, `R`, `F2`).

## [1.1.0] - 2026-12-21

### Features & UX Improvements
- **Auto-Play & Stepping**: Added **Play / Pause** animation with selectable speeds (**Slow / Normal / Fast**), plus **Step Gen** (full generation in one click) alongside **Step Phase**.
- **Interactive ES Parameter Panel**: Exposed live controls in the right sidebar for Population Size ($\lambda$), Parents ($\mu$), Mutation Strength ($\sigma$), Selection Strategy (**Elitist**, **Roulette Wheel**, **Tournament**), **Keep Parents ($\mu + \lambda$)**, **Adaptive $\sigma$ Decay**, and **Clamp Offspring to Bounds**.
- **Live Telemetry & Convergence Chart**: Added real-time Generation, Phase, Active $\sigma$, Best $z$, Best $(x, y)$, Mean $z$, and a custom anti-aliased `FitnessChartPanel` plotting Best vs. Mean fitness over generations.
- **Additional Benchmark Functions**: Added **Ackley** and **Himmelblau** (7 benchmarks total), along with per-function recommended XY bounds and live formula/global-minimum display.
- **Toolbar Export & Plot Controls**: Added **Export PNG**, **Export SVG**, **Plot Options** sidebar toggle, and **Show Coords** toggle directly to the toolbar; exported PNG/SVG files now include rendered organisms.
- **Visual Polish**: Enabled native system Look & Feel, anti-aliased 3D surface rendering, crisp outlined organism markers sorted by priority (`Best` highlighted in green on top), and a ranked `Population Inspector` with color-coded status dots and legend.

### Engine & Rendering Fixes
- Fixed organism aliasing bug in `Population.repopulate()` by cloning archived and retained organisms and capping `prevOrganisms` history to prevent unbounded memory growth during long runs.
- Fixed `JSurface.plotPoint()` linear coordinate projection for general `[xmin, xmax] x [ymin, ymax]` domains and removed redundant per-quad `plotPoints()` calls inside `plotArea()` for noticeably smoother 3D rotation.
- Fixed `TestFunctionControl.maxValue` initialization (`-Float.MAX_VALUE` instead of `Float.MIN_VALUE`) and separated non-tracking `evaluate()` from surface-bound-tracking `compute()`.
- Made slider dragging responsive by updating live numeric labels immediately and replotting on release (`!getValueIsAdjusting()`).

## [1.0.0] - 2026-12-21

### Build System & Modernization
- Migrated from a legacy Eclipse JavaSE-1.7 project (`.project`, `.classpath`, `src/`, `bin/`, `lib/`) to a standard **Apache Maven** layout (`pom.xml`, `src/main/java`, `src/main/resources`, `src/test/java`).
- Added **Apache Maven Wrapper** (`mvnw`, `mvnw.cmd`, `.mvn/wrapper/maven-wrapper.properties`) pinned to Maven `3.9.9` so builds work out of the box without a global Maven installation.
- Configured compilation targeting **Java 21** (`<maven.compiler.release>21</maven.compiler.release>`) with `-Xlint:deprecation` and `-Xlint:unchecked`, verified on **Eclipse Temurin JDK 25 LTS** with zero compiler warnings.
- Added `maven-shade-plugin` to produce a self-contained runnable uber-JAR (`target/evolution-strategies-visualization-1.0.0.jar`), plus `exec-maven-plugin` and `maven-javadoc-plugin`.

### Dependencies & Library Audit
- **Restored missing `net.ericaro.surfaceplotter` 2.0.1 files**: Restored the missing upstream classes (`DefaultSurfaceModel`, `Mapper`, `BeanProperty`, `ModelBindedBeanProperty`, `ModelSource`, `ColorModel`, `LineAccumulator`, `Projector`, `SurfaceColor`, `SurfaceVertex`) and Swing UI resource bundles (`JSurfacePanel.properties`, `VerticalConfigurationPanel.properties`) required to compile and run the vendored plotter.
- **Replaced legacy JavaML bundle**: Removed `lib/javaml/` (6 unmanaged legacy JARs: `javaml-0.1.7.jar`, `ajt-2.9.jar`, `commons-math-1.2.jar`, `Jama-1.0.2.jar`, `libsvm.jar`, `weka.jar`), of which only `KDTree` was ever imported. Replaced it with a clean, self-contained pure-Java 2D KD-Tree (`net.ericaro.surfaceplotter.point.PointKDTree`).
- **Restored & updated Apache Batik**: Replaced missing `.classpath` references to `lib/batik/*.jar` with Maven Central dependency `org.apache.xmlgraphics:batik-svggen:1.19` so `JSurface.doExportSVG` compiles and runs cleanly.
- **Removed obsolete classes**: Removed unused `JSurfaceApplet.java` (extended deprecated-for-removal/removed `javax.swing.JApplet`) and unused duplicate `net.ericaro.surfaceplotter.AbstractSurfaceModel.java`.

### Code Fixes & Improvements
- Launched Swing GUI initialization on the Event Dispatch Thread (`SwingUtilities.invokeLater`) in `Main`, and fixed an EDT self-deadlock in `DefaultSurfaceModel.plot()` where `SwingWorker.done()` called `get()` before `FutureTask` completed when invoked synchronously via `.run()` on the EDT. Also reset `z1Min`/`z1Max`/`z2Min`/`z2Max` at the start of each `plot()`.
- Replaced deprecated APIs (`new Integer(...)`, `JComponent.setNextFocusableComponent`, `Container.layout()`).
- Fixed `GUIControl.clearShownPoints()` and the **Reset** button handler so stale organisms and list entries are properly cleared.
- Fixed `JSurface.setModel()` listener unregistration bug (`this.model` instead of `model`) and guarded `setPointColor()` against missing coordinates and `plotPoint()` against zero division when `zmax == zmin`.
- Fixed resource leak in `JSurface.doExportSVG()` using try-with-resources and `StandardCharsets.UTF_8`, and removed a stray debug `System.out.println`.
- Guarded `Population.setBestOrganism()`, `elitistSelection()`, and `rouletteWheelSelection()` against null `best`, bounds mismatches, and zero/non-positive fitness values.

### Testing & Documentation
- Added a **JUnit 5** test suite covering all 5 benchmark functions, ES lifecycle & selection, `PointKDTree`, resource bundle loading, offscreen surface rendering, and SVG export.
- Added `README.md`, `ARCHITECTURE.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `THIRD-PARTY-NOTICES.md`, and `.gitignore`.
