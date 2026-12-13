//! Column-major 4x4 matrices (OpenGL layout).

/// 4x4 matrix, column-major `m[col * 4 + row]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    /// Elements.
    pub m: [f64; 16],
}

impl Mat4 {
    /// Identity.
    pub const fn identity() -> Self {
        Self {
            m: [
                1.0, 0.0, 0.0, 0.0, //
                0.0, 1.0, 0.0, 0.0, //
                0.0, 0.0, 1.0, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    /// Zero matrix.
    pub const fn zero() -> Self {
        Self { m: [0.0; 16] }
    }

    /// As f32 array for GPU upload.
    pub fn to_f32_array(self) -> [f32; 16] {
        let mut out = [0.0f32; 16];
        for i in 0..16 {
            out[i] = self.m[i] as f32;
        }
        out
    }

    /// Translation.
    pub fn translate(x: f64, y: f64, z: f64) -> Self {
        let mut r = Self::identity();
        r.m[12] = x;
        r.m[13] = y;
        r.m[14] = z;
        r
    }

    /// Non-uniform scale.
    pub fn scale(x: f64, y: f64, z: f64) -> Self {
        let mut r = Self::identity();
        r.m[0] = x;
        r.m[5] = y;
        r.m[10] = z;
        r
    }

    /// Rotation about X (degrees).
    pub fn rotate_x(deg: f64) -> Self {
        let t = deg.to_radians();
        let (s, c) = (t.sin(), t.cos());
        let mut r = Self::identity();
        r.m[5] = c;
        r.m[6] = s;
        r.m[9] = -s;
        r.m[10] = c;
        r
    }

    /// Rotation about Y (degrees).
    pub fn rotate_y(deg: f64) -> Self {
        let t = deg.to_radians();
        let (s, c) = (t.sin(), t.cos());
        let mut r = Self::identity();
        r.m[0] = c;
        r.m[2] = -s;
        r.m[8] = s;
        r.m[10] = c;
        r
    }

    /// Rotation about Z (degrees).
    pub fn rotate_z(deg: f64) -> Self {
        let t = deg.to_radians();
        let (s, c) = (t.sin(), t.cos());
        let mut r = Self::identity();
        r.m[0] = c;
        r.m[1] = s;
        r.m[4] = -s;
        r.m[5] = c;
        r
    }

    /// Orthographic projection.
    pub fn ortho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64) -> Self {
        let mut m = Self::zero();
        m.m[0] = 2.0 / (r - l);
        m.m[5] = 2.0 / (t - b);
        m.m[10] = -2.0 / (f - n);
        m.m[12] = -(r + l) / (r - l);
        m.m[13] = -(t + b) / (t - b);
        m.m[14] = -(f + n) / (f - n);
        m.m[15] = 1.0;
        m
    }

    /// Frustum projection.
    pub fn frustum(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64) -> Self {
        let mut m = Self::zero();
        m.m[0] = (2.0 * n) / (r - l);
        m.m[5] = (2.0 * n) / (t - b);
        m.m[8] = (r + l) / (r - l);
        m.m[9] = (t + b) / (t - b);
        m.m[10] = -(f + n) / (f - n);
        m.m[11] = -1.0;
        m.m[14] = -(2.0 * f * n) / (f - n);
        m
    }

    /// Matrix multiply `self * rhs` (column vectors).
    pub fn mul(self, rhs: Self) -> Self {
        let mut out = Self::zero();
        for col in 0..4 {
            for row in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += self.m[k * 4 + row] * rhs.m[col * 4 + k];
                }
                out.m[col * 4 + row] = s;
            }
        }
        out
    }

    /// Transform point (w=1).
    pub fn transform_point(self, x: f64, y: f64, z: f64) -> (f64, f64, f64, f64) {
        let x2 = self.m[0] * x + self.m[4] * y + self.m[8] * z + self.m[12];
        let y2 = self.m[1] * x + self.m[5] * y + self.m[9] * z + self.m[13];
        let z2 = self.m[2] * x + self.m[6] * y + self.m[10] * z + self.m[14];
        let w2 = self.m[3] * x + self.m[7] * y + self.m[11] * z + self.m[15];
        (x2, y2, z2, w2)
    }

