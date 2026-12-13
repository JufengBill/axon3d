# plot3d-rs

Rust rewrite of a 3D surface/plot engine inspired by [QwtPlot3D](https://qwtplot3d.sourceforge.net/),
with a stable C ABI for Qt / C++ hosts.

This repository currently keeps the historical C++/Qt sources under `src/` and `include/`
as a reference while the Rust crates are built out.

## Layout

```
crates/
  plot3d-core/     # math, data, scene (no Qt)
  plot3d-render/   # GPU draw commands (OpenGL first)
  plot3d-ffi/      # C ABI (cdylib)
bindings/
  cpp/             # generated / curated C header
  qt/              # thin QOpenGLWidget host (later)
legacy/            # (optional) pointer to reference C++ — sources remain at repo root for now
```

## Status

Phase 0: repository bootstrap. Rust toolchain required (`rustup`).

```bash
cargo build
cargo test
```

## License

- Historical QwtPlot3D sources: see `COPYING` (zlib-style, Michael Bieber).
- New Rust code: MIT OR Apache-2.0 — see `LICENSE-MIT` and `LICENSE-APACHE`.
- Attribution: see `NOTICE`.
