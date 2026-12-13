# Axon3D C ABI v0.2

Header: [`bindings/cpp/axon3d.h`](../bindings/cpp/axon3d.h)  
Library: `axon3d` cdylib (`axon3d.dll` / `libaxon3d.so`)

## Contract

1. Host owns the OpenGL **3.3+** context; call `axon3d_gl_init` once with `getProcAddress`.
2. `axon3d_resize` on resize; `axon3d_paint` each frame while context is current.
3. View / face-wall / zoom changes do **not** rebuild mesh VBOs.
4. Grid, stride, colormap, or style that alters tessellation sets rebuild dirty; query with `axon3d_mesh_needs_rebuild`.
5. No product-specific symbols in this ABI.

## Enumerations (C ints)

| Name | Values |
|---|---|
| Plot style | 0=none, 1=filled, 2=filled_mesh, 3=wireframe, 4=points |
| Floor style | 0=none, 1=data, 2=iso |
| Coord style | 0=none, 1=box, 2=frame |
| Axis id | 0=X, 1=Y, 2=Z |
| Legend layout | 0=auto, 1=left_bar, 2=right_bar |

## Core lifecycle

`create` / `destroy` / `load_grid_f64` / `load_xyz_grid_f64` / `set_mesh_stride` /
`gl_init` / `paint` / `resize` / `hull` / `map_world_to_widget`

## Appearance & interaction

`set_colormap_rgba` / `set_plot_style` / `set_floor_style` / `set_coord_style` /
`set_axis_log` / `set_axis_majors` / `set_axis_tick_labels` /
`set_legend_visible` / `set_legend_majors` / `set_legend_layout` /
`set_grid_sides` / `set_mouse_enabled` / `mesh_needs_rebuild` /
overlays & axis titles / view & face-wall (`set_face_wall`, `set_wall_view`)

## Versioning

- v0.x may break ABI; document in CHANGELOG.
- v1.0+ prefers additive changes.

## Packaging (Windows MSVC)

Rust emits `axon3d.dll` + `axon3d.dll.lib`. For qmake `-laxon3d`, copy/alias to `axon3d.lib` (`scripts/build_ffi.ps1` does this).
