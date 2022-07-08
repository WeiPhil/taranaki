use std::{collections::HashMap, thread::ThreadId, time::Instant};

use egui_glow::glow;
use egui_glow::glow::HasContext;

use image::EncodableLayout;
use taranaki_core::base::{bitmap::DataFormat, vector::Vector2u, Float, ScalarFloat};

pub struct RenderFrame {
    render_texture_program: glow::NativeProgram,
    vao: glow::NativeVertexArray,
    pub render_texture: glow::NativeTexture,
    pub render_texture_res: Vector2u,
    pub render_texture_last_update: Instant,
    pub update_render_texture: bool,
    /// Progress quads program and transforms
    render_quad_program: glow::NativeProgram,
    /// thread_id for each rendered quad with scale and translation in image space
    pub progress_quads_transforms: HashMap<ThreadId, ([f32; 2], [f32; 2])>,
}

unsafe fn create_program(
    gl: &glow::Context,
    vertex_shader_source: &str,
    fragment_shader_source: &str,
) -> glow::NativeProgram {
    let program = gl.create_program().expect("Cannot create program");

    let shader_sources = [
        (glow::VERTEX_SHADER, vertex_shader_source),
        (glow::FRAGMENT_SHADER, fragment_shader_source),
    ];

    let mut shaders = Vec::with_capacity(shader_sources.len());

    for (shader_type, shader_source) in shader_sources.iter() {
        let shader = gl
            .create_shader(*shader_type)
            .expect("Cannot create shader");
        gl.shader_source(shader, shader_source);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            panic!("{}", gl.get_shader_info_log(shader));
        }
        gl.attach_shader(program, shader);
        shaders.push(shader);
    }

    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        panic!("{}", gl.get_program_info_log(program));
    }

    for shader in shaders {
        gl.detach_shader(program, shader);
        gl.delete_shader(shader);
    }

    program
}

unsafe fn create_vertex_buffer(gl: &glow::Context) -> glow::NativeVertexArray {
    // We now construct a vertex array to describe the format of the input buffer
    let vao = gl.create_vertex_array().unwrap();
    gl.bind_vertex_array(Some(vao));
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);

    vao
}

impl RenderFrame {
    // pub fn new(display: &glium::Display) -> Self {
    pub fn new(gl: &glow::Context) -> Self {
        // Render texture program, and buffer
        unsafe {
            let render_texture_program = create_program(
                &gl,
                include_str!("../shaders/preview.vert"),
                include_str!("../shaders/preview.frag"),
            );

            gl.use_program(Some(render_texture_program));

            // Create a vertex buffer and vertex array object
            let vao = create_vertex_buffer(&gl);

            let render_texture = gl.create_texture().expect("Failed creating texture");

            gl.bind_texture(glow::TEXTURE_2D, Some(render_texture));

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::NEAREST as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::NEAREST as i32,
            );

            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                glow::CLAMP_TO_BORDER as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::CLAMP_TO_BORDER as i32,
            );

            // let splat_image = image::load_from_memory(include_bytes!("../tnki_splat.png")).unwrap();
            // let splat_image_rgb32f = splat_image.into_rgba32f();
            // let splat_im_width = splat_image_rgb32f.width() as i32;
            // let splat_im_height = splat_image_rgb32f.height() as i32;
            // let raw_data = splat_image_rgb32f.into_raw();