    /// Invert a general 4×4. Returns `None` if singular.
    pub fn try_inverse(self) -> Option<Self> {
        let m = &self.m;
        let mut inv = [0.0f64; 16];

        inv[0] = m[5] * m[10] * m[15] - m[5] * m[11] * m[14] - m[9] * m[6] * m[15]
            + m[9] * m[7] * m[14]
            + m[13] * m[6] * m[11]
            - m[13] * m[7] * m[10];
        inv[4] = -m[4] * m[10] * m[15] + m[4] * m[11] * m[14] + m[8] * m[6] * m[15]
            - m[8] * m[7] * m[14]
            - m[12] * m[6] * m[11]
            + m[12] * m[7] * m[10];
        inv[8] = m[4] * m[9] * m[15] - m[4] * m[11] * m[13] - m[8] * m[5] * m[15]
            + m[8] * m[7] * m[13]
            + m[12] * m[5] * m[11]
            - m[12] * m[7] * m[9];
        inv[12] = -m[4] * m[9] * m[14] + m[4] * m[10] * m[13] + m[8] * m[5] * m[14]
            - m[8] * m[6] * m[13]
            - m[12] * m[5] * m[10]
            + m[12] * m[6] * m[9];
        inv[1] = -m[1] * m[10] * m[15] + m[1] * m[11] * m[14] + m[9] * m[2] * m[15]
            - m[9] * m[3] * m[14]
            - m[13] * m[2] * m[11]
            + m[13] * m[3] * m[10];
        inv[5] = m[0] * m[10] * m[15] - m[0] * m[11] * m[14] - m[8] * m[2] * m[15]
            + m[8] * m[3] * m[14]
            + m[12] * m[2] * m[11]
            - m[12] * m[3] * m[10];
        inv[9] = -m[0] * m[9] * m[15] + m[0] * m[11] * m[13] + m[8] * m[1] * m[15]
            - m[8] * m[3] * m[13]
            - m[12] * m[1] * m[11]
            + m[12] * m[3] * m[9];
        inv[13] = m[0] * m[9] * m[14] - m[0] * m[10] * m[13] - m[8] * m[1] * m[14]
            + m[8] * m[2] * m[13]
            + m[12] * m[1] * m[10]
            - m[12] * m[2] * m[9];
        inv[2] = m[1] * m[6] * m[15] - m[1] * m[7] * m[14] - m[5] * m[2] * m[15]
            + m[5] * m[3] * m[14]
            + m[13] * m[2] * m[7]
            - m[13] * m[3] * m[6];
        inv[6] = -m[0] * m[6] * m[15] + m[0] * m[7] * m[14] + m[4] * m[2] * m[15]
            - m[4] * m[3] * m[14]
            - m[12] * m[2] * m[7]
            + m[12] * m[3] * m[6];
        inv[10] = m[0] * m[5] * m[15] - m[0] * m[7] * m[13] - m[4] * m[1] * m[15]
            + m[4] * m[3] * m[13]
            + m[12] * m[1] * m[7]
            - m[12] * m[3] * m[5];
        inv[14] = -m[0] * m[5] * m[14] + m[0] * m[6] * m[13] + m[4] * m[1] * m[14]
            - m[4] * m[2] * m[13]
            - m[12] * m[1] * m[6]
            + m[12] * m[2] * m[5];
        inv[3] = -m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11]
            - m[5] * m[3] * m[10]
            - m[9] * m[2] * m[7]
            + m[9] * m[3] * m[6];
        inv[7] = m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11]
            + m[4] * m[3] * m[10]
            + m[8] * m[2] * m[7]
            - m[8] * m[3] * m[6];
        inv[11] = -m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11]
            - m[4] * m[3] * m[9]
            - m[8] * m[1] * m[7]
            + m[8] * m[3] * m[5];
        inv[15] = m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10]
            + m[4] * m[2] * m[9]
            + m[8] * m[1] * m[6]
            - m[8] * m[2] * m[5];

        let det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12];
        if det.abs() < 1e-18 {
            return None;
        }
        let inv_det = 1.0 / det;
        for v in &mut inv {
            *v *= inv_det;
        }
        Some(Self { m: inv })
    }
}

impl std::ops::Mul for Mat4 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Mat4::mul(self, rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_point() {
        let (x, y, z, w) = Mat4::identity().transform_point(1.0, 2.0, 3.0);
        assert!((x - 1.0).abs() < 1e-12);
        assert!((y - 2.0).abs() < 1e-12);
        assert!((z - 3.0).abs() < 1e-12);
        assert!((w - 1.0).abs() < 1e-12);
    }

    #[test]
    fn translate_then_scale() {
        let m = Mat4::scale(2.0, 2.0, 2.0) * Mat4::translate(1.0, 0.0, 0.0);
        let (x, y, z, w) = m.transform_point(1.0, 0.0, 0.0);
        assert!((x - 4.0).abs() < 1e-12);
        assert!((y).abs() < 1e-12);
        assert!((z).abs() < 1e-12);
        assert!((w - 1.0).abs() < 1e-12);
    }
}
