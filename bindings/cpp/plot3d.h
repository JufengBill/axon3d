/* Auto-curated C ABI for plot3d-rs. Keep in sync with crates/plot3d-ffi. */
#ifndef PLOT3D_RS_H_
#define PLOT3D_RS_H_

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct Plot3DHandle Plot3DHandle;

Plot3DHandle* plot3d_create(void);
void plot3d_destroy(Plot3DHandle* h);

int plot3d_load_grid_f64(
    Plot3DHandle* h,
    const double* z,
    uint32_t cols,
    uint32_t rows,
    double xmin,
    double xmax,
    double ymin,
    double ymax);

void plot3d_set_oros_face_wall(Plot3DHandle* h, int on);
void plot3d_set_oros_view(
    Plot3DHandle* h,
    double skew_deg,
    double floor_open,
    double wall_height);

int plot3d_hull(
    const Plot3DHandle* h,
    double* out_min_x,
    double* out_min_y,
    double* out_min_z,
    double* out_max_x,
    double* out_max_y,
    double* out_max_z);

#ifdef __cplusplus
}
#endif

#endif /* PLOT3D_RS_H_ */
