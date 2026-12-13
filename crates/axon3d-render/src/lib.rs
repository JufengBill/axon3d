//! OpenGL renderer via `glow`. Host must make a GL context current and supply
//! a `get_proc_address` loader before `paint`.

#![deny(missing_docs)]

use axon3d_core::{
    ColoredMesh, ColorRgba, CoordStyle, LegendLayout, LinearColormap, PlotDocument, PlotStyle,
    Triple, axis_box_lines, build_view_projection, legend_color_samples,
    mesh_from_grid_colored_ex,
};
use glow::HasContext;
use std::sync::Arc;

/// Function pointer loader supplied by the host (Qt / WGL / EGL).
pub type GetProcAddress = Arc<dyn Fn(&str) -> *const std::ffi::c_void + Send + Sync>;

/// GPU renderer state.
pub struct GlRenderer {
    gl: Option<glow::Context>,
    program: Option<glow::Program>,
    vao: Option<glow::VertexArray>,
    vbo: Option<glow::Buffer>,
    ibo: Option<glow::Buffer>,
    /// Separate VAO for lines/legend so mesh attrib bindings stay intact.
    line_vao: Option<glow::VertexArray>,
    line_vbo: Option<glow::Buffer>,
    index_count: i32,
    mesh_gen: u64,
    uploaded_gen: u64,
    cached_mesh: Option<ColoredMesh>,
    bgcolor: ColorRgba,
}

impl Default for GlRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl GlRenderer {
    /// Empty renderer (not yet bound to a GL context).
    pub fn new() -> Self {
        Self {
            gl: None,
            program: None,
            vao: None,
            vbo: None,
            ibo: None,
            line_vao: None,
            line_vbo: None,
            index_count: 0,
            mesh_gen: 0,
            uploaded_gen: 0,
            cached_mesh: None,
            bgcolor: ColorRgba::rgb(0.12, 0.12, 0.14),
        }
    }

    /// Initialize GL objects using host loader. Safe to call once per context.
    ///
    /// # Safety
    /// A compatible OpenGL context must be current.
    pub unsafe fn init_gl(&mut self, loader: GetProcAddress) -> Result<(), String> {
        if self.gl.is_some() {
            return Ok(());
        }
        let gl = glow::Context::from_loader_function(|s| loader(s));
        let program = create_program(&gl)?;
        let vao = gl.create_vertex_array().map_err(|e| e.to_string())?;
        let line_vao = gl.create_vertex_array().map_err(|e| e.to_string())?;
        let vbo = gl.create_buffer().map_err(|e| e.to_string())?;
        let ibo = gl.create_buffer().map_err(|e| e.to_string())?;
        let line_vbo = gl.create_buffer().map_err(|e| e.to_string())?;
        self.gl = Some(gl);
        self.program = Some(program);
        self.vao = Some(vao);
        self.line_vao = Some(line_vao);
        self.vbo = Some(vbo);
        self.ibo = Some(ibo);
        self.line_vbo = Some(line_vbo);
        Ok(())
    }

    /// Whether GL was initialized.
    pub fn is_ready(&self) -> bool {
        self.gl.is_some()
    }

    /// Mark CPU mesh dirty (call after grid / stride / colormap change).
    pub fn bump_mesh(&mut self) {
        self.mesh_gen = self.mesh_gen.wrapping_add(1);
        self.cached_mesh = None;
    }

    /// Rebuild CPU mesh if needed; upload VBO only when mesh generation changes.
    pub fn sync_mesh(&mut self, doc: &PlotDocument) {
        let mut rebuilt = false;
        if self.cached_mesh.is_none() {
            if let Some(grid) = doc.effective_grid() {
                self.cached_mesh = Some(mesh_from_grid_colored_ex(
                    &grid,
                    &doc.colormap,
                    doc.axis_z.log_scale,
                ));
            } else {
                self.cached_mesh = Some(ColoredMesh::default());
            }
            rebuilt = true;
        }
        if rebuilt || self.mesh_gen != self.uploaded_gen {
            self.upload_mesh();
            self.uploaded_gen = self.mesh_gen;
        }
    }

