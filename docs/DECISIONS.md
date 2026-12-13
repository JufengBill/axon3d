# Project decisions (locked)

Recorded 2026-12-13.

| # | Topic | Decision |
|---|---|---|
| 1 | First render backend | **OpenGL first**; C ABI must not hard-bind the backend (wgpu later OK) |
| 2 | OROS isometric / face-wall | **Open source** (first-class in core, not HY-only plugin) |
| 3 | Hosting | **GitHub** (primary); Gitee mirror optional later |
| 4 | Branding | **Axon3D** — no “Qwt” / “qwtplot3d” in product identity (legacy tree kept as reference only) |
| 5 | Staffing | **Dedicated** owner → Phase 1–3 target **~3 months** (not 6–9 mo part-time) |

## Implications

- Qt host makes GL context current; Rust draws via glow (or similar); paint entry stays backend-swappable behind the ABI where possible.
- OROS parameters stay in public C ABI (`axon3d_set_oros_*`).
- GitHub repo name: `axon3d`. Crates: `axon3d-core`, `axon3d-render`, `axon3d-ffi`. Header: `axon3d.h`.
- Milestone pressure: capability matrix → core mesh/view → FFI+Qt shell → waterfall-parity subset in one dedicated quarter.
