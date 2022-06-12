#version 330

vec2 positions[6] = vec2[](vec2(-1.0, -1.0), vec2(-1.0, 1.0), vec2(1.0, 1.0), vec2(1.0, 1.0), vec2(1.0, -1.0), vec2(-1.0, -1.0));

vec2 uvs[6] = vec2[](vec2(0.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0));

uniform float film_aspect_ratio;
uniform float window_aspect_ratio;

out vec2 tex_coord;

void main() {

	vec2 position = positions[gl_VertexID];
	if(window_aspect_ratio > film_aspect_ratio) {
		float scale = film_aspect_ratio / window_aspect_ratio;
		gl_Position = vec4(scale * position.x, position.y, 0.0, 1.0);
	} else {
		float scale = window_aspect_ratio / film_aspect_ratio;
		gl_Position = vec4(position.x, position.y * scale, 0.0, 1.0);
	}
	vec2 uv = uvs[gl_VertexID];
	tex_coord = vec2(uv.x, uv.y);
}