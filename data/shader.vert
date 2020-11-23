#version 400

in vec2 position;
in vec2 tex_coords;

out vec2 v_tex_coords;

uniform float aspect_ratio;

void main() {
  v_tex_coords = tex_coords;
  // Ensures the triangles are correctly rescaled given the ratio
  if (aspect_ratio > 1) {
    gl_Position = vec4(position.x / aspect_ratio, position.y, 0.0, 1.0);
  } else {
    gl_Position = vec4(position.x, position.y * aspect_ratio, 0.0, 1.0);
  }
}