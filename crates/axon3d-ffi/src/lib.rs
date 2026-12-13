//! C ABI for Axon3D (Qt / C++ / other hosts). Generic names only.

use axon3d_core::{
    AxisId, BoxEdges, ColorRgba, CoordStyle, FloorStyle, GridData, GridSides, LegendLayout,
    LinearColormap, OverlayPolyline, PlotDocument, PlotStyle, Triple, ViewMode, major_ticks,
    map_widget_to_ray, map_world_to_widget, view_matrices,
};
use axon3d_render::{GetProcAddress, GlRenderer};
use std::ffi::{CStr, c_char, c_double, c_float, c_int, c_void};
use std::sync::Arc;

/// Opaque plot handle.
pub struct Axon3DHandle {
    doc: PlotDocument,
    renderer: GlRenderer,
}

fn bump(h: &mut Axon3DHandle) {
    h.doc.mark_mesh_dirty();
    h.renderer.bump_mesh();
}

/// Create an empty plot.
#[no_mangle]
pub extern "C" fn axon3d_create() -> *mut Axon3DHandle {
    Box::into_raw(Box::new(Axon3DHandle {
        doc: PlotDocument::new(),
        renderer: GlRenderer::new(),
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
    (*h).renderer.bump_mesh();
    0
}

/// Load non-uniform X/Y samples + Z. 0 = ok.
///
/// # Safety
/// `x` cols, `y` rows, `z` cols*rows.
#[no_mangle]
pub unsafe extern "C" fn axon3d_load_xyz_grid_f64(
    h: *mut Axon3DHandle,
    x: *const c_double,
    y: *const c_double,
    z: *const c_double,
    cols: u32,
    rows: u32,
) -> c_int {
    if h.is_null() || x.is_null() || y.is_null() || z.is_null() || cols == 0 || rows == 0 {
        return 1;
    }
    let xs = std::slice::from_raw_parts(x, cols as usize).to_vec();
    let ys = std::slice::from_raw_parts(y, rows as usize).to_vec();
    let zs = std::slice::from_raw_parts(z, (cols as usize) * (rows as usize)).to_vec();
    let Some(grid) = GridData::from_xyz_samples(xs, ys, zs, cols, rows) else {
        return 2;
    };
    (*h).doc.set_grid(grid);
    (*h).renderer.bump_mesh();
    0
}

/// Set colormap stops (RGBA interleaved floats 0..1). 0 = ok.
///
/// # Safety
/// `rgba` length >= count*4; count >= 2.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_colormap_rgba(
    h: *mut Axon3DHandle,
    rgba: *const c_float,
    count: u32,
) -> c_int {
    if h.is_null() || rgba.is_null() || count < 2 {
        return 1;
    }
    let slice = std::slice::from_raw_parts(rgba, (count as usize) * 4);
    let mut stops = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        stops.push(ColorRgba {
            r: slice[i * 4],
            g: slice[i * 4 + 1],
            b: slice[i * 4 + 2],
            a: slice[i * 4 + 3],
        });
    }
    (*h).doc.colormap = LinearColormap { stops };
    bump(&mut *h);
    0
}

/// Mesh stride.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_mesh_stride(h: *mut Axon3DHandle, stride: u32) {
    if h.is_null() {
        return;
    }
    (*h).doc.mesh_stride = stride.max(1);
    bump(&mut *h);
}

/// 1 if mesh needs rebuild/upload.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_mesh_needs_rebuild(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return 0;
    }
    if (*h).doc.mesh_dirty {
        1
    } else {
        0
    }
}

