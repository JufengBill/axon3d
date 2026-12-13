# Axon3D

Rust 3D surface/plot engine with a stable C ABI for Qt / C++ hosts.
API concepts inspired by [QwtPlot3D](https://qwtplot3d.sourceforge.net/); public identity is **Axon3D** only.

**Repo:** https://github.com/JufengBill/axon3d

## Features (v0.1)

- Grid surfaces → VBO mesh (no display lists)
- Euler orbit + **OROS** face-wall projection
- Linear colormap, axis box, screen-space color legend
- Overlay polylines + `map_world_to_widget`
- Mesh stride downsampling for large grids
- Qt `QOpenGLWidget` host + `examples/qt_surface`

## How to test

### 1) Rust unit tests (no Qt)

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
cargo test --workspace
```

### 2) Build the native library

```powershell
.\scripts\build_ffi.ps1
# → target\release\axon3d.dll
```

### 3) Qt visual demo

```powershell
cd examples\qt_surface
qmake qt_surface.pro
# then nmake / jom / mingw32-make
```

Put `target\release\axon3d.dll` next to the exe (or on `PATH`).

**Demo checks**

| Action | Expect |
|---|---|
| Window opens | Colored sinc surface + axis box + color bar |
| Left-drag | Rotates (or OROS skew when checkbox on) |
| Wheel | Zoom |
| Toggle stride | Mesh density changes; drag stays smooth |
| Add mid cursor | Yellow overlay polyline on surface |
| Save PNG | Writes `axon3d_qt_surface.png` |

## Layout

```
crates/axon3d-core|render|ffi
bindings/cpp/axon3d.h
bindings/qt/Axon3DWidget.*
examples/qt_surface/
docs/
scripts/build_ffi.ps1
```

## License

- New Axon3D code: MIT OR Apache-2.0
- QwtPlot3D attribution: `docs/COPYING.QwtPlot3D` + `NOTICE`
