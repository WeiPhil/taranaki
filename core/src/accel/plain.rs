use super::*;
use crate::{
    base::{
        bbox::Bbox3f,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
    },
    gen_struct_config,
    sceneparser::SceneParser,
    shapes::*,
};

#[derive(Clone, Debug)]
pub struct Plain {
    shapes: ShapeSlab,
    shape_keys: Vec<ShapeKey>,
    bbox: Bbox3f,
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

impl Plain {
    /// Create a new plain shape group from a configuration
    pub fn new(config: PlainConfig) -> Plain {
        let config_id = config.id();
        let mut shapes = ShapeSlab::new();
        let mut shape_keys = Vec::with_capacity(config.shapes.len());

        for shape_config in &config.shapes {
            let (shape_key, instance_keys) =
                SceneParser::extract_shape_and_instances(shape_config, &mut shapes);
            shape_keys.push(shape_key);
            for instance_key in instance_keys {
                shape_keys.push(instance_key);
            }
        }

        Plain {
            shapes,
            shape_keys,
            bbox: Bbox3f::empty(),
            config_id,
        }
    }
}

impl ShapeAccelInterface for Plain {
    /// Returns a reference to a shape from a key without any check (unsafe)
    fn shape(&self, shape_key: ShapeKey) -> &Shape {
        unsafe { self.shapes.get_unchecked(shape_key) }
    }

    // /// Returns a mutable reference to a shape from a key without any check (unsafe)
    // fn shape_mut(&mut self, shape_key: ShapeKey) -> &mut Shape {
    //     unsafe { self.shapes.get_unchecked_mut(shape_key) }
    // }

    // /// Returns a mutable reference to a shape from a key if it exists
    // fn shape_mut_checked(&mut self, shape_key: ShapeKey) -> Option<&mut Shape> {
    //     self.shapes.get_mut(shape_key)
    // }

    // /// Returns a reference to a shape from a key if it exists
    // fn shape_checked(&self, shape_key: ShapeKey) -> Option<&Shape> {
    //     self.shapes.get(shape_key)
    // }

    /// Returns a reference to the shapes
    fn shapes(&self) -> &ShapeSlab {
        &self.shapes
    }

    // /// Returns a mutable reference to the shapes and associated keys
    fn shapes_and_keys_mut(&mut self) -> (&mut ShapeSlab, &mut Vec<ShapeKey>) {
        (&mut self.shapes, &mut self.shape_keys)
    }

    /// Returns a mutable reference to the shapes
    fn shapes_mut(&mut self) -> &mut ShapeSlab {
        &mut self.shapes
    }

    /// Removes a shape from the kdtree given its shape key
    fn remove_shape(&mut self, shape_key: ShapeKey) {
        self.shapes.remove(shape_key);
        self.shape_keys.remove(
            self.shape_keys
                .iter()
                .position(|x| *x == shape_key)
                .unwrap(),
        );
    }

    fn bbox(&self) -> &Bbox3f {
        &self.bbox
    }

    fn rebuild(&mut self) {
        self.build();
    }

    fn build(&mut self) {
        for (_, shape) in &self.shapes {
            if let Shape::Instance(instance) = shape {
                self.bbox
                    .expand_mut(&instance.bbox_instance(0.0, 0.0, &self.shapes))
            } else {
                for i in 0..shape.stored_prim_num() {
                    self.bbox.expand_mut(&shape.bbox(i, 0.0, 0.0));
                }
            }
        }
    }

    /// Bruteforce ray intersection over the stored shapes
    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray) -> Option<ItsRecord<'a>> {
        if let Some((_min_t, _max_t)) = self.bbox.ray_intersect(ray) {
            let mut intersection = None;
            let mut ray = ray.clone();
            for (_, shape) in self.shapes() {
                match shape {
                    Shape::Instance(instance) => {
                        if let Some(temp_rec) = instance.ray_intersect_instance(&ray, &self.shapes)
                        {
                            ray.max_t = temp_rec.t;
                            intersection = Some(temp_rec);
                        }
                    }
                    _ => {
                        for idx in 0..shape.stored_prim_num() {
                            if let Some(temp_rec) = shape.ray_intersect(idx, &ray) {
                                ray.max_t = temp_rec.t;
                                intersection = Some(temp_rec);
                            }
                        }
                    }
                }
            }
            intersection
        } else {
            None
        }
    }

    fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        if let Some((_min_t, _max_t)) = self.bbox.shadow_ray_intersect(ray) {
            for (_, shape) in self.shapes() {
                match shape {
                    Shape::Instance(instance) => {
                        if instance.shadow_ray_intersect_instance(&ray, &self.shapes) {
                            return true;
                        }
                    }
                    _ => {
                        for idx in 0..shape.stored_prim_num() {
                            if shape.shadow_ray_intersect(idx, &ray) {
                                return true;
                            }
                        }
                    }
                }
            }
            false
        } else {
            false
        }
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}
