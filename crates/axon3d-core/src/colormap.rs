//! Simple linear colormaps.

/// RGBA color in 0..1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorRgba {
    /// Red
    pub r: f32,
    /// Green
    pub g: f32,
    /// Blue
    pub b: f32,
    /// Alpha
    pub a: f32,
}

impl ColorRgba {
    /// Opaque RGB.
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// White.
    pub const fn white() -> Self {
        Self::rgb(1.0, 1.0, 1.0)
    }
}

/// Linear colormap between stops sampled by normalized t in [0,1].
#[derive(Debug, Clone)]
pub struct LinearColormap {
    /// Color stops (at least 2).
    pub stops: Vec<ColorRgba>,
}

impl Default for LinearColormap {
    fn default() -> Self {
        Self::jet_like()
    }
}

impl LinearColormap {
    /// Blue → cyan → green → yellow → red.
    pub fn jet_like() -> Self {
        Self {
            stops: vec![
                ColorRgba::rgb(0.0, 0.0, 0.5),
                ColorRgba::rgb(0.0, 0.0, 1.0),
                ColorRgba::rgb(0.0, 1.0, 1.0),
                ColorRgba::rgb(0.0, 1.0, 0.0),
                ColorRgba::rgb(1.0, 1.0, 0.0),
                ColorRgba::rgb(1.0, 0.0, 0.0),
                ColorRgba::rgb(0.5, 0.0, 0.0),
            ],
        }
    }

    /// Map value in [min,max] to RGBA.
    pub fn map(&self, value: f64, min: f64, max: f64) -> ColorRgba {
        let t = if (max - min).abs() < 1e-18 {
            0.5
        } else {
            ((value - min) / (max - min)).clamp(0.0, 1.0)
        };
        self.map_norm(t as f32)
    }

    /// Map normalized t in [0,1].
    pub fn map_norm(&self, t: f32) -> ColorRgba {
        let t = t.clamp(0.0, 1.0);
        let n = self.stops.len();
        if n == 0 {
            return ColorRgba::white();
        }
        if n == 1 {
            return self.stops[0];
        }
        let f = t * (n as f32 - 1.0);
        let i = (f.floor() as usize).min(n - 2);
        let local = f - i as f32;
        let a = self.stops[i];
        let b = self.stops[i + 1];
        ColorRgba {
            r: a.r + (b.r - a.r) * local,
            g: a.g + (b.g - a.g) * local,
            b: a.b + (b.b - a.b) * local,
            a: a.a + (b.a - a.a) * local,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints() {
        let cm = LinearColormap::jet_like();
        let a = cm.map(0.0, 0.0, 1.0);
        let b = cm.map(1.0, 0.0, 1.0);
        assert!(a.b > 0.4);
        assert!(b.r > 0.4);
    }
}
