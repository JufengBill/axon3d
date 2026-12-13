# Performance notes (v0.1)

## Design targets

| Scenario | Budget (guidance) | Mechanism |
|---|---|---|
| View / OROS / zoom change | No mesh rebuild; GPU draw only | Matrices as uniforms |
| Grid replace | One VBO/IBO upload | `mesh_dirty` |
| ≥512×512 interactive drag | Prefer `axon3d_set_mesh_stride` ≥2 during drag | Downsample |

## vs legacy QwtPlot3D

Legacy path used OpenGL display lists and often rebuilt on interaction. Axon3D:

- Builds interleaved VBO once per data/stride change
- Applies Euler / OROS via MVP uniform
- Overlay polylines are dynamic line buffers (small)

Quantitative timings depend on GPU/driver; capture with RenderDoc or simple CPU timers around `axon3d_paint` in the Qt demo.