/// Mesh / grid stats for HUD. 0 = ok (grid present).
///
/// # Safety
/// outs may be null; valid handle required.
#[no_mangle]
pub unsafe extern "C" fn axon3d_mesh_stats(
    h: *const Axon3DHandle,
    out_cols: *mut u32,
    out_rows: *mut u32,
    out_stride: *mut u32,
    out_vertices: *mut u32,
    out_triangles: *mut u32,
) -> c_int {
    if h.is_null() {
        return 1;
    }
    let doc = &(*h).doc;
    let Some(grid) = doc.effective_grid() else {
        return 2;
    };
    let cols = grid.cols;
    let rows = grid.rows;
    let verts = cols.saturating_mul(rows);
    let tris = if cols >= 2 && rows >= 2 {
        (cols - 1).saturating_mul(rows - 1).saturating_mul(2)
    } else {
        0
    };
    if !out_cols.is_null() {
        *out_cols = cols;
    }
    if !out_rows.is_null() {
        *out_rows = rows;
    }
    if !out_stride.is_null() {
        *out_stride = doc.mesh_stride.max(1);
    }
    if !out_vertices.is_null() {
        *out_vertices = verts;
    }
    if !out_triangles.is_null() {
        *out_triangles = tris;
    }
    0
}

/// Plot style enum.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_plot_style(h: *mut Axon3DHandle, style: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.plot_style = PlotStyle::from_i32(style);
}

/// Query plot style.
///
/// # Safety
/// Valid handle or null → 1.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_plot_style(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return PlotStyle::Filled as i32;
    }
    (*h).doc.plot_style as i32
}

/// Floor style.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_floor_style(h: *mut Axon3DHandle, style: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.floor_style = FloorStyle::from_i32(style);
}

/// Query floor style.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_floor_style(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return FloorStyle::None as i32;
    }
    (*h).doc.floor_style as i32
}

/// Coordinate style.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_coord_style(h: *mut Axon3DHandle, style: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.coord_style = CoordStyle::from_i32(style);
}

/// Query coord style.
///
/// # Safety
/// Valid handle or null → 1.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_coord_style(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return CoordStyle::Box as i32;
    }
    (*h).doc.coord_style as i32
}

/// Axis log flag (axis: 0=X,1=Y,2=Z).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_axis_log(h: *mut Axon3DHandle, axis: c_int, is_log: c_int) {
    if h.is_null() {
        return;
    }
    if let Some(id) = AxisId::from_i32(axis) {
        (*h).doc.axis_mut(id).log_scale = is_log != 0;
        if id == AxisId::Z {
            bump(&mut *h);
        }
    }
}

/// Axis majors = requested major *interval* count (Qwt `Axis::setMajors` parity).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_axis_majors(h: *mut Axon3DHandle, axis: c_int, majors: u32) {
    if h.is_null() {
        return;
    }
    if let Some(id) = AxisId::from_i32(axis) {
        (*h).doc.axis_mut(id).majors = majors.max(1);
    }
}

/// Query axis majors hint (default 5). Actual tick count may differ after autoscale.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_axis_majors(h: *const Axon3DHandle, axis: c_int) -> u32 {
    if h.is_null() {
        return 5;
    }
    AxisId::from_i32(axis)
        .map(|id| (*h).doc.axis(id).majors.max(1))
        .unwrap_or(5)
}

/// Fill Qwt-style major tick values into `out[0..cap)`.
///
/// Linear: {1,2,5}×10^n autoscale (same as QwtPlot3D). `majors` is the requested
/// interval count; returned length is typically `intervals+1` and may differ.
/// Log: even geometric samples, length = `majors` (clamped ≥2).
///
/// Returns the number of values written (0 if `out` is null or `cap` is 0).
///
/// # Safety
/// `out` must be writable for `cap` doubles when non-null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_major_ticks(
    min: c_double,
    max: c_double,
    majors: u32,
    is_log: c_int,
    out: *mut c_double,
    cap: u32,
) -> u32 {
    if out.is_null() || cap == 0 {
        return 0;
    }
    let ticks = major_ticks(min, max, majors.max(1), is_log != 0);
    let n = ticks.len().min(cap as usize);
    std::ptr::copy_nonoverlapping(ticks.as_ptr(), out, n);
    n as u32
}

