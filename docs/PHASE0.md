# Phase 0 — bootstrap

Done:

- Isolated tree (not under HYCode); build artifacts removed
- Brand **Axon3D**; crates `axon3d-core` / `axon3d-render` / `axon3d-ffi`
- C header `bindings/cpp/axon3d.h`
- Dual license for new code; legacy `COPYING` retained
- Decisions locked in [DECISIONS.md](DECISIONS.md)

## Next

1. Install Rust (`rustup`) → `cargo test`
2. Capability matrix from legacy `include/qwt3d_plot.h` → `docs/capability-matrix.md`
3. Create GitHub repo `axon3d` and set `repository` URL in workspace `Cargo.toml`
4. First GL paint path (`axon3d_paint`, host-provided context)
