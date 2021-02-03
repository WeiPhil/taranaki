use core::panic;
use std::sync::Arc;

use crate::{
    base::ray::Ray,
    base::records::{DirectLightRecord, SamplingMeasure},
    base::vector::Color3f,
    base::Float,
    emitters::{Emitter, EmitterPlugin},
    samplers::Sampler,
    samplers::SamplerPlugin,
    scene::Scene,
    shapes::ShapePlugin,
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

    /// Adds an emitter to the light hierarchy
    pub fn add_emitter(&mut self, emitter: Arc<Emitter>) {
        debug!("Adding emitter to light hierarchy: {:?}", emitter);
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
     *  Returns the probability of sampling an emitter from the filled DirectLightRecord
     *  by converting the probability to the right measure.
     */
    pub fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float {
        let mut emit_pos_rec = direct_light_rec.emit_pos_rec.clone().unwrap();
        let sampled_emitter_pdf = direct_light_rec
            .emit_shape
            .unwrap()
            .pdf_position(&mut emit_pos_rec);

        assert!(sampled_emitter_pdf.is_finite());

        let uniform_emitter_pdf = 1.0 / self.emitters.len() as Float;

        // We expect a SolidAngle measure
        assert!(direct_light_rec.measure == SamplingMeasure::SolidAngle);

        if emit_pos_rec.measure == SamplingMeasure::Area {
            // We convert the pdf to solid angle measure and check orientation
            let dir = direct_light_rec.dir.unwrap();
            let dist = direct_light_rec.dist.unwrap();

            let abs_cos_theta = ((-dir).dot(&emit_pos_rec.n)).abs();
            let measure_factor = if abs_cos_theta != 0.0 {
                (dist * dist) / abs_cos_theta
            } else {
                0.0
            };

            if !measure_factor.is_finite() {
                error!(
                    "measure factor is not finite, dir {} dist {} abs_cos_theta {}",
                    dir, dist, abs_cos_theta
                );
            }

            sampled_emitter_pdf * measure_factor * uniform_emitter_pdf
        } else if emit_pos_rec.measure == SamplingMeasure::SolidAngle {
            sampled_emitter_pdf * uniform_emitter_pdf
        } else {
            panic!(
                "Can't convert {:?} to SamplingMeasure::SolidAngle measure",
                emit_pos_rec.measure
            );
        }
    }
}
