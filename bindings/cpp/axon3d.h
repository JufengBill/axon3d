/* C ABI for Axon3D. Keep in sync with crates/axon3d-ffi. */
#ifndef AXON3D_H_
#define AXON3D_H_

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct Axon3DHandle Axon3DHandle;

Axon3DHandle* axon3d_create(void);
void axon3d_destroy(Axon3DHandle* h);

int axon3d_load_grid_f64(
    Axon3DHandle* h,
    const double* z,
    uint32_t cols,
    uint32_t rows,
    double xmin,
    double xmax,
    double ymin,
    double ymax);

void axon3d_set_oros_face_wall(Axon3DHandle* h, int on);
void axon3d_set_oros_view(
    Axon3DHandle* h,
    double skew_deg,
    double floor_open,
    double wall_height);

int axon3d_hull(
    const Axon3DHandle* h,
    double* out_min_x,
    double* out_min_y,
    double* out_min_z,
    double* out_max_x,
    double* out_max_y,
    double* out_max_z);

#ifdef __cplusplus
}
#endif

#endif /* AXON3D_H_ */