/// Fill tick values for one axis from the document hull + stored majors/log.
///
/// # Safety
/// Valid handle; `out` writable for `cap` doubles when non-null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_axis_tick_values(
    h: *const Axon3DHandle,
    axis: c_int,
    out: *mut c_double,
    cap: u32,
) -> u32 {
    if h.is_null() || out.is_null() || cap == 0 {
        return 0;
    }
    let Some(id) = AxisId::from_i32(axis) else {
        return 0;
    };
    let Some(hull) = (*h).doc.hull() else {
        return 0;
    };
    let (lo, hi) = match id {
        AxisId::X => (hull.min.x, hull.max.x),
        AxisId::Y => (hull.min.y, hull.max.y),
        AxisId::Z => (hull.min.z, hull.max.z),
    };
    let params = (*h).doc.axis(id);
    axon3d_major_ticks(lo, hi, params.majors, i32::from(params.log_scale), out, cap)
}

/// Query axis log flag.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_axis_log(h: *const Axon3DHandle, axis: c_int) -> c_int {
    if h.is_null() {
        return 0;
    }
    AxisId::from_i32(axis)
        .map(|id| i32::from((*h).doc.axis(id).log_scale))
        .unwrap_or(0)
}

/// Replace axis tick labels (UTF-8, consecutive NUL-terminated strings). count labels.
///
/// # Safety
/// `labels` is array of count C strings (or null to clear).
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_axis_tick_labels(
    h: *mut Axon3DHandle,
    axis: c_int,
    labels: *const *const c_char,
    count: u32,
) {
    if h.is_null() {
        return;
    }
    let Some(id) = AxisId::from_i32(axis) else {
        return;
    };
    let mut out = Vec::new();
    if !labels.is_null() && count > 0 {
        let arr = std::slice::from_raw_parts(labels, count as usize);
        for &p in arr {
            if p.is_null() {
                out.push(String::new());
            } else {
                out.push(CStr::from_ptr(p).to_string_lossy().into_owned());
            }
        }
    }
    (*h).doc.axis_mut(id).tick_labels = out;
}

/// Legend visible.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_legend_visible(h: *mut Axon3DHandle, visible: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.legend.visible = visible != 0;
}

/// Query legend visible.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_legend_visible(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return 0;
    }
    if (*h).doc.legend.visible {
        1
    } else {
        0
    }
}

/// Legend majors.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_legend_majors(h: *mut Axon3DHandle, majors: u32) {
    if h.is_null() {
        return;
    }
    (*h).doc.legend.majors = majors.max(2);
}

/// Query legend majors.
///
/// # Safety
/// Valid handle or null → 5.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_legend_majors(h: *const Axon3DHandle) -> u32 {
    if h.is_null() {
        return 5;
    }
    (*h).doc.legend.majors
}

/// Legend layout enum.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_legend_layout(h: *mut Axon3DHandle, layout: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.legend.layout = LegendLayout::from_i32(layout);
}

/// Query legend layout.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_legend_layout(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return LegendLayout::Auto as i32;
    }
    (*h).doc.legend.layout as i32
}

/// AxisAttached wall thickness as fraction of hull X span (typical 0.01).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_legend_wall_thickness(h: *mut Axon3DHandle, frac: c_double) {
    if h.is_null() {
        return;
    }
    (*h).doc.legend.wall_thickness = frac.clamp(0.001, 0.2);
}

/// Query legend wall thickness fraction.
///
/// # Safety
/// Valid handle or null → 0.01.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_legend_wall_thickness(h: *const Axon3DHandle) -> c_double {
    if h.is_null() {
        return 0.01;
    }
    (*h).doc.legend.wall_thickness
}

/// Grid side bitflags.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_grid_sides(h: *mut Axon3DHandle, sides: u32) {
    if h.is_null() {
        return;
    }
    (*h).doc.grid_sides = GridSides(sides);
}

