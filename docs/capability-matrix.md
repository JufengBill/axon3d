# Axon3D capability matrix

Priority: **P0** = v0.1 / waterfall-min; **P1** = soon after; **P2** = later / non-goal this quarter.

| Area | Capability | Priority | Status | Notes |
|---|---|---|---|---|
| Data | Grid Z matrix `load_grid_f64` | P0 | done | |
| Data | Triple grid / mesh cells | P1 | — | |
| Data | Parametric / function sampling | P2 | — | |
| View | Rotation / shift / scale / zoom | P0 | done | |
| View | Ortho / perspective | P0 | done | |
| View | OROS face-wall + skew/open/height | P0 | done | Open-sourced |
| View | Viewport shift | P0 | done | In `ViewParams` |
| Project | `map_world_to_widget` | P0 | done | |
| Mesh | Triangle mesh from grid | P0 | done | |
| Mesh | Vertex normals | P0 | done | |
| Mesh | Vertex colormap (linear) | P0 | done | |
| Render | VBO/IBO OpenGL (glow) | P0 | done | Host GL context |
| Render | `axon3d_paint` | P0 | done | |
| Render | Lighting | P1 | partial | Simple diffuse in shader |
| Axes | Coordinate box | P0 | done | Wire box |
| Axes | Linear tick labels | P1 | — | Titles via Qt |
| Axes | Log scale | P1 | — | |
| Legend | Color bar (OROS left / right) | P0 | done | NDC bar |
| Titles | Screen-fixed axis titles | P0 | done | Qt `QPainter` |
| Overlay | Polyline strips | P0 | done | |
| IO | PNG via Qt grab | P0 | done | `savePng` |
| IO | Vector (gl2ps) | P2 | — | |
| Host | Qt `QOpenGLWidget` shell | P0 | done | |
| Host | Mouse orbit / OROS drag | P0 | done | |
| Perf | View change without mesh rebuild | P0 | done | |
| Perf | Large grid downsample | P0 | done | `mesh_stride` |
| Backend | wgpu | P2 | — | |
| Plot | VolumePlot / Enrichments | P2 | — | |

## HY waterfall mapping

| HY need | Axon3D |
|---|---|
| Surface + colormap | Grid + jet-like colormap + VBO |
| OROS isometric | `axon3d_set_oros_*` |
| Screen axis titles | Qt overlay |
| Tracers | Overlay polylines + map API |
| Smooth drag | Matrix-only updates + optional stride |
