use super::*;
use crate::{
    base::{
        bbox::Bbox3f,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
    },
    gen_struct_config,
    shapes::*,
};

#[derive(Clone, Debug)]
pub struct Plain {
    shapes: Vec<ShapeKey>,
    bbox: Bbox3f,

    /// Whether the acceleration data-structure is built and valid
    valid: bool,
    /// Configuration id associated with this entity
    /// (Note that the root acceleration data-structure has one assigned even if not generated
    /// through a configuration structure)
    config_id: TnkiConfigId,
}

gen_struct_config!(PlainConfig for Plain, {
    shapes: Vec<ShapeConfig> = Vec::new(),
    #[serde(skip)]
    shape_creation : Option<ShapeConfig> = None,
});

impl From<PlainConfig> for Plain {
    /// Create a new plain shape group from a configuration
    fn from(config: PlainConfig) -> Plain {
        let config_id = config.id();

        Plain {
            shapes: Vec::new(),
            bbox: Bbox3f::empty(),
            valid: false,
            config_id,
        }
    }
}

impl ShapeAccelInterface for Plain {
    fn set_shapes(&mut self, shapes: Vec<ShapeKey>) {
        self.shapes = shapes;
        self.valid = false;
    }

    fn remove_shape(&mut self, shape: ShapeKey) {
        self.shapes.retain(|&key| key != shape);
        self.valid = false;
    }

    fn remove_shapes(&mut self) -> Vec<ShapeKey> {
        self.valid = false;
        self.shapes.drain(..).collect()
    }

    fn add_shape(&mut self, shape: ShapeKey) {
        self.shapes.push(shape);
        self.valid = false;
    }

    fn shapes(&self) -> &Vec<ShapeKey> {
        &self.shapes
    }

    fn bbox(&self) -> &Bbox3f {
        &self.bbox
    }

    fn build(&mut self, shape_map: &ShapeMap) {
        self.bbox = Bbox3f::empty();
        for &shape_key in &self.shapes {
            let shape = &shape_map[shape_key];
            if let Shape::Instance(instance) = shape {
                self.bbox
                    .expand_mut(&instance.bbox_instance(0.0, 0.0, shape_map))
            } else {
                for i in 0..shape.stored_prim_num() {
                    self.bbox.expand_mut(&shape.bbox(i, 0.0, 0.0));
                }
            }
        }
        self.valid = true;
    }

    /// Bruteforce ray intersection over the stored shapes
    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray, scene: &'a Scene) -> Option<ItsRecord<'a>> {
        if let Some((_min_t, _max_t)) = self.bbox.ray_intersect(ray) {
            let mut intersection = None;
            let mut ray = ray.clone();
            for shape in self.shapes.iter().map(|&key| scene.shape(key)) {
                for idx in 0..shape.stored_prim_num() {
                    if let Some(temp_rec) = shape.ray_intersect(idx, &ray, scene) {
                        ray.max_t = temp_rec.t;
                        intersection = Some(temp_rec);
                    }
                }
            }
            intersection
        } else {
            None
        }
    }

    fn shadow_ray_intersect(&self, ray: &ShadowRay, scene: &Scene) -> bool {
        if let Some((_min_t, _max_t)) = self.bbox.shadow_ray_intersect(ray) {
            for shape in self.shapes.iter().map(|&key| scene.shape(key)) {
                for idx in 0..shape.stored_prim_num() {
                    if shape.shadow_ray_intersect(idx, &ray, scene) {
                        return true;
                    }
                }
            }
            false
        } else {
            false
        }
    }

    fn valid(&self) -> bool {
        self.valid
    }

    fn invalidate(&mut self) {
        self.valid = false;
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };

    impl UpdateWith<PlainConfig> for Plain {}

    impl ConfigurableUi for PlainConfig {
        fn configurable_ui(
            &mut self,
            _ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            false
        }
    }
}
