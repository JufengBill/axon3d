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
    /// QwtPlot3D PACKETLINES: one colored LINE_STRIP per column (no fill).
    PacketLines = 5,
}

impl PlotStyle {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Self::None,
            2 => Self::FilledMesh,
            3 => Self::Wireframe,
            4 => Self::Points,
            5 => Self::PacketLines,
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

/// High-level camera / projection mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum ViewMode {
    /// Free Euler orbit.
    #[default]
    FreeOrbit = 0,
    /// Isometric face-wall projection.
    FaceWall = 1,
}

impl ViewMode {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::FaceWall,
            _ => Self::FreeOrbit,
        }
    }
}

/// Color legend placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum LegendLayout {
    /// Face-wall → axis-attached; free orbit → right bar.
    #[default]
    Auto = 0,
    /// Screen-space left bar.
    LeftBar = 1,
    /// Screen-space right bar.
    RightBar = 2,
    /// World-space bar on the left-front vertical wall (with thickness).
    AxisAttached = 3,
}

impl LegendLayout {
    /// From C ABI int.
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::LeftBar,
            2 => Self::RightBar,
            3 => Self::AxisAttached,
            _ => Self::Auto,
        }
    }
}

/// Bit flags for which of the 12 cuboid edges are drawn (order matches `axis_box_lines`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxEdges(pub u32);

impl BoxEdges {
    /// Bottom front  (y=min, z=min): corners 0–1
    pub const BOTTOM_FRONT: u32 = 1 << 0;
    /// Bottom right  (x=max, z=min): 1–2
    pub const BOTTOM_RIGHT: u32 = 1 << 1;
    /// Bottom back   (y=max, z=min): 2–3
    pub const BOTTOM_BACK: u32 = 1 << 2;
    /// Bottom left   (x=min, z=min): 3–0
    pub const BOTTOM_LEFT: u32 = 1 << 3;
    /// Top front     (y=min, z=max): 4–5
    pub const TOP_FRONT: u32 = 1 << 4;
    /// Top right     (x=max, z=max): 5–6
    pub const TOP_RIGHT: u32 = 1 << 5;
    /// Top back      (y=max, z=max): 6–7
    pub const TOP_BACK: u32 = 1 << 6;
    /// Top left      (x=min, z=max): 7–4
    pub const TOP_LEFT: u32 = 1 << 7;
    /// Vertical front-left  (x=min, y=min): 0–4
    pub const VERT_FRONT_LEFT: u32 = 1 << 8;
    /// Vertical front-right (x=max, y=min): 1–5
    pub const VERT_FRONT_RIGHT: u32 = 1 << 9;
    /// Vertical back-right  (x=max, y=max): 2–6
    pub const VERT_BACK_RIGHT: u32 = 1 << 10;
    /// Vertical back-left   (x=min, y=max): 3–7
    pub const VERT_BACK_LEFT: u32 = 1 << 11;

    /// All 12 edges.
    pub const ALL: Self = Self(0x0fff);
    /// None.
    pub const NONE: Self = Self(0);
    /// The three open-side silhouette edges often hidden in isometric plots:
    /// top-front, top-right, front-right vertical.
    pub const OPEN_SILHOUETTE: u32 =
        Self::TOP_FRONT | Self::TOP_RIGHT | Self::VERT_FRONT_RIGHT;
    /// Full box minus the open silhouette (keep floor/left/back rim).
    pub const OPEN_ISOMETRIC: Self = Self(Self::ALL.0 & !Self::OPEN_SILHOUETTE);

    /// Whether a bit is set.
    pub fn has(self, bit: u32) -> bool {
        self.0 & bit != 0
    }
}

impl Default for BoxEdges {
    fn default() -> Self {
        Self::ALL
    }
}

/// Bit flags for which box faces show grid lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GridSides(pub u32);

impl GridSides {
    /// Floor face (z = min).
    pub const FLOOR: u32 = 1 << 0;
    /// Left wall (x = min).
    pub const LEFT: u32 = 1 << 1;
    /// Back wall (y = max).
    pub const BACK: u32 = 1 << 2;
    /// Right wall (x = max).
    pub const RIGHT: u32 = 1 << 3;
    /// Front wall (y = min).
    pub const FRONT: u32 = 1 << 4;
    /// Top face (z = max).
    pub const TOP: u32 = 1 << 5;

    /// Common open-plot walls: floor + left + back.
    pub const DEFAULT_WALLS: Self = Self(Self::FLOOR | Self::LEFT | Self::BACK);
    /// All faces.
    pub const ALL: Self = Self(0xffff_ffff);
    /// None.
    pub const NONE: Self = Self(0);

    /// Whether a bit is set.
    pub fn has(self, bit: u32) -> bool {
        self.0 & bit != 0
    }
}
