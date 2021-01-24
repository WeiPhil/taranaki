use super::SamplingIntegratorPlugin;
use crate::gen_struct_config;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    ray::Ray,
    records::EmitterDirectRecord,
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
            let mut emit_direct_rec = EmitterDirectRecord::from(its.pos, Some(its.sh_frame.n));

            let value =
                scene
                    .lighthierarchy
                    .sample_direct(scene, &mut emit_direct_rec, true, sampler);

            // set the outgoing direction to point to the emitter
            let bsdf_rec = BsdfRecord::from_its(&its)
                .with_wo(its.sh_frame.to_local(&-emit_direct_rec.dir.unwrap()));

            let bsdf_value = its.bsdf.eval(&bsdf_rec);

            throughput.component_mul_assign(&value.component_mul(&bsdf_value));
            result += throughput;
        }

        result
    }
}
