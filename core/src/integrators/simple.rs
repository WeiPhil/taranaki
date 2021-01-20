use super::SamplingIntegratorPlugin;
use crate::gen_struct_config;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    ray::Ray,
    records::{EmitterDirectRecord, SamplingMeasure},
    scene::Scene,
};
use crate::{samplers::Sampler, utils::vector::*};

pub struct SimpleIntegrator {}

gen_struct_config!(SimpleIntegratorConfig for SimpleIntegrator);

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
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);

        let mut result = Vector3f::zeros();

        if let Some(its) = scene.ray_intersect(&ray) {
            let mut emit_direct_rec =
                EmitterDirectRecord::for_sampling(&its, SamplingMeasure::Area);

            let (value, _pdf) =
                scene
                    .lighthierarchy
                    .sample_direct(scene, &mut emit_direct_rec, true, sampler);

            let mut bsdf_rec = BsdfRecord::from(&its);
            // set the outgoing direction to point to the emitter
            let local_light_dir: Vector3f = its.sh_frame.to_local(&-emit_direct_rec.dir.unwrap());
            bsdf_rec.wo = Some(local_light_dir);

            let bsdf_value = its.bsdf.eval(&bsdf_rec);

            throughput.component_mul_assign(&value.component_mul(&bsdf_value));
            result += throughput;
        }

        result
    }
}
