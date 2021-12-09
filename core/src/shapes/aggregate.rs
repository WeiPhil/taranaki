use crate::{
    accel::{ShapeAccelInterface, *},
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        Float,
    },
    gen_struct_config,
    scene::Scene,
    shapes::{PrimIdx, ShapeInterface},
};
use std::fmt::Debug;

use super::instance::InstanceConfig;

#[derive(Clone, Debug)]
pub struct Aggregate {
    /// The acceleration data-structure used by the aggregated shapes
    accel: ShapeAccel,
    /// The configuration id associated with this shape
    config_id: TnkiConfigId,
}

gen_struct_config!(AggregateConfig for Aggregate, {
    accel : Box<ShapeAccelConfig> where "default_accel" = Box::new(ShapeAccelConfig::KdTree(KdTreeConfig::default())),
    instances : Option<Vec<InstanceConfig>> where "default_instances" = None,
});

impl Aggregate {
    pub fn new(config: AggregateConfig) -> Self {
        let config_id = config.id();
        let accel = (*config.accel).into();

        // The acceleration data-structure is build when the scene is initialised
        Aggregate { accel, config_id }
    }

    pub fn accel(&self) -> &ShapeAccel {
        &self.accel
    }

    pub fn accel_mut(&mut self) -> &mut ShapeAccel {
        &mut self.accel
    }
}

impl ShapeInterface for Aggregate {
    fn stored_prim_num(&self) -> usize {
        1
    }

    fn effective_prim_num(&self, _scene: &Scene) -> usize {
        todo!()
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        assert_eq!(idx, 0);
        self.accel.ray_intersect(ray)
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay) -> bool {
        assert_eq!(idx, 0);
        self.accel.shadow_ray_intersect(ray)
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Bbox3f {
        self.accel.bbox().clone()
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    impl ConfigurableUi for AggregateConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            egui::CollapsingHeader::new(format!("Aggregate"))
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tshapes");
                        ui.add_space(-4.0);
                        ui.separator();

                        self.accel.configurable_ui(ui, ctx, scene_edits);
                    });

                    if let Some(instances) = &mut self.instances {
                        ui.group(|ui| {
                            ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tinstances");
                            ui.add_space(-4.0);
                            ui.separator();

                            for instance in instances {
                                instance.configurable_ui(ui, ctx, scene_edits);
                            }
                        });
                    }
                });

            false
        }
    }
}
