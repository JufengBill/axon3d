//! C ABI for Axon3D (Qt / C++ hosts).

use axon3d_core::{
    GridData, OverlayPolyline, PlotDocument, Triple, ColorRgba, map_world_to_widget,
};
use axon3d_render::{GetProcAddress, GlRenderer};
use std::ffi::{CStr, c_char, c_double, c_float, c_int, c_void};
use std::sync::Arc;

/// Opaque plot handle.
pub struct Axon3DHandle {
    doc: PlotDocument,
    renderer: GlRenderer,
    mesh_dirty: bool,
}

/// Create an empty plot.
#[no_mangle]
pub extern "C" fn axon3d_create() -> *mut Axon3DHandle {
    Box::into_raw(Box::new(Axon3DHandle {
        doc: PlotDocument::new(),
        renderer: GlRenderer::new(),
        mesh_dirty: true,
    }))
}

/// Destroy a plot.
///
/// # Safety
/// `h` null or from `axon3d_create`.
#[no_mangle]
pub unsafe extern "C" fn axon3d_destroy(h: *mut Axon3DHandle) {
    if !h.is_null() {
        drop(Box::from_raw(h));
    }
}

/// Load row-major Z grid. 0 = ok.
///
/// # Safety
/// `z` points to cols*rows doubles.
#[no_mangle]
pub unsafe extern "C" fn axon3d_load_grid_f64(
    h: *mut Axon3DHandle,
    z: *const c_double,
    cols: u32,
    rows: u32,
    xmin: c_double,
    xmax: c_double,
    ymin: c_double,
    ymax: c_double,
) -> c_int {
    if h.is_null() || z.is_null() || cols == 0 || rows == 0 {
        return 1;
    }
    let len = (cols as usize).saturating_mul(rows as usize);
    let slice = std::slice::from_raw_parts(z, len);
    let Some(grid) = GridData::from_z(slice.to_vec(), cols, rows, xmin, xmax, ymin, ymax) else {
        return 2;
    };
    (*h).doc.set_grid(grid);
    (*h).mesh_dirty = true;
    0
}

/// Set mesh downsample stride (>=1).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_mesh_stride(h: *mut Axon3DHandle, stride: u32) {
    if h.is_null() {
        return;
    }
    (*h).doc.mesh_stride = stride.max(1);
    (*h).mesh_dirty = true;
}

/// Set Euler rotation (degrees).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_rotation(
    h: *mut Axon3DHandle,
    x: c_double,
    y: c_double,
    z: c_double,
) {
    if h.is_null() {
        return;
    }
    let v = &mut (*h).doc.view;
    v.x_rot = x;
    v.y_rot = y;
    v.z_rot = z;
}

/// Set zoom.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_zoom(h: *mut Axon3DHandle, zoom: c_double) {
    if h.is_null() {
        return;
    }
    (*h).doc.view.zoom = zoom;
}

/// Set scale.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_scale(
    h: *mut Axon3DHandle,
    x: c_double,
    y: c_double,
    z: c_double,
) {
    if h.is_null() {
        return;
    }
    let v = &mut (*h).doc.view;
    v.x_scale = x;
    v.y_scale = y;
    v.z_scale = z;
}

/// Set object shift.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_shift(
    h: *mut Axon3DHandle,
    x: c_double,
    y: c_double,
    z: c_double,
) {
    if h.is_null() {
        return;
    }
    let v = &mut (*h).doc.view;
    v.x_shift = x;
    v.y_shift = y;
    v.z_shift = z;
}

/// Orthographic (1) or perspective (0).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_ortho(h: *mut Axon3DHandle, ortho: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.view.ortho = ortho != 0;
}

/// OROS face wall on/off.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_oros_face_wall(h: *mut Axon3DHandle, on: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.oros.face_wall = on != 0;
}

/// OROS view parameters.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_oros_view(
    h: *mut Axon3DHandle,
    skew_deg: c_double,
    floor_open: c_double,
    wall_height: c_double,
) {
    if h.is_null() {
        return;
    }
    let o = &mut (*h).doc.oros;
    o.depth_skew_deg = skew_deg;
    o.floor_open = floor_open;
    o.wall_height = wall_height;
}

/// Resize viewport.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_resize(
    h: *mut Axon3DHandle,
    width: c_int,
    height: c_int,
    dpi_scale: c_float,
) {
    if h.is_null() {
        return;
    }
    (*h).doc.viewport.width = width.max(1) as u32;
    (*h).doc.viewport.height = height.max(1) as u32;
    (*h).doc.viewport.dpi_scale = if dpi_scale > 0.0 { dpi_scale } else { 1.0 };
}

/// Map world to widget pixels (Qt top-left). 0 = ok.
///
/// # Safety
/// outs non-null; valid handle.
#[no_mangle]
pub unsafe extern "C" fn axon3d_map_world_to_widget(
    h: *const Axon3DHandle,
    x: c_double,
    y: c_double,
    z: c_double,
    out_px: *mut c_double,
    out_py: *mut c_double,
) -> c_int {
    if h.is_null() || out_px.is_null() || out_py.is_null() {
        return 1;
    }
    let doc = &(*h).doc;
    let Some(hull) = doc.hull() else {
        return 2;
    };
    let Some((px, py)) =
        map_world_to_widget(Triple::new(x, y, z), hull, &doc.view, &doc.oros, doc.viewport)
    else {
        return 3;
    };
    *out_px = px;
    *out_py = py;
    0
}

