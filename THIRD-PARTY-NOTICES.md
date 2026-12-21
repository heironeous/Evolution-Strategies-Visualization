# Third-Party Notices

This project builds upon the following open-source software and Rust crates:

---

## 1. Original Project & 3D Surface Plotter Heritage

- **Evolution Strategies Visualization (Original Java Version)**: Originally developed at ETH Zurich (CHAB / ModLab).
- **Surface Plotter Projection & Color Concepts**: The 3D perspective camera (`src/surface/projector.rs`) and HSB surface color models (`src/surface/color.rs`) are inspired by the Java `surfaceplotter` library originally written by Yanto Suryono (1996–2001) and adapted by Eric Aro (`net.ericaro:surfaceplotter:2.0.1`), licensed under the GNU Lesser General Public License (LGPL), version 2.1 or later.

---

## 2. Rust Crate Dependencies (`Cargo.toml`)

| Crate | Purpose | License |
| :--- | :--- | :--- |
| [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) | Native cross-platform desktop windowing, immediate-mode GUI, and GPU-accelerated 2D/3D mesh rendering | MIT OR Apache-2.0 |
| [`rand`](https://crates.io/crates/rand) | Seedable and OS-entropy pseudorandom number generation (`StdRng`) | MIT OR Apache-2.0 |
| [`rfd`](https://crates.io/crates/rfd) | Native OS file save dialogs for PNG, SVG, and CSV export | MIT |
| [`image`](https://crates.io/crates/image) | PNG image encoding for GUI screenshot capture | MIT OR Apache-2.0 |
| [`tiny-skia`](https://crates.io/crates/tiny-skia) | Pure-Rust anti-aliased 2D software rasterizer used for offscreen PNG plot export | BSD-3-Clause |
| [`tempfile`](https://crates.io/crates/tempfile) *(dev-dependency)* | Temporary directories for PNG, SVG, and CSV export tests | MIT OR Apache-2.0 |

Full transitive dependency versions are recorded in `Cargo.lock`.
