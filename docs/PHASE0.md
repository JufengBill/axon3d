# Phase 0 — bootstrap

Done:

- Isolated tree (not under HYCode); build artifacts removed
- Brand **Axon3D**; crates `axon3d-core` / `axon3d-render` / `axon3d-ffi`
- C header `bindings/cpp/axon3d.h`
- Dual license for new code; legacy `COPYING` retained
- Decisions locked in [DECISIONS.md](DECISIONS.md)

## Done (beyond bootstrap)

- Rust installed; `cargo test` green
- Capability matrix, ABI, PERF docs
- glow VBO paint + Qt `Axon3DWidget` + `examples/qt_surface`
- Tag target: `v0.1.0`

See [CHANGELOG.md](../CHANGELOG.md).
