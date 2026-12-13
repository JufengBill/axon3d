# qt_surface

Minimal Qt6/Qt5 demo for Axon3D.

## Prerequisites

- Rust (`rustup`), MSVC toolchain on Windows
- Qt with OpenGL Widgets

## Build

From repo root:

```powershell
.\scripts\build_ffi.ps1
cd examples\qt_surface
qmake qt_surface.pro
nmake   # or mingw32-make / jom
```

Ensure `axon3d.dll` is on `PATH` or beside the exe (`target\release\`).

## Controls

- Plot style / face-wall / log-Z colormap / legend
- Left-drag: rotate (or face-wall skew/open when checked)
- Wheel: zoom
- Buttons: stride, overlay polyline, save PNG

See `docs/INTEGRATING.md` for third-party integration.
