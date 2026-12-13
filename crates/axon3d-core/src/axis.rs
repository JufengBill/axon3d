//! Per-axis display parameters.

/// Axis identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum AxisId {
    /// X
    X = 0,
    /// Y
    Y = 1,
    /// Z
    Z = 2,
}

impl AxisId {
    /// From C int.
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::X),
            1 => Some(Self::Y),
            2 => Some(Self::Z),
            _ => None,
        }
    }
}

/// One axis' tick / scale settings.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisParams {
    /// Major tick count hint.
    pub majors: u32,
    /// Logarithmic scale when true.
    pub log_scale: bool,
    /// Optional host-supplied labels (empty → engine default numeric).
    pub tick_labels: Vec<String>,
}

impl Default for AxisParams {
    fn default() -> Self {
        Self {
            majors: 5,
            log_scale: false,
            tick_labels: Vec::new(),
        }
    }
}

/// Format a tick value for default labels.
pub fn format_tick(value: f64, log_scale: bool) -> String {
    if log_scale {
        if value > 0.0 {
            format!("{:.2e}", value)
        } else {
            "0".into()
        }
    } else if value.abs() >= 1e4 || (value != 0.0 && value.abs() < 1e-3) {
        format!("{:.3e}", value)
    } else {
        format!("{:.4}", value)
    }
}

/// Sample major tick positions in [min, max].
pub fn major_ticks(min: f64, max: f64, majors: u32, log_scale: bool) -> Vec<f64> {
    let n = majors.max(2);
    if log_scale {
        let lo = if min > 0.0 { min.ln() } else { (max.max(1e-12) * 1e-6).ln() };
        let hi = if max > 0.0 { max.ln() } else { lo + 1.0 };
        (0..n)
            .map(|i| {
                let t = i as f64 / (n - 1) as f64;
                (lo + (hi - lo) * t).exp()
            })
            .collect()
    } else {
        (0..n)
            .map(|i| {
                let t = i as f64 / (n - 1) as f64;
                min + (max - min) * t
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_ticks_positive() {
        let t = major_ticks(1.0, 1000.0, 4, true);
        assert_eq!(t.len(), 4);
        assert!(t[0] < t[3]);
    }
}
