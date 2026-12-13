//! CPU mesh generation with normals and vertex colors.

use crate::{BoxEdges, ColorRgba, GridData, GridSides, Hull, LinearColormap, Triple, major_ticks};

/// Interleaved-friendly colored triangle mesh.
#[derive(Debug, Clone, Default)]
pub struct ColoredMesh {
    /// Positions.
    pub positions: Vec<Triple>,
    /// Normals.
    pub normals: Vec<Triple>,
    /// Vertex colors.
    pub colors: Vec<ColorRgba>,
    /// Indices.
    pub indices: Vec<u32>,
}

impl ColoredMesh {
    /// Triangle count.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Build colored mesh from grid + colormap.
pub fn mesh_from_grid_colored(grid: &GridData, cmap: &LinearColormap) -> ColoredMesh {
    mesh_from_grid_colored_ex(grid, cmap, false)
}

/// Build colored mesh; when `log_z` is set, colormap uses log of positive Z.
pub fn mesh_from_grid_colored_ex(
    grid: &GridData,
    cmap: &LinearColormap,
    log_z: bool,
) -> ColoredMesh {
    let cols = grid.cols as usize;
    let rows = grid.rows as usize;
    if cols < 2 || rows < 2 {
        return ColoredMesh::default();
    }

    let hull = grid.hull();
    let (zmin, zmax) = if log_z {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for v in &grid.z {
            if *v > 0.0 {
                lo = lo.min(*v);
                hi = hi.max(*v);
            }
        }
        if !lo.is_finite() {
            (hull.min.z, hull.max.z)
        } else {
            (lo.ln(), hi.ln())
        }
    } else {
        (hull.min.z, hull.max.z)
    };

    let mut positions = Vec::with_capacity(cols * rows);
    let mut colors = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            let p = Triple::new(grid.x_at(c as u32), grid.y_at(r as u32), grid.z_at(c as u32, r as u32));
            positions.push(p);
            let cv = if log_z && p.z > 0.0 { p.z.ln() } else { p.z };
            colors.push(cmap.map(cv, zmin, zmax));
        }
    }

    let mut normals = vec![Triple::zero(); cols * rows];
    let mut indices = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            let i0 = (r * cols + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + cols as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
            accumulate_normal(&positions, &mut normals, i0, i2, i1);
            accumulate_normal(&positions, &mut normals, i1, i2, i3);
        }
    }
    for n in &mut normals {
        let len = n.length();
        if len > 1e-12 {
            *n = Triple::new(n.x / len, n.y / len, n.z / len);
        } else {
            *n = Triple::new(0.0, 0.0, 1.0);
        }
    }

    ColoredMesh {
        positions,
        normals,
        colors,
        indices,
    }
}

fn accumulate_normal(pos: &[Triple], normals: &mut [Triple], ia: u32, ib: u32, ic: u32) {
    let a = pos[ia as usize];
    let b = pos[ib as usize];
    let c = pos[ic as usize];
    let ab = b - a;
    let ac = c - a;
    let nx = ab.y * ac.z - ab.z * ac.y;
    let ny = ab.z * ac.x - ab.x * ac.z;
    let nz = ab.x * ac.y - ab.y * ac.x;
    let n = Triple::new(nx, ny, nz);
    for idx in [ia, ib, ic] {
        let cur = normals[idx as usize];
        normals[idx as usize] = cur + n;
    }
}

/// Axis box wire lines (12 edges) in world space.
pub fn axis_box_lines(hull: Hull) -> Vec<[Triple; 2]> {
    axis_box_lines_masked(hull, BoxEdges::ALL)
}

/// Cuboid edges filtered by `BoxEdges` bit mask (bit i → edge i).
pub fn axis_box_lines_masked(hull: Hull, mask: BoxEdges) -> Vec<[Triple; 2]> {
    let a = hull.min;
    let b = hull.max;
    let corners = [
        Triple::new(a.x, a.y, a.z),
        Triple::new(b.x, a.y, a.z),
        Triple::new(b.x, b.y, a.z),
        Triple::new(a.x, b.y, a.z),
        Triple::new(a.x, a.y, b.z),
        Triple::new(b.x, a.y, b.z),
        Triple::new(b.x, b.y, b.z),
        Triple::new(a.x, b.y, b.z),
    ];
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    edges
        .iter()
        .enumerate()
        .filter(|(idx, _)| mask.0 & (1u32 << idx) != 0)
        .map(|(_, &(i, j))| [corners[i], corners[j]])
        .collect()
}

