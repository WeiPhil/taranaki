#version 330

in vec2 v_tex_coords;
out vec4 color;

uniform sampler2D tex;

float linear_to_srgb(float channel){
    float gamma_corrected;
    if (channel <= 0.0031308) {
        gamma_corrected = 12.92 * channel;
    } else {
        gamma_corrected = 1.055 * pow(channel,1.0 / 2.4) - 0.055;
    };
        clamp(gamma_corrected, 0.0, 1.0);
    return gamma_corrected;
}

vec3 linear_to_srgb(vec3 color){
    return vec3(linear_to_srgb(color.x),linear_to_srgb(color.y),linear_to_srgb(color.z));
}

void main() { 
    // Retrieve stored radiance sample and weights
    vec4 tex_color = texture(tex, v_tex_coords);
    // tex_color.xyz /= tex_color.w;
    // if (tex_color.x > 10 || tex_color.y > 10 || tex_color.y > 10 || tex_color.w > 10){
    //     color = vec4(1,0,0,1);
    // }
    color = vec4(tex_color.xyz,1.0);
}