//! Camera / OROS view matrices (ported from legacy Plot3D::applyDataViewMatrices).

use crate::{Hull, Mat4, Triple};

/// Camera / object view parameters (Euler + scale + zoom).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewParams {
    /// Rotation around X (degrees).
    pub x_rot: f64,
    /// Rotation around Y (degrees).
    pub y_rot: f64,
    /// Rotation around Z (degrees).
    pub z_rot: f64,
    /// Object shift X.
    pub x_shift: f64,
    /// Object shift Y.
    pub y_shift: f64,
    /// Object shift Z.
    pub z_shift: f64,
    /// Relative viewport shift X [-1..1].
    pub x_vp_shift: f64,
    /// Relative viewport shift Y [-1..1].
    pub y_vp_shift: f64,
    /// Scale X.
    pub x_scale: f64,
    /// Scale Y.
    pub y_scale: f64,
    /// Scale Z.
    pub z_scale: f64,
    /// Zoom factor.
    pub zoom: f64,
    /// Orthographic when true.
    pub ortho: bool,
}

impl Default for ViewParams {
    fn default() -> Self {
        Self {
            x_rot: 30.0,
            y_rot: 0.0,
            z_rot: 45.0,
            x_shift: 0.0,
            y_shift: 0.0,
            z_shift: 0.0,
            x_vp_shift: 0.0,
            y_vp_shift: 0.0,
            x_scale: 1.0,
            y_scale: 1.0,
            z_scale: 1.0,
            zoom: 1.0,
            ortho: true,
        }
    }
}

/// OROS-style isometric face-wall parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrosView {
    /// When true, use face-wall projection instead of free Euler orbit.
    pub face_wall: bool,
    /// Horizontal depth-line skew in degrees.
    pub depth_skew_deg: f64,
    /// Floor open vs back wall.
    pub floor_open: f64,
    /// Z wall height scale.
    pub wall_height: f64,
}

impl Default for OrosView {
    fn default() -> Self {
        Self {
            face_wall: false,
            depth_skew_deg: 35.0,
            floor_open: 0.35,
            wall_height: 1.0,
        }
    }
}

/// Widget pixel viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Device pixel ratio.
    pub dpi_scale: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            width: 1,
            height: 1,
            dpi_scale: 1.0,
        }
    }
}

/// Model-view and projection matching legacy QwtPlot3D.
#[derive(Debug, Clone, Copy)]
pub struct ViewProjection {
    /// Model-view matrix.
    pub modelview: Mat4,
    /// Projection matrix (includes eye translate / VP shift as in legacy).
    pub projection: Mat4,
    /// Hull used.
    pub hull: Hull,
    /// Radius used for frustum.
    pub radius: f64,
}