/// Query grid sides.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_grid_sides(h: *const Axon3DHandle) -> u32 {
    if h.is_null() {
        return 0;
    }
    (*h).doc.grid_sides.0
}

/// Cuboid edge bitflags (12 bits; see `BoxEdges` / axon3d.h).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_box_edges(h: *mut Axon3DHandle, edges: u32) {
    if h.is_null() {
        return;
    }
    (*h).doc.box_edges = BoxEdges(edges & 0x0fff);
}

/// Query box edges mask.
///
/// # Safety
/// Valid handle or null → all edges.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_box_edges(h: *const Axon3DHandle) -> u32 {
    if h.is_null() {
        return BoxEdges::ALL.0;
    }
    (*h).doc.box_edges.0
}

/// Engine mouse handling (1=on). Hosts that drive view should pass 0.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_mouse_enabled(h: *mut Axon3DHandle, enabled: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.mouse_enabled = enabled != 0;
}

/// Query mouse enabled.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_mouse_enabled(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return 0;
    }
    if (*h).doc.mouse_enabled {
        1
    } else {
        0
    }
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

/// Query rotation degrees.
///
/// # Safety
/// outs may be null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_rotation(
    h: *const Axon3DHandle,
    x: *mut c_double,
    y: *mut c_double,
    z: *mut c_double,
) {
    if h.is_null() {
        return;
    }
    let v = &(*h).doc.view;
    if !x.is_null() {
        *x = v.x_rot;
    }
    if !y.is_null() {
        *y = v.y_rot;
    }
    if !z.is_null() {
        *z = v.z_rot;
    }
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

/// Query zoom.
///
/// # Safety
/// Valid handle or null → 1.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_zoom(h: *const Axon3DHandle) -> c_double {
    if h.is_null() {
        return 1.0;
    }
    (*h).doc.view.zoom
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

/// Viewport shift [-1..1].
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_viewport_shift(
    h: *mut Axon3DHandle,
    x: c_double,
    y: c_double,
) {
    if h.is_null() {
        return;
    }
    (*h).doc.view.x_vp_shift = x;
    (*h).doc.view.y_vp_shift = y;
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

/// Query ortho flag.
///
/// # Safety
/// Valid handle or null → 1.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_ortho(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return 1;
    }
    if (*h).doc.view.ortho {
        1
    } else {
        0
    }
}

/// Query mesh stride.
///
/// # Safety
/// Valid handle or null → 1.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_mesh_stride(h: *const Axon3DHandle) -> u32 {
    if h.is_null() {
        return 1;
    }
    (*h).doc.mesh_stride.max(1)
}

/// High-level view mode: 0=free_orbit, 1=face_wall.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_view_mode(h: *mut Axon3DHandle, mode: c_int) {
    if h.is_null() {
        return;
    }
    let vm = ViewMode::from_i32(mode);
    (*h).doc.wall.face_wall = matches!(vm, ViewMode::FaceWall);
}

/// Query view mode.
///
/// # Safety
/// Valid handle or null → 0.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_view_mode(h: *const Axon3DHandle) -> c_int {
    if h.is_null() {
        return 0;
    }
    if (*h).doc.wall.face_wall {
        ViewMode::FaceWall as i32
    } else {
        ViewMode::FreeOrbit as i32
    }
}

/// Enable or disable face-wall (isometric wall) projection.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_face_wall(h: *mut Axon3DHandle, on: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.wall.face_wall = on != 0;
}

/// Face-wall view parameters (skew, floor open, wall height).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_wall_view(
    h: *mut Axon3DHandle,
    skew_deg: c_double,
    floor_open: c_double,
    wall_height: c_double,
) {
    if h.is_null() {
        return;
    }
    let o = &mut (*h).doc.wall;
    // Same clamps as QwtPlot3D::setOrosView
    o.depth_skew_deg = skew_deg.clamp(-80.0, 80.0);
    o.floor_open = floor_open.clamp(0.05, 2.8);
    o.wall_height = wall_height.clamp(0.04, 2.8);
}

