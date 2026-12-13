//! OpenGL renderer via `glow`. Host must make a GL context current and supply
//! a `get_proc_address` loader before `paint`.

#![deny(missing_docs)]

use axon3d_core::{
    ColoredMesh, ColorRgba, CoordStyle, LegendLayout, LinearColormap, PlotDocument, PlotStyle,
    Triple, axis_box_lines_masked, build_view_projection, face_grid_lines,
    legend_color_samples, mesh_from_grid_colored_ex,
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
    /// GL_LINES index buffer for PacketLines (column strips).
    packet_ibo: Option<glow::Buffer>,
    index_count: i32,
    packet_index_count: i32,
    mesh_cols: u32,
    mesh_rows: u32,
    mesh_gen: u64,
    uploaded_gen: u64,
    cached_mesh: Option<ColoredMesh>,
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
            packet_ibo: None,
            index_count: 0,
            packet_index_count: 0,
            mesh_cols: 0,
            mesh_rows: 0,
            mesh_gen: 0,
            uploaded_gen: 0,
            cached_mesh: None,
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
        let packet_ibo = gl.create_buffer().map_err(|e| e.to_string())?;
        self.gl = Some(gl);
        self.program = Some(program);
        self.vao = Some(vao);
        self.line_vao = Some(line_vao);
        self.vbo = Some(vbo);
        self.ibo = Some(ibo);
        self.line_vbo = Some(line_vbo);
        self.packet_ibo = Some(packet_ibo);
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
                self.mesh_cols = grid.cols;
                self.mesh_rows = grid.rows;
                self.cached_mesh = Some(mesh_from_grid_colored_ex(
                    &grid,
                    &doc.colormap,
                    doc.axis_z.log_scale,
                ));
            } else {
                self.mesh_cols = 0;
                self.mesh_rows = 0;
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
        let packet_ibo = self.packet_ibo.unwrap();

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

        // PacketLines = Qwt PACKETLINES: one strip per row (depth/time packet) along cols (freq).
        // Mesh layout is row-major r*cols+c; HY maps axon_rows=depth, axon_cols=freq.
        let cols = self.mesh_cols as usize;
        let rows = self.mesh_rows as usize;
        let mut packet_indices: Vec<u32> = Vec::new();
        if cols >= 2 && rows >= 1 {
            packet_indices.reserve(rows * (cols - 1) * 2);
            for r in 0..rows {
                let base = r * cols;
                for c in 0..(cols - 1) {
                    packet_indices.push((base + c) as u32);
                    packet_indices.push((base + c + 1) as u32);
                }
            }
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
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(packet_ibo));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                bytemuck_bytes(&packet_indices),
                glow::STATIC_DRAW,
            );
            // Restore triangle IBO as the VAO element binding default.
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
            gl.bind_vertex_array(None);
        }
        self.index_count = mesh.indices.len() as i32;
        self.packet_index_count = packet_indices.len() as i32;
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
        let bg = doc.background;
        gl.clear_color(bg.r, bg.g, bg.b, bg.a);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

        let hull = doc.hull().unwrap_or_default_hull();
        let vp = build_view_projection(hull, &doc.view, &doc.wall);
        let mvp = (vp.projection * vp.modelview).to_f32_array();

        gl.use_program(Some(program));
        if let Some(loc) = gl.get_uniform_location(program, "uMVP") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &mvp);
        }
        // Flat colormap / wall fills (no shade).
        if let Some(loc) = gl.get_uniform_location(program, "uLighting") {
            gl.uniform_1_f32(Some(&loc), 0.0);
        }

        // Flat colormap colors (no shade). Qwt waterfall filled/packetlines both look bright;
        // Lambertian ndl was crushing the surface into a muddy veil.
        if doc.plot_style != PlotStyle::None {
            gl.bind_vertex_array(self.vao);
            gl.bind_buffer(glow::ARRAY_BUFFER, self.vbo);
            match doc.plot_style {
                PlotStyle::Filled if self.index_count > 0 => {
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, self.ibo);
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                }
                PlotStyle::FilledMesh if self.index_count > 0 => {
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, self.ibo);
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::LINE);
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::FILL);
                }
                PlotStyle::Wireframe if self.index_count > 0 => {
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, self.ibo);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::LINE);
                    gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
                    gl.polygon_mode(glow::FRONT_AND_BACK, glow::FILL);
                }
                PlotStyle::Points if self.index_count > 0 => {
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, self.ibo);
                    gl.draw_elements(glow::POINTS, self.index_count, glow::UNSIGNED_INT, 0);
                }
                PlotStyle::PacketLines if self.packet_index_count > 0 => {
                    gl.enable(glow::BLEND);
                    gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
                    // Wider strokes read denser like Qwt (drivers may still clamp to 1).
                    gl.line_width(2.0);
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, self.packet_ibo);
                    gl.draw_elements(
                        glow::LINES,
                        self.packet_index_count,
                        glow::UNSIGNED_INT,
                        0,
                    );
                    gl.line_width(1.0);
                    gl.disable(glow::BLEND);
                }
                _ => {}
            }
            gl.bind_vertex_array(None);
        }
        // Grids / box / legend use flat vertex color (no shade).
        if let Some(loc) = gl.get_uniform_location(program, "uLighting") {
            gl.uniform_1_f32(Some(&loc), 0.0);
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
                doc.wall_colors.floor,
            );
        }

        if doc.coord_style != CoordStyle::None {
            let box_edges = axis_box_lines_masked(hull, doc.box_edges);
            draw_lines(
                gl,
                self.line_vao,
                self.line_vbo,
                program,
                &mvp,
                &box_edges,
                doc.wall_colors.edge,
            );
            if doc.grid_sides.0 != 0 {
                let grids = face_grid_lines(
                    hull,
                    doc.grid_sides,
                    doc.axis_x.majors,
                    doc.axis_y.majors,
                    doc.axis_z.majors,
                );
                draw_lines(
                    gl,
                    self.line_vao,
                    self.line_vbo,
                    program,
                    &mvp,
                    &grids,
                    doc.wall_colors.grid,
                );
            }
        }
        // Qwt OROS thick walls: after surface + grids, blended, no depth write.
        let legend_layout = match doc.legend.layout {
            LegendLayout::Auto => {
                if doc.wall.face_wall {
                    LegendLayout::AxisAttached
                } else {
                    LegendLayout::RightBar
                }
            }
            other => other,
        };
        if doc.coord_style != CoordStyle::None
            && (doc.wall.face_wall || (doc.legend.visible && legend_layout == LegendLayout::AxisAttached))
        {
            draw_oros_thick_walls(
                gl,
                self.line_vao,
                self.line_vbo,
                program,
                &mvp,
                hull,
                doc.legend.wall_thickness,
                doc.wall_colors.left,
                doc.wall_colors.back,
            );
        }

        // Overlays (tracers / slices): always on top, like Qwt Drawable overlays.
        if !doc.overlays.is_empty() {
            gl.disable(glow::DEPTH_TEST);
            for ov in &doc.overlays {
                if ov.points.len() < 2 {
                    continue;
                }
                let mut segs = Vec::new();
                for w in ov.points.windows(2) {
                    segs.push([w[0], w[1]]);
                }
                if ov.width > 0.0 {
                    gl.line_width(ov.width as f32);
                }
                draw_lines(gl, self.line_vao, self.line_vbo, program, &mvp, &segs, ov.color);
                gl.line_width(1.0);
            }
            gl.enable(glow::DEPTH_TEST);
        }

        if doc.legend.visible {
            let layout = legend_layout;
            match layout {
                LegendLayout::AxisAttached => {
                    draw_legend_axis_attached(
                        gl,
                        self.line_vao,
                        self.line_vbo,
                        program,
                        &mvp,
                        hull,
                        &doc.colormap,
                        doc.legend.wall_thickness,
                        doc.wall_colors.left,
                        doc.wall_colors.back,
                    );
                }
                LegendLayout::LeftBar => {
                    draw_legend_ndc(gl, self.line_vao, self.line_vbo, program, &doc.colormap, true);
                }
                LegendLayout::RightBar | LegendLayout::Auto => {
                    draw_legend_ndc(gl, self.line_vao, self.line_vbo, program, &doc.colormap, false);
                }
            }
        }

        // Leave a clean GL state for host QPainter overlays in paintGL.
        gl.bind_vertex_array(None);
        gl.use_program(None);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::BLEND);
        gl.disable(glow::CULL_FACE);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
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

