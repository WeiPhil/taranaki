use super::SamplingIntegratorPlugin;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    ray::Ray,
    samplers::SamplerPlugin,
    scene::Scene,
};
use crate::{
    samplers::Sampler,
    utils::{vector::*, Float, UInt},
};

pub struct SimpleIntegrator;

impl SimpleIntegrator {
    pub fn new() -> SimpleIntegrator {
        SimpleIntegrator {}
    }
}

impl Default for SimpleIntegrator {
    fn default() -> Self {
        Self::new()
    }
}

impl SamplingIntegratorPlugin for SimpleIntegrator {
    /**
     *  Samples the incident light for a given incident ray in the scene.
     *  We are sampling Li(camera,wi) = Lo(x,wo) = Le(x,wo) + int{hemisphere} Li * f(wi,wo) * cos(theta_wi) dw
     *  Note however that the convention in taranaki is that wi represents the incident ray (-ray.dir) and wo
     *  the outgoing direction of the ray once scattered
     */
    fn sample(
        &self,
        mut ray: Ray,
        scene: &Scene,
        max_depth: UInt,
        sampler: &mut Sampler,
    ) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut bounces = 0;

        while let Some(its) = scene.ray_intersect(&ray, 0.001, Float::MAX) {
            if bounces < max_depth {
                let mut bsdf_rec = BsdfRecord::from(&its);

                // eval * cos(theta)
                let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());

                // update ray
                ray.update_with(its.pos, its.sh_frame.to_world(&bsdf_rec.wo.unwrap()));

                // update throughput
                throughput.component_mul_assign(&bsdf_value);
                bounces += 1;
                continue;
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
