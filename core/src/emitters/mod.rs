pub mod area;
pub mod constant;
pub mod point;

use super::shapes::ItsRecord;
use crate::{
    gen_enum_config,
    shapes::{Shape, ShapePlugin},
    utils::{vector::*, Float},
};
pub use area::Area as AreaEmitter;
pub use area::AreaConfig as AreaEmitterConfig;
pub use constant::Constant as ConstantEmitter;
pub use constant::ConstantConfig as ConstantEmitterConfig;
pub use point::Point as PointEmitter;
pub use point::PointConfig as PointEmitterConfig;
use std::{fmt::Display, sync::Arc};

/// A generic Emitter enum to store concrete types that implement the EmitterPlugin trait
#[derive(Debug, Clone)]
pub enum Emitter {
    Constant(ConstantEmitter),
    Point(PointEmitter),
    Area(AreaEmitter),
}

gen_enum_config!(EmitterConfig for Emitter, {
    Constant as "constant" : ConstantEmitterConfig,
    Point as "point" : PointEmitterConfig,
    Area as "area" : AreaEmitterConfig,
});

/// The different type of measures for lights
pub enum EmitterMeasure {
    Area,
    SolidAngle,
}

/**
 *  A structure representing an emitter record for direct illumination.
 *  This is used when sampling the incident radiance at some reference point (e.g. next-event estimation)
 *  Options are either filled by the sampling process or by passing an emitter intersection to self.to_query(emit_its)
 *  using the builder pattern. (e.g for estimating the probability of sampling a certain direction with another strategy)
 */
pub struct EmitterDirectRecord<'its, 'emitter> {
    /// In which measure the pdf has to be returned
    pub measure: EmitterMeasure,

    /// Pointer to the reference intersection
    pub ref_its: &'its ItsRecord<'its>,

    // /// Probability of sampling the returned direction
    // pub pdf: Option<Float>,
    /// Sampled position on the emitter in world coordinates
    pub emit_pos: Option<Point3f>,

    /// Sampled normal on the emitter in world coordinates
    pub emit_n: Option<Normal3f>,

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
    pub fn from(
        ref_its: &'its ItsRecord,
        measure: EmitterMeasure,
    ) -> EmitterDirectRecord<'its, 'emitter> {
        EmitterDirectRecord {
            measure,
            ref_its,
            dir: None,
            emit_pos: None,
            emit_n: None,
            dist: None,
            emitter: None,
        }
    }

    /// Fills an emitter direct record from an emitter intersection (e.g. obtained by bsdf sampling)
    pub fn new_query_from(
        mut self,
        emit_its: &'emitter ItsRecord,
    ) -> EmitterDirectRecord<'its, 'emitter> {
        self.emit_pos = Some(emit_its.pos);
        self.emit_n = Some(emit_its.sh_frame.n);
        let dir = self.ref_its.pos - emit_its.pos;
        self.dist = Some(dir.norm());
        self.dir = Some(dir);
        self.emitter = emit_its.shape.emitter();
        self
    }
}

pub trait EmitterPlugin {
    /**
     *  Samples the incident radiance arriving at a reference point and fills the emitter
     *  record with the obtained information (i.e. the sample's position,normal and
     *  direction towards the reference point).
     *  
     *  The light hierarchy is responsible of the co  
     *
     *  The function returns both the incident radiance and the pdf as a by-product
     */
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float);

    /**
     *  Evaluates the incident radiance arriving at a reference point given a filled
     *  emitter direct record.
     */
    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f;

    /**
     *  Returns the probability of sampling the filled in direction using the current
     *  direct illumination strategy. (e.g. after populating the record with `self.to_query`)
     */
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float;

    /// Returns the associated shape if any or None
    fn shape(&self) -> Option<&Arc<Shape>> {
        None
    }
}

impl Display for Emitter {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Emitter::Constant(emitter) => emitter.to_string(),
                Emitter::Point(emitter) => emitter.to_string(),
                Emitter::Area(emitter) => emitter.to_string(),
            }
        )
    }
}

impl EmitterPlugin for Emitter {
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        match self {
            Emitter::Constant(emitter) => emitter.sample_direct(emit_direct_rec, sample),
            Emitter::Point(emitter) => emitter.sample_direct(emit_direct_rec, sample),
            Emitter::Area(emitter) => emitter.sample_direct(emit_direct_rec, sample),
        }
    }

    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        match self {
            Emitter::Constant(emitter) => emitter.eval_direct(emit_direct_rec),
            Emitter::Point(emitter) => emitter.eval_direct(emit_direct_rec),
            Emitter::Area(emitter) => emitter.eval_direct(emit_direct_rec),
        }
    }

    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        match self {
            Emitter::Constant(emitter) => emitter.pdf_direct(emit_direct_rec),
            Emitter::Point(emitter) => emitter.pdf_direct(emit_direct_rec),
            Emitter::Area(emitter) => emitter.pdf_direct(emit_direct_rec),
        }
    }
}