/// Build MV + P from hull + view + OROS (legacy-compatible order).
pub fn build_view_projection(hull: Hull, view: &ViewParams, oros: &OrosView) -> ViewProjection {
    let center = if hull.is_valid() {
        hull.center()
    } else {
        Triple::zero()
    };
    let radius = if hull.is_valid() {
        let r = hull.radius();
        if r < 1e-12 {
            1.0
        } else {
            r
        }
    } else {
        1.0
    };

    // Modelview: matches glRotate*/glScale/glTranslate post-multiply order.
    let mv = if oros.face_wall {
        let th = oros.depth_skew_deg.to_radians();
        let shx = th.sin();
        let shy = oros.floor_open;
        let wall_h = oros.wall_height;
        // Exact memory layout of legacy GLdouble shear[16].
        let shear = Mat4 {
            m: [
                1.0, 0.0, 0.0, 0.0, //
                shx, 1.0, shy, 0.0, //
                0.0, 0.0, wall_h, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        };
        Mat4::rotate_x(-90.0)
            * shear
            * Mat4::scale(
                view.zoom * view.x_scale,
                view.zoom * view.y_scale,
                view.zoom * view.z_scale,
            )
            * Mat4::translate(
                view.x_shift - center.x,
                view.y_shift - center.y,
                view.z_shift - center.z,
            )
    } else {
        Mat4::rotate_x(view.x_rot - 90.0)
            * Mat4::rotate_y(view.y_rot)
            * Mat4::rotate_z(view.z_rot)
            * Mat4::scale(
                view.zoom * view.x_scale,
                view.zoom * view.y_scale,
                view.zoom * view.z_scale,
            )
            * Mat4::translate(
                view.x_shift - center.x,
                view.y_shift - center.y,
                view.z_shift - center.z,
            )
    };

    // Projection: legacy does glFrustum/Ortho then glTranslate on the projection matrix
    // → M = P * T_eye (column vectors).
    let valid = hull.is_valid()
        && (hull.min.x != hull.max.x || hull.min.y != hull.max.y || hull.min.z != hull.max.z);
    let base = if valid {
        if oros.face_wall {
            Mat4::frustum(-radius, radius, -radius, radius, 3.0 * radius, 400.0 * radius)
        } else if view.ortho {
            Mat4::ortho(-radius, radius, -radius, radius, 0.0, 40.0 * radius)
        } else {
            Mat4::frustum(-radius, radius, -radius, radius, 5.0 * radius, 400.0 * radius)
        }
    } else if oros.face_wall {
        Mat4::frustum(-1.0, 1.0, -1.0, 1.0, 6.0, 100.0)
    } else if view.ortho {
        Mat4::ortho(-1.0, 1.0, -1.0, 1.0, 10.0, 100.0)
    } else {
        Mat4::frustum(-1.0, 1.0, -1.0, 1.0, 10.0, 100.0)
    };

    let eye_z = if oros.face_wall {
        -4.5 * radius
    } else {
        -7.0 * radius
    };
    let proj = base
        * Mat4::translate(
            view.x_vp_shift * 2.0 * radius,
            view.y_vp_shift * 2.0 * radius,
            eye_z,
        );

    ViewProjection {
        modelview: mv,
        projection: proj,
        hull,
        radius,
    }
}

/// Map world point to widget pixels (Qt origin top-left). Returns None if behind camera.
pub fn map_world_to_widget(
    world: Triple,
    hull: Hull,
    view: &ViewParams,
    oros: &OrosView,
    viewport: Viewport,
) -> Option<(f64, f64)> {
    let vp = build_view_projection(hull, view, oros);
    let mvp = vp.projection * vp.modelview;
    let (x, y, z, w) = mvp.transform_point(world.x, world.y, world.z);
    if w.abs() < 1e-12 {
        return None;
    }
    let ndc_x = x / w;
    let ndc_y = y / w;
    let _ndc_z = z / w;
    let width = viewport.width.max(1) as f64;
    let height = viewport.height.max(1) as f64;
    // NDC [-1,1] → window; GL y up → Qt y down
    let win_x = (ndc_x * 0.5 + 0.5) * width;
    let win_y_gl = (ndc_y * 0.5 + 0.5) * height;
    let win_y = height - 1.0 - win_y_gl;
    Some((win_x, win_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oros_and_euler_produce_finite_matrices() {
        let hull = Hull {
            min: Triple::new(0.0, 0.0, 0.0),
            max: Triple::new(1.0, 1.0, 1.0),
        };
        let view = ViewParams::default();
        let mut oros = OrosView::default();
        let a = build_view_projection(hull, &view, &oros);
        assert!(a.modelview.m.iter().all(|v| v.is_finite()));
        oros.face_wall = true;
        let b = build_view_projection(hull, &view, &oros);
        assert!(b.projection.m.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn map_center_near_widget_middle() {
        let hull = Hull {
            min: Triple::new(-1.0, -1.0, -1.0),
            max: Triple::new(1.0, 1.0, 1.0),
        };
        let view = ViewParams {
            x_rot: 0.0,
            y_rot: 0.0,
            z_rot: 0.0,
            ortho: true,
            ..ViewParams::default()
        };
        let oros = OrosView {
            face_wall: false,
            ..OrosView::default()
        };
        let vp = Viewport {
            width: 200,
            height: 100,
            dpi_scale: 1.0,
        };
        let (x, y) = map_world_to_widget(hull.center(), hull, &view, &oros, vp).unwrap();
        assert!(x > 50.0 && x < 150.0, "x={x}");
        assert!(y > 20.0 && y < 80.0, "y={y}");
    }
}
