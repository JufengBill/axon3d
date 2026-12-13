# Axon3D public capability matrix (v0.2)

Legend: **P0** = v0.2; **P1** = next; **P2** = later.  
`Consumer` marks who also needs it (informational only — ABI stays generic).

| Area | Capability | Pri | Status | Consumer |
|---|---|---|---|---|
| Data | `load_grid_f64` | P0 | done | general, HY |
| Data | XYZ grid load | P0 | done | general, HY |
| Data | Mesh stride / downsample | P0 | done | general, HY |
| Data | Rebuild/dirty query | P0 | done | general, HY |
| View | Rotation / zoom / scale / shift / ortho | P0 | done | general |
| View | Viewport shift | P0 | done | general, HY |
| View | OROS face-wall projection | P0 | done | general, HY |
| Style | Plot style filled/mesh/wire/points/none | P0 | done | general, HY |
| Style | Floor style none/data/iso | P0 | done | general, HY |
| Style | Coordinate style box/frame/none | P0 | done | general, HY |
| Color | Linear colormap stops API | P0 | done | general, HY |
| Axes | Majors count | P0 | done | general, HY |
| Axes | Linear / log scale | P0 | done | general, HY |
| Axes | Host-supplied tick labels | P0 | done | general, HY |
| Axes | Screen axis titles | P0 | done | general, HY |
| Legend | Show / majors / layout | P0 | done | general, HY |
| Grid | Side flags | P0 | done | general, HY |
| Overlay | Polylines | P0 | done | general, HY |
| Pick | `map_world_to_widget` | P0 | done | general, HY |
| Input | Mouse enable (engine vs host) | P0 | done | general, HY |
| Host | Qt widget reference | P0 | done | general |
| Docs | Integrating guide + packaging | P0 | done | general |
| Pick | Widget → world ray | P1 | — | general, HY |
| Data | Irregular mesh cells | P1 | — | general |
| Render | Full lighting model | P1 | — | general |
| IO | Vector export | P2 | — | |
| Backend | wgpu | P2 | — | |

See also: [consumers/hy-waterfall.md](consumers/hy-waterfall.md) (non-normative).
