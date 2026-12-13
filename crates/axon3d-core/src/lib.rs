//! Axon3D core: data, transforms, colormap (no GUI / GPU).

#![deny(missing_docs)]

mod axis;
mod colormap;
mod mat4;
mod mesh;
mod style;
mod view;

pub use axis::{AxisId, AxisParams, format_tick, linear_autoscale, major_ticks};
pub use colormap::{ColorRgba, LinearColormap};
pub use mat4::Mat4;
pub use mesh::{
    ColoredMesh, axis_box_lines, axis_box_lines_masked, face_grid_lines, legend_color_samples,
    mesh_from_grid_colored, mesh_from_grid_colored_ex,
};
pub use style::{BoxEdges, CoordStyle, FloorStyle, GridSides, LegendLayout, PlotStyle, ViewMode};
pub use view::{
    WallView, ViewParams, Viewport, build_view_projection, logical_viewport_size,
    map_widget_to_ray, map_world_to_widget, view_matrices,
};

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

    /// Euclidean length.
    pub fn length(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

impl std::ops::Add for Triple {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl std::ops::Sub for Triple {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl std::ops::Div<f64> for Triple {
    type Output = Self;
    fn div(self, rhs: f64) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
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

    /// Center point.
    pub fn center(self) -> Triple {
        (self.min + self.max) / 2.0
    }

    /// Half-diagonal length used for camera framing.
    pub fn radius(self) -> f64 {
        (self.center() - self.min).length()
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
    /// Optional non-uniform X samples (length `cols`).
    pub x_samples: Option<Vec<f64>>,
    /// Optional non-uniform Y samples (length `rows`).
    pub y_samples: Option<Vec<f64>>,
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
            x_samples: None,
            y_samples: None,
        })
    }

    /// Build from explicit X (cols) / Y (rows) sample vectors + Z matrix.
    pub fn from_xyz_samples(
        x: Vec<f64>,
        y: Vec<f64>,
        z: Vec<f64>,
        cols: u32,
        rows: u32,
    ) -> Option<Self> {
        if cols == 0 || rows == 0 {
            return None;
        }
        if x.len() != cols as usize || y.len() != rows as usize {
            return None;
        }
        if z.len() != (cols as usize) * (rows as usize) {
            return None;
        }
        let xmin = x.iter().cloned().fold(f64::INFINITY, f64::min);
        let xmax = x.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let ymin = y.iter().cloned().fold(f64::INFINITY, f64::min);
        let ymax = y.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        Some(Self {
            cols,
            rows,
            xmin,
            xmax,
            ymin,
            ymax,
            z,
            x_samples: Some(x),
            y_samples: Some(y),
        })
    }

    /// Sample spacing helpers.
    pub fn x_at(&self, c: u32) -> f64 {
        if let Some(ref xs) = self.x_samples {
            return xs[c as usize];
        }
        if self.cols <= 1 {
            self.xmin
        } else {
            self.xmin + (self.xmax - self.xmin) * (c as f64) / ((self.cols - 1) as f64)
        }
    }

    /// Y coordinate at row.
    pub fn y_at(&self, r: u32) -> f64 {
        if let Some(ref ys) = self.y_samples {
            return ys[r as usize];
        }
        if self.rows <= 1 {
            self.ymin
        } else {
            self.ymin + (self.ymax - self.ymin) * (r as f64) / ((self.rows - 1) as f64)
        }
    }

    /// Z at (col, row).
    pub fn z_at(&self, c: u32, r: u32) -> f64 {
        self.z[(r * self.cols + c) as usize]
    }

    /// Compute the data hull (including Z range).
    pub fn hull(&self) -> Hull {
        let mut h = Hull::empty();
        if self.cols == 0 || self.rows == 0 {
            return h;
        }
        for r in 0..self.rows {
            for c in 0..self.cols {
                h.include(Triple::new(self.x_at(c), self.y_at(r), self.z_at(c, r)));
            }
        }
        h
    }

    /// Downsample by stride (keep every `stride`-th sample). `stride >= 1`.
    pub fn downsampled(&self, stride: u32) -> Self {
        let stride = stride.max(1);
        let cols = ((self.cols + stride - 1) / stride).max(1);
        let rows = ((self.rows + stride - 1) / stride).max(1);
        let mut z = Vec::with_capacity((cols * rows) as usize);
        for r in 0..rows {
            let sr = (r * stride).min(self.rows - 1);
            for c in 0..cols {
                let sc = (c * stride).min(self.cols - 1);
                z.push(self.z_at(sc, sr));
            }
        }
        let x_samples = self.x_samples.as_ref().map(|xs| {
            (0..cols)
                .map(|c| xs[(c * stride).min(self.cols - 1) as usize])
                .collect()
        });
        let y_samples = self.y_samples.as_ref().map(|ys| {
            (0..rows)
                .map(|r| ys[(r * stride).min(self.rows - 1) as usize])
                .collect()
        });
        Self {
            cols,
            rows,
            xmin: self.xmin,
            xmax: self.xmax,
            ymin: self.ymin,
            ymax: self.ymax,
            z,
            x_samples,
            y_samples,
        }
    }
}

/// Polyline overlay in world space (e.g. waterfall cursors).
#[derive(Debug, Clone)]
pub struct OverlayPolyline {
    /// Vertices.
    pub points: Vec<Triple>,
    /// RGBA 0..1.
    pub color: ColorRgba,
    /// Line width in pixels (hint).
    pub width: f32,
}

impl Default for OverlayPolyline {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            color: ColorRgba::rgb(1.0, 1.0, 0.0),
            width: 2.0,
        }
    }
}

