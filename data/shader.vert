#version 330

in vec2 position;
in vec2 tex_coords;

out vec2 v_tex_coords;

uniform float win_aspect_ratio;
uniform float cam_aspect_ratio;

void main() {
  v_tex_coords = tex_coords;
  // Ensures the triangles are correctly rescaled given the ratio
  if (win_aspect_ratio > 1.0) {
    gl_Position = vec4(position.x / win_aspect_ratio * cam_aspect_ratio,
                       position.y, 0.0, 1.0);
  } else {
    gl_Position = vec4(position.x * cam_aspect_ratio,
                       position.y * win_aspect_ratio, 0.0, 1.0);
  }
}