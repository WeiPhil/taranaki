use crate::utils::{vector::Vector3f, Float};

/// Reflects a ray in world space (further simplifcation possible once in local space)
pub fn reflect(w: &Vector3f, n: &Vector3f) -> Vector3f {
    w - (2.0 * w.dot(n) * n)
}

/// Refracts a ray in world space (/!\ assumes `w` and `n` as unit vectors
/// eta is also assumed to be defined as incident_eta / transmitted_eta
pub fn refract(w: &Vector3f, n: &Vector3f, eta: Float) -> Vector3f {
    let cos_theta = -w.dot(n);
    let r_parallel = eta * (w + cos_theta * n);
    let r_perp = -(1.0 - r_parallel.norm_squared()).sqrt() * n;
    r_parallel + r_perp
}

/// Schlick's approximation of the fresnel for dielectric
pub fn schlick(cos_theta: Float, eta: Float) -> Float {
    let r0 = (1.0 - eta) / (1.0 + eta);
    let r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}
