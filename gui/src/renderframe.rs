use egui_glium::EguiGlium;
use std::collections::HashMap;
use std::thread::ThreadId;

use glium::{
    glutin::dpi::LogicalSize, implement_vertex, uniform, IndexBuffer, Program, Surface,
    VertexBuffer,
};

use taranaki_core::{base::vector::Vector2f, film::Film};

#[derive(Copy, Clone)]
pub struct VertexGl {
    position: [f32; 2],
    uv: [f32; 2],
}

implement_vertex!(VertexGl, position, uv);

pub struct RenderFrame;

impl RenderFrame {
    pub fn draw(
        display: &glium::Display,
        egui: &mut EguiGlium,
        shapes: Vec<egui::epaint::ClippedShape>,
        active_film: Option<&Film>,
        render_texture: &mut glium::Texture2d,
        render_texture_padding: &Vector2f,
        render_texture_draw_data: &(Program, VertexBuffer<VertexGl>, IndexBuffer<u16>),
        progress_quad_draw_data: &(Program, VertexBuffer<VertexGl>, IndexBuffer<u16>),
        progress_quads_transforms: &HashMap<ThreadId, [[f32; 4]; 4]>,
    ) {
        let mut frame = display.draw();

        let clear_color = egui::Rgba::from_gray(0.1);
        frame.clear_color(
            clear_color[0],
            clear_color[1],
            clear_color[2],
            clear_color[3],
        );

        // Get the rendered frame size to adjust rendered texture format
        let win_size = glium::glutin::dpi::PhysicalSize::new(
            display.gl_window().window().inner_size().width as f32,
            display.gl_window().window().inner_size().height as f32,
        )
        .to_logical(display.gl_window().window().scale_factor())
            as LogicalSize<f32>;

        // Draw the render texture and the progress quads
        if let Some(film) = active_film {
            let (scale_x, scale_y) = (
                (win_size.width - render_texture_padding.x) / win_size.width,
                (win_size.height - render_texture_padding.y) / win_size.height,
            );
            let (offset_x, offset_y) = (
                render_texture_padding.x / win_size.width,
                render_texture_padding.y / win_size.height,
            );

            let win_aspect_ratio = (win_size.width - render_texture_padding.x)
                / (win_size.height - render_texture_padding.y);

            #[rustfmt::skip]
            let to_frame = if win_aspect_ratio > film.aspect_ratio{
                [[(win_size.height-render_texture_padding.y)/win_size.width * film.aspect_ratio, 0.0, 0.0, 0.0],
                [0.0, scale_y, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [offset_x, -offset_y, 0.0, 1.0f32]]
            }else{
                [[scale_x, 0.0, 0.0, 0.0],
                [0.0, 1.0/win_size.height / film.aspect_ratio * (win_size.width - render_texture_padding.x), 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [offset_x, -offset_y, 0.0, 1.0f32]]
            };

            frame
                .draw(
                    &render_texture_draw_data.1,
                    &render_texture_draw_data.2,
                    &render_texture_draw_data.0,
                    &uniform! {
                        tex: render_texture.sampled(),
                        to_frame: to_frame
                    },
                    &Default::default(),
                )
                .unwrap();

            // Draw the quads
            let lines_draw_params = glium::DrawParameters {
                polygon_mode: glium::PolygonMode::Line,
                line_width: Some(2.0),
                ..Default::default()
            };

            for (_, &quad_transform) in progress_quads_transforms {
                frame
                    .draw(
                        &progress_quad_draw_data.1,
                        &progress_quad_draw_data.2,
                        &progress_quad_draw_data.0,
                        &uniform! {
                            quad_transform: quad_transform,
                            to_frame: to_frame,
                        },
                        &lines_draw_params,
                    )
                    .unwrap();
            }
        }

        // Paint the gui
        egui.paint(&display, &mut frame, shapes);

        frame.finish().unwrap();
    }

    pub fn render_texture_program_and_index_buffer(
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

    pub fn progress_quad_program_and_buffers(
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
