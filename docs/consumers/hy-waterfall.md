# Reference consumer notes: HY waterfall (non-normative)

This file is **not** part of the public ABI. It records how HYCode's
`HYWaterFallPlot` may map onto Axon3D's generic APIs when dual-tracking.

| HY call / need | Public Axon3D API |
|---|---|
| `loadData` / grid Z | `axon3d_load_grid_f64` / `axon3d_load_xyz_grid_f64` |
| `setColorMap` | `axon3d_set_colormap_rgba` |
| plot style toolbar | `axon3d_set_plot_style` |
| floor / coord style | `axon3d_set_floor_style` / `axon3d_set_coord_style` |
| Face-wall / iso view | `axon3d_set_view_mode` / `axon3d_set_wall_view` |
| Perspective free orbit | `axon3d_set_view_mode(FreeOrbit)` + `axon3d_set_ortho(0)` + `axon3d_set_rotation` |
| tracers / slices | `axon3d_add_overlay_polyline` |
| click / tracer drag / zoom rubber | `axon3d_get_view_matrices` → host `WaterfallTracerDrawable` pick |
| floor pick ray | `axon3d_map_widget_to_ray` (optional; matrices path preferred) |
| axis majors hint | `axon3d_set_axis_majors` (interval count, Qwt parity) |
| nice tick positions | `axon3d_axis_tick_values` / `axon3d_major_ticks` |
| tick **text** (Prefixed / Fixed / …) | Host `HyLinearTicScale` / `HY_FormatNumber` → `axon3d_set_axis_tick_labels` |
| legend | `axon3d_set_legend_*` |
| floor / coord / grid | `axon3d_set_floor_style` / `set_coord_style` / `set_grid_sides` |
| disable built-in mouse | `axon3d_set_mouse_enabled(0)` |
| large rebuild wait | `axon3d_mesh_needs_rebuild` |
| orbit / wall drag paint | Host: `requestUpdate()` / `update()` only; **do not** sync `repaint`+`processEvents` each move |
| auto majors while dragging | Defer `applyAutoMajorsFromViewport` + label push until mouse release |

Product UI, settings persistence, spectrum notation, and OROS mouse constraints stay in HYCode.
