use crate::scene::Scene;
use crate::{ray::Ray, records::SamplingMeasure};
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
        debug!("Adding emitter to light hierarchy: {:?}", emitter);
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
    ) -> Color3f {
        let idx = sampler.in_range(0, self.emitters.len());
        let emitter = &self.emitters[idx];
        let emitter_pdf = 1.0 / self.emitters.len() as Float;
        // The value is eval/pdf in solid angle measure (the geometric term has been accounted for)
        let value = emitter.sample_direct(rec, sampler.next_2d());

        assert!(
            rec.measure == SamplingMeasure::SolidAngle || rec.measure == SamplingMeasure::Discrete
        );

        if check_visibility {
            let shadow_ray = Ray::new_shadow(
                rec.emit_pos_rec.as_ref().unwrap().pos,
                rec.dir.unwrap(),
                rec.dist.unwrap(),
            );
            if scene.shadow_ray_intersect(&shadow_ray) {
                return Color3f::zeros();
            }
        }
        if rec.pdf != 0.0 {
            // Todo: do we need the pdf to be updated?
            rec.pdf *= emitter_pdf;
            value / emitter_pdf
        } else {
            Color3f::zeros()
        }
    }

    /**
     *  Returns the probability of sampling the filled in direction using the current
     *  direct illumination strategy. (e.g. after populating the record with `self.to_query`)
     */
    pub fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }
}
