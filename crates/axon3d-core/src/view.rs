//! Camera / face-wall view matrices.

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

/// Isometric face-wall projection parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallView {
    /// When true, use face-wall projection instead of free Euler orbit.
    pub face_wall: bool,
    /// Horizontal depth-line skew in degrees.
    pub depth_skew_deg: f64,
    /// Floor open vs back wall.
    pub floor_open: f64,
    /// Z wall height scale.
    pub wall_height: f64,
}

impl Default for WallView {
    fn default() -> Self {
        Self {
            face_wall: false,
            // Match HY waterfall isometric defaults (same as Qwt setOrosView after framing).
            depth_skew_deg: 1.0,
            floor_open: 0.55,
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

/// Model-view and projection for the plot camera.
#[derive(Debug, Clone, Copy)]
pub struct ViewProjection {
    /// Model-view matrix.
    pub modelview: Mat4,
    /// Projection matrix (includes eye translate / VP shift).
    pub projection: Mat4,
    /// Hull used.
    pub hull: Hull,
    /// Radius used for frustum.
    pub radius: f64,
}

/// Build MV + P from hull + view + face-wall settings.
pub fn build_view_projection(hull: Hull, view: &ViewParams, wall: &WallView) -> ViewProjection {
    let center = if hull.is_valid() {
        hull.center()
    } else {
        Triple::zero()
    };
    // Match QwtPlot3D::applyDataViewMatrices: radius = |(center - beg)| on the
    // *unscaled* hull. setScale then stretches the modelview inside a frustum sized
    // for the raw diagonal (perspective slack ~1.5× at eye), so isometric floor
    // aspect (e.g. 1.6:1) reads taller/deeper instead of being zoomed back out.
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
    let mv = if wall.face_wall {
        let th = wall.depth_skew_deg.to_radians();
        let shx = th.sin();
        let shy = wall.floor_open;
        let wall_h = wall.wall_height;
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

    // Projection: frustum/ortho then eye translate → M = P * T_eye (column vectors).
    let valid = hull.is_valid()
        && (hull.min.x != hull.max.x || hull.min.y != hull.max.y || hull.min.z != hull.max.z);
    let base = if valid {
        if wall.face_wall {
            Mat4::frustum(-radius, radius, -radius, radius, 3.0 * radius, 400.0 * radius)
        } else if view.ortho {
            Mat4::ortho(-radius, radius, -radius, radius, 0.0, 40.0 * radius)
        } else {
            Mat4::frustum(-radius, radius, -radius, radius, 5.0 * radius, 400.0 * radius)
        }
    } else if wall.face_wall {
        Mat4::frustum(-1.0, 1.0, -1.0, 1.0, 6.0, 100.0)
    } else if view.ortho {
        Mat4::ortho(-1.0, 1.0, -1.0, 1.0, 10.0, 100.0)
    } else {
        Mat4::frustum(-1.0, 1.0, -1.0, 1.0, 10.0, 100.0)
    };

    let eye_z = if wall.face_wall {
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

/// Logical widget size (device pixels ÷ dpi). Matches Qt mouse / QPainter coords.
pub fn logical_viewport_size(viewport: Viewport) -> (f64, f64) {
    let dpr = f64::from(viewport.dpi_scale).max(1e-6);
    (
        (f64::from(viewport.width) / dpr).max(1.0),
        (f64::from(viewport.height) / dpr).max(1.0),
    )
}

/// Map world point to widget pixels (Qt origin top-left). Returns None if behind camera.
pub fn map_world_to_widget(
    world: Triple,
    hull: Hull,
    view: &ViewParams,
    wall: &WallView,
    viewport: Viewport,
) -> Option<(f64, f64)> {
    let vp = build_view_projection(hull, view, wall);
    let mvp = vp.projection * vp.modelview;
    let (x, y, z, w) = mvp.transform_point(world.x, world.y, world.z);
    if w.abs() < 1e-12 {
        return None;
    }
    let ndc_x = x / w;
    let ndc_y = y / w;
    let _ndc_z = z / w;
    let (width, height) = logical_viewport_size(viewport);
    // NDC [-1,1] → window; GL y up → Qt y down
    let win_x = (ndc_x * 0.5 + 0.5) * width;
    let win_y_gl = (ndc_y * 0.5 + 0.5) * height;
    let win_y = height - 1.0 - win_y_gl;
    Some((win_x, win_y))
}

/// OpenGL-style view matrices for host pick / gluProject.
///
/// `out_model` / `out_proj` are column-major 4×4. Viewport is
/// `[0, 0, logical_w, logical_h]` so widget (top-left) mouse coords match.
pub fn view_matrices(
    hull: Hull,
    view: &ViewParams,
    wall: &WallView,
    viewport: Viewport,
) -> ([f64; 16], [f64; 16], [i32; 4]) {
    let vp = build_view_projection(hull, view, wall);
    let (w, h) = logical_viewport_size(viewport);
    (
        vp.modelview.m,
        vp.projection.m,
        [0, 0, w.round() as i32, h.round() as i32],
    )
}

/// Widget pixel (Qt top-left) → world-space ray (near, far clip).
pub fn map_widget_to_ray(
    widget_x: f64,
    widget_y: f64,
    hull: Hull,
    view: &ViewParams,
    wall: &WallView,
    viewport: Viewport,
) -> Option<(Triple, Triple)> {
    let vp = build_view_projection(hull, view, wall);
    let mvp = vp.projection * vp.modelview;
    let inv = mvp.try_inverse()?;
    let (width, height) = logical_viewport_size(viewport);
    // Match gluUnProject: winZ 0/1 → NDC z -1/+1; widget Y down → GL Y up.
    let ndc_x = (widget_x / width) * 2.0 - 1.0;
    let ndc_y = ((height - 1.0 - widget_y) / height) * 2.0 - 1.0;
    let near = unproject_ndc(&inv, ndc_x, ndc_y, -1.0)?;
    let far = unproject_ndc(&inv, ndc_x, ndc_y, 1.0)?;
    Some((near, far))
}

fn unproject_ndc(inv_mvp: &Mat4, ndc_x: f64, ndc_y: f64, ndc_z: f64) -> Option<Triple> {
    // Homogeneous: inv * (ndc_x, ndc_y, ndc_z, 1)
    let x2 = inv_mvp.m[0] * ndc_x + inv_mvp.m[4] * ndc_y + inv_mvp.m[8] * ndc_z + inv_mvp.m[12];
    let y2 = inv_mvp.m[1] * ndc_x + inv_mvp.m[5] * ndc_y + inv_mvp.m[9] * ndc_z + inv_mvp.m[13];
    let z2 = inv_mvp.m[2] * ndc_x + inv_mvp.m[6] * ndc_y + inv_mvp.m[10] * ndc_z + inv_mvp.m[14];
    let w2 = inv_mvp.m[3] * ndc_x + inv_mvp.m[7] * ndc_y + inv_mvp.m[11] * ndc_z + inv_mvp.m[15];
    if w2.abs() < 1e-12 {
        return None;
    }
    Some(Triple::new(x2 / w2, y2 / w2, z2 / w2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_and_euler_produce_finite_matrices() {
        let hull = Hull {
            min: Triple::new(0.0, 0.0, 0.0),
            max: Triple::new(1.0, 1.0, 1.0),
        };
        let view = ViewParams::default();
        let mut wall = WallView::default();
        let a = build_view_projection(hull, &view, &wall);
        assert!(a.modelview.m.iter().all(|v| v.is_finite()));
        wall.face_wall = true;
        let b = build_view_projection(hull, &view, &wall);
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
        let wall = WallView {
            face_wall: false,
            ..WallView::default()
        };
        let vp = Viewport {
            width: 200,
            height: 100,
            dpi_scale: 1.0,
        };
        let (x, y) = map_world_to_widget(hull.center(), hull, &view, &wall, vp).unwrap();
        assert!(x > 50.0 && x < 150.0, "x={x}");
        assert!(y > 20.0 && y < 80.0, "y={y}");
    }

    #[test]
    fn widget_ray_roundtrips_near_center() {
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
        let wall = WallView {
            face_wall: false,
            ..WallView::default()
        };
        let vp = Viewport {
            width: 200,
            height: 100,
            dpi_scale: 1.0,
        };
        let (cx, cy) = map_world_to_widget(hull.center(), hull, &view, &wall, vp).unwrap();
        let (near, far) = map_widget_to_ray(cx, cy, hull, &view, &wall, vp).unwrap();
        let dir = Triple::new(far.x - near.x, far.y - near.y, far.z - near.z);
        let len = (dir.x * dir.x + dir.y * dir.y + dir.z * dir.z).sqrt();
        assert!(len > 1e-6);
        // Center should lie near the ray (ortho eye looks down -Z after rotations).
        let t = ((hull.center().x - near.x) * dir.x
            + (hull.center().y - near.y) * dir.y
            + (hull.center().z - near.z) * dir.z)
            / (len * len);
        let closest = Triple::new(near.x + t * dir.x, near.y + t * dir.y, near.z + t * dir.z);
        let dx = closest.x - hull.center().x;
        let dy = closest.y - hull.center().y;
        let dz = closest.z - hull.center().z;
        assert!(
            (dx * dx + dy * dy + dz * dz).sqrt() < 0.25,
            "closest=({} {} {})",
            closest.x,
            closest.y,
            closest.z
        );
    }
}
