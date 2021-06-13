use core::panic;
use std::ops::DerefMut;

use crate::{
    base::ray::Ray,
    base::ray::ShadowRay,
    base::records::{DirectLightRecord, Measure},
    base::Float,
    base::{
        bbox::Bbox3f,
        spectrum::{Spectrum, Zero},
        vector::Point3f,
        Ptr,
    },
    emitters::{Emitter, EmitterPlugin},
    samplers::Sampler,
    samplers::SamplerPlugin,
    scene::Scene,
};

/**
 *  A simplistic light hierarchy to sample lights efficiently.
 *  
 *  The light hierarchy offers mutliple method of sampling lights
 *  in a scene, for example uniformly at random in the scene or based
 *  on the light's overall contribution to the scene.
 */
#[derive(Debug)]
pub struct LightHierarchy {
    /// A list of references to the emitters (environment included if any)
    emitters: Vec<Emitter>,
    /// An optional environment emitter
    env_emitter: Option<Ptr<Emitter>>,
}

// TODO: in the future we will both need to be able to sample positions and directions on lights
// e.g. for light tracing. The differenc is that sampling a position doesn't depend on a reference
// Direction could also
impl LightHierarchy {
    /// Constructs an empty light hierarchy
    pub fn new() -> LightHierarchy {
        LightHierarchy {
            emitters: Vec::new(),
            env_emitter: None,
        }
    }

    /// Adds an emitter to the light hierarchy
    pub fn add_emitter(&mut self, emitter: Emitter) {
        self.emitters.push(emitter);
    }

    /// Builds the lighthierarchy, for now simply sets and configures any environment emitter
    pub fn build(&mut self, scene_bbox: Bbox3f, scene_center: Point3f) {
        self.set_environment_emitter();
        if let Some(env_emitter) = &mut self.env_emitter {
            match env_emitter.deref_mut() {
                Emitter::Environment(env) => env.configure(scene_bbox, scene_center),
                Emitter::Constant(env) => env.configure(scene_bbox, scene_center),
                _ => (),
            }
        }
    }

    fn set_environment_emitter(&mut self) {
        for emitter in &mut self.emitters {
            // If no shapes are associated the emitter is considered an environment emitter
            if emitter.is_environment() {
                if let Some(_) = self.env_emitter {
                    panic!("Only one environemnt emitter per scene can be specified!")
                } else {
                    unsafe { self.env_emitter = Some(Ptr::new(emitter as *mut Emitter)) }
                }
            }
        }
    }

    /// Returns an immutable slice over the emitters in the lighthierarchy
    pub fn emitters(&self) -> &[Emitter] {
        &self.emitters
    }

    /// Returns an mutable slice over the emitters in the lighthierarchy
    pub fn emitters_mut(&mut self) -> &mut [Emitter] {
        &mut self.emitters
    }

    /**
     *  Samples an emitter in the scene uniformly at random and returns the
     *  associated pdf of sampling that emitter
     */
    fn uniform_emitter_pdf(&self, sampler: &mut Sampler) -> (&Emitter, Float) {
        let idx = sampler.in_range(0..self.emitters.len());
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
    ) -> Spectrum {
        let (emitter, emitter_pdf) = self.uniform_emitter_pdf(sampler);
        // The value is eval/pdf in solid angle measure (the geometric term has been accounted for)
        let value = emitter.sample_direct(rec, sampler.next_2d());

        assert!(rec.measure == Measure::SolidAngle || rec.measure == Measure::Dirac);

        // Only cast a shadow ray if there is a possible contribution and we asked for it
        if !value.is_zero() && rec.pdf != 0.0 && check_visibility {
            let shadow_ray = ShadowRay::new(rec.ref_its.pos, rec.dir.unwrap(), rec.dist.unwrap());
            if scene.shadow_ray_intersect(&shadow_ray) {
                return Spectrum::zero();
            }
        }
        if rec.pdf != 0.0 {
            rec.pdf *= emitter_pdf;
            value / emitter_pdf
        } else {
            Spectrum::zero()
        }
    }

    /**
     *  This method evaluates any possible environment for a given direction pointing
     *  away from the reference point.
     */
    pub fn eval_environment(&self, ray: &Ray) -> Option<(Spectrum, &Emitter)> {
        if let Some(env) = self.env_emitter.as_deref() {
            let emitter_value = env.emitted_radiance(&ray);
            if !emitter_value.is_zero() {
                Some((emitter_value, env))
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
        assert!(direct_light_rec.measure == Measure::SolidAngle);

        sampled_emitter_pdf * uniform_emitter_pdf
    }
}
