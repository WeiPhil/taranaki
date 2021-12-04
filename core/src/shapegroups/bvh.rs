use super::*;
use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::Configurable,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
    },
    gen_struct_config,
    scene::{ShapeKey, ShapeSlab},
    shapes::*,
};

#[derive(Clone, Debug)]
pub struct Bvh {
    shapes: ShapeSlab,
    shape_keys: Vec<ShapeKey>,
    bbox: Bbox3f,
}

gen_struct_config!(BvhConfig for Bvh, {
    shapes: Vec<ShapeConfig> where "default_shapes" = Vec::new()
});

impl Bvh {
    /// Create a new plain shape group
    pub fn new_from_shapes(shapes: ShapeSlab, shape_keys: Vec<ShapeKey>) -> Bvh {
        let mut bbox = Bbox3f::empty();
        // Create adequate shape offsets for the registered shapes
        for (_, shape) in &shapes {
            for i in 0..shape.get_num_primitives() {
                if let Some(b) = shape.bbox(i, 0.0, 0.0) {
                    bbox.expand_mut(&b);
                }
            }
        }

        Bvh {
            shapes,
            shape_keys,
            bbox,
        }
    }

    /// Create a new plain shape group from a configuration
    pub fn new(config: BvhConfig) -> Bvh {
        let mut shapes = ShapeSlab::new();
        let mut shape_keys = Vec::with_capacity(config.shapes.len());

        for shape in config.shapes {
            shape_keys.push(shapes.insert(shape.into()));
        }

        let mut bbox = Bbox3f::empty();
        // Create adequate shape offsets for the registered shapes
        for (_, shape) in &shapes {
            for i in 0..shape.get_num_primitives() {
                if let Some(b) = shape.bbox(i, 0.0, 0.0) {
                    bbox.expand_mut(&b);
                }
            }
        }

        Bvh {
            shapes,
            shape_keys,
            bbox,
        }
    }
}

impl ShapeGroupInterface for Bvh {
    fn shape(&self, shape_key: ShapeKey) -> &Shape {
        todo!()
    }

    fn shape_mut(&mut self, shape_key: ShapeKey) -> &mut Shape {
        todo!()
    }

    fn shape_mut_checked(&mut self, shape_key: ShapeKey) -> Option<&mut Shape> {
        todo!()
    }

    fn shape_checked(&self, shape_key: ShapeKey) -> Option<&Shape> {
        todo!()
    }

    fn shapes(&self) -> &ShapeSlab {
        todo!()
    }

    fn shapes_and_keys_mut(&mut self) -> (&mut ShapeSlab, &mut Vec<ShapeKey>) {
        todo!()
    }

    fn shapes_mut(&mut self) -> &mut ShapeSlab {
        todo!()
    }

    fn remove_shape(&mut self, shape_key: ShapeKey) {
        todo!()
    }

    fn bbox(&self) -> Option<&Bbox3f> {
        todo!()
    }

    fn rebuild(&mut self) {
        todo!()
    }

    fn build(&mut self) {
        todo!()
    }

    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray) -> Option<ItsRecord<'a>> {
        todo!()
    }

    fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        todo!()
    }
}
