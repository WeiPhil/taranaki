use super::SamplingIntegratorPlugin;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::{EmitterDirectRecord, EmitterMeasure},
    ray::Ray,
    scene::Scene,
};
use crate::{gen_struct_config, utils::frame::Frame};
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
            let mut emit_direct_rec = EmitterDirectRecord::from(&its, EmitterMeasure::Area);

            let (value, _pdf) =
                scene
                    .lighthierarchy
                    .sample_direct(scene, &mut emit_direct_rec, true, sampler);

            let bsdf_rec = BsdfRecord::from(&its);

            // eval * cos(theta)
            let cosine = Frame::cos_theta(&its.sh_frame.to_local(&-emit_direct_rec.dir.unwrap()));
            let bsdf_value = its.bsdf.eval(&bsdf_rec) * cosine;

            throughput.component_mul_assign(&value.component_mul(&bsdf_value));
            result += throughput;
        }

        result
    }
}
