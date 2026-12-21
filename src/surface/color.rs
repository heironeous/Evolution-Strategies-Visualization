use crate::spatial::RgbColor;
use crate::surface::model::PlotType;

/// Available surface shading and color-mapping modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotColor {
    Spectrum,
    DualShade,
    Grayscale,
    Fog,
    Opaque,
}

impl PlotColor {
    pub const ALL: [PlotColor; 5] = [
        PlotColor::Spectrum,
        PlotColor::DualShade,
        PlotColor::Grayscale,
        PlotColor::Fog,
        PlotColor::Opaque,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Spectrum => "Spectrum",
            Self::DualShade => "Dual Shade",
            Self::Grayscale => "Grayscale",
            Self::Fog => "Fog",
            Self::Opaque => "Hidden Surface",
        }
    }

    /// Maps a normalized elevation `z_norm` in `[0.0, 1.0]` to an RGB polygon color.
    pub fn polygon_color(self, plot_type: PlotType, z_norm: f32) -> RgbColor {
        let z = z_norm.clamp(0.0, 1.0);
        let effective = match (plot_type, self) {
            (PlotType::Contour | PlotType::Density, PlotColor::Opaque) => PlotColor::DualShade,
            (_, mode) => mode,
        };

        const RED_H: f32 = 0.941_896;
        const RED_S: f32 = 0.751_724_1;
        const RED_B: f32 = 0.568_627_5;

        match effective {
            Self::Spectrum => {
                // Blue at low z (0.6666) -> cyan -> green -> yellow -> red at high z (0.0)
                let hue = (1.0 - z) * 0.6666;
                hsb_to_rgb(hue, 0.92, 0.96)
            }
            Self::DualShade => {
                let bright = 0.40 + z * 0.60;
                hsb_to_rgb(RED_H, RED_S, bright)
            }
            Self::Grayscale => {
                let v = 0.15 + z * 0.80;
                hsb_to_rgb(0.0, 0.0, v)
            }
            Self::Fog => hsb_to_rgb(RED_H, z, RED_B.max(0.75)),
            Self::Opaque => hsb_to_rgb(RED_H, 0.10, 0.96),
        }
    }
}

/// Converts HSB/HSV values in `[0.0, 1.0]` to an [`RgbColor`].
pub fn hsb_to_rgb(h: f32, s: f32, b: f32) -> RgbColor {
    let h = h.rem_euclid(1.0);
    let s = s.clamp(0.0, 1.0);
    let v = b.clamp(0.0, 1.0);

    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);

    let (r, g, bl) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };

    RgbColor::rgb(
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (bl * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}