    fn upload_mesh(&mut self) {
        let Some(gl) = self.gl.as_ref() else {
            return;
        };
        let Some(mesh) = self.cached_mesh.as_ref() else {
            return;
        };
        let vao = self.vao.unwrap();
        let vbo = self.vbo.unwrap();
        let ibo = self.ibo.unwrap();

        let mut interleaved: Vec<f32> = Vec::with_capacity(mesh.positions.len() * 10);
        for i in 0..mesh.positions.len() {
            let p = mesh.positions[i];
            let n = mesh.normals.get(i).copied().unwrap_or(Triple::new(0.0, 0.0, 1.0));
            let c = mesh.colors.get(i).copied().unwrap_or(ColorRgba::white());
            interleaved.extend_from_slice(&[
                p.x as f32,
                p.y as f32,
                p.z as f32,
                n.x as f32,
                n.y as f32,
                n.z as f32,
                c.r,
                c.g,
                c.b,
                c.a,
            ]);
        }

        unsafe {
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck_bytes(&interleaved),
                glow::STATIC_DRAW,
            );
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                bytemuck_bytes(&mesh.indices),
                glow::STATIC_DRAW,
            );
            let stride = (10 * std::mem::size_of::<f32>()) as i32;
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 3 * 4);
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_f32(2, 4, glow::FLOAT, false, stride, 6 * 4);
            gl.bind_vertex_array(None);
        }
        self.index_count = mesh.indices.len() as i32;
    }

    /// Draw one frame. View-only changes do not rebuild VBO.
    ///
    /// # Safety
    /// Same GL context as `init_gl` must be current.
    pub unsafe fn paint(&mut self, doc: &PlotDocument) {
        self.sync_mesh(doc);
        let Some(gl) = self.gl.as_ref() else {
            return;
        };
        let Some(program) = self.program else {
            return;
        };
        let w = doc.viewport.width.max(1);
        let h = doc.viewport.height.max(1);
        gl.viewport(0, 0, w as i32, h as i32);
        gl.enable(glow::DEPTH_TEST);
        gl.clear_color(self.bgcolor.r, self.bgcolor.g, self.bgcolor.b, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

        let hull = doc.hull().unwrap_or_default_hull();
        let vp = build_view_projection(hull, &doc.view, &doc.wall);
        let mvp = (vp.projection * vp.modelview).to_f32_array();

        gl.use_program(Some(program));
        if let Some(loc) = gl.get_uniform_location(program, "uMVP") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &mvp);
        }

        // Surface by plot style (rebind mesh buffers: line/legend use a different VAO)
        if self.index_count > 0 && doc.plot_style != PlotStyle::None {
            gl.bind_vertex_array(self.vao);
            gl.bind_buffer(glow::ARRAY_BUFFER, self.vbo);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, self.ibo);
            match doc.plot_style {
                PlotStyle::Filled => {
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                }
                PlotStyle::FilledMesh => {
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::LINE);
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::FILL);
                }
                PlotStyle::Wireframe => {
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::LINE);
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::FILL);
                }
                PlotStyle::Points => {
                    gl.draw_elements(glow::POINTS, self.index_count, glow::UNSIGNED_INT, 0);
                }
                PlotStyle::None => {}
            }
            gl.bind_vertex_array(None);
        }

        // Floor projection (simple Z=min plane copy of hull footprint)
        if doc.floor_style != axon3d_core::FloorStyle::None {
            let z0 = hull.min.z;
            let corners = [
                Triple::new(hull.min.x, hull.min.y, z0),
                Triple::new(hull.max.x, hull.min.y, z0),
                Triple::new(hull.max.x, hull.max.y, z0),
                Triple::new(hull.min.x, hull.max.y, z0),
            ];
            let segs = [
                [corners[0], corners[1]],
                [corners[1], corners[2]],
                [corners[2], corners[3]],
                [corners[3], corners[0]],
            ];
            draw_lines(
                gl,
                self.line_vao,
                self.line_vbo,
                program,
                &mvp,
                &segs,
                ColorRgba::rgb(0.55, 0.55, 0.6),
            );
        }

        if doc.coord_style != CoordStyle::None && doc.grid_sides.0 != 0 {
            draw_lines(
                gl,
                self.line_vao,
                self.line_vbo,
                program,
                &mvp,
                &axis_box_lines(hull),
                ColorRgba::rgb(0.85, 0.85, 0.85),
            );
        }
        for ov in &doc.overlays {
            if ov.points.len() < 2 {
                continue;
            }
            let mut segs = Vec::new();
            for w in ov.points.windows(2) {
                segs.push([w[0], w[1]]);
            }
            draw_lines(gl, self.line_vao, self.line_vbo, program, &mvp, &segs, ov.color);
        }

        if doc.legend.visible {
            let left = match doc.legend.layout {
                LegendLayout::LeftBar => true,
                LegendLayout::RightBar => false,
                LegendLayout::Auto => doc.wall.face_wall,
            };
            draw_legend_ndc(
                gl,
                self.line_vao,
                self.line_vbo,
                program,
                &doc.colormap,
                left,
            );
        }

        gl.use_program(None);
    }
}

