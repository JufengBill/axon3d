# Axon3D

Open-source **3D surface/plot engine** in Rust with a stable **C ABI** for Qt,
C++, and other hosts. Inspired by [QwtPlot3D](https://qwtplot3d.sourceforge.net/);
product identity is **Axon3D** only.

**Repo:** https://github.com/JufengBill/axon3d  
**Version:** 0.2.0

## Who is this for?

- Third-party Qt/C++ apps that need grid surfaces, axes, colormaps, overlays
- Internal products (e.g. HY waterfall) that consume the **same public ABI**

No HYCode dependency for building or using the library.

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

Docs: [INTEGRATING.md](docs/INTEGRATING.md) · [ABI.md](docs/ABI.md) · [capability-matrix.md](docs/capability-matrix.md)

## Features (v0.2)

- Grid / XYZ-sample surfaces → VBO (no display lists)
- Plot styles, floor/coord styles, colormap stops
- Linear/log axis flags, legend layouts, grid sides
- Euler + **OROS** projection, overlays, `map_world_to_widget`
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

MIT OR Apache-2.0 for Axon3D code; see `NOTICE` and `docs/COPYING.QwtPlot3D`.
