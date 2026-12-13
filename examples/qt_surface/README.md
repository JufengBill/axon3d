# qt_surface

Minimal Qt5/Qt6 demo for the property-driven Axon3D widget.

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

## Minimal integration

```cpp
auto* plot = new Axon3DWidget;
plot->setViewMode(Axon3DWidget::FaceWall);
plot->setLegendVisible(true);
plot->setCoordStyle(Axon3DWidget::Box);
plot->loadGrid(z, cols, rows, xmin, xmax, ymin, ymax);
```

## Controls

- `viewMode` / `coordStyle` / `plotStyle`
- Legend, ortho, background, log-Z
- Left-drag: rotate (or face-wall skew/open)
- Wheel: zoom
- Buttons: stride, overlay polyline, save PNG

See `docs/INTEGRATING.md`.