trait HullDefault {
    fn unwrap_or_default_hull(self) -> axon3d_core::Hull;
}

impl HullDefault for Option<axon3d_core::Hull> {
    fn unwrap_or_default_hull(self) -> axon3d_core::Hull {
        self.unwrap_or(axon3d_core::Hull {
            min: Triple::new(-1.0, -1.0, -1.0),
            max: Triple::new(1.0, 1.0, 1.0),
        })
    }
}

unsafe fn draw_lines(
    gl: &glow::Context,
    vao: Option<glow::VertexArray>,
    line_vbo: Option<glow::Buffer>,
    program: glow::Program,
    mvp: &[f32; 16],
    segs: &[[Triple; 2]],
    color: ColorRgba,
) {
    if segs.is_empty() {
        return;
    }
    let mut data: Vec<f32> = Vec::with_capacity(segs.len() * 20);
    for s in segs {
        for p in s {
            data.extend_from_slice(&[
                p.x as f32,
                p.y as f32,
                p.z as f32,
                0.0,
                0.0,
                1.0,
                color.r,
                color.g,
                color.b,
                color.a,
            ]);
        }
    }
    if let Some(loc) = gl.get_uniform_location(program, "uMVP") {
        gl.uniform_matrix_4_f32_slice(Some(&loc), false, mvp);
    }
    gl.bind_vertex_array(vao);
    gl.bind_buffer(glow::ARRAY_BUFFER, line_vbo);
    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck_bytes(&data), glow::DYNAMIC_DRAW);
    let stride = (10 * std::mem::size_of::<f32>()) as i32;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 3 * 4);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_f32(2, 4, glow::FLOAT, false, stride, 6 * 4);
    gl.draw_arrays(glow::LINES, 0, (segs.len() * 2) as i32);
    gl.bind_vertex_array(None);
}

unsafe fn draw_legend_ndc(
    gl: &glow::Context,
    vao: Option<glow::VertexArray>,
    line_vbo: Option<glow::Buffer>,
    program: glow::Program,
    cmap: &LinearColormap,
    left_bar: bool,
) {
    // Screen-space: identity MVP, bar on left (face-wall) or right.
    let identity = [
        1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    if let Some(loc) = gl.get_uniform_location(program, "uMVP") {
        gl.uniform_matrix_4_f32_slice(Some(&loc), false, &identity);
    }
    let samples = legend_color_samples(cmap, 64);
    let x0 = if left_bar { -0.95f32 } else { 0.88 };
    let x1 = if left_bar { -0.88f32 } else { 0.95 };
    let y0 = -0.7f32;
    let y1 = 0.7f32;
    let mut data: Vec<f32> = Vec::new();
    let n = samples.len();
    for i in 0..(n - 1) {
        let t0 = i as f32 / (n - 1) as f32;
        let t1 = (i + 1) as f32 / (n - 1) as f32;
        let ya = y0 + (y1 - y0) * t0;
        let yb = y0 + (y1 - y0) * t1;
        let c = samples[i];
        for (x, y) in [(x0, ya), (x1, ya), (x0, yb), (x1, ya), (x1, yb), (x0, yb)] {
            data.extend_from_slice(&[x, y, 0.0, 0.0, 0.0, 1.0, c.r, c.g, c.b, c.a]);
        }
    }
    gl.disable(glow::DEPTH_TEST);
    gl.bind_vertex_array(vao);
    gl.bind_buffer(glow::ARRAY_BUFFER, line_vbo);
    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck_bytes(&data), glow::DYNAMIC_DRAW);
    let stride = (10 * std::mem::size_of::<f32>()) as i32;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 3 * 4);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_f32(2, 4, glow::FLOAT, false, stride, 6 * 4);
    gl.draw_arrays(glow::TRIANGLES, 0, ((n - 1) * 6) as i32);
    gl.bind_vertex_array(None);
    gl.enable(glow::DEPTH_TEST);
}