/// QwtPlot3D OROS thick left/back walls: outside the data hull, blended,
/// depthMask=false so packet lines / filled surface stay visible.
unsafe fn draw_oros_thick_walls(
    gl: &glow::Context,
    vao: Option<glow::VertexArray>,
    line_vbo: Option<glow::Buffer>,
    program: glow::Program,
    mvp: &[f32; 16],
    hull: axon3d_core::Hull,
    thickness_frac: f64,
    left: ColorRgba,
    back: ColorRgba,
) {
    if left.a <= 0.01 && back.a <= 0.01 {
        return;
    }
    let dx = (hull.max.x - hull.min.x).abs().max(1e-12);
    let dy = (hull.max.y - hull.min.y).abs().max(1e-12);
    let tx = dx * thickness_frac.clamp(0.002, 0.08);
    let mut ty = tx;
    if dx > 1e-12 && dy > 0.0 {
        ty = (tx * (dy / dx)).min(dy * 0.05);
    }
    let x0 = hull.min.x - tx; // left outer
    let x1 = hull.min.x; // left inner (= grid)
    let y0 = hull.min.y; // front
    let y1 = hull.max.y; // back inner
    let y2 = hull.max.y + ty; // back outer
    let z0 = hull.min.z;
    let z1 = hull.max.z;

    let mut body: Vec<f32> = Vec::new();
    let mut push_quad = |p0: Triple, p1: Triple, p2: Triple, p3: Triple, col: ColorRgba| {
        if col.a <= 0.01 {
            return;
        }
        for p in [p0, p1, p2, p0, p2, p3] {
            body.extend_from_slice(&[
                p.x as f32,
                p.y as f32,
                p.z as f32,
                0.0,
                0.0,
                1.0,
                col.r,
                col.g,
                col.b,
                col.a,
            ]);
        }
    };

    // Left wall body (all faces except front — front is color bar).
    push_quad(
        Triple::new(x0, y0, z0),
        Triple::new(x0, y1, z0),
        Triple::new(x0, y1, z1),
        Triple::new(x0, y0, z1),
        left,
    );
    push_quad(
        Triple::new(x1, y0, z0),
        Triple::new(x1, y0, z1),
        Triple::new(x1, y1, z1),
        Triple::new(x1, y1, z0),
        left,
    );
    push_quad(
        Triple::new(x0, y1, z0),
        Triple::new(x0, y1, z1),
        Triple::new(x1, y1, z1),
        Triple::new(x1, y1, z0),
        left,
    );
    push_quad(
        Triple::new(x0, y0, z1),
        Triple::new(x1, y0, z1),
        Triple::new(x1, y1, z1),
        Triple::new(x0, y1, z1),
        left,
    );
    push_quad(
        Triple::new(x0, y0, z0),
        Triple::new(x0, y1, z0),
        Triple::new(x1, y1, z0),
        Triple::new(x1, y0, z0),
        left,
    );

    // Back wall body (joins left outer corner).
    push_quad(
        Triple::new(x0, y2, z0),
        Triple::new(hull.max.x, y2, z0),
        Triple::new(hull.max.x, y2, z1),
        Triple::new(x0, y2, z1),
        back,
    );
    push_quad(
        Triple::new(x0, y1, z0),
        Triple::new(x0, y1, z1),
        Triple::new(hull.max.x, y1, z1),
        Triple::new(hull.max.x, y1, z0),
        back,
    );
    push_quad(
        Triple::new(x0, y1, z0),
        Triple::new(x0, y2, z0),
        Triple::new(x0, y2, z1),
        Triple::new(x0, y1, z1),
        back,
    );
    push_quad(
        Triple::new(hull.max.x, y1, z0),
        Triple::new(hull.max.x, y1, z1),
        Triple::new(hull.max.x, y2, z1),
        Triple::new(hull.max.x, y2, z0),
        back,
    );
    push_quad(
        Triple::new(x0, y1, z1),
        Triple::new(hull.max.x, y1, z1),
        Triple::new(hull.max.x, y2, z1),
        Triple::new(x0, y2, z1),
        back,
    );
    push_quad(
        Triple::new(x0, y1, z0),
        Triple::new(x0, y2, z0),
        Triple::new(hull.max.x, y2, z0),
        Triple::new(hull.max.x, y1, z0),
        back,
    );

    if body.is_empty() {
        return;
    }
    if let Some(loc) = gl.get_uniform_location(program, "uMVP") {
        gl.uniform_matrix_4_f32_slice(Some(&loc), false, mvp);
    }
    gl.enable(glow::BLEND);
    gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
    gl.depth_mask(false);
    gl.enable(glow::POLYGON_OFFSET_FILL);
    gl.polygon_offset(1.0, 1.0);
    gl.bind_vertex_array(vao);
    gl.bind_buffer(glow::ARRAY_BUFFER, line_vbo);
    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck_bytes(&body), glow::DYNAMIC_DRAW);
    let stride = (10 * std::mem::size_of::<f32>()) as i32;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 3 * 4);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_f32(2, 4, glow::FLOAT, false, stride, 6 * 4);
    gl.draw_arrays(glow::TRIANGLES, 0, (body.len() / 10) as i32);
    gl.disable(glow::POLYGON_OFFSET_FILL);
    gl.depth_mask(true);
    gl.disable(glow::BLEND);
    gl.bind_vertex_array(None);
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

