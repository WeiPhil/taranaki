use std::fmt::Debug;

use crate::{
    bsdfs::Bsdf,
    shapes::ShapeRef,
    utils::{frame::Frame, vector::*, Float},
};

/// The different type of sampling measures used for query records
#[derive(Copy, Debug, Clone, PartialEq)]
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

impl Debug for ItsRecord<'_> {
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
 *  A structure representing a position record on a surface.
 *  This can be used when sampling the incident radiance at some reference point (e.g. next-event estimation)
 *  Options are either filled by the sampling process or by passing an emitter intersection to self.to_query(emit_its)
 *  using the builder pattern. (e.g for estimating the probability of sampling a certain direction with another strategy)
 */
pub struct PositionRecord {
    /// Position on the shape in world coordinates
    pub pos: Point3f,
    /// Normal on the shape in world coordinates
    pub n: Normal3f,
    /// Probability of sampling the returned position (invalid if measure = SamplingMeasure::Unknown)
    pub pdf: Float,
    /// In which measure the pdf is returned
    pub measure: SamplingMeasure,
}

impl PositionRecord {
    /**
     *  Creates a new PositionRecord with unknown measure and probabiliy 0.
     */
    pub fn new(pos: Point3f, n: Normal3f) -> Self {
        PositionRecord {
            pos,
            n,
            measure: SamplingMeasure::Unknown,
            pdf: 0.0,
        }
    }

    /**
     *  Creates a new PositionRecord from an intersection record
     *  with unknown measure and probabiliy 0.
     */
    pub fn from_its(its: &ItsRecord) -> Self {
        PositionRecord {
            pos: its.pos,
            n: its.sh_frame.n,
            measure: SamplingMeasure::Unknown,
            pdf: 0.0,
        }
    }

    /**
     *  Sets a measure for sampling
     */
    pub fn with_measure(mut self, measure: SamplingMeasure) -> Self {
        self.measure = measure;
        self
    }

    /**
     *  Sets a measure for sampling
     */
    pub fn with_pdf(mut self, pdf: Float) -> Self {
        self.pdf = pdf;
        self
    }
}

/**
 *  A structure representing an emitter record for direct illumination.
 *  This is used when sampling the incident radiance at some reference point (e.g. next-event estimation)
 *  Options are either filled by the sampling process or by passing an emitter intersection to self.to_query(emit_its)
 *  using the builder pattern. (e.g for estimating the probability of sampling a certain direction with another strategy)
 */
pub struct EmitterDirectRecord {
    /// In which measure the pdf is returned
    pub measure: SamplingMeasure,

    /// The reference position (in world coordinates)
    pub ref_pos: Point3f,

    /// An optional reference normal (in world coordinates)
    pub ref_n: Option<Normal3f>,

    /// Sampled position on the emitter in world coordinates
    pub emit_pos_rec: Option<PositionRecord>,

    /// Unit direction towards the reference point in world coordinates (ref_its.p - emit_pos)
    pub dir: Option<Vector3f>,

    /// Distance between the emitter and the reference point
    pub dist: Option<Float>,

    /// Probability of sampling that direct light contribution (0 by default)
    pub pdf: Float,
}

impl EmitterDirectRecord {
    /**
     *  Creates a new emitter record to sample direct illumination at a reference point
     *  given a reference intersection record.
     *  The measure is, by default, set to `SamplingMeasure::Unknown` and probability 0
     */
    pub fn from(ref_pos: Point3f, ref_n: Option<Normal3f>) -> Self {
        EmitterDirectRecord {
            measure: SamplingMeasure::Unknown,
            ref_pos,
            ref_n,
            emit_pos_rec: None,
            dir: None,
            dist: None,
            pdf: 0.0,
        }
    }

    /**
     *  Fills am existing record with an emitter position record to evaluate the direct illumination
     *  on a reference position. The measure is also copied from the emitter position record.
     */
    pub fn with_emit_pos_rec(mut self, emit_pos_rec: PositionRecord) -> Self {
        let dir = self.ref_pos - emit_pos_rec.pos;
        self.measure = emit_pos_rec.measure;
        self.emit_pos_rec = Some(emit_pos_rec);
        self.dist = Some(dir.norm());
        self.dir = Some(dir.normalize());
        self
    }

    /**
     *  Sets a measure for sampling
     */
    pub fn with_measure(mut self, measure: SamplingMeasure) -> Self {
        self.measure = measure;
        self
    }
}
