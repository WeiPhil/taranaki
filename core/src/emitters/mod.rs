pub mod area;
pub mod collimated;
pub mod constant;
pub mod environment;
pub mod point;

use crate::{
    base::records::{DirectLightRecord, PositionRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        ray::Ray,
        spectrum::Spectrum,
        vector::*,
        Float,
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
    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord, scene: &Scene) -> Float;

    /**
     *  Uniformly samples a position on the shape and returns the sampled position,
     *  the associated shading normal and the probability of sampling that position.
     */
    fn sample_position(&self, sample: Vector2f, scene: &Scene) -> PositionRecord;

    /// Returns the probability of sampling the position given by the PositionRecord, fills it and returns the pdf
    fn pdf_position(&self, pos_sample: &mut PositionRecord, scene: &Scene) -> Float;

    /// Returns the associated shape if any or None
    fn shape<'a, 'b>(&'a self, _scene: &'b Scene) -> Option<&'b Shape> {
        None
    }

    /// Returns if the emitter is an environment emitter or not
    fn is_environment(&self) -> bool {
        false
    }

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

impl Configurable for EmitterConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            EmitterConfig::Area(config) => config.id(),
            EmitterConfig::Collimated(config) => config.id(),
            EmitterConfig::Constant(config) => config.id(),
            EmitterConfig::Environment(config) => config.id(),
            EmitterConfig::Point(config) => config.id(),
        }
    }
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
            ui.set_width(ui.available_width());
            let mut new_config_tuple = None;
            match self {
                EmitterConfig::Area(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple = Some((EmitterConfig::Area(config.clone()), config.id()));
                    }
                }
                EmitterConfig::Collimated(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple =
                            Some((EmitterConfig::Collimated(config.clone()), config.id()));
                    }
                }
                EmitterConfig::Constant(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple =
                            Some((EmitterConfig::Constant(config.clone()), config.id()));
                    }
                }
                EmitterConfig::Environment(config) => {
                    // Environment map are treated separately to lazily load from disk
                    let prev_filename = config.filename.clone();
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        let filename = config.filename.clone();
                        let new_config = config.clone();
                        scene_edits.insert(
                            config.id(),
                            Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                                if let Err(message) = scene.replace_environment(
                                    id,
                                    new_config,
                                    filename != prev_filename,
                                ) {
                                    error!("{}", message);
                                }
                            }),
                        );
                    }
                }
                EmitterConfig::Point(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple =
                            Some((EmitterConfig::Point(config.clone()), config.id()));
                    }
                }
            };

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                        if let Err(message) = scene.replace_emitter(id, new_config) {
                            error!("{}", message);
                        }
                    }),
                );
            }

            false
        }
    }
}
