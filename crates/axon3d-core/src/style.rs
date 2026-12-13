//! Public drawing styles (domain-neutral).

/// Surface plot style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum PlotStyle {
    /// No surface.
    None = 0,
    /// Filled triangles.
    #[default]
    Filled = 1,
    /// Filled + mesh edges.
    FilledMesh = 2,
    /// Wireframe only.
    Wireframe = 3,
    /// Points at vertices.
    Points = 4,
}

impl PlotStyle {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Self::None,
            2 => Self::FilledMesh,
            3 => Self::Wireframe,
            4 => Self::Points,
            _ => Self::Filled,
        }
    }
}

/// Floor projection style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum FloorStyle {
    /// No floor.
    #[default]
    None = 0,
    /// Projected data.
    Data = 1,
    /// Isolines on floor.
    Iso = 2,
}

impl FloorStyle {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Data,
            2 => Self::Iso,
            _ => Self::None,
        }
    }
}

/// Coordinate frame style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum CoordStyle {
    /// No frame.
    None = 0,
    /// Full box.
    #[default]
    Box = 1,
    /// Frame only.
    Frame = 2,
}

impl CoordStyle {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Self::None,
            2 => Self::Frame,
            _ => Self::Box,
        }
    }
}

/// Color legend placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum LegendLayout {
    /// Prefer left when face-wall mode is on, else right.
    #[default]
    Auto = 0,
    /// Force left bar.
    LeftBar = 1,
    /// Force right bar.
    RightBar = 2,
}

impl LegendLayout {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::LeftBar,
            2 => Self::RightBar,
            _ => Self::Auto,
        }
    }
}

/// Bit flags for which box sides show grid lines (bit0=+X … extend as needed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GridSides(pub u32);

impl GridSides {
    /// All sides.
    pub const ALL: Self = Self(0xffff_ffff);
    /// None.
    pub const NONE: Self = Self(0);
}
