#version 330

vec2 positions[4] = vec2[](vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0));

uniform vec2 quad_scale;
uniform vec2 quad_translate;

uniform float film_aspect_ratio;
uniform float window_aspect_ratio;

void main() {

  vec2 position = positions[gl_VertexID];
  position *= quad_scale;
  position += quad_translate;

  // in [-1;1]
  position = position * 2.0 - vec2(1.0);

  if(window_aspect_ratio > film_aspect_ratio) {
    float scale = film_aspect_ratio / window_aspect_ratio;
    position = vec2(scale * position.x, position.y);
  } else {
    float scale = window_aspect_ratio / film_aspect_ratio;
    position = vec2(position.x, position.y * scale);
  }

  gl_Position = vec4(position, 0.0, 1.0);
  // gl_Position = vec4(position, 0.0, 1.0);
}