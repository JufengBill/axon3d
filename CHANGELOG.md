# Changelog

## Unreleased

### Removed

- Legacy QwtPlot3D C++/Qt tree (`src/`, `include/`, old `examples/`, `3rdparty/gl2ps`, qmake/`HYPlotGraph` project files)
- Attribution retained in `docs/COPYING.QwtPlot3D` and `NOTICE`

## 0.1.0 — 2026-12-13

### Added

- Workspace crates: `axon3d-core`, `axon3d-render` (glow), `axon3d-ffi` (`axon3d` cdylib)
- C ABI: grid load, view/OROS, resize, map_world_to_widget, overlays, axis titles, gl_init/paint
- Qt host: `bindings/qt/Axon3DWidget` + `examples/qt_surface`
- OROS face-wall projection (open source)
- Mesh stride downsampling for large grids
- Color legend (screen-space bar), axis box, PNG via Qt grab
- Docs: capability matrix, ABI, performance notes
- GitHub Actions CI (`cargo test` on Windows)

### Notes

- Inspired by QwtPlot3D (attribution only; no upstream sources in tree after cleanup branch)
- HYCode integration deferred (feature-flag dual track later)
