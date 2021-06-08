#version 330

in vec2 position;

uniform mat4 to_frame;
uniform mat4 quad_transform;

void main() {
  gl_Position = to_frame * quad_transform * vec4(position,0.0,1.0);
}