/// Soft wall / frame colors (RGBA 0..1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallColors {
    /// Thick left wall body (AxisAttached).
    pub left: ColorRgba,
    /// Thick back wall body.
    pub back: ColorRgba,
    /// Floor plane tint (when drawn).
    pub floor: ColorRgba,
    /// Cuboid wire edges.
    pub edge: ColorRgba,
    /// Face grid lines.
    pub grid: ColorRgba,
}

impl Default for WallColors {
    fn default() -> Self {
        // Match QwtPlot3D OROS thick walls: glColor4d(0.75, 0.78, 0.85, 0.22).
        Self {
            left: ColorRgba {
                r: 0.75,
                g: 0.78,
                b: 0.85,
                a: 0.22,
            },
            back: ColorRgba {
                r: 0.75,
                g: 0.78,
                b: 0.85,
                a: 0.22,
            },
            floor: ColorRgba {
                r: 0.75,
                g: 0.78,
                b: 0.85,
                a: 0.0,
            },
            edge: ColorRgba::rgb(0.05, 0.05, 0.05),
            grid: ColorRgba::rgb(0.35, 0.35, 0.35),
        }
    }
}

/// Legend display settings.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendParams {
    /// Visible.
    pub visible: bool,
    /// Major divisions hint.
    pub majors: u32,
    /// Placement.
    pub layout: LegendLayout,
    /// AxisAttached wall thickness as a fraction of hull X span (typical ~0.01).
    pub wall_thickness: f64,
}

impl Default for LegendParams {
    fn default() -> Self {
        Self {
            visible: true,
            majors: 5,
            layout: LegendLayout::Auto,
            wall_thickness: 0.01,
        }
    }
}