/// Query face-wall parameters.
///
/// # Safety
/// outs may be null; valid handle.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_wall_view(
    h: *const Axon3DHandle,
    skew_deg: *mut c_double,
    floor_open: *mut c_double,
    wall_height: *mut c_double,
) {
    if h.is_null() {
        return;
    }
    let o = &(*h).doc.wall;
    if !skew_deg.is_null() {
        *skew_deg = o.depth_skew_deg;
    }
    if !floor_open.is_null() {
        *floor_open = o.floor_open;
    }
    if !wall_height.is_null() {
        *wall_height = o.wall_height;
    }
}

/// Clear / background color (RGBA 0..1).
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_background_rgba(
    h: *mut Axon3DHandle,
    r: c_float,
    g: c_float,
    b: c_float,
    a: c_float,
) {
    if h.is_null() {
        return;
    }
    (*h).doc.background = ColorRgba { r, g, b, a };
}

/// Query background color.
///
/// # Safety
/// outs may be null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_background_rgba(
    h: *const Axon3DHandle,
    r: *mut c_float,
    g: *mut c_float,
    b: *mut c_float,
    a: *mut c_float,
) {
    if h.is_null() {
        return;
    }
    let c = (*h).doc.background;
    if !r.is_null() {
        *r = c.r;
    }
    if !g.is_null() {
        *g = c.g;
    }
    if !b.is_null() {
        *b = c.b;
    }
    if !a.is_null() {
        *a = c.a;
    }
}

/// Wall / frame color which: 0=left, 1=back, 2=floor, 3=edge, 4=grid.
///
/// # Safety
/// Valid handle or null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_wall_color_rgba(
    h: *mut Axon3DHandle,
    which: c_int,
    r: c_float,
    g: c_float,
    b: c_float,
    a: c_float,
) {
    if h.is_null() {
        return;
    }
    let c = ColorRgba { r, g, b, a };
    let w = &mut (*h).doc.wall_colors;
    match which {
        0 => w.left = c,
        1 => w.back = c,
        2 => w.floor = c,
        3 => w.edge = c,
        4 => w.grid = c,
        _ => {}
    }
}

/// Query wall / frame color.
///
/// # Safety
/// outs may be null.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_wall_color_rgba(
    h: *const Axon3DHandle,
    which: c_int,
    r: *mut c_float,
    g: *mut c_float,
    b: *mut c_float,
    a: *mut c_float,
) {
    if h.is_null() {
        return;
    }
    let w = &(*h).doc.wall_colors;
    let c = match which {
        0 => w.left,
        1 => w.back,
        2 => w.floor,
        3 => w.edge,
        4 => w.grid,
        _ => return,
    };
    if !r.is_null() {
        *r = c.r;
    }
    if !g.is_null() {
        *g = c.g;
    }
    if !b.is_null() {
        *b = c.b;
    }
    if !a.is_null() {
        *a = c.a;
    }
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
        map_world_to_widget(Triple::new(x, y, z), hull, &doc.view, &doc.wall, doc.viewport)
    else {
        return 3;
    };
    *out_px = px;
    *out_py = py;
    0
}

