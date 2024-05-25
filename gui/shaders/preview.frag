#version 330

in vec2 tex_coord;
out vec4 color;

uniform sampler2D tex;

// Data conversions:
// 0 = xyz to linear with weight w
// 1 = srgb to linear with weight w
// 2 = None with weight w
uniform int data_conversion;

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

vec3 xyz_to_linear(vec3 color) {
  return vec3(3.240479 * color.x - 1.537150 * color.y - 0.498535 * color.z,
              -0.969256 * color.x + 1.875991 * color.y + 0.041556 * color.z,
              0.055648 * color.x - 0.204043 * color.y + 1.057311 * color.z);
}

vec3 xyz_to_srgb(vec3 color) { return linear_to_srgb(xyz_to_linear(color)); }

void main() {
  // Retrieve stored radiance sample and weights
  vec4 tex_color = texture(tex, tex_coord);
  // Divide the radiance values by the alpha channel representing the weights
  // For the gui preview mode we we need to handle negative weights accordingly
  tex_color.xyz /= abs(tex_color.w);
  vec3 color_rgb;
  if(data_conversion == 0) {
    color_rgb = xyz_to_linear(tex_color.xyz);
  }else if(data_conversion == 1) {
    color_rgb = tex_color.rgb;
  }else {
    color_rgb = tex_color.rgb;
  }
  // Apply gamma correction for display
  color = vec4(linear_to_srgb(color_rgb),1.0);
}