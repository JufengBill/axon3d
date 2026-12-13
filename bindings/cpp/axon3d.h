/* C ABI for Axon3D v0.2. Keep in sync with crates/axon3d-ffi. */
#ifndef AXON3D_H_
#define AXON3D_H_

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32) && !defined(AXON3D_STATIC)
#  ifdef AXON3D_BUILD
#    define AXON3D_API __declspec(dllexport)
#  else
#    define AXON3D_API __declspec(dllimport)
#  endif
#else
#  define AXON3D_API
#endif

typedef struct Axon3DHandle Axon3DHandle;
typedef void* (*Axon3DGetProc)(const char* name);

/* Plot style: 0=none 1=filled 2=filled_mesh 3=wireframe 4=points */
/* Floor style: 0=none 1=data 2=iso */
/* Coord style: 0=none 1=box 2=frame */
/* Axis id: 0=X 1=Y 2=Z */
/* Legend layout: 0=auto 1=left_bar 2=right_bar */

AXON3D_API Axon3DHandle* axon3d_create(void);
AXON3D_API void axon3d_destroy(Axon3DHandle* h);

AXON3D_API int axon3d_load_grid_f64(
    Axon3DHandle* h, const double* z, uint32_t cols, uint32_t rows,
    double xmin, double xmax, double ymin, double ymax);
AXON3D_API int axon3d_load_xyz_grid_f64(
    Axon3DHandle* h, const double* x, const double* y, const double* z,
    uint32_t cols, uint32_t rows);

AXON3D_API int axon3d_set_colormap_rgba(Axon3DHandle* h, const float* rgba, uint32_t count);
AXON3D_API void axon3d_set_mesh_stride(Axon3DHandle* h, uint32_t stride);
AXON3D_API int axon3d_mesh_needs_rebuild(const Axon3DHandle* h);
AXON3D_API int axon3d_mesh_stats(
    const Axon3DHandle* h,
    uint32_t* out_cols,
    uint32_t* out_rows,
    uint32_t* out_stride,
    uint32_t* out_vertices,
    uint32_t* out_triangles);

AXON3D_API void axon3d_set_plot_style(Axon3DHandle* h, int style);
AXON3D_API void axon3d_set_floor_style(Axon3DHandle* h, int style);
AXON3D_API void axon3d_set_coord_style(Axon3DHandle* h, int style);

AXON3D_API void axon3d_set_axis_log(Axon3DHandle* h, int axis, int is_log);
AXON3D_API void axon3d_set_axis_majors(Axon3DHandle* h, int axis, uint32_t majors);
AXON3D_API void axon3d_set_axis_tick_labels(
    Axon3DHandle* h, int axis, const char* const* labels, uint32_t count);

AXON3D_API void axon3d_set_legend_visible(Axon3DHandle* h, int visible);
AXON3D_API void axon3d_set_legend_majors(Axon3DHandle* h, uint32_t majors);
AXON3D_API void axon3d_set_legend_layout(Axon3DHandle* h, int layout);
AXON3D_API void axon3d_set_grid_sides(Axon3DHandle* h, uint32_t sides);

AXON3D_API void axon3d_set_mouse_enabled(Axon3DHandle* h, int enabled);
AXON3D_API int axon3d_mouse_enabled(const Axon3DHandle* h);

AXON3D_API void axon3d_set_rotation(Axon3DHandle* h, double x, double y, double z);
AXON3D_API void axon3d_set_zoom(Axon3DHandle* h, double zoom);
AXON3D_API void axon3d_set_scale(Axon3DHandle* h, double x, double y, double z);
AXON3D_API void axon3d_set_shift(Axon3DHandle* h, double x, double y, double z);
AXON3D_API void axon3d_set_viewport_shift(Axon3DHandle* h, double x, double y);
AXON3D_API void axon3d_set_ortho(Axon3DHandle* h, int ortho);

AXON3D_API void axon3d_set_face_wall(Axon3DHandle* h, int on);
AXON3D_API void axon3d_set_wall_view(
    Axon3DHandle* h, double skew_deg, double floor_open, double wall_height);

AXON3D_API void axon3d_resize(Axon3DHandle* h, int width, int height, float dpi_scale);

AXON3D_API int axon3d_map_world_to_widget(
    const Axon3DHandle* h, double x, double y, double z,
    double* out_px, double* out_py);

AXON3D_API int axon3d_hull(
    const Axon3DHandle* h,
    double* out_min_x, double* out_min_y, double* out_min_z,
    double* out_max_x, double* out_max_y, double* out_max_z);

AXON3D_API void axon3d_clear_overlays(Axon3DHandle* h);
AXON3D_API int axon3d_add_overlay_polyline(
    Axon3DHandle* h, const double* xyz, uint32_t count,
    float r, float g, float b, float a, float width);

AXON3D_API void axon3d_set_axis_titles(
    Axon3DHandle* h, const char* left, const char* bottom, const char* right);

AXON3D_API int axon3d_gl_init(Axon3DHandle* h, Axon3DGetProc get_proc);
AXON3D_API int axon3d_paint(Axon3DHandle* h);

#ifdef __cplusplus
}
#endif

#endif /* AXON3D_H_ */
