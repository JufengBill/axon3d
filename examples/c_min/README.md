# Minimal C host sketch

This folder documents a GL-context-agnostic usage path (no Qt required in the
API). Provide your own window/`getProcAddress`.

```c
#include "axon3d.h"

/* make GL 3.3 core current, then: */
Axon3DHandle* h = axon3d_create();
if (axon3d_gl_init(h, my_get_proc) != 0) { /* error */ }

axon3d_load_grid_f64(h, z, cols, rows, xmin, xmax, ymin, ymax);
axon3d_set_plot_style(h, 1);          /* filled */
axon3d_set_legend_visible(h, 1);
axon3d_set_mouse_enabled(h, 0);       /* app drives camera */

axon3d_resize(h, width, height, 1.f);
axon3d_paint(h);

axon3d_destroy(h);
```

Link `axon3d` (see `docs/INTEGRATING.md`). Header: `bindings/cpp/axon3d.h`.