/// World-space color bar on the left-front wall with thickness (Qwt-style).
unsafe fn draw_legend_axis_attached(
    gl: &glow::Context,
    vao: Option<glow::VertexArray>,
    line_vbo: Option<glow::Buffer>,
    program: glow::Program,
    mvp: &[f32; 16],
    hull: axon3d_core::Hull,
    cmap: &LinearColormap,
    thickness_frac: f64,
    left_wall: ColorRgba,
    back_wall: ColorRgba,
) {
    let dx = (hull.max.x - hull.min.x).abs().max(1e-12);
    let dy = (hull.max.y - hull.min.y).abs().max(1e-12);
    let tx = dx * thickness_frac.clamp(0.002, 0.08);
    let mut ty = tx;
    if dx > 1e-12 && dy > 0.0 {
        ty = (tx * (dy / dx)).min(dy * 0.05);
    }
    let x0 = hull.min.x - tx; // outer
    let x1 = hull.min.x; // inner (= left grid)
    let y0 = hull.min.y; // front
    let _y1 = hull.max.y; // back (face fill drawn earlier)
    let z0 = hull.min.z;
    let z1 = hull.max.z;

    if let Some(loc) = gl.get_uniform_location(program, "uMVP") {
        gl.uniform_matrix_4_f32_slice(Some(&loc), false, mvp);
    }

    let _ = (left_wall, back_wall, ty, _y1); // face fills drawn earlier; legend is gradient strip only

    gl.enable(glow::BLEND);
    gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
    gl.bind_vertex_array(vao);
    gl.bind_buffer(glow::ARRAY_BUFFER, line_vbo);
    let stride = (10 * std::mem::size_of::<f32>()) as i32;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, stride, 3 * 4);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_f32(2, 4, glow::FLOAT, false, stride, 6 * 4);

    // Front face = color gradient (y = front). Always opaque.
    let samples = legend_color_samples(cmap, 64);
    let n = samples.len().max(2);
    let mut front: Vec<f32> = Vec::new();
    for i in 0..(n - 1) {
        let t0 = i as f64 / (n - 1) as f64;
        let t1 = (i + 1) as f64 / (n - 1) as f64;
        let za = z0 + (z1 - z0) * t0;
        let zb = z0 + (z1 - z0) * t1;
        let c = samples[i];
        let opaque = ColorRgba {
            r: c.r,
            g: c.g,
            b: c.b,
            a: 1.0,
        };
        for p in [
            Triple::new(x0, y0, za),
            Triple::new(x1, y0, za),
            Triple::new(x1, y0, zb),
            Triple::new(x0, y0, za),
            Triple::new(x1, y0, zb),
            Triple::new(x0, y0, zb),
        ] {
            front.extend_from_slice(&[
                p.x as f32,
                p.y as f32,
                p.z as f32,
                0.0,
                0.0,
                1.0,
                opaque.r,
                opaque.g,
                opaque.b,
                opaque.a,
            ]);
        }
    }
    gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck_bytes(&front), glow::DYNAMIC_DRAW);
    gl.draw_arrays(glow::TRIANGLES, 0, (front.len() / 10) as i32);

    gl.bind_vertex_array(None);
    gl.disable(glow::BLEND);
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
uniform float uLighting;
out vec4 FragColor;
void main() {
    float ndl = 1.0;
    if (uLighting > 0.5) {
        ndl = 0.35 + 0.65 * max(dot(normalize(vNormal), normalize(vec3(0.3, 0.5, 1.0))), 0.0);
    }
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
