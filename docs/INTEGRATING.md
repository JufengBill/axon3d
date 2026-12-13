# Integrating Axon3D

Axon3D is a **host-provided OpenGL context** engine. Prefer the Qt widget’s
**properties** for appearance; use the C ABI when embedding in non-Qt hosts.

## Qt (recommended)

```cpp
#include "Axon3DWidget.h"

auto* plot = new Axon3DWidget(parent);
plot->setViewMode(Axon3DWidget::FaceWall);   // or FreeOrbit
plot->setCoordStyle(Axon3DWidget::Box);
plot->setLegendVisible(true);
plot->setBackgroundColor(QColor::fromRgbF(0.12, 0.12, 0.14));
plot->setAxisTitles(QStringLiteral("Y"), QStringLiteral("X"), QStringLiteral("Z"));
plot->loadGrid(z, cols, rows, xmin, xmax, ymin, ymax);
```

### Useful properties

| Property | Default | Role |
|---|---|---|
| `viewMode` | FreeOrbit | Free Euler vs face-wall |
| `backgroundColor` | black | Clear color |
| `leftWallColor` / `backWallColor` / `floorWallColor` | soft gray+alpha | Soft wall fills |
| `boxEdgeColor` / `gridLineColor` | light / mid gray | Cuboid edges and face grids |
| `coordStyle` | Box | Cuboid frame |
| `gridSides` | FLOOR\|LEFT\|BACK | Face grids |
| `boxEdges` | all 12 | Cuboid edges; use `setHideOpenSilhouette(true)` to drop top-front / top-right / front-right |
| `legendVisible` | true | Color bar |
| `legendLayout` | Auto | Auto→axis wall in face-wall; or Left/Right/AxisAttached |
| `legendWallThickness` | 0.01 | AxisAttached wall thickness (fraction of X span) |
| `plotStyle` | Filled | Surface style |
| `ortho` | true | Ortho vs perspective |
| `zoom` / rotations / wall* | … | Camera |
| `mouseEnabled` | true | Built-in drag/zoom |
| `perfHudVisible` | **false** | Debug overlay |

Data APIs stay methods: `loadGrid`, `loadXyzGrid`, `setColormapRgba`, overlays.

### Axis ticks (Qt)

1. `setAxisMajors(axis, intervals)` — interval **hint** (Qwt-style), not final label count.
2. `axisTickValues(axis)` / `majorTickValues(min, max, majors, isLog)` — nice positions from the engine (`{1,2,5}×10ⁿ` when linear).
3. Format those values in the host (SI prefixes, fixed decimals, …), then `setAxisTickLabels(axis, labels)` with **the same length** as the value list.
4. The Qt widget draws titles/ticks as textured quads after `axon3d_paint` (glyph cache; positions update with the camera).

## Interactive updates (important)

View / wall / zoom / rotation changes are cheap for the GPU mesh. Keep the UI thread free:

- Prefer **`update()` / `requestUpdate()`** during drag or animation.
- Avoid per-frame **`repaint()` + `QCoreApplication::processEvents()`** on the plot — that can cost hundreds of milliseconds of wall time even when GL paint itself is ~5–10 ms.
- Defer viewport-dependent work (auto majors, regenerating tick strings) until **mouse release** or a throttled timer; do not recompute labels on every move unless the values actually change.

Built-in mouse (`mouseEnabled`) already paints asynchronously. Hosts that drive the camera themselves should mirror that pattern.

## C ABI lifecycle

1. Create a GL 3.3+ core context and make it current.
2. `h = axon3d_create()`
3. `axon3d_gl_init(h, getProcAddress)`
4. `axon3d_load_grid_f64(...)` (or `axon3d_load_xyz_grid_f64`)
5. Each frame: `axon3d_resize` if needed, then `axon3d_paint(h)`
6. `axon3d_destroy(h)`

View / face-wall / background / zoom changes do **not** rebuild GPU buffers.  
Data / colormap / Z-log / stride changes set dirty; poll `axon3d_mesh_needs_rebuild`.

Tick helpers (no GL required): `axon3d_major_ticks` / `axon3d_axis_tick_values` — see [ABI.md](ABI.md).

## Build

```powershell
.\scripts\build_ffi.ps1
cd examples\qt_surface
qmake qt_surface.pro && nmake release
```

| Artifact | Role |
|---|---|
| `axon3d.dll` | Runtime |
| `axon3d.lib` | MSVC import alias (`build_ffi.ps1`) |

## Threading

Call GL/`paint` only on the thread that owns the context (typically the UI thread).

## Mouse policy

`axon3d_set_mouse_enabled(0)` / `setMouseEnabled(false)` when the application drives the camera.

See also [ABI.md](ABI.md) and [capability-matrix.md](capability-matrix.md).
