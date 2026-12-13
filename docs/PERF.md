# Performance notes (v0.2)

## On-screen HUD (`examples/qt_surface`)

Enable **Perf HUD** (default on). It shows:

| Field | Meaning |
|---|---|
| `paint ms` / avg | Wall time of `axon3d_paint` this frame / EMA |
| `FPS` | `1000 / avg_paint_ms` (upper bound from CPU timer) |
| `rebuild this frame` | Was mesh dirty **before** paint? Drag / face-wall should stay **no** |
| `grid / stride / verts / tris` | Effective mesh after stride |

**How to compare hosts**

1. Same machine, Release builds, similar grid size.
2. Drag only: Axon3D HUD should show `rebuild=no` and stable paint ms.
3. Toggle stride 1↔4: verts/tris drop; drag paint ms should improve.
4. Reload / log-Z / colormap change: one frame with `rebuild=YES`, then back to `no`.

## Design targets

| Scenario | Budget (guidance) | Mechanism |
|---|---|---|
| View / face-wall / zoom change | No mesh rebuild; GPU draw only | Matrices as uniforms |
| Grid replace | One VBO/IBO upload | `mesh_dirty` |
| ≥512×512 interactive drag | Prefer `axon3d_set_mesh_stride` ≥2 during drag | Downsample |

## Architecture notes

Axon3D:

- Builds interleaved VBO once per data/stride change
- Applies Euler / face-wall via MVP uniform
- Overlay polylines are dynamic line buffers (small)
- `axon3d_mesh_needs_rebuild` / HUD make the difference observable
