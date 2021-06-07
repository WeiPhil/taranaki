#version 330

in vec2 position;
in vec2 uv;

out vec2 tex_coord;

uniform mat4 to_frame;

void main() {
  tex_coord = vec2(1.0 - uv.x, uv.y);
  gl_Position = to_frame * vec4(position,0.0,1.0);
}