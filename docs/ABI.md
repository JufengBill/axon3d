# Axon3D C ABI v0.3

Header: [`bindings/cpp/axon3d.h`](../bindings/cpp/axon3d.h)  
Library: `axon3d` cdylib (`axon3d.dll` / `libaxon3d.so`)

## Contract

1. Host owns the OpenGL **3.3+** context; call `axon3d_gl_init` once with `getProcAddress`.
2. `axon3d_resize` on resize; `axon3d_paint` each frame while context is current.
3. View / face-wall / zoom / background changes do **not** rebuild mesh VBOs.
4. Grid, stride, colormap, or style that alters tessellation sets rebuild dirty; query with `axon3d_mesh_needs_rebuild`.
5. No product-specific symbols in this ABI.

## Enumerations (C ints)

| Name | Values |
|---|---|
| Plot style | 0=none, 1=filled, 2=filled_mesh, 3=wireframe, 4=points |
| Floor style | 0=none, 1=data, 2=iso |
| Coord style | 0=none, 1=box, 2=frame |
| Axis id | 0=X, 1=Y, 2=Z |
| Legend layout | 0=auto, 1=left_bar, 2=right_bar, 3=axis_attached |
| View mode | 0=free_orbit, 1=face_wall |
| Grid sides | bit0=FLOOR, bit1=LEFT, bit2=BACK, bit3=RIGHT, bit4=FRONT, bit5=TOP |
| Box edges | 12 bits; bit4=top_front, bit5=top_right, bit9=vert_front_right (open silhouette) |

## Core lifecycle

`create` / `destroy` / `load_grid_f64` / `load_xyz_grid_f64` / `set_mesh_stride` /
`gl_init` / `paint` / `resize` / `hull` / `map_world_to_widget` /
`map_widget_to_ray` / `get_view_matrices`

## Appearance & interaction

`set_colormap_rgba` / `set_plot_style` / `set_floor_style` / `set_coord_style` /
`set_axis_log` / `get_axis_log` / `set_axis_majors` / `get_axis_majors` /
`major_ticks` / `axis_tick_values` / `set_axis_tick_labels` /
`set_legend_*` / `set_grid_sides` / `set_box_edges` / `set_mouse_enabled` /
`set_view_mode` / `set_face_wall` / `set_wall_view` /
`set_background_rgba` / overlays & axis titles / matching `get_*` where listed in the header

## Axis majors & tick values

| API | Contract |
|---|---|
| `axon3d_set_axis_majors(h, axis, majors)` | `majors` = requested major **interval** count (QwtPlot3D `Axis::setMajors` parity), not the final label count. |
| `axon3d_get_axis_majors` | Returns that interval hint (default 5). |
| `axon3d_major_ticks(min, max, majors, is_log, out, cap)` | Fills nice tick **positions**. Linear: `{1,2,5}×10ⁿ` autoscale (same idea as Qwt `LinearAutoScaler`); returned length is typically `actual_intervals + 1` and may differ from `majors`. Log: even geometric samples, length ≈ `majors` (clamped ≥2). Returns count written into `out[0..cap)`. |
| `axon3d_axis_tick_values(h, axis, out, cap)` | Same algorithm using document hull + stored majors/log for that axis. |
| `axon3d_set_axis_tick_labels` | Host-formatted UTF-8 strings. Prefer one label per value from `major_ticks` / `axis_tick_values` so grids and text share the same positions. Empty → engine fallback numeric format. |

Grid lines use the same `major_ticks` positions. Number formatting (SI `k` / fixed decimals / scientific) stays in the host.

## Versioning

- v0.x may break ABI; document in CHANGELOG.
- v1.0+ prefers additive changes.

## Packaging (Windows MSVC)

Rust emits `axon3d.dll` + `axon3d.dll.lib`. For qmake `-laxon3d`, copy/alias to `axon3d.lib` (`scripts/build_ffi.ps1` does this).
