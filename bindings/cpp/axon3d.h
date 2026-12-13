/* C ABI for Axon3D v0.3. Keep in sync with crates/axon3d-ffi. */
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
/* Legend layout: 0=auto 1=left_bar 2=right_bar 3=axis_attached */
/* View mode: 0=free_orbit 1=face_wall */
/* Grid sides bits: 1=FLOOR 2=LEFT 4=BACK 8=RIGHT 16=FRONT 32=TOP */
/* Box edges bits (12): bit0=bottom_front … bit4=top_front bit5=top_right
   bit9=vert_front_right; OPEN_SILHOUETTE = top_front|top_right|vert_front_right
   OPEN_ISOMETRIC = ALL & ~OPEN_SILHOUETTE (= 0x0DCF) */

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
AXON3D_API int axon3d_get_plot_style(const Axon3DHandle* h);
AXON3D_API void axon3d_set_floor_style(Axon3DHandle* h, int style);
AXON3D_API int axon3d_get_floor_style(const Axon3DHandle* h);
AXON3D_API void axon3d_set_coord_style(Axon3DHandle* h, int style);
AXON3D_API int axon3d_get_coord_style(const Axon3DHandle* h);

AXON3D_API void axon3d_set_axis_log(Axon3DHandle* h, int axis, int is_log);
AXON3D_API int axon3d_get_axis_log(const Axon3DHandle* h, int axis);
/** majors = requested major interval count (Qwt Axis::setMajors parity). */
AXON3D_API void axon3d_set_axis_majors(Axon3DHandle* h, int axis, uint32_t majors);
AXON3D_API uint32_t axon3d_get_axis_majors(const Axon3DHandle* h, int axis);
/** Qwt-style {1,2,5}×10^n tick values; returns count written into out[0..cap). */
AXON3D_API uint32_t axon3d_major_ticks(
    double min, double max, uint32_t majors, int is_log, double* out, uint32_t cap);
AXON3D_API uint32_t axon3d_axis_tick_values(
    const Axon3DHandle* h, int axis, double* out, uint32_t cap);
AXON3D_API void axon3d_set_axis_tick_labels(
    Axon3DHandle* h, int axis, const char* const* labels, uint32_t count);

AXON3D_API void axon3d_set_legend_visible(Axon3DHandle* h, int visible);
AXON3D_API int axon3d_get_legend_visible(const Axon3DHandle* h);
AXON3D_API void axon3d_set_legend_majors(Axon3DHandle* h, uint32_t majors);
AXON3D_API uint32_t axon3d_get_legend_majors(const Axon3DHandle* h);
AXON3D_API void axon3d_set_legend_layout(Axon3DHandle* h, int layout);
AXON3D_API int axon3d_get_legend_layout(const Axon3DHandle* h);
AXON3D_API void axon3d_set_legend_wall_thickness(Axon3DHandle* h, double frac);
AXON3D_API double axon3d_get_legend_wall_thickness(const Axon3DHandle* h);
AXON3D_API void axon3d_set_grid_sides(Axon3DHandle* h, uint32_t sides);
AXON3D_API uint32_t axon3d_get_grid_sides(const Axon3DHandle* h);
AXON3D_API void axon3d_set_box_edges(Axon3DHandle* h, uint32_t edges);
AXON3D_API uint32_t axon3d_get_box_edges(const Axon3DHandle* h);

AXON3D_API void axon3d_set_mouse_enabled(Axon3DHandle* h, int enabled);
AXON3D_API int axon3d_mouse_enabled(const Axon3DHandle* h);

AXON3D_API void axon3d_set_rotation(Axon3DHandle* h, double x, double y, double z);
AXON3D_API void axon3d_get_rotation(const Axon3DHandle* h, double* x, double* y, double* z);
AXON3D_API void axon3d_set_zoom(Axon3DHandle* h, double zoom);
AXON3D_API double axon3d_get_zoom(const Axon3DHandle* h);
AXON3D_API void axon3d_set_scale(Axon3DHandle* h, double x, double y, double z);
AXON3D_API void axon3d_set_shift(Axon3DHandle* h, double x, double y, double z);
AXON3D_API void axon3d_set_viewport_shift(Axon3DHandle* h, double x, double y);
AXON3D_API void axon3d_set_ortho(Axon3DHandle* h, int ortho);
AXON3D_API int axon3d_get_ortho(const Axon3DHandle* h);

AXON3D_API void axon3d_set_view_mode(Axon3DHandle* h, int mode);
AXON3D_API int axon3d_get_view_mode(const Axon3DHandle* h);
AXON3D_API void axon3d_set_face_wall(Axon3DHandle* h, int on);
AXON3D_API void axon3d_set_wall_view(
    Axon3DHandle* h, double skew_deg, double floor_open, double wall_height);
AXON3D_API void axon3d_get_wall_view(
    const Axon3DHandle* h, double* skew_deg, double* floor_open, double* wall_height);

AXON3D_API void axon3d_set_background_rgba(Axon3DHandle* h, float r, float g, float b, float a);
AXON3D_API void axon3d_get_background_rgba(
    const Axon3DHandle* h, float* r, float* g, float* b, float* a);
/* Wall color which: 0=left 1=back 2=floor 3=edge 4=grid */
AXON3D_API void axon3d_set_wall_color_rgba(
    Axon3DHandle* h, int which, float r, float g, float b, float a);
AXON3D_API void axon3d_get_wall_color_rgba(
    const Axon3DHandle* h, int which, float* r, float* g, float* b, float* a);

AXON3D_API uint32_t axon3d_get_mesh_stride(const Axon3DHandle* h);

AXON3D_API void axon3d_resize(Axon3DHandle* h, int width, int height, float dpi_scale);

AXON3D_API int axon3d_map_world_to_widget(
    const Axon3DHandle* h, double x, double y, double z,
    double* out_px, double* out_py);

/* Widget (Qt top-left) → world ray near/far clip. 0 = ok. */
AXON3D_API int axon3d_map_widget_to_ray(
    const Axon3DHandle* h, double widget_x, double widget_y,
    double* out_near_x, double* out_near_y, double* out_near_z,
    double* out_far_x, double* out_far_y, double* out_far_z);

/* Column-major modelview[16] + projection[16] + viewport[4]={0,0,w,h} (logical). 0 = ok. */
AXON3D_API int axon3d_get_view_matrices(
    const Axon3DHandle* h,
    double* out_model, double* out_proj, int* out_viewport);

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
