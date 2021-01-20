use std::{fmt::Display, sync::Arc};

use crate::{
    bsdfs::Bsdf,
    emitters::Emitter,
    shapes::ShapeRef,
    utils::{frame::Frame, vector::*, Float},
};

/// The different type of sampling measures used for query records
#[derive(Copy, Debug, Clone)]
pub enum SamplingMeasure {
    Unknown,
    Discrete,
    Area,
    SolidAngle,
}

/// An intersection record storing all the relevant information to represent the information at an intersection.
pub struct ItsRecord<'its> {
    /// The incident ray's direction (in local coordinates)
    pub wi: Vector3f,

    /// The distance travelled along a ray
    pub t: Float,

    /// The position in world coordinates of the intersection
    pub pos: Point3f,

    /// The geometric frame of the intersection using the true geometry normal
    pub geo_frame: Frame,

    /// The shading frame of the intersection with interpolated vertex normals
    pub sh_frame: Frame,

    /// The uv coordinate at the intersection
    pub uv: Point2f,

    /// A refernce to the BSDF at the intersection point
    pub bsdf: &'its Bsdf,

    /// A reference to the underlying shape if any
    pub shape: ShapeRef<'its>,
}

/// An intersection record filled when tracing against the acceleration datastructure
impl<'its> ItsRecord<'its> {
    pub fn new(
        wi: Vector3f,
        t: Float,
        pos: Point3f,
        geo_frame: Frame,
        sh_frame: Frame,
        uv: Point2f,
        bsdf: &'its Bsdf,
        shape: ShapeRef<'its>,
    ) -> ItsRecord<'its> {
        ItsRecord {
            wi,
            t,
            pos,
            geo_frame,
            sh_frame,
            uv,
            bsdf,
            shape,
        }
    }
}

impl Display for ItsRecord<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nItsRecord [ wi = {}
            t = {}
            p = {:?} 
            geo_frame = {:?} 
            sh_frame = {:?} 
            uv = {:?},
            shape = {:?} ]",
            self.wi,
            self.t,
            self.pos.coords.as_slice(),
            self.geo_frame,
            self.sh_frame,
            self.uv.coords.as_slice(),
            self.shape,
        )
    }
}

/**
 *  A structure representing a sampled position on a shape record for direct illumination.
 *  This is used when sampling the incident radiance at some reference point (e.g. next-event estimation)
 *  Options are either filled by the sampling process or by passing an emitter intersection to self.to_query(emit_its)
 *  using the builder pattern. (e.g for estimating the probability of sampling a certain direction with another strategy)
 */
pub struct ShapePositionSample {
    /// Sampled position on the shape in world coordinates
    pub pos: Point3f,
    /// Sampled normal on the shape in world coordinates
    pub n: Normal3f,
    /// Probability of sampling the returned position
    pub pdf: Float,
    /// In which measure the pdf is returned
    pub measure: SamplingMeasure,
}

/**
 *  A structure representing an emitter record for direct illumination.
 *  This is used when sampling the incident radiance at some reference point (e.g. next-event estimation)
 *  Options are either filled by the sampling process or by passing an emitter intersection to self.to_query(emit_its)
 *  using the builder pattern. (e.g for estimating the probability of sampling a certain direction with another strategy)
 */
pub struct EmitterDirectRecord<'its, 'emitter> {
    /// In which measure the pdf is returned
    pub measure: SamplingMeasure,

    /// Pointer to the reference intersection
    pub ref_its: Option<&'its ItsRecord<'its>>,

    /// Sampled position on the emitter in world coordinates
    pub emitter_sample: Option<ShapePositionSample>,

    /// Sampled unit direction towards the reference point in world coordinates (ref_its.p - emit_pos)
    pub dir: Option<Vector3f>,

    /// Distance to the sampled emitter position
    pub dist: Option<Float>,

    pub emitter: Option<&'emitter Arc<Emitter>>,
}

impl<'its, 'emitter> EmitterDirectRecord<'its, 'emitter> {
    /**
     *  Creates a new emitter record to sample direct illumination at a reference intersection with
     *  a given measure
     */
    pub fn for_sampling(ref_its: &'its ItsRecord, measure: SamplingMeasure) -> Self {
        EmitterDirectRecord {
            measure,
            ref_its: Some(ref_its),
            dir: None,
            emitter_sample: None,
            dist: None,
            emitter: None,
        }
    }

    /**
     *  Creates a new emitter record to evaluate the direct illumination
     *  on a reference position. (The reference intersection is not filled in)
     */
    pub fn for_eval(
        ref_pos: Point3f,
        emit_its: &'its ItsRecord,
        emitter: &'emitter Arc<Emitter>,
        measure: SamplingMeasure,
    ) -> Self {
        let dir = ref_pos - emit_its.pos;
        EmitterDirectRecord {
            measure,
            ref_its: None,
            dist: Some(dir.norm()),
            dir: Some(dir.normalize()),
            emitter_sample: Some(ShapePositionSample {
                pos: emit_its.pos,
                n: emit_its.sh_frame.n,
                pdf: 1.0,
                measure,
            }),
            emitter: Some(emitter),
        }
    }

    // Fills an emitter direct record from an emitter intersection (e.g. obtained by bsdf sampling)
    // pub fn new_query_from(
    //     mut self,
    //     emit_its: &'emitter ItsRecord,
    // ) -> EmitterDirectRecord<'its, 'emitter> {
    //     self.emitter_sample = Some(ShapePositionSample {
    //         pos: emit_its.pos,
    //         n: emit_its.sh_frame.n,
    //         pdf: 1.0,
    //     });
    //     let dir = self.ref_its.pos - emit_its.pos;
    //     self.dist = Some(dir.norm());
    //     self.dir = Some(dir);
    //     self.emitter = emit_its.shape.emitter();
    //     self
    // }
}
