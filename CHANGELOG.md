# Changelog

## 0.2.0 — 2026-12-13

### Added

- Public surface API: colormap stops, plot/floor/coord styles, axis log/majors/labels
- Legend visibility/majors/layout, grid sides, mouse enable policy
- `axon3d_load_xyz_grid_f64`, `axon3d_mesh_needs_rebuild`, viewport shift
- Face-wall projection: `axon3d_set_face_wall`, `axon3d_set_wall_view`
- Docs: INTEGRATING.md, expanded capability matrix, consumers/hy-waterfall.md (non-normative)
- examples/c_min sketch; qt_surface style/log/legend controls
- Packaging: `build_ffi.ps1` aliases `axon3d.lib` for MSVC

### Notes

- ABI is still 0.x (may break). No product-specific symbols in the public API.
- HY dual-track host lives in HYCode (`axon3dhost/`) behind `HY_USE_AXON3D` (default off).

## 0.1.0 — 2026-12-13

- Initial engine: core/render/ffi, face-wall view, overlays, Qt host, CI
