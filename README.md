# Axon3D

Open-source **3D surface/plot engine** in Rust with a stable **C ABI** and a
**property-driven Qt widget** for Qt/C++ hosts.

**Repo:** https://github.com/JufengBill/axon3d  
**Version:** 0.3.1

## Who is this for?

- Third-party Qt/C++ apps that need grid surfaces, axes, colormaps, overlays
- Hosts that want **new → set properties → loadGrid → show** with little boilerplate

## Quick start

```powershell
# Tests
cargo test --workspace

# Native library (Windows)
.\scripts\build_ffi.ps1
# → target\release\axon3d.dll (+ axon3d.lib for MSVC)

# Qt demo
cd examples\qt_surface
qmake qt_surface.pro
nmake release
```

Minimal Qt:

```cpp
auto* plot = new Axon3DWidget;
plot->setViewMode(Axon3DWidget::FaceWall);
plot->setLegendVisible(true);
plot->setCoordStyle(Axon3DWidget::Box);
plot->loadGrid(z, cols, rows, xmin, xmax, ymin, ymax);
```

Docs: [INTEGRATING.md](docs/INTEGRATING.md) · [ABI.md](docs/ABI.md) · [capability-matrix.md](docs/capability-matrix.md)

## Features (v0.3.1)

- Grid / XYZ-sample surfaces → VBO
- `Q_PROPERTY` appearance: viewMode, background, box/frame, legend, grid sides
- Euler + **face-wall** projection, overlays, `map_world_to_widget` / `map_widget_to_ray` / `get_view_matrices`
- Mesh stride + rebuild dirty flag
- Mouse enable/disable for host-driven UIs
- Official Qt `QOpenGLWidget` host

## Layout

```
crates/axon3d-core|render|ffi
bindings/cpp/axon3d.h
bindings/qt/
examples/qt_surface/  examples/c_min/
docs/
```

## License

MIT OR Apache-2.0. See `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
