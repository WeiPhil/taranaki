use std::collections::HashMap;
use std::thread::ThreadId;
use std::time::Instant;

use glium::glutin::window::Window;
use glium::{
    glutin::dpi::LogicalSize, implement_vertex, uniform, IndexBuffer, Program, Surface,
    VertexBuffer,
};

use taranaki_core::base::bbox::Bbox2f;
use taranaki_core::base::vector::Point2f;

#[derive(Copy, Clone)]
pub struct VertexGl {
    position: [f32; 2],
    uv: [f32; 2],
}

implement_vertex!(VertexGl, position, uv);

pub struct RenderFrame {
    pub render_texture_padding: Bbox2f,
    pub render_texture_draw_data: (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>),
    pub render_texture: glium::texture::Texture2d,
    pub update_render_texture: bool,
    pub render_texture_update_time: Instant,
    // Progress quads program and index buffer
    pub progress_quad_draw_data: (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>),
    pub progress_quads_transforms: HashMap<ThreadId, [[f32; 4]; 4]>,
}

impl RenderFrame {
    pub fn new(display: &glium::Display) -> Self {
        // Render texture program, and buffer
        let render_texture_padding = Bbox2f::new(Point2f::new(0.0, 0.0), Point2f::new(0.0, 0.0));
        let render_texture_draw_data = Self::render_texture_program_and_index_buffer(&display);
        // A dummy black texture
        let render_texture = glium::texture::Texture2d::new(
            display,
            glium::texture::RawImage2d::from_raw_rgb(vec![0.0, 0.0, 0.0], (1, 1)),
        )
        .unwrap();
        let update_render_texture = true;
        let render_texture_update_time = Instant::now();

        // Progress quads program and index buffer
        let progress_quad_draw_data = Self::progress_quad_program_and_buffers(&display);
        let progress_quads_transforms = HashMap::new();

        RenderFrame {
            render_texture_padding,
            render_texture_draw_data,
            render_texture,
            update_render_texture,
            render_texture_update_time,
            progress_quad_draw_data,
            progress_quads_transforms,
        }
    }

