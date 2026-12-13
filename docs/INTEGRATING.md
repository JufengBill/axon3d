# Integrating Axon3D

Axon3D is a **host-provided OpenGL context** engine. Any Qt, GLFW, or custom
windowing stack can use the C ABI in [`bindings/cpp/axon3d.h`](../bindings/cpp/axon3d.h).

## Lifecycle

1. Create a GL 3.3+ core context and make it current.
2. `h = axon3d_create()`
3. `axon3d_gl_init(h, getProcAddress)`
4. `axon3d_load_grid_f64(...)` (or `axon3d_load_xyz_grid_f64`)
5. Each frame: `axon3d_resize` if needed, then `axon3d_paint(h)`
6. `axon3d_destroy(h)`

View changes (rotation, face-wall, zoom) do **not** rebuild GPU buffers.  
Data / colormap / Z-log / stride changes set dirty; poll `axon3d_mesh_needs_rebuild`.

## Qt reference host

Use [`bindings/qt/Axon3DWidget`](../bindings/qt/) and `include(axon3d_qt.pri)`.

```powershell
.\scripts\build_ffi.ps1   # builds axon3d.dll + axon3d.lib alias
cd examples\qt_surface
qmake qt_surface.pro && nmake release
```

## Windows packaging

| Artifact | Role |
|---|---|
| `axon3d.dll` | Runtime |
| `axon3d.dll.lib` | Rust import lib |
| `axon3d.lib` | Alias for MSVC `-laxon3d` (created by `build_ffi.ps1`) |

Ship `axon3d.dll` next to your exe (plus Qt plugins if using the Qt host).

## Threading

Call GL/`paint` only on the thread that owns the context (typically the UI thread).

## Mouse policy

`axon3d_set_mouse_enabled(0)` when the application drives camera / face-wall itself
(recommended for specialized UIs). The official Qt widget honors this flag.

## Minimal C sketch

```c
Axon3DHandle* h = axon3d_create();
axon3d_gl_init(h, my_get_proc);
axon3d_load_grid_f64(h, z, cols, rows, xmin, xmax, ymin, ymax);
axon3d_set_plot_style(h, 1);
axon3d_resize(h, w, hgt, 1.f);
axon3d_paint(h);
axon3d_destroy(h);
```

See also [ABI.md](ABI.md) and [capability-matrix.md](capability-matrix.md).
