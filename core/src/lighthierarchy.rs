use crate::{
    base::ray::Ray,
    base::ray::ShadowRay,
    base::records::{DirectLightRecord, Measure},
    base::Float,
    base::{
        bbox::Bbox3f,
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::Point3f,
    },
    emitters::{Emitter, EmitterInterface},
    samplers::Sampler,
    samplers::SamplerInterface,
    scene::Scene,
};

use slab::Slab;

pub type EmitterSlab = Slab<Emitter>;
pub type EmitterKey = usize;

/**
 *  A simplistic light hierarchy to sample lights efficiently.
 *  
 *  The light hierarchy offers mutliple method of sampling lights
 *  in a scene, for example uniformly at random in the scene or based
 *  on the light's overall contribution to the scene.
 */
#[derive(Debug)]
pub struct LightHierarchy {
    /// The map containing all emitters
    emitters: EmitterSlab,
    /// The list of keys to the emitters (environment included if any)
    emitter_keys: Vec<EmitterKey>,
    /// An optional environment emitter
    env_emitter: Option<EmitterKey>,
}

// TODO: in the future we will both need to be able to sample positions and directions on lights
// e.g. for light tracing. The differenc is that sampling a position doesn't depend on a reference
// Direction could also
impl LightHierarchy {
    /// Constructs an empty light hierarchy
    pub fn new(emitters: EmitterSlab, emitter_keys: Vec<EmitterKey>) -> LightHierarchy {
        LightHierarchy {
            emitters,
            emitter_keys,
            env_emitter: None,
        }
    }

    /// Returns a reference to the emitters
    pub fn emitters(&self) -> &EmitterSlab {
        &self.emitters
    }

    /// Returns a reference to the emitters and associated keys
    pub(crate) fn emitters_and_keys_mut(&mut self) -> (&mut EmitterSlab, &mut Vec<EmitterKey>) {
        (&mut self.emitters, &mut self.emitter_keys)
    }

    /// Returns a reference to a shape from a key without any check (unsafe)
    pub fn emitter(&self, emitter_key: EmitterKey) -> &Emitter {
        unsafe { self.emitters.get_unchecked(emitter_key) }
    }

    /// Returns a mutable reference to a shape from a key without any check (unsafe)
    pub fn emitter_mut(&mut self, emitter_key: EmitterKey) -> &mut Emitter {
        unsafe { self.emitters.get_unchecked_mut(emitter_key) }
    }

    /// Returns a mutable reference to a shape from a key if it exists
    pub fn emitter_mut_checked(&mut self, emitter_key: EmitterKey) -> Option<&mut Emitter> {
        self.emitters.get_mut(emitter_key)
    }

    /// Returns a reference to a shape from a key if it exists
    pub fn emitter_checked(&self, emitter_key: EmitterKey) -> Option<&Emitter> {
        self.emitters.get(emitter_key)
    }

    /// Adds an emitter (and the created key) to the light hierarchy
    pub fn add_emitter(&mut self, emitter: Emitter) -> EmitterKey {
        let emitter_key = self.emitters.insert(emitter);
        if unsafe {
            self.emitters
                .get_unchecked_mut(emitter_key)
                .is_environment()
        } {
            if self.env_emitter.is_some() {
                panic!("Only one environemnt emitter per scene can be specified!")
            } else {
                self.env_emitter = Some(emitter_key);
            }
        }
        self.emitter_keys.push(emitter_key);
        emitter_key
    }

    /// Removes an emitter from the light hierarchy
    pub fn remove_emitter(&mut self, emitter_key: EmitterKey) {
        self.emitters.remove(emitter_key);
        if let Some(key) = self.env_emitter {
            if key == emitter_key {
                self.env_emitter = None;
            }
        }
        self.emitter_keys.remove(
            self.emitter_keys
                .iter()
                .position(|x| *x == emitter_key)
                .unwrap(),
        );
    }

    /// Builds the lighthierarchy, for now simply sets and configures any environment emitter
    pub fn build(&mut self, scene_bbox: &Bbox3f, scene_center: Point3f) {
        self.set_environment_emitter();
        if let Some(env_emitter) = self.env_emitter.and_then(|key| self.emitters.get_mut(key)) {
            match env_emitter {
                Emitter::Environment(env) => env.configure(&scene_bbox, scene_center),
                Emitter::Constant(env) => env.configure(&scene_bbox, scene_center),
                _ => (),
            }
        }
    }

    fn set_environment_emitter(&mut self) {
        for (emitter_key, emitter) in &self.emitters {
            // If no shapes are associated the emitter is considered an environment emitter
            if emitter.is_environment() {
                if self.env_emitter.is_some() {
                    panic!("Only one environemnt emitter per scene can be specified!")
                } else {
                    self.env_emitter = Some(emitter_key);
                }
            }
        }
    }

    /**
     *  Samples an emitter in the scene uniformly at random and returns the
     *  associated pdf of sampling that emitter
     */
    fn uniform_emitter_pdf(&self, sampler: &mut Sampler) -> (&Emitter, Float) {
        let idx = sampler.in_range(0..self.emitters.len());
        (
            unsafe { self.emitters.get_unchecked(self.emitter_keys[idx]) },
            1.0 / self.emitters.len() as Float,
        )
    }

    /**
     *  This sampling method first samples a light in the scene (e.g. uniformly at random).
     *  Subsequently, it samples a point on that light, check if it is visible from the reference point
     *  and if yes, returns the incident radiance weighted by its probability. The underlying
     *  sampling routine should, if possible, convert to Solid Angle measure.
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
        let value = emitter.sample_direct(rec, sampler.next_2d(), scene);

        assert!(rec.measure == Measure::SolidAngle || rec.measure == Measure::Dirac);

        // Only cast a shadow ray if there is a possible contribution and we asked for it
        if !value.is_zero() && !rec.pdf.is_zero() && check_visibility {
            let shadow_ray = ShadowRay::new(rec.ref_its.pos, rec.dir.unwrap(), rec.dist.unwrap());
            if scene.shadow_ray_intersect(&shadow_ray) {
                return Spectrum::zero();
            }
        }
        if !rec.pdf.is_zero() {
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
        if let Some(env) = self.env_emitter.and_then(|key| self.emitters.get(key)) {
            let emitter_value = env.emitted_radiance(ray);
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
     *  The measure associated with the pdf has to be in Solid Angle measure.
     */
    pub fn pdf_direct(&self, direct_light_rec: &DirectLightRecord, scene: &Scene) -> SpectralPdf {
        // We expect to return SolidAngle measure
        assert!(direct_light_rec.measure == Measure::SolidAngle);

        let sampled_emitter_pdf = direct_light_rec
            .emitter
            .unwrap()
            .pdf_direct(direct_light_rec, scene);

        assert!(sampled_emitter_pdf.is_finite());

        let uniform_emitter_pdf = 1.0 / self.emitters.len() as Float;

        SpectralPdf::from(sampled_emitter_pdf * uniform_emitter_pdf)
    }
}
