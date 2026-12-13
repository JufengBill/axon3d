//! C ABI surface for Qt / C++ hosts (Axon3D).
//!
//! Ownership: `axon3d_create` allocates; caller must `axon3d_destroy`.
//! Strings (when added) are UTF-8. GL context is owned by the host.

use axon3d_core::{GridData, PlotDocument};
use std::os::raw::{c_double, c_int};

/// Opaque plot handle for C.
pub struct Axon3DHandle {
    doc: PlotDocument,
}

/// Create an empty plot. Returns null on allocation failure (rare).
#[no_mangle]
pub extern "C" fn axon3d_create() -> *mut Axon3DHandle {
    let handle = Box::new(Axon3DHandle {
        doc: PlotDocument::new(),
    });
    Box::into_raw(handle)
}

/// Destroy a plot created by `axon3d_create`. No-op on null.
///
/// # Safety
/// `h` must be null or a pointer from `axon3d_create` that was not destroyed yet.
#[no_mangle]
pub unsafe extern "C" fn axon3d_destroy(h: *mut Axon3DHandle) {
    if !h.is_null() {
        drop(Box::from_raw(h));
    }
}

/// Load a row-major Z grid. Returns 0 on success, non-zero on error.
///
/// # Safety
/// `z` must point to `cols * rows` doubles (or `h`/dims invalid → error).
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
    0
}

/// Set OROS face-wall mode (1 = on, 0 = off).
///
/// # Safety
/// `h` must be a valid handle or null (null → no-op).
#[no_mangle]
pub unsafe extern "C" fn axon3d_set_oros_face_wall(h: *mut Axon3DHandle, on: c_int) {
    if h.is_null() {
        return;
    }
    (*h).doc.oros.face_wall = on != 0;
}

/// Set OROS view parameters in one call.
///
/// # Safety
/// `h` must be a valid handle or null (null → no-op).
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
    let oros = &mut (*h).doc.oros;
    oros.depth_skew_deg = skew_deg;
    oros.floor_open = floor_open;
    oros.wall_height = wall_height;
}

/// Write data hull to out pointers. Returns 0 if grid present, else non-zero.
///
/// # Safety
/// `h` and all `out_*` must be valid when non-null; all six outs required.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_load_hull_destroy() {
        unsafe {
            let h = axon3d_create();
            assert!(!h.is_null());
            let z = [0.0_f64, 1.0, 2.0, 3.0];
            assert_eq!(
                axon3d_load_grid_f64(h, z.as_ptr(), 2, 2, 0.0, 10.0, 0.0, 20.0),
                0
            );
            let mut min_x = 0.0;
            let mut min_y = 0.0;
            let mut min_z = 0.0;
            let mut max_x = 0.0;
            let mut max_y = 0.0;
            let mut max_z = 0.0;
            assert_eq!(
                axon3d_hull(
                    h, &mut min_x, &mut min_y, &mut min_z, &mut max_x, &mut max_y, &mut max_z
                ),
                0
            );
            assert_eq!(min_x, 0.0);
            assert_eq!(max_x, 10.0);
            assert_eq!(max_z, 3.0);
            axon3d_destroy(h);
        }
    }
}
