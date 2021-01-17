pub mod area;
pub mod constant;
pub mod point;

use crate::{
    gen_enum_config,
    records::EmitterDirectRecord,
    shapes::Shape,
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

pub trait EmitterPlugin {
    /**
     *  Samples the incident radiance arriving at a reference point and fills the emitter
     *  record with the obtained information (i.e. the sample's position,normal and
     *  direction towards the reference point).
     *  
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
