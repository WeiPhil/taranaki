use std::sync::Arc;

use crate::{
    bvh::{BVHShapeIdx, BVH},
    emitters::Emitter,
    emitters::EmitterDirectRecord,
    scene::Scene,
    shapes::Shape,
    utils::vector::Color3f,
    utils::{vector::Vector2f, Float},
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
    pub fn new() -> LightHierarchy {
        LightHierarchy {
            emitters: Vec::new(),
        }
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
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
        check_visibility: bool,
    ) -> (Color3f, Float) {
        todo!()
    }

    /**
     *  Evaluates the incident radiance arriving at a reference point given a filled
     *  emitter direct record.
     */
    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        todo!()
    }

    /**
     *  Returns the probability of sampling the filled in direction using the current
     *  direct illumination strategy. (e.g. after populating the record with `self.to_query`)
     */
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }
}
