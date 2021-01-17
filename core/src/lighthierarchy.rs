use crate::ray::Ray;
use crate::scene::Scene;
use std::sync::Arc;

use crate::{
    emitters::{Emitter, EmitterPlugin},
    records::EmitterDirectRecord,
    samplers::Sampler,
    samplers::SamplerPlugin,
    utils::vector::Color3f,
    utils::Float,
};
/**
 *  A simplistic light hierarchy to sample lights efficiently.
 *  
 *  The light hierarchy offers mutliple method of sampling lights
 *  in a scene, for example uniformly at random in the scene or based
 *  on the light's overall contribution to the scene.
 */
pub struct LightHierarchy {
    /// An list of references to the emitters
    emitters: Vec<Arc<Emitter>>,
}

// TODO: in the future we will both need to be able to sample positions and directions on lights
// e.g. for light tracing. The differenc is that sampling a position doesn't depend on a reference
// Direction could also
impl LightHierarchy {
    /// Constructs an empty light hierarchy
    pub fn default() -> LightHierarchy {
        LightHierarchy {
            emitters: Vec::new(),
        }
    }

    /// Constructs a light hierarchy with the given list of emitters
    pub fn new(emitters: Vec<Arc<Emitter>>) -> LightHierarchy {
        LightHierarchy { emitters }
    }

    pub fn add_emitter(&mut self, emitter: Arc<Emitter>) {
        self.emitters.push(emitter);
    }

    /**
     *  This sampling method first samples a light in the scene (e.g. uniformly at random).
     *  Subsequently, it samples a point on that light, check if it is visible from the reference point
     *  and if yes, returns the associated pdf, the incident radiance and
     */
    /**
     *  Samples the incident radiance arriving at a reference point and fills the emitter
     *  record with the obtained information (i.e. the sample's position,normal and
     *  direction towards the reference point).
     *  The function returns both the incident radiance and the pdf as a by-product
     */
    pub fn sample_direct(
        &self,
        scene: &Scene,
        rec: &mut EmitterDirectRecord,
        check_visibility: bool,
        sampler: &mut Sampler,
    ) -> (Color3f, Float) {
        let idx = sampler.in_range(0, self.emitters.len());
        let emitter = &self.emitters[idx];
        let pdf = 1.0 / self.emitters.len() as Float;
        let (value, pdf_emitter) = emitter.sample_direct(rec, sampler.next_2d());

        if check_visibility {
            let shadow_ray = Ray::new_shadow(
                rec.emitter_sample.as_ref().unwrap().pos,
                rec.dir.unwrap(),
                rec.dist.unwrap(),
            );
            if scene.shadow_ray_intersect(&shadow_ray) {
                return (Color3f::zeros(), 0.0);
            }
        }
        (value, pdf * pdf_emitter)
    }

    /**
     *  Evaluates the incident radiance arriving at a reference point given a filled
     *  emitter direct record.
     */
    pub fn eval_direct(
        &self,
        _scene: &Scene,
        _emit_direct_rec: &EmitterDirectRecord,
        _check_visibility: bool,
    ) -> Color3f {
        todo!()
    }

    /**
     *  Returns the probability of sampling the filled in direction using the current
     *  direct illumination strategy. (e.g. after populating the record with `self.to_query`)
     */
    pub fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }
}
