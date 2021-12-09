pub mod bvh;
pub mod kdtree;
pub mod plain;

use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        ray::{Ray, ShadowRay},
        records::ItsRecord,
    },
    gen_enum_config,
    shapes::*,
};
use slab::Slab;

pub use self::{bvh::*, kdtree::*, plain::*};

pub type ShapeSlab = Slab<Shape>;
pub type ShapeKey = usize;

/// A generic Bsdf enum to store concrete types that implement the BsdfInterface trait
#[enum_dispatch(ShapeAccelInterface)]
#[derive(Debug, Clone)]
pub enum ShapeAccel {
    KdTree(KdTree),
    Bvh(Bvh),
    Plain(Plain),
}

gen_enum_config!(ShapeAccelConfig for ShapeAccel, {
    KdTree as "kdtree" : KdTreeConfig,
    Bvh as "bvh" : BvhConfig,
    Plain as "plain" : PlainConfig,
});

#[enum_dispatch]
pub trait ShapeAccelInterface {
    /// Returns a reference to a shape from a key without any check (unsafe)
    fn shape(&self, shape_key: ShapeKey) -> &Shape;

    // /// Returns a mutable reference to a shape from a key without any check (unsafe)
    // fn shape_mut(&mut self, shape_key: ShapeKey) -> &mut Shape;

    // /// Returns a mutable reference to a shape from a key if it exists
    // fn shape_mut_checked(&mut self, shape_key: ShapeKey) -> Option<&mut Shape>;

    // /// Returns a reference to a shape from a key if it exists
    // fn shape_checked(&self, shape_key: ShapeKey) -> Option<&Shape>;

    /// Returns a reference to the shapes
    fn shapes(&self) -> &ShapeSlab;

    /// Returns a mutable reference to the shapes and associated keys
    fn shapes_and_keys_mut(&mut self) -> (&mut ShapeSlab, &mut Vec<ShapeKey>);

    /// Returns a mutable reference to the shapes
    fn shapes_mut(&mut self) -> &mut ShapeSlab;

    /// Removes a shape from the kdtree given its shape key
    fn remove_shape(&mut self, shape_key: ShapeKey);

    /// Returns the bbox of the acceleration data-structure, i.e. the bbox that includes all the shapes contained
    fn bbox(&self) -> &Bbox3f;

    /// Rebuilds the shape group
    fn rebuild(&mut self);

    /// Builds the shape group
    fn build(&mut self);

    /* Intersection Methods */

    /// Intersect a ray with the shape group and returns a possible intersection with a primitive
    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray) -> Option<ItsRecord<'a>>;

    /// Intersect a shadow ray with the shape group and returns wether any primitive was intersected
    fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool;

    // Returns the unique id of the configuration used to create this shape group
    fn config_id(&self) -> TnkiConfigId;
}

impl Configurable for ShapeAccelConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            ShapeAccelConfig::KdTree(config) => config.id(),
            ShapeAccelConfig::Bvh(config) => config.id(),
            ShapeAccelConfig::Plain(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::ConfigurableUi,
        scene::{SceneConfig, SceneEdit},
        shapes::SphereConfig,
    };

    #[derive(PartialEq, Clone)]
    enum ShapeAccelType {
        KdTree,
        Bvh,       
        Plain, 
    }

    impl ConfigurableUi for ShapeAccelConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut new_config_tuple = None;

            ui.vertical_centered_justified(|ui| {
                let accel_initial_type;

                macro_rules! accel_configurable_ui {
                    ($(($accelvariant:ident,$accelvariantconfig:ident,$accel_name:expr)),+) => {
                        match self {
                            $(ShapeAccelConfig::$accelvariant(config) => {
                                accel_initial_type = ShapeAccelType::$accelvariant;
                                let config_id = config.id();
                                egui::CollapsingHeader::new($accel_name)
                                    .id_source(config_id)
                                    .show(ui, |ui| {

                                        // We make the reasonable assumption than only one shape can be removed per frame
                                        let mut shape_to_delete = None;
                                        for (shape_idx, shape_config) in &mut config.shapes.iter_mut().enumerate() {
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .add(
                                                        egui::Button::new("🗑")
                                                            .text_color(egui::Color32::from_rgb(200, 100, 100)),
                                                    )
                                                    .clicked()
                                                {
                                                    let shape_id = shape_config.id();
                                                    scene_edits.insert(
                                                        shape_id,
                                                        Box::new(|scene, config_id| scene.remove_shape(config_id)),
                                                    );
                                                    shape_to_delete = Some(shape_idx);
                                                }
                                                shape_config.configurable_ui(ui, ctx, scene_edits);
                                            });
                                            ui.separator();
                                        }
                                        if let Some(shape_idx) = shape_to_delete {
                                            config.shapes.remove(shape_idx);
                                        }

                                        SceneConfig::shape_creation_window(
                                            &mut config.shapes,
                                            &mut config.shape_creation,
                                            config_id,
                                            ctx,
                                            scene_edits,
                                        );

                                        if ui.button("➕ ⬟").on_hover_text("Add a new Shape").clicked()
                                            && config.shape_creation.is_none()
                                        {
                                            config.shape_creation = Some(ShapeConfig::Sphere(SphereConfig::default()));
                                        }
                                    });
                            }),+
                        }

                        let mut accel_replace = accel_initial_type.clone();

                        egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                            .selected_text("Replace Acceleration")
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                $(ui.selectable_value(&mut accel_replace, ShapeAccelType::$accelvariant, $accel_name);)+
                            });

                        if accel_replace != accel_initial_type {
                            let new_default_accel = match accel_replace {
                                $(ShapeAccelType::$accelvariant => ShapeAccelConfig::$accelvariant($accelvariantconfig::default())),+
                            };
                            new_config_tuple = Some((new_default_accel.clone(), self.id()));
                            *self = new_default_accel;
                        }
                    }
                }
                
                // This macro call handles any BSDF change in the gui
                // Make sure your BSDF is added to this list
                accel_configurable_ui!(
                    (KdTree, KdTreeConfig, "KdTree"),
                    (Bvh, BvhConfig, "Bvh"),
                    (Plain, PlainConfig, "Plain")
                );
            });

            false
        }
    }
}
