pub mod color;
pub mod model;
pub mod projector;
pub mod renderer;

pub use color::PlotColor;
pub use model::{PlotType, SurfaceModel, SurfaceOptions, SurfaceVertex};
pub use projector::Projector;
pub use renderer::{DrawCmd, PlotScene, SurfaceOverlays, build_scene, export_png, export_svg, render_to_egui};
