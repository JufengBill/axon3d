# Changelog

## 0.3.1 — 2026-12-13

### Added

- `axon3d_map_widget_to_ray` / `axon3d_get_view_matrices` for host pick, tracer drag, zoom rubber
- Logical (dpi-aware) widget mapping for `map_world_to_widget` so Qt mouse / QPainter coords match
- Qwt-style linear tick autoscale (`{1,2,5}×10ⁿ`): `major_ticks` / `linear_autoscale` in core; FFI `axon3d_major_ticks` / `axon3d_axis_tick_values`
- Docs: majors = interval hint; host formats labels; async `update` during drag (see `ABI.md`, `INTEGRATING.md`)

### Changed

- `set_axis_majors` semantics clarified as requested **interval** count (Qwt `Axis::setMajors` parity); grid/labels share nice tick positions

## 0.3.0 — 2026-12-13

### Added

- Property-driven Qt widget (`Q_PROPERTY` for viewMode, background, styles, legend, gridSides, boxEdges, titles, …)
- `boxEdges` / `axon3d_set_box_edges` + `setHideOpenSilhouette` (hide top-front / top-right / front-right)
- `LegendLayout::AxisAttached` world-space color bar on thick left-front wall + `legendWallThickness`
- Wall/frame colors as properties: `leftWallColor`, `backWallColor`, `floorWallColor`, `boxEdgeColor`, `gridLineColor` (+ ABI `axon3d_set_wall_color_rgba`); default background black
- `PlotStyle::PacketLines` (ABI 5): QwtPlot3D-style colored column strips without surface fill; unlit vertex color
- `axon3d_set_view_mode` / `axon3d_get_view_mode`
- `axon3d_set_background_rgba` / `axon3d_get_background_rgba`
- Getters for plot/floor/coord style, legend, grid sides, zoom, ortho, rotation, wall view, mesh stride
- `GridSides` bits: FLOOR / LEFT / BACK / RIGHT / FRONT / TOP; default walls = floor+left+back
- Face grid lines from axis majors; Qt overlay draws legend tick labels

### Changed

- Default `perfHudVisible` is **false** (open-source control default)
- Default coord style remains Box; default grid sides are DEFAULT_WALLS
- Version bump to 0.3.0

## 0.2.0 — 2026-12-13

### Added

- Public surface API: colormap stops, plot/floor/coord styles, axis log/majors/labels
- Legend visibility/majors/layout, grid sides, mouse enable policy
- `axon3d_load_xyz_grid_f64`, `axon3d_mesh_needs_rebuild`, viewport shift
- Face-wall projection: `axon3d_set_face_wall`, `axon3d_set_wall_view`
- Docs and qt_surface / c_min examples

### Notes

- ABI is still 0.x (may break). No product-specific symbols in the public API.

## 0.1.0 — 2026-12-13

- Initial engine: core/render/ffi, face-wall view, overlays, Qt host, CI