fn bytemuck_bytes<T>(slice: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            slice.as_ptr() as *const u8,
            std::mem::size_of_val(slice),
        )
    }
}

unsafe fn create_program(gl: &glow::Context) -> Result<glow::Program, String> {
    let vs = compile(gl, glow::VERTEX_SHADER, VS_SRC)?;
    let fs = compile(gl, glow::FRAGMENT_SHADER, FS_SRC)?;
    let program = gl.create_program().map_err(|e| e.to_string())?;
    gl.attach_shader(program, vs);
    gl.attach_shader(program, fs);
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        return Err(gl.get_program_info_log(program));
    }
    gl.detach_shader(program, vs);
    gl.detach_shader(program, fs);
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    Ok(program)
}

unsafe fn compile(gl: &glow::Context, ty: u32, src: &str) -> Result<glow::Shader, String> {
    let shader = gl.create_shader(ty).map_err(|e| e.to_string())?;
    gl.shader_source(shader, src);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        return Err(gl.get_shader_info_log(shader));
    }
    Ok(shader)
}

const VS_SRC: &str = r#"#version 330 core
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNormal;
layout(location=2) in vec4 aColor;
uniform mat4 uMVP;
out vec4 vColor;
out vec3 vNormal;
void main() {
    vColor = aColor;
    vNormal = aNormal;
    gl_Position = uMVP * vec4(aPos, 1.0);
}
"#;

const FS_SRC: &str = r#"#version 330 core
in vec4 vColor;
in vec3 vNormal;
out vec4 FragColor;
void main() {
    float ndl = 0.35 + 0.65 * max(dot(normalize(vNormal), normalize(vec3(0.3, 0.5, 1.0))), 0.0);
    FragColor = vec4(vColor.rgb * ndl, vColor.a);
}
"#;

/// CPU-only mesh helper (no GL) for tests / offline.
pub fn build_surface_mesh(doc: &PlotDocument) -> ColoredMesh {
    match doc.effective_grid() {
        Some(g) => mesh_from_grid_colored_ex(&g, &doc.colormap, doc.axis_z.log_scale),
        None => ColoredMesh::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axon3d_core::GridData;

    #[test]
    fn cpu_mesh_from_doc() {
        let mut doc = PlotDocument::new();
        doc.set_grid(
            GridData::from_z(vec![0.0, 1.0, 1.0, 2.0], 2, 2, 0.0, 1.0, 0.0, 1.0).unwrap(),
        );
        let m = build_surface_mesh(&doc);
        assert_eq!(m.triangle_count(), 2);
    }

    #[test]
    fn stride_reduces_triangles() {
        let mut z = Vec::new();
        for r in 0..16 {
            for c in 0..16 {
                z.push((r + c) as f64);
            }
        }
        let mut doc = PlotDocument::new();
        doc.set_grid(GridData::from_z(z, 16, 16, 0.0, 1.0, 0.0, 1.0).unwrap());
        doc.mesh_stride = 4;
        let m = build_surface_mesh(&doc);
        // 16/4 = 4 samples → 3x3 cells → 18 tris
        assert_eq!(m.triangle_count(), 18);
    }
}
