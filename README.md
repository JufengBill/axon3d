# Axon3D

Rust 3D surface/plot engine with a stable C ABI for Qt / C++ hosts.
Inspired by [QwtPlot3D](https://qwtplot3d.sourceforge.net/) (reference sources kept in-tree); public identity is **Axon3D** only.

## Layout

```
crates/
  axon3d-core/     # math, data, scene (no Qt)
  axon3d-render/   # GPU draw commands (OpenGL first; wgpu later)
  axon3d-ffi/      # C ABI (cdylib)
bindings/
  cpp/axon3d.h     # C header for Qt/C++
  qt/              # thin QOpenGLWidget host (later)
src/ include/      # legacy C++ reference (not the product API)
```

## Status

Phase 0 bootstrap. Decisions: OpenGL first, OROS open-sourced, GitHub hosting, dedicated staffing — see `docs/DECISIONS.md`.

```bash
cargo test
```

## C ABI (sketch)

```c
#include "axon3d.h"

Axon3DHandle* h = axon3d_create();
axon3d_load_grid_f64(h, z, cols, rows, xmin, xmax, ymin, ymax);
axon3d_set_oros_face_wall(h, 1);
axon3d_destroy(h);
```

## License

- Historical QwtPlot3D sources: `COPYING` (zlib-style, Michael Bieber).
- New Axon3D code: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
- Attribution: `NOTICE`.