/// Widget pixel (Qt top-left) → world ray near/far. 0 = ok.
///
/// # Safety
/// outs non-null; valid handle.
#[no_mangle]
pub unsafe extern "C" fn axon3d_map_widget_to_ray(
    h: *const Axon3DHandle,
    widget_x: c_double,
    widget_y: c_double,
    out_near_x: *mut c_double,
    out_near_y: *mut c_double,
    out_near_z: *mut c_double,
    out_far_x: *mut c_double,
    out_far_y: *mut c_double,
    out_far_z: *mut c_double,
) -> c_int {
    if h.is_null()
        || out_near_x.is_null()
        || out_near_y.is_null()
        || out_near_z.is_null()
        || out_far_x.is_null()
        || out_far_y.is_null()
        || out_far_z.is_null()
    {
        return 1;
    }
    let doc = &(*h).doc;
    let Some(hull) = doc.hull() else {
        return 2;
    };
    let Some((near, far)) =
        map_widget_to_ray(widget_x, widget_y, hull, &doc.view, &doc.wall, doc.viewport)
    else {
        return 3;
    };
    *out_near_x = near.x;
    *out_near_y = near.y;
    *out_near_z = near.z;
    *out_far_x = far.x;
    *out_far_y = far.y;
    *out_far_z = far.z;
    0
}

/// Column-major modelview + projection + logical viewport `[x,y,w,h]`. 0 = ok.
///
/// # Safety
/// outs non-null (16 + 16 + 4 ints); valid handle.
#[no_mangle]
pub unsafe extern "C" fn axon3d_get_view_matrices(
    h: *const Axon3DHandle,
    out_model: *mut c_double,
    out_proj: *mut c_double,
    out_viewport: *mut c_int,
) -> c_int {
    if h.is_null() || out_model.is_null() || out_proj.is_null() || out_viewport.is_null() {
        return 1;
    }
    let doc = &(*h).doc;
    let Some(hull) = doc.hull() else {
        return 2;
    };
    let (model, proj, vp) = view_matrices(hull, &doc.view, &doc.wall, doc.viewport);
    for i in 0..16 {
        *out_model.add(i) = model[i];
        *out_proj.add(i) = proj[i];
    }
    for i in 0..4 {
        *out_viewport.add(i) = vp[i];
    }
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

/// Append polyline overlay.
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

/// Set screen axis titles (UTF-8).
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

/// Initialize GL resources.
///
/// # Safety
/// GL context current.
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

/// Paint into the current GL context.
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
    if (*h).doc.mesh_dirty {
        (*h).renderer.bump_mesh();
    }
    (*h).renderer.paint(&(*h).doc);
    (*h).doc.clear_mesh_dirty();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_and_colormap_api() {
        unsafe {
            let h = axon3d_create();
            let z = [0.0_f64, 1.0, 2.0, 3.0];
            assert_eq!(
                axon3d_load_grid_f64(h, z.as_ptr(), 2, 2, 0.0, 1.0, 0.0, 1.0),
                0
            );
            let cmap = [0.0f32, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0];
            assert_eq!(axon3d_set_colormap_rgba(h, cmap.as_ptr(), 2), 0);
            axon3d_set_plot_style(h, 3);
            axon3d_set_axis_log(h, 2, 1);
            assert_eq!(axon3d_mesh_needs_rebuild(h), 1);
            axon3d_set_mouse_enabled(h, 0);
            assert_eq!(axon3d_mouse_enabled(h), 0);
            axon3d_set_view_mode(h, 1);
            assert_eq!(axon3d_get_view_mode(h), 1);
            axon3d_set_background_rgba(h, 0.1, 0.2, 0.3, 1.0);
            let mut br = 0.0f32;
            let mut bg = 0.0f32;
            let mut bb = 0.0f32;
            let mut ba = 0.0f32;
            axon3d_get_background_rgba(h, &mut br, &mut bg, &mut bb, &mut ba);
            assert!((br - 0.1).abs() < 1e-6);
            let mut cols = 0u32;
            let mut rows = 0u32;
            let mut stride = 0u32;
            let mut verts = 0u32;
            let mut tris = 0u32;
            assert_eq!(
                axon3d_mesh_stats(h, &mut cols, &mut rows, &mut stride, &mut verts, &mut tris),
                0
            );
            assert_eq!((cols, rows, verts, tris), (2, 2, 4, 2));
            axon3d_destroy(h);
        }
    }
}