/// Grid lines on selected box faces (FLOOR / LEFT / BACK / …).
pub fn face_grid_lines(
    hull: Hull,
    sides: GridSides,
    majors_x: u32,
    majors_y: u32,
    majors_z: u32,
) -> Vec<[Triple; 2]> {
    let a = hull.min;
    let b = hull.max;
    let mut segs = Vec::new();

    if sides.has(GridSides::FLOOR) {
        for y in major_ticks(a.y, b.y, majors_y, false) {
            segs.push([Triple::new(a.x, y, a.z), Triple::new(b.x, y, a.z)]);
        }
        for x in major_ticks(a.x, b.x, majors_x, false) {
            segs.push([Triple::new(x, a.y, a.z), Triple::new(x, b.y, a.z)]);
        }
    }
    if sides.has(GridSides::LEFT) {
        for y in major_ticks(a.y, b.y, majors_y, false) {
            segs.push([Triple::new(a.x, y, a.z), Triple::new(a.x, y, b.z)]);
        }
        for z in major_ticks(a.z, b.z, majors_z, false) {
            segs.push([Triple::new(a.x, a.y, z), Triple::new(a.x, b.y, z)]);
        }
    }
    if sides.has(GridSides::BACK) {
        for x in major_ticks(a.x, b.x, majors_x, false) {
            segs.push([Triple::new(x, b.y, a.z), Triple::new(x, b.y, b.z)]);
        }
        for z in major_ticks(a.z, b.z, majors_z, false) {
            segs.push([Triple::new(a.x, b.y, z), Triple::new(b.x, b.y, z)]);
        }
    }
    if sides.has(GridSides::RIGHT) {
        for y in major_ticks(a.y, b.y, majors_y, false) {
            segs.push([Triple::new(b.x, y, a.z), Triple::new(b.x, y, b.z)]);
        }
        for z in major_ticks(a.z, b.z, majors_z, false) {
            segs.push([Triple::new(b.x, a.y, z), Triple::new(b.x, b.y, z)]);
        }
    }
    if sides.has(GridSides::FRONT) {
        for x in major_ticks(a.x, b.x, majors_x, false) {
            segs.push([Triple::new(x, a.y, a.z), Triple::new(x, a.y, b.z)]);
        }
        for z in major_ticks(a.z, b.z, majors_z, false) {
            segs.push([Triple::new(a.x, a.y, z), Triple::new(b.x, a.y, z)]);
        }
    }
    if sides.has(GridSides::TOP) {
        for y in major_ticks(a.y, b.y, majors_y, false) {
            segs.push([Triple::new(a.x, y, b.z), Triple::new(b.x, y, b.z)]);
        }
        for x in major_ticks(a.x, b.x, majors_x, false) {
            segs.push([Triple::new(x, a.y, b.z), Triple::new(x, b.y, b.z)]);
        }
    }
    segs
}

/// Color-legend quad strip in NDC-ish vertical bar (CPU helper for legend samples).
pub fn legend_color_samples(cmap: &LinearColormap, steps: usize) -> Vec<ColorRgba> {
    let steps = steps.max(2);
    (0..steps)
        .map(|i| cmap.map_norm(i as f32 / (steps - 1) as f32))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colored_mesh_has_normals() {
        let g = GridData::from_z(vec![0.0, 0.0, 0.0, 1.0], 2, 2, 0.0, 1.0, 0.0, 1.0).unwrap();
        let m = mesh_from_grid_colored(&g, &LinearColormap::default());
        assert_eq!(m.triangle_count(), 2);
        assert_eq!(m.normals.len(), 4);
        assert_eq!(m.colors.len(), 4);
    }

    #[test]
    fn face_grid_has_floor_segments() {
        let hull = Hull {
            min: Triple::new(0.0, 0.0, 0.0),
            max: Triple::new(1.0, 1.0, 1.0),
        };
        let segs = face_grid_lines(hull, GridSides::DEFAULT_WALLS, 3, 3, 3);
        assert!(!segs.is_empty());
    }
}
