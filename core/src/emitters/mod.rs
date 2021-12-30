pub mod area;
pub mod collimated;
pub mod constant;
pub mod environment;
pub mod point;

use crate::{
    accel::ShapeKey,
    base::records::{DirectLightRecord, PositionRecord},
    base::{
        configparsing::TnkiConfigId,
        ray::Ray,
        spectrum::{SpectralPdf, Spectrum},
        vector::*,
    },
    gen_enum_config,
    scene::Scene,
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

/// A generic Emitter enum to store concrete types that implement the EmitterInterface trait
#[enum_dispatch(EmitterInterface, ConfigureWithScene)]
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
pub trait EmitterInterface {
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
    fn sample_direct(
        &self,
        direct_light_rec: &mut DirectLightRecord,
        sample: Vector2f,
        scene: &Scene,
    ) -> Spectrum;

    /**
     *  Returns the probability of sampling the filled in direction using the current
     *  direct illumination strategy. (e.g. after populating the record with `self.to_query`)
     */
    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord, scene: &Scene) -> SpectralPdf;

    /**
     *  Uniformly samples a position on the shape and returns the sampled position,
     *  the associated shading normal and the probability of sampling that position.
     */
    fn sample_position(&self, sample: Vector2f, scene: &Scene) -> PositionRecord;

    /// Returns the probability of sampling the position given by the PositionRecord, fills it and returns the pdf
    fn pdf_position(&self, pos_sample: &mut PositionRecord, scene: &Scene) -> SpectralPdf;

    /// Returns the associated shape if any or None
    fn shape<'a, 'b>(&'a self, _scene: &'b Scene) -> Option<&'b Shape> {
        None
    }

    /// Returns the key of the associated shape
    fn shape_key(&self) -> Option<ShapeKey> {
        None
    }

    /// Sets the associated shape for this emitter
    fn set_shape(&mut self, _shape: Option<ShapeKey>) {
        unimplemented!()
    }

    /// Returns if the emitter is an environment emitter or not
    fn is_environment(&self) -> bool {
        false
    }

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};
    use std::collections::HashMap;

    impl ConfigurableUi for EmitterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            match self {
                EmitterConfig::Area(config) => config.configurable_ui(ui, ctx, scene_edits),
                EmitterConfig::Collimated(config) => config.configurable_ui(ui, ctx, scene_edits),
                EmitterConfig::Constant(config) => config.configurable_ui(ui, ctx, scene_edits),
                EmitterConfig::Environment(config) => config.configurable_ui(ui, ctx, scene_edits),
                EmitterConfig::Point(config) => config.configurable_ui(ui, ctx, scene_edits),
            };

            false
        }
    }
}
