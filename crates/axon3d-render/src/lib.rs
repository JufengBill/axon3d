//! Rendering facade for Axon3D. Phase 0 is a stub: mesh extraction only.
//!
//! Later: glow/OpenGL draw path that assumes the host already made a GL context
//! current (Qt `QOpenGLWidget::paintGL`).

#![deny(missing_docs)]

use axon3d_core::{GridData, Triple};

/// Triangle mesh in world space (interleaved-friendly).
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    /// Vertex positions.
    pub positions: Vec<Triple>,
    /// Optional per-vertex normals.
    pub normals: Vec<Triple>,
    /// Triangle indices.
    pub indices: Vec<u32>,
}

impl Mesh {
    /// Empty mesh.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Build a triangle mesh from regular grid data (two tris per cell).
pub fn mesh_from_grid(grid: &GridData) -> Mesh {
    let cols = grid.cols as usize;
    let rows = grid.rows as usize;
    if cols < 2 || rows < 2 {
        return Mesh::new();
    }

    let mut positions = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        let y = grid.ymin + (grid.ymax - grid.ymin) * (r as f64) / ((rows - 1) as f64);
        for c in 0..cols {
            let x = grid.xmin + (grid.xmax - grid.xmin) * (c as f64) / ((cols - 1) as f64);
            let z = grid.z[r * cols + c];
            positions.push(Triple::new(x, y, z));
        }
    }

    let mut indices = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            let i0 = (r * cols + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + cols as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
    }

    Mesh {
        positions,
        normals: Vec::new(),
        indices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axon3d_core::GridData;

    #[test]
    fn two_by_two_grid_makes_two_tris() {
        let g = GridData::from_z(vec![0.0, 0.0, 0.0, 1.0], 2, 2, 0.0, 1.0, 0.0, 1.0).unwrap();
        let m = mesh_from_grid(&g);
        assert_eq!(m.positions.len(), 4);
        assert_eq!(m.triangle_count(), 2);
    }
}
