pub mod area;
pub mod collimated;
pub mod constant;
pub mod directional;
pub mod environment;
pub mod point;

use crate::{
    accel::ShapeKey,
    base::{
        configparsing::TnkiConfigId,
        ray::Ray,
        records::{DirectLightRecord, PositionRecord},
        spectrum::{SpectralPdf, Spectrum},
        vector::*,
    },
    gen_enum_config,
    scene::Scene,
    shapes::Shape,
};
pub use area::{AreaEmitter, AreaEmitterConfig};
pub use collimated::{CollimatedEmitter, CollimatedEmitterConfig};
pub use constant::{ConstantEmitter, ConstantEmitterConfig};
pub use directional::{DirectionalEmitter, DirectionalEmitterConfig};
pub use environment::{EnvironmentEmitter, EnvironmentEmitterConfig};
pub use point::{PointEmitter, PointEmitterConfig};

/// A generic Emitter enum to store concrete types that implement the EmitterInterface trait
#[enum_dispatch(EmitterInterface, ConfigureWithScene)]
#[derive(Debug, Clone)]
pub enum Emitter {
    ConstantEmitter,
    PointEmitter,
    AreaEmitter,
    EnvironmentEmitter,
    DirectionalEmitter,
    CollimatedEmitter,
}

gen_enum_config!(EmitterConfig for Emitter, {
    ConstantEmitter as "constant" : ConstantEmitterConfig,
    PointEmitter as "point" : PointEmitterConfig,
    AreaEmitter as "area" : AreaEmitterConfig,
    EnvironmentEmitter as "environment" : EnvironmentEmitterConfig,
    DirectionalEmitter as "directional" : DirectionalEmitterConfig,
    CollimatedEmitter as "collimated" : CollimatedEmitterConfig,
});

#[enum_dispatch]
pub trait EmitterInterface {
    /**
     *  Returns the radiance emitted by a potential environment map for the given incoming ray diraction.
     */
    fn eval_env(&self, _ray: &Ray) -> Spectrum {
        // TODO : create an eval function for all emitters that takes an intersection and an arbitrary direction to evaluate
        unimplemented!();
    }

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
     *  Evaluates the incident radiance arriving at a reference point given a filled
     *  emitter position record and an incoming direction (i.e. emit_pos - ref_pos)
     */
    fn eval_position(&self, emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum;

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
    use crate::{
        base::configparsing::ui::ConfigurableUi, enum_config_configurable_uis, scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for EmitterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut _update_parent = false;

            enum_config_configurable_uis!(
                self,
                ui,
                ctx,
                scene_edits,
                _update_parent,
                EmitterConfig,
                EmitterType,
                [
                    AreaEmitter,
                    CollimatedEmitter,
                    ConstantEmitter,
                    EnvironmentEmitter,
                    DirectionalEmitter,
                    PointEmitter
                ]
            );

            false
        }
    }
}
