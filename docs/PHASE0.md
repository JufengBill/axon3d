# Phase 0 — bootstrap

Done in this repo snapshot:

- Isolated tree at `D:\repos\qwtplot3d` (not under HYCode)
- Build artifacts removed (`tmp/`, qmake Makefiles, PDBs, …)
- Workspace crates: `plot3d-core`, `plot3d-render`, `plot3d-ffi`
- C header stub: `bindings/cpp/plot3d.h`
- Dual license for new code: MIT OR Apache-2.0; legacy `COPYING` retained

## Next (Phase 0 remainder)

1. Install Rust: https://rustup.rs/ then `cargo test`
2. Inventory HY-facing APIs from legacy `include/qwt3d_plot.h` → `docs/capability-matrix.md`
3. Decide public name / remote (`plot3d-rs` vs other)
4. First real render path behind `plot3d_paint` (host-provided GL context)
