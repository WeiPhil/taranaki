pub mod area;
pub mod collimated;
pub mod constant;
pub mod environment;
pub mod point;

use crate::{
    base::records::{DirectLightRecord, PositionRecord},
    base::{configparsing::TnkiConfigId, ray::Ray, spectrum::Spectrum, vector::*, Float, Ptr},
    gen_enum_config,
    shapes::Shape,
};
pub use area::Area as AreaEmitter;
pub use area::AreaConfig as AreaEmitterConfig;
pub use collimated::Collimated as CollimatedEmitter;
pub use collimated::CollimatedConfig as CollimatedEmitterConfig;
pub use constant::Constant as ConstantEmitter;
pub use constant::ConstantConfig as ConstantEmitterConfig;
pub use environment::Environment as EnvironmentEmitter;
pub use environment::EnvironmentConfig as EnvironmentEmitterConfig;
pub use point::Point as PointEmitter;
pub use point::PointConfig as PointEmitterConfig;

/// A generic Emitter enum to store concrete types that implement the EmitterPlugin trait
#[enum_dispatch(EmitterPlugin, ConfigureWithScene)]
#[derive(Debug, Clone)]
pub enum Emitter {
    Constant(ConstantEmitter),
    Point(PointEmitter),
    Area(AreaEmitter),
    Environment(EnvironmentEmitter),
    Collimated(CollimatedEmitter),
}

gen_enum_config!(EmitterConfig for Emitter, {
    Constant as "constant" : ConstantEmitterConfig,
    Point as "point" : PointEmitterConfig,
    Area as "area" : AreaEmitterConfig,
    Environment as "environment" : EnvironmentEmitterConfig,
    Collimated as "collimated" : CollimatedEmitterConfig,
});

#[enum_dispatch]
pub trait EmitterPlugin {
    /**
     *  Returns the radiance emitted for the given incoming ray.
     */
    fn emitted_radiance(&self, ray: &Ray) -> Spectrum;

    /**
     *  Evaluates the incident radiance arriving at a reference point given a filled
     *  emitter position record and an incoming direction (i.e. emit_pos - ref_pos)
     */
    fn eval(&self, emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum;

    /**
     *  Samples the incident radiance arriving at a reference point and fills the emitter
     *  record with the obtained information (i.e. the sample's position,normal and
     *  direction towards the reference point).
     *  
     *
     *  The function returns eval/pdf
     */
    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f)
        -> Spectrum;

    /**
     *  Returns the probability of sampling the filled in direction using the current
     *  direct illumination strategy. (e.g. after populating the record with `self.to_query`)
     */
    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float;

    /**
     *  Uniformly samples a position on the shape and returns the sampled position,
     *  the associated shading normal and the probability of sampling that position.
     */
    fn sample_position(&self, sample: Vector2f) -> PositionRecord;

    /// Returns the probability of sampling the position given by the PositionRecord, fills it and returns the pdf
    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float;

    /// Returns the associated shape if any or None
    fn shape(&self) -> Option<&Shape> {
        None
    }

    /// Sets the associated emitter for this shape
    fn set_shape(&mut self, _emitter: Ptr<Shape>) {
        panic!("This emitter type does not support associated shapes");
    }

    /// Returns if the emitter is an environment emitter or not
    fn is_environment(&self) -> bool {
        false
    }

    /// Returns the unique id of the configuration used to create the bsdf
    fn id(&self) -> TnkiConfigId;
}
