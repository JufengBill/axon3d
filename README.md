# Axon3D

Rust 3D surface/plot engine with a stable C ABI for Qt / C++ hosts.
Inspired by [QwtPlot3D](https://qwtplot3d.sourceforge.net/) (reference sources kept in-tree); public identity is **Axon3D** only.

**Repo:** https://github.com/JufengBill/axon3d

## Features (v0.1)

- Grid surfaces → VBO mesh (no display lists)
- Euler orbit + **OROS** face-wall projection
- Linear colormap, axis box, screen-space color legend
- Overlay polylines + `map_world_to_widget`
- Mesh stride downsampling for large grids
- Qt `QOpenGLWidget` host + `examples/qt_surface`

## Build (Rust)

```bash
rustup default stable   # MSVC on Windows
cargo test --workspace
cargo build -p axon3d-ffi --release
# → target/release/axon3d.dll (Windows)
```

## Build Qt demo

```bash
cargo build -p axon3d-ffi --release
cd examples/qt_surface
qmake qt_surface.pro
# nmake / mingw32-make / jom
```

## Layout

```
crates/axon3d-core|render|ffi
bindings/cpp/axon3d.h
bindings/qt/Axon3DWidget.*
examples/qt_surface/
docs/   # DECISIONS, capability-matrix, ABI, PERF
src/ include/   # legacy C++ reference only
```

## License

- Historical QwtPlot3D sources: `COPYING` (zlib-style).
- New Axon3D code: MIT OR Apache-2.0.
- See `NOTICE`.
