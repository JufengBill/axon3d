# Reference consumer notes: HY waterfall (non-normative)

This file is **not** part of the public ABI. It records how HYCode's
`HYWaterFallPlot` may map onto Axon3D's generic APIs when dual-tracking.

| HY call / need | Public Axon3D API |
|---|---|
| `loadData` / grid Z | `axon3d_load_grid_f64` / `axon3d_load_xyz_grid_f64` |
| `setColorMap` | `axon3d_set_colormap_rgba` |
| plot style toolbar | `axon3d_set_plot_style` |
| floor / coord style | `axon3d_set_floor_style` / `axon3d_set_coord_style` |
| Face-wall / iso view | `axon3d_set_face_wall` / `axon3d_set_wall_view` |
| tracers / slices | `axon3d_add_overlay_polyline` |
| axis formats / log | `axon3d_set_axis_*` + host-formatted labels |
| legend | `axon3d_set_legend_*` |
| disable built-in mouse | `axon3d_set_mouse_enabled(0)` |
| large rebuild wait | `axon3d_mesh_needs_rebuild` |

Product UI, settings persistence, and spectrum-specific hit-testing stay in HYCode.
