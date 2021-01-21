#version 330

in vec2 position;
in vec2 uv;

out vec2 tex_coord;

uniform float win_aspect_ratio;
uniform float cam_aspect_ratio;

void main() {
  // Ensures the triangles are correctly rescaled given the windows and film
  // aspect ratio
  tex_coord = vec2(1.0 - uv.x, uv.y);
  if (win_aspect_ratio > cam_aspect_ratio) {
    gl_Position = vec4(position.x / win_aspect_ratio * cam_aspect_ratio,
                       position.y, 0.0, 1.0);
  } else {
    gl_Position = vec4(
        position.x, position.y / cam_aspect_ratio * win_aspect_ratio, 0.0, 1.0);
  }
}