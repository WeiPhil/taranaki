use super::SamplingIntegratorPlugin;
use crate::core::{bsdfs::BsdfPlugin, ray::Ray, scene::Scene};
use crate::utils::{random::PCG32, vector::*, Float, UInt};

pub struct Raytracer;

impl Raytracer {
    pub fn new() -> Raytracer {
        Raytracer {}
    }
}

impl Default for Raytracer {
    fn default() -> Self {
        Self::new()
    }
}

impl SamplingIntegratorPlugin for Raytracer {
    fn sample(&self, mut ray: Ray, scene: &Scene, max_depth: UInt, rng: &mut PCG32) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut bounces = 0;

        while let Some(rec) = scene.ray_intersect(&ray, 0.001, Float::MAX) {
            if bounces < max_depth {
                let (intersection, attenuation) = rec.bsdf.scatter(&ray, &rec, rng.next());
                if let Some(new_ray) = intersection {
                    ray = new_ray;
                    throughput.component_mul_assign(&attenuation);
                    bounces += 1;
                    continue;
                }
            }
            return Vector3f::zeros();
        }

        let unit_direction = ray.dir().normalize();
        let t = 0.5 * (unit_direction[1] + 1.0);
        let envmap_color =
            (1. - t) * Vector3f::new(1.0, 1.0, 1.0) + t * Vector3f::new(0.5, 0.7, 1.0);
        throughput.component_mul(&envmap_color)
    }
}
