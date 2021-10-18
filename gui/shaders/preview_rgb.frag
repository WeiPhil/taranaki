#version 330

in vec2 tex_coord;
out vec4 color;

uniform sampler2D tex;

float linear_to_srgb(float channel) {
  float gamma_corrected;
  if (channel <= 0.0031308) {
    gamma_corrected = 12.92 * channel;
  } else {
    gamma_corrected = 1.055 * pow(channel, 1.0 / 2.4) - 0.055;
  };
  clamp(gamma_corrected, 0.0, 1.0);
  return gamma_corrected;
}

vec3 linear_to_srgb(vec3 color) {
  return vec3(linear_to_srgb(color.x), linear_to_srgb(color.y),
              linear_to_srgb(color.z));
}

void main() {
  // Retrieve stored radiance sample and weights
  vec4 tex_color = texture(tex, tex_coord);
  // Divide the radiance values by the alpha channel representing the weights
  // For the gui preview mode we we need to handle negative weights accordingly
  tex_color.xyz /= abs(tex_color.w);
  color = vec4(linear_to_srgb(tex_color.xyz), 1.0);
}