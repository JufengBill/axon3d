# Project decisions (locked)

Recorded 2026-12-13.

| # | Topic | Decision |
|---|---|---|
| 1 | First render backend | **OpenGL first**; C ABI must not hard-bind the backend (wgpu later OK) |
| 2 | Face-wall / isometric projection | **Open source** (first-class in core) |
| 3 | Hosting | **GitHub** (primary); Gitee mirror optional later |
| 4 | Branding | **Axon3D** only — neutral public API names |
| 5 | Staffing | **Dedicated** owner → Phase 1–3 target **~3 months** (not 6–9 mo part-time) |
| 6 | Integration style | **Property-driven** Qt widget; C ABI remains source of truth |
| 7 | Linear major ticks | **Qwt-style `{1,2,5}×10ⁿ` autoscale** in core; `majors` = interval hint; host owns number formatting |
| 8 | Interactive paint | Hosts should **async `update`** during drag; avoid sync `repaint`+`processEvents` per move |

## Implications

- Qt host makes GL context current; Rust draws via glow (or similar); paint entry stays backend-swappable behind the ABI where possible.
- Appearance uses `Q_PROPERTY` + matching `axon3d_set_*` / `axon3d_get_*`.
- Face-wall parameters stay in public C ABI (`axon3d_set_view_mode`, `axon3d_set_wall_view`).
- Tick **positions** come from `major_ticks` / `axis_tick_values`; tick **strings** stay host-side (`set_axis_tick_labels`).
- GitHub repo name: `axon3d`. Crates: `axon3d-core`, `axon3d-render`, `axon3d-ffi`. Header: `axon3d.h`.
