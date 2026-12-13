# Axon3D C ABI v0.1

Header: [`bindings/cpp/axon3d.h`](../bindings/cpp/axon3d.h)  
Library: `axon3d.dll` / `libaxon3d.so` / `libaxon3d.dylib` (from `cargo build -p axon3d-ffi`)

## Contract

1. Host creates and makes current an OpenGL **3.3+ core** context (Qt `QOpenGLWidget`).
2. Call `axon3d_gl_init(h, getProcAddress)` once.
3. Call `axon3d_resize` on resize; `axon3d_paint` each frame while context is current.
4. Changing rotation / OROS / zoom does **not** rebuild GPU mesh buffers.
5. Changing grid or `mesh_stride` marks mesh dirty and rebuilds VBO on next paint.

## Migration from QwtPlot3D (subset)

| QwtPlot3D | Axon3D |
|---|---|
| `SurfacePlot::loadFromData` | `axon3d_load_grid_f64` |
| `setRotation` | `axon3d_set_rotation` |
| `setZoom` / `setScale` / `setShift` | matching `axon3d_set_*` |
| `setOrosFaceWall` / `setOrosView` | `axon3d_set_oros_*` |
| `mapWorldToWidget` | `axon3d_map_world_to_widget` |
| `setOverlayDrawable` | `axon3d_add_overlay_polyline` |
| `setScreenAxisTitles` | `axon3d_set_axis_titles` + Qt `QPainter` |
| Display lists | Removed — VBO only |

## Versioning

v0.1.x may break ABI. From v1.0.0, additive changes preferred; removals need major bump.