/// Hull query.
///
/// # Safety
/// All outs non-null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_hull(
    h: *const Axon3DHandle,
    out_min_x: *mut c_double,
    out_min_y: *mut c_double,
    out_min_z: *mut c_double,
    out_max_x: *mut c_double,
    out_max_y: *mut c_double,
    out_max_z: *mut c_double,
) -> c_int {
    if h.is_null()
        || out_min_x.is_null()
        || out_min_y.is_null()
        || out_min_z.is_null()
        || out_max_x.is_null()
        || out_max_y.is_null()
        || out_max_z.is_null()
    {
        return 1;
    }
    let Some(hull) = (*h).doc.hull() else {
        return 2;
    };
    *out_min_x = hull.min.x;
    *out_min_y = hull.min.y;
    *out_min_z = hull.min.z;
    *out_max_x = hull.max.x;
    *out_max_y = hull.max.y;
    *out_max_z = hull.max.z;
    0
}

/// Clear overlays.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_clear_overlays(h: *mut Axon3DHandle) {
    if h.is_null() {
        return;
    }
    (*h).doc.overlays.clear();
}

/// Append polyline overlay. `xyz` is x,y,z interleaved. 0 = ok.
///
/// # Safety
/// xyz length >= count*3.
#[no_mangle]
pub unsafe extern "C" fn axon3d_add_overlay_polyline(
    h: *mut Axon3DHandle,
    xyz: *const c_double,
    count: u32,
    r: c_float,
    g: c_float,
    b: c_float,
    a: c_float,
    width: c_float,
) -> c_int {
    if h.is_null() || xyz.is_null() || count < 2 {
        return 1;
    }
    let slice = std::slice::from_raw_parts(xyz, (count as usize) * 3);
    let mut points = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        points.push(Triple::new(slice[i * 3], slice[i * 3 + 1], slice[i * 3 + 2]));
    }
    (*h).doc.overlays.push(OverlayPolyline {
        points,
        color: ColorRgba { r, g, b, a },
        width,
    });
    0
}

/// Set screen axis titles (UTF-8). Host may also draw via Qt.
///
/// # Safety
/// C strings or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_axis_titles(
    h: *mut Axon3DHandle,
    left: *const c_char,
    bottom: *const c_char,
    right: *const c_char,
) {
    if h.is_null() {
        return;
    }
    let read = |p: *const c_char| -> String {
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    };
    (*h).doc.axis_title_left = read(left);
    (*h).doc.axis_title_bottom = read(bottom);
    (*h).doc.axis_title_right = read(right);
}

type HostGetProc = Option<unsafe extern "C" fn(*const c_char) -> *const c_void>;

/// Initialize GL resources with host getProcAddress. 0 = ok.
///
/// # Safety
/// GL context current; `get_proc` resolves GL entry points.
#[no_mangle]
pub unsafe extern "C" fn axon3d_gl_init(
    h: *mut Axon3DHandle,
    get_proc: HostGetProc,
) -> c_int {
    if h.is_null() || get_proc.is_none() {
        return 1;
    }
    let get_proc = get_proc.unwrap();
    let loader: GetProcAddress = Arc::new(move |name: &str| {
        let c = std::ffi::CString::new(name).unwrap_or_default();
        get_proc(c.as_ptr())
    });
    match (*h).renderer.init_gl(loader) {
        Ok(()) => 0,
        Err(_) => 2,
    }
}

/// Paint into the current GL context. 0 = ok.
///
/// # Safety
/// Same context as `axon3d_gl_init` must be current.
#[no_mangle]
pub unsafe extern "C" fn axon3d_paint(h: *mut Axon3DHandle) -> c_int {
    if h.is_null() {
        return 1;
    }
    if !(*h).renderer.is_ready() {
        return 2;
    }
    if (*h).mesh_dirty {
        (*h).renderer.bump_mesh();
        (*h).mesh_dirty = false;
    }
    (*h).renderer.paint(&(*h).doc);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_load_map_destroy() {
        unsafe {
            let h = axon3d_create();
            let z = [0.0_f64, 1.0, 2.0, 3.0];
            assert_eq!(
                axon3d_load_grid_f64(h, z.as_ptr(), 2, 2, 0.0, 10.0, 0.0, 20.0),
                0
            );
            axon3d_resize(h, 200, 100, 1.0);
            axon3d_set_rotation(h, 20.0, 0.0, 30.0);
            let mut px = 0.0;
            let mut py = 0.0;
            assert_eq!(
                axon3d_map_world_to_widget(h, 5.0, 10.0, 1.5, &mut px, &mut py),
                0
            );
            assert!(px.is_finite() && py.is_finite());
            axon3d_destroy(h);
        }
    }
}