            let raw_data = [0.0f32, 0.0, 0.0, 1.0];
            let render_texture_res = Vector2u::new(1u32, 1);
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                render_texture_res.x as i32,
                render_texture_res.y as i32,
                0,
                glow::RGBA,
                glow::FLOAT,
                Some(raw_data.as_bytes()),
            );

            let render_texture_last_update = Instant::now();

            // Progress quads program and index buffer

            let render_quad_program = create_program(
                &gl,
                include_str!("../shaders/progress_quad.vert"),
                include_str!("../shaders/progress_quad.frag"),
            );

            // let progress_quad_draw_data = Self::progress_quad_program_and_buffers(display);
            let progress_quads_transforms = HashMap::new();

            RenderFrame {
                render_texture_program,
                vao,
                render_texture,
                render_texture_res,
                render_texture_last_update,
                update_render_texture: true,
                render_quad_program,
                progress_quads_transforms,
            }
        }
    }

    pub fn update_render_texture(
        &mut self,
        gl: &glow::Context,
        data: Vec<f32>,
        resolution: Vector2u,
    ) {
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.render_texture));

            if resolution != self.render_texture_res {
                self.render_texture_res = resolution;
                gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA as i32,
                    self.render_texture_res.x as i32,
                    self.render_texture_res.y as i32,
                    0,
                    glow::RGBA,
                    glow::FLOAT,
                    Some(data.as_bytes()),
                );
            } else {
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    0,
                    self.render_texture_res.x as i32,
                    self.render_texture_res.y as i32,
                    glow::RGBA,
                    glow::FLOAT,
                    glow::PixelUnpackData::Slice(data.as_bytes()),
                );
            }
        }
        self.render_texture_last_update = Instant::now();
        self.update_render_texture = true;
    }

    fn data_format_to_conversion(data_format: DataFormat) -> i32 {
        match data_format {
            DataFormat::Auto => todo!(),
            DataFormat::SRgb => 2,
            DataFormat::SRgba => 2,
            DataFormat::Rgb => 1,
            DataFormat::Rgba => 1,
            DataFormat::Xyz => 0,
            DataFormat::Xyza => 0,
            DataFormat::Luminance => todo!(),
            DataFormat::Raw4 => todo!(),
            DataFormat::Raw3 => 2,
            DataFormat::Raw2 => todo!(),
            DataFormat::Raw => todo!(),
            DataFormat::SpectrumSamples => todo!(),
            DataFormat::ReflectanceRgb => todo!(),
            DataFormat::IlluminantRgb => todo!(),
        }
    }

    pub fn draw(
        &self,
        gl: &glow::Context,
        window_aspect_ratio: f32,
        film_aspect_ratio: Option<Float>,
        aov_data_format: DataFormat,
    ) {
        // Draw the render texture and the progress quads
        if let Some(film_aspect_ratio) = film_aspect_ratio {
            let film_aspect_ratio = ScalarFloat::from(film_aspect_ratio) as f32;

            unsafe {
                gl.use_program(Some(self.render_texture_program));

                gl.bind_vertex_array(Some(self.vao));
                gl.enable_vertex_attrib_array(0);
                gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);

                let uniform_location =
                    gl.get_uniform_location(self.render_texture_program, "film_aspect_ratio");
                gl.uniform_1_f32(uniform_location.as_ref(), film_aspect_ratio);

                let uniform_location =
                    gl.get_uniform_location(self.render_texture_program, "window_aspect_ratio");
                gl.uniform_1_f32(uniform_location.as_ref(), window_aspect_ratio);

                let data_conversion = Self::data_format_to_conversion(aov_data_format);
                let uniform_location =
                    gl.get_uniform_location(self.render_texture_program, "data_conversion");
                gl.uniform_1_i32(uniform_location.as_ref(), data_conversion);

                gl.bind_texture(glow::TEXTURE_2D, Some(self.render_texture));
                gl.draw_arrays(glow::TRIANGLES, 0, 6);
            }

            unsafe {
                gl.use_program(Some(self.render_quad_program));

                let uniform_location =
                    gl.get_uniform_location(self.render_quad_program, "film_aspect_ratio");
                gl.uniform_1_f32(uniform_location.as_ref(), film_aspect_ratio);

                let uniform_location =
                    gl.get_uniform_location(self.render_quad_program, "window_aspect_ratio");
                gl.uniform_1_f32(uniform_location.as_ref(), window_aspect_ratio);

                for quad_transform in self.progress_quads_transforms.values() {
                    let uniform_location =
                        gl.get_uniform_location(self.render_quad_program, "quad_scale");
                    gl.uniform_2_f32_slice(uniform_location.as_ref(), &quad_transform.0);
                    let uniform_location =
                        gl.get_uniform_location(self.render_quad_program, "quad_translate");
                    gl.uniform_2_f32_slice(uniform_location.as_ref(), &quad_transform.1);

                    gl.draw_arrays(glow::LINE_LOOP, 0, 4);
                }
            }
        }
    }

    pub fn clear(&mut self, gl: &glow::Context) {
        let black_pixel = [0.0f32, 0.0, 0.0, 1.0];
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.render_texture));

            gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                1,
                1,
                glow::RGBA,
                glow::FLOAT,
                glow::PixelUnpackData::Slice(&black_pixel.as_bytes()),
            );
        }
    }

    pub fn destroy(&mut self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.render_texture_program);
            gl.delete_vertex_array(self.vao);
            gl.delete_texture(self.render_texture);
        }
    }

    // fn progress_quad_program_and_buffers(
    //     display: &glium::Display,
    // ) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
    //     let progress_quad_program = glium::Program::from_source(
    //         display,
    //         include_str!("../shaders/progress_quad.vert"),
    //         include_str!("../shaders/progress_quad.frag"),
    //         None,
    //     )
    //     .unwrap();

    //     let progress_quad_vertex_buffer = VertexBuffer::new(
    //         display,
    //         &[
    //             VertexGl {
    //                 position: [1.0, 1.0], // top right
    //                 uv: [0.0, 0.0],
    //             },
    //             VertexGl {
    //                 position: [1.0, -1.0], // bottom right
    //                 uv: [0.0, 1.0],
    //             },
    //             VertexGl {
    //                 position: [-1.0, -1.0],
    //                 uv: [1.0, 1.0], // bottom left
    //             },
    //             VertexGl {
    //                 position: [-1.0, 1.0], // top left
    //                 uv: [1.0, 0.0],
    //             },
    //         ],
    //     )
    //     .unwrap();

    //     let progress_quad_index_buffer = IndexBuffer::new(
    //         display,
    //         glium::index::PrimitiveType::LineStrip,
    //         &[0, 1, 2, 3, 0u16],
    //     )
    //     .unwrap();

    //     (
    //         progress_quad_program,
    //         progress_quad_vertex_buffer,
    //         progress_quad_index_buffer,
    //     )
    // }
}