/// Plot document held by the engine (data + view + overlays).
#[derive(Debug, Clone)]
pub struct PlotDocument {
    /// Optional grid surface.
    pub grid: Option<GridData>,
    /// View / camera.
    pub view: ViewParams,
    /// Face-wall / isometric projection knobs.
    pub wall: WallView,
    /// Clear color (RGBA 0..1).
    pub background: ColorRgba,
    /// Soft walls / edges / grids.
    pub wall_colors: WallColors,
    /// Widget viewport.
    pub viewport: Viewport,
    /// Mesh resolution stride (>=1). Larger = fewer triangles.
    pub mesh_stride: u32,
    /// Overlay polylines.
    pub overlays: Vec<OverlayPolyline>,
    /// Screen-space axis titles (drawn by host or textured later).
    pub axis_title_left: String,
    /// Bottom title.
    pub axis_title_bottom: String,
    /// Right title.
    pub axis_title_right: String,
    /// Active colormap.
    pub colormap: LinearColormap,
    /// Surface style.
    pub plot_style: PlotStyle,
    /// Floor style.
    pub floor_style: FloorStyle,
    /// Coordinate frame style.
    pub coord_style: CoordStyle,
    /// X axis.
    pub axis_x: AxisParams,
    /// Y axis.
    pub axis_y: AxisParams,
    /// Z axis.
    pub axis_z: AxisParams,
    /// Legend.
    pub legend: LegendParams,
    /// Grid side bitflags.
    pub grid_sides: GridSides,
    /// Which cuboid edges to draw (12 bits).
    pub box_edges: BoxEdges,
    /// When false, engine ignores built-in mouse (host drives view).
    pub mouse_enabled: bool,
    /// Mesh must be rebuilt / re-uploaded.
    pub mesh_dirty: bool,
}

impl Default for PlotDocument {
    fn default() -> Self {
        Self {
            grid: None,
            view: ViewParams::default(),
            wall: WallView::default(),
            background: ColorRgba::rgb(0.0, 0.0, 0.0),
            wall_colors: WallColors::default(),
            viewport: Viewport::default(),
            mesh_stride: 1,
            overlays: Vec::new(),
            axis_title_left: String::new(),
            axis_title_bottom: String::new(),
            axis_title_right: String::new(),
            colormap: LinearColormap::default(),
            plot_style: PlotStyle::default(),
            floor_style: FloorStyle::default(),
            coord_style: CoordStyle::default(),
            axis_x: AxisParams::default(),
            axis_y: AxisParams::default(),
            axis_z: AxisParams::default(),
            legend: LegendParams::default(),
            grid_sides: GridSides::DEFAULT_WALLS,
            box_edges: BoxEdges::ALL,
            mouse_enabled: true,
            mesh_dirty: true,
        }
    }
}

impl PlotDocument {
    /// New empty document.
    pub fn new() -> Self {
        Self::default()
    }

    /// Load / replace grid data.
    pub fn set_grid(&mut self, grid: GridData) {
        self.grid = Some(grid);
        self.mesh_dirty = true;
    }

    /// Mark mesh dirty.
    pub fn mark_mesh_dirty(&mut self) {
        self.mesh_dirty = true;
    }

    /// Clear dirty after successful GPU sync.
    pub fn clear_mesh_dirty(&mut self) {
        self.mesh_dirty = false;
    }

    /// Axis by id.
    pub fn axis(&self, id: AxisId) -> &AxisParams {
        match id {
            AxisId::X => &self.axis_x,
            AxisId::Y => &self.axis_y,
            AxisId::Z => &self.axis_z,
        }
    }

    /// Axis by id (mutable).
    pub fn axis_mut(&mut self, id: AxisId) -> &mut AxisParams {
        match id {
            AxisId::X => &mut self.axis_x,
            AxisId::Y => &mut self.axis_y,
            AxisId::Z => &mut self.axis_z,
        }
    }

    /// Data hull if grid present.
    pub fn hull(&self) -> Option<Hull> {
        self.grid.as_ref().map(|g| g.hull())
    }

    /// Effective grid after stride.
    pub fn effective_grid(&self) -> Option<GridData> {
        self.grid
            .as_ref()
            .map(|g| g.downsampled(self.mesh_stride.max(1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_hull_includes_corners() {
        let g = GridData::from_z(vec![0.0, 1.0, 2.0, 3.0], 2, 2, 0.0, 10.0, 0.0, 20.0).unwrap();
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

    #[test]
    fn downsample_halves() {
        let g = GridData::from_z((0..16).map(|i| i as f64).collect(), 4, 4, 0.0, 1.0, 0.0, 1.0)
            .unwrap();
        let d = g.downsampled(2);
        assert_eq!(d.cols, 2);
        assert_eq!(d.rows, 2);
    }
}