    pub fn draw(
        &mut self,
        window: &Window,
        frame: &mut glium::Frame,
        film_aspect_ratio: Option<f32>,
        preview_mode: bool,
    ) {
        let clear_color = egui::Rgba::from_gray(0.1);
        frame.clear_color(
            clear_color[0],
            clear_color[1],
            clear_color[2],
            clear_color[3],
        );

        // Get the rendered frame size to adjust rendered texture format
        let win_size = glium::glutin::dpi::PhysicalSize::new(
            window.inner_size().width as f32,
            window.inner_size().height as f32,
        )
        .to_logical(window.scale_factor()) as LogicalSize<f32>;

        // Draw the render texture and the progress quads
        if let Some(film_aspect_ratio) = film_aspect_ratio {
            let total_padding_x =
                self.render_texture_padding.min.x + self.render_texture_padding.max.x;
            let (scale_x, scale_y) = (
                (win_size.width - total_padding_x) / win_size.width,
                (win_size.height - self.render_texture_padding.min.y) / win_size.height,
            );
            let (offset_x, offset_y) = (
                (self.render_texture_padding.min.x - self.render_texture_padding.max.x)
                    / win_size.width,
                self.render_texture_padding.min.y / win_size.height,
            );

            let win_aspect_ratio = (win_size.width - total_padding_x)
                / (win_size.height - self.render_texture_padding.min.y);

            #[rustfmt::skip]
            let to_frame = if win_aspect_ratio > film_aspect_ratio{
                [[(win_size.height-self.render_texture_padding.min.y)/win_size.width * film_aspect_ratio, 0.0, 0.0, 0.0],
                [0.0, scale_y, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [offset_x, -offset_y, 0.0, 1.0f32]]
            }else{
                [[scale_x, 0.0, 0.0, 0.0],
                [0.0, 1.0/win_size.height / film_aspect_ratio * (win_size.width - total_padding_x), 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [offset_x, -offset_y, 0.0, 1.0f32]]
            };

            if let Err(draw_error) = frame.draw(
                &self.render_texture_draw_data.1,
                &self.render_texture_draw_data.2,
                &self.render_texture_draw_data.0,
                &uniform! {
                    tex: self.render_texture.sampled(),
                    to_frame: to_frame
                },
                &Default::default(),
            ) {
                if preview_mode {
                    // silently ignore as edits can be faster than the texture update on screen
                } else {
                    panic!("{:?}", draw_error);
                }
            }

            // Draw the quads
            let lines_draw_params = glium::DrawParameters {
                polygon_mode: glium::PolygonMode::Line,
                line_width: Some(2.0),
                ..Default::default()
            };

            for (_, &quad_transform) in &self.progress_quads_transforms {
                frame
                    .draw(
                        &self.progress_quad_draw_data.1,
                        &self.progress_quad_draw_data.2,
                        &self.progress_quad_draw_data.0,
                        &uniform! {
                            quad_transform: quad_transform,
                            to_frame: to_frame,
                        },
                        &lines_draw_params,
                    )
                    .unwrap();
            }
        }
    }

    pub fn reset_to_black(&mut self, display: &glium::Display) {
        self.render_texture = glium::texture::Texture2d::new(
            display,
            glium::texture::RawImage2d::from_raw_rgb(vec![0.0, 0.0, 0.0], (1, 1)),
        )
        .unwrap();
    }

    fn render_texture_program_and_index_buffer(
        display: &glium::Display,
    ) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
        // The program that creates
        let render_texture_program = glium::Program::from_source(
            display,
            include_str!("../shaders/preview.vert"),
            include_str!("../shaders/preview_xyz.frag"),
            // include_str!("../shaders/preview.frag"),
            None,
        )
        .unwrap();

        let render_texture_vertex_buffer = VertexBuffer::new(
            display,
            &[
                VertexGl {
                    position: [1.0, 1.0], // top right
                    uv: [0.0, 0.0],
                },
                VertexGl {
                    position: [1.0, -1.0], // bottom right
                    uv: [0.0, 1.0],
                },
                VertexGl {
                    position: [-1.0, -1.0],
                    uv: [1.0, 1.0], // bottom left
                },
                VertexGl {
                    position: [-1.0, 1.0], // top left
                    uv: [1.0, 0.0],
                },
            ],
        )
        .unwrap();

        let render_texture_index_buffer = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::TrianglesList,
            &[0, 1, 2, 2, 3, 0u16],
        )
        .unwrap();

        (
            render_texture_program,
            render_texture_vertex_buffer,
            render_texture_index_buffer,
        )
    }

    fn progress_quad_program_and_buffers(
        display: &glium::Display,
    ) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
        let progress_quad_program = glium::Program::from_source(
            display,
            include_str!("../shaders/progress_quad.vert"),
            include_str!("../shaders/progress_quad.frag"),
            None,
        )
        .unwrap();

        let progress_quad_vertex_buffer = VertexBuffer::new(
            display,
            &[
                VertexGl {
                    position: [1.0, 1.0], // top right
                    uv: [0.0, 0.0],
                },
                VertexGl {
                    position: [1.0, -1.0], // bottom right
                    uv: [0.0, 1.0],
                },
                VertexGl {
                    position: [-1.0, -1.0],
                    uv: [1.0, 1.0], // bottom left
                },
                VertexGl {
                    position: [-1.0, 1.0], // top left
                    uv: [1.0, 0.0],
                },
            ],
        )
        .unwrap();

        let progress_quad_index_buffer = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::LineStrip,
            &[0, 1, 2, 3, 0u16],
        )
        .unwrap();

        (
            progress_quad_program,
            progress_quad_vertex_buffer,
            progress_quad_index_buffer,
        )
    }
}
