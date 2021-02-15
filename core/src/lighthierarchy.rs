use core::panic;
use std::sync::Arc;

use crate::{
    base::ray::Ray,
    base::records::{DirectLightRecord, SamplingMeasure},
    base::vector::{Color3f, Vector3f},
    base::Float,
    emitters::{Emitter, EmitterPlugin},
    samplers::Sampler,
    samplers::SamplerPlugin,
    scene::Scene,
};
use num_traits::Zero;

/**
 *  A simplistic light hierarchy to sample lights efficiently.
 *  
 *  The light hierarchy offers mutliple method of sampling lights
 *  in a scene, for example uniformly at random in the scene or based
 *  on the light's overall contribution to the scene.
 */
pub struct LightHierarchy {
    /// A list of references to the emitters (environment included if any)
    emitters: Vec<Arc<Emitter>>,
    /// An optional environment emitter
    env_emitter: Option<Arc<Emitter>>,
}

// TODO: in the future we will both need to be able to sample positions and directions on lights
// e.g. for light tracing. The differenc is that sampling a position doesn't depend on a reference
// Direction could also
impl LightHierarchy {
    /// Constructs an empty light hierarchy
    pub fn default() -> LightHierarchy {
        LightHierarchy {
            emitters: Vec::new(),
            env_emitter: None,
        }
    }

    /// Constructs a light hierarchy with the given list of emitters
    pub fn new(emitters: Vec<Arc<Emitter>>, env_emitter: Option<Arc<Emitter>>) -> LightHierarchy {
        LightHierarchy {
            emitters,
            env_emitter,
        }
    }

    /// Adds an emitter to the light hierarchy
    pub fn add_emitter(&mut self, emitter: Arc<Emitter>) {
        debug!("Adding emitter to light hierarchy: {:?}", emitter);
        // If no shapes are associated the emitter is considered an environment emitter
        if emitter.is_environment() {
            if self.env_emitter.is_some() {
                panic!("Only one environemnt emitter per scene can be specified!")
            } else {
                self.env_emitter = Some(emitter.clone())
            }
        }
        self.emitters.push(emitter);
    }

    /**
     *  Samples an emitter in the scene uniformly at random and returns the
     *  associated pdf of sampling that emitter
     */
    fn uniform_emitter_pdf(&self, sampler: &mut Sampler) -> (&Emitter, Float) {
        let idx = sampler.in_range(0, self.emitters.len());
        (&self.emitters[idx], 1.0 / self.emitters.len() as Float)
    }

    /**
     *  This sampling method first samples a light in the scene (e.g. uniformly at random).
     *  Subsequently, it samples a point on that light, check if it is visible from the reference point
     *  and if yes, returns the associated pdf, the incident radiance and
     */
    pub fn sample_direct(
        &self,
        scene: &Scene,
        rec: &mut DirectLightRecord,
        check_visibility: bool,
        sampler: &mut Sampler,
    ) -> Color3f {
        let (emitter, emitter_pdf) = self.uniform_emitter_pdf(sampler);
        // The value is eval/pdf in solid angle measure (the geometric term has been accounted for)
        let value = emitter.sample_direct(rec, sampler.next_2d());

        assert!(
            rec.measure == SamplingMeasure::SolidAngle || rec.measure == SamplingMeasure::Discrete
        );

        // Only cast a shadow ray if there is a possible contribution and we asked for it
        if !value.is_zero() && rec.pdf != 0.0 && check_visibility {
            let shadow_ray = Ray::new_shadow(rec.ref_pos, rec.dir.unwrap(), rec.dist.unwrap());
            if scene.shadow_ray_intersect(&shadow_ray) {
                return Color3f::zeros();
            }
        }
        if rec.pdf != 0.0 {
            rec.pdf *= emitter_pdf;
            value / emitter_pdf
        } else {
            Color3f::zeros()
        }
    }

    /**
     *  This method evaluates any possible environment for a given direction pointing
     *  away from the reference point.
     */
    pub fn eval_environment(&self, dir: &Vector3f) -> Option<(Color3f, &Arc<Emitter>)> {
        if let Some(env_emitter) = &self.env_emitter {
            let emitter_value = env_emitter.emitted_radiance(&-dir);
            if !emitter_value.is_zero() {
                Some((emitter_value, env_emitter))
            } else {
                None
            }
        } else {
            None
        }
    }

    /**
     *  Returns the probability of sampling an emitter given the filled DirectLightRecord.
     */
    pub fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float {
        let sampled_emitter_pdf = direct_light_rec
            .emitter
            .unwrap()
            .pdf_direct(&direct_light_rec);

        assert!(sampled_emitter_pdf.is_finite());

        let uniform_emitter_pdf = 1.0 / self.emitters.len() as Float;

        // We expect to return a SolidAngle measure
        assert!(direct_light_rec.measure == SamplingMeasure::SolidAngle);

        sampled_emitter_pdf * uniform_emitter_pdf
    }
}
