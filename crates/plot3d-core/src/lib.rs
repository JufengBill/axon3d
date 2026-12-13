//! Core types for plot3d-rs: points, hulls, grid data, and view transforms.
//!
//! This crate has no GUI or GPU dependency. Qt/C++ hosts talk to the engine
//! through `plot3d-ffi`; rendering lives in `plot3d-render`.

#![deny(missing_docs)]

/// A 3D point in data / world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triple {
    /// X
    pub x: f64,
    /// Y
    pub y: f64,
    /// Z
    pub z: f64,
}

impl Triple {
    /// Create a point.
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Origin.
    pub const fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

/// Axis-aligned bounding box in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hull {
    /// Minimum corner.
    pub min: Triple,
    /// Maximum corner.
    pub max: Triple,
}

impl Hull {
    /// Empty / invalid hull.
    pub const fn empty() -> Self {
        Self {
            min: Triple::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            max: Triple::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }

    /// Expand to include `p`.
    pub fn include(&mut self, p: Triple) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.min.z = self.min.z.min(p.z);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
        self.max.z = self.max.z.max(p.z);
    }

    /// Whether the hull has finite extents.
    pub fn is_valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y && self.min.z <= self.max.z
    }
}

/// Regular grid surface: `z[row * cols + col]` with axis extents.
#[derive(Debug, Clone)]
pub struct GridData {
    /// Number of columns (X samples).
    pub cols: u32,
    /// Number of rows (Y samples).
    pub rows: u32,
    /// X minimum.
    pub xmin: f64,
    /// X maximum.
    pub xmax: f64,
    /// Y minimum.
    pub ymin: f64,
    /// Y maximum.
    pub ymax: f64,
    /// Row-major Z values, length `cols * rows`.
    pub z: Vec<f64>,
}

impl GridData {
    /// Build from a flat Z buffer. Returns `None` if dimensions mismatch.
    pub fn from_z(
        z: Vec<f64>,
        cols: u32,
        rows: u32,
        xmin: f64,
        xmax: f64,
        ymin: f64,
        ymax: f64,
    ) -> Option<Self> {
        if cols == 0 || rows == 0 {
            return None;
        }
        if z.len() != (cols as usize) * (rows as usize) {
            return None;
        }
        Some(Self {
            cols,
            rows,
            xmin,
            xmax,
            ymin,
            ymax,
            z,
        })
    }

    /// Compute the data hull (including Z range).
    pub fn hull(&self) -> Hull {
        let mut h = Hull::empty();
        if self.cols == 0 || self.rows == 0 {
            return h;
        }
        for r in 0..self.rows {
            let y = if self.rows == 1 {
                self.ymin
            } else {
                self.ymin
                    + (self.ymax - self.ymin) * (r as f64) / ((self.rows - 1) as f64)
            };
            for c in 0..self.cols {
                let x = if self.cols == 1 {
                    self.xmin
                } else {
                    self.xmin
                        + (self.xmax - self.xmin) * (c as f64) / ((self.cols - 1) as f64)
                };
                let z = self.z[(r * self.cols + c) as usize];
                h.include(Triple::new(x, y, z));
            }
        }
        h
    }
}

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
            x_scale: 1.0,
            y_scale: 1.0,
            z_scale: 1.0,
            zoom: 1.0,
            ortho: true,
        }
    }
}

/// OROS-style isometric face-wall parameters (HY extensions).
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
            depth_skew_deg: 0.0,
            floor_open: 0.0,
            wall_height: 1.0,
        }
    }
}

/// Plot document held by the engine (data + view).
#[derive(Debug, Clone, Default)]
pub struct PlotDocument {
    /// Optional grid surface.
    pub grid: Option<GridData>,
    /// View / camera.
    pub view: ViewParams,
    /// OROS projection knobs.
    pub oros: OrosView,
}

impl PlotDocument {
    /// New empty document.
    pub fn new() -> Self {
        Self::default()
    }

    /// Load / replace grid data.
    pub fn set_grid(&mut self, grid: GridData) {
        self.grid = Some(grid);
    }

    /// Data hull if grid present.
    pub fn hull(&self) -> Option<Hull> {
        self.grid.as_ref().map(|g| g.hull())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_hull_includes_corners() {
        let g = GridData::from_z(
            vec![0.0, 1.0, 2.0, 3.0],
            2,
            2,
            0.0,
            10.0,
            0.0,
            20.0,
        )
        .unwrap();
        let h = g.hull();
        assert!(h.is_valid());
        assert_eq!(h.min.x, 0.0);
        assert_eq!(h.max.x, 10.0);
        assert_eq!(h.min.y, 0.0);
        assert_eq!(h.max.y, 20.0);
        assert_eq!(h.min.z, 0.0);
        assert_eq!(h.max.z, 3.0);
    }

    #[test]
    fn grid_rejects_bad_len() {
        assert!(GridData::from_z(vec![1.0], 2, 2, 0.0, 1.0, 0.0, 1.0).is_none());
    }
}
