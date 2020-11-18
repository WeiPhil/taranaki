use super::SamplingIntegratorPlugin;
use crate::core::{bsdfs::BsdfPlugin, emitters::EmitterPlugin, ray::Ray, scene::Scene};
use crate::utils::{random::PCG32, vector::*, Float, UInt};

pub struct RaytracerLight {
    background: Color3f,
}

impl RaytracerLight {
    pub fn new(background: Color3f) -> RaytracerLight {
        RaytracerLight { background }
    }
}

impl Default for RaytracerLight {
    fn default() -> Self {
        Self::new(Color3f::zeros())
    }
}

impl SamplingIntegratorPlugin for RaytracerLight {
    fn sample(&self, mut ray: Ray, scene: &Scene, max_depth: UInt, rng: &mut PCG32) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut bounces = 0;
        let mut result = Vector3f::zeros();

        while let Some(rec) = scene.ray_intersect(&ray, 0.001, Float::MAX) {
            if let Some(emitter) = rec.emitter {
                // we hit a light, add it's contribution and return
                throughput.component_mul_assign(&emitter.eval(&rec));
                result += throughput;
                return result;
            }

            if bounces < max_depth {
                let (intersection, attenuation) = rec.bsdf.scatter(&ray, &rec, rng.next());
                if let Some(new_ray) = intersection {
                    ray = new_ray;
                    throughput.component_mul_assign(&attenuation);
                    bounces += 1;
                    continue;
                } else {
                    // if we don't hit anything return the background color
                    return self.background;
                }
            }
            return result;
        }

        result
    }
}
