//! Per-axis display parameters.
//!
//! Linear major ticks follow QwtPlot3D `LinearAutoScaler` ({1,2,5}×10^n), so
//! host-formatted labels (SI `k` / fixed decimals) land on the same nice values
//! as the Qwt waterfall path.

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
    /// Requested major *interval* count (Qwt `Axis::setMajors` parity).
    /// Actual tick count after 1-2-5 autoscale may differ (`intervals + 1`).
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

fn practically_zero(a: f64, b: f64) -> bool {
    if b == 0.0 {
        a.abs() <= f64::MIN_POSITIVE
    } else {
        (a - b).abs() <= a.abs().min(b.abs()) * f64::EPSILON
    }
}

/// Largest {1,2,5}×10^n mantissa ≤ |x| (Qwt `floorExt` with mantissi 1,2,5).
fn floor_125(x: f64) -> (f64, i32) {
    const MANTISSI: [f64; 3] = [1.0, 2.0, 5.0];
    if x == 0.0 {
        return (0.0, 0);
    }
    let sign = if x > 0.0 { 1.0 } else { -1.0 };
    let lx = x.abs().log10();
    let mut exponent = lx.floor() as i32;
    let mut fr = 10f64.powf(lx - f64::from(exponent));
    if fr >= 10.0 {
        fr = 1.0;
        exponent += 1;
    } else {
        for i in (0..MANTISSI.len()).rev() {
            if fr >= MANTISSI[i] {
                fr = MANTISSI[i];
                break;
            }
        }
    }
    (sign * fr, exponent)
}

fn anchor_value(start: f64, m: f64, n: i32) -> f64 {
    let step = m * 10f64.powi(n);
    step * (start / step).ceil()
}

fn segments(
    start: f64,
    stop: f64,
    anchor: f64,
    m: f64,
    n: i32,
) -> (i32, i32, i32) {
    let val = m * 10f64.powi(n);
    let r_intervals = ((stop - anchor) / val).floor() as i32;
    let l_intervals = ((anchor - start) / val).floor() as i32;
    (l_intervals, r_intervals, r_intervals + l_intervals)
}

/// Qwt `LinearAutoScaler::execute` — returns `(auto_start, auto_stop, intervals)`.
pub fn linear_autoscale(start: f64, stop: f64, ivals: u32) -> (f64, f64, u32) {
    let (mut start, mut stop) = if start > stop {
        (stop, start)
    } else {
        (start, stop)
    };
    let mut intervals = ivals.max(1);

    let delta = stop - start;
    if practically_zero(delta, 0.0) {
        return (start, stop, intervals);
    }

    let (mut c, mut n) = floor_125(delta);
    let mut anchor = anchor_value(start, c, n);
    let (mut l_ival, mut r_ival, mut ival) = segments(start, stop, anchor, c, n);

    if ival >= intervals as i32 {
        let a = anchor - f64::from(l_ival) * c * 10f64.powi(n);
        let b = anchor + f64::from(r_ival) * c * 10f64.powi(n);
        return (a, b, ival.max(1) as u32);
    }

    loop {
        let prev_c = c;
        let prev_n = n;
        let prev_anchor = anchor;
        let prev_ival = ival;
        let prev_l = l_ival;
        let prev_r = r_ival;

        if c as i32 == 1 {
            c = 5.0;
            n -= 1;
        } else if (c as i32) == 5 {
            c = 2.0;
        } else {
            // 2 → 1
            c = 1.0;
        }

        anchor = anchor_value(start, c, n);
        let seg = segments(start, stop, anchor, c, n);
        l_ival = seg.0;
        r_ival = seg.1;
        ival = seg.2;

        let prev_diff = intervals as i32 - prev_ival;
        let actual_diff = ival - intervals as i32;

        if prev_diff >= 0 && actual_diff >= 0 {
            if prev_diff < actual_diff {
                c = prev_c;
                n = prev_n;
                anchor = prev_anchor;
                ival = prev_ival;
                l_ival = prev_l;
                r_ival = prev_r;
            }
            start = anchor - f64::from(l_ival) * c * 10f64.powi(n);
            stop = anchor + f64::from(r_ival) * c * 10f64.powi(n);
            intervals = ival.max(1) as u32;
            break;
        }
    }
    (start, stop, intervals)
}

/// Sample major tick positions in `[min, max]`.
///
/// For linear scales, `majors` is the requested interval count (Qwt parity);
/// returned length is `actual_intervals + 1` on the autoscaled sub-range.
pub fn major_ticks(min: f64, max: f64, majors: u32, log_scale: bool) -> Vec<f64> {
    if log_scale {
        let n = majors.max(2);
        let lo = if min > 0.0 {
            min.ln()
        } else {
            (max.max(1e-12) * 1e-6).ln()
        };
        let hi = if max > 0.0 { max.ln() } else { lo + 1.0 };
        return (0..n)
            .map(|i| {
                let t = i as f64 / (n - 1) as f64;
                (lo + (hi - lo) * t).exp()
            })
            .collect();
    }

    let (a, b, intervals) = linear_autoscale(min, max, majors.max(1));
    if intervals == 0 || practically_zero(b - a, 0.0) {
        return vec![min, max];
    }
    let span = b - a;
    (0..=intervals)
        .map(|i| {
            let t = i as f64 / f64::from(intervals);
            let mut v = a + t * span;
            // Qwt LinearScale::calculate — snap near-zero rounding noise.
            if practically_zero(a, -t * span) {
                v = 0.0;
            }
            v
        })
        .collect()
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

    #[test]
    fn linear_frequency_like_qwt() {
        // Viewport often requests ~12 intervals on 0..12800 Hz → 0,1k,...,12k.
        let t = major_ticks(0.0, 12800.0, 12, false);
        assert!(t.len() >= 2);
        assert!((t[0] - 0.0).abs() < 1e-9);
        let step = t[1] - t[0];
        assert!((step - 1000.0).abs() < 1e-6, "step={step}, ticks={t:?}");
        for w in t.windows(2) {
            assert!((w[1] - w[0] - step).abs() < 1e-6);
        }
        assert!(t.last().copied().unwrap() <= 12800.0 + 1e-6);
    }

    #[test]
    fn linear_time_fixed_thousands() {
        let t = major_ticks(0.0, 4096.0, 4, false);
        assert!(t.len() >= 2);
        // Nice 1-2-5 steps inside the hull.
        let step = t[1] - t[0];
        assert!(step > 0.0);
        let mant = step / 10f64.powi(step.log10().floor() as i32);
        assert!(
            (mant - 1.0).abs() < 1e-6 || (mant - 2.0).abs() < 1e-6 || (mant - 5.0).abs() < 1e-6,
            "step={step}"
        );
    }
}
