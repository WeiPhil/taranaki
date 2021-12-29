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
pub struct Bvh {
    _shapes: ShapeSlab,
    _shape_keys: Vec<ShapeKey>,
    _bbox: Bbox3f,
    /// Configuration id associated with this entity
    /// (Note that the root acceleration data-structure has one assigned even if not generated
    /// through a configuration structure)
    config_id: TnkiConfigId,
}

impl Default for Bvh {
    fn default() -> Self {
        BvhConfig::default().into()
    }
}

gen_struct_config!(BvhConfig for Bvh, {
    shapes: Vec<ShapeConfig> = Vec::new(),
    #[serde(skip)]
    shape_creation : Option<ShapeConfig> = None,
});

impl Bvh {
    /// Create a new BVH from a configuration
    pub fn new(config: BvhConfig) -> Bvh {
        let config_id = config.id();
        let mut shapes = ShapeSlab::new();
        let mut shape_keys = Vec::with_capacity(config.shapes.len());

        for shape in config.shapes {
            shape_keys.push(shapes.insert(shape.into()));
        }

        let mut bbox = Bbox3f::empty();
        // Create adequate shape offsets for the registered shapes
        for (_, shape) in &shapes {
            for i in 0..shape.stored_prim_num() {
                bbox.expand_mut(&shape.bbox(i, 0.0, 0.0));
            }
        }

        Bvh {
            _shapes: shapes,
            _shape_keys: shape_keys,
            _bbox: bbox,
            config_id,
        }
    }
}

impl ShapeAccelInterface for Bvh {
    fn shape(&self, _shape_key: ShapeKey) -> &Shape {
        todo!()
    }

    /// Returns a mutable reference to a shape from a key without any check (unsafe)
    fn shape_mut(&mut self, _shape_key: ShapeKey) -> &mut Shape {
        todo!()
    }

    fn shapes(&self) -> &ShapeSlab {
        todo!()
    }

    fn shapes_mut(&mut self) -> &mut ShapeSlab {
        todo!()
    }

    fn remove_shape(&mut self, _shape_key: ShapeKey) {
        todo!()
    }

    /// Adds a shape to the acceleration data-structure
    fn add_shape(&mut self, _shape: Shape) -> ShapeKey {
        todo!()
    }

    fn bbox(&self) -> &Bbox3f {
        todo!()
    }

    fn rebuild(&mut self) {
        todo!()
    }

    fn build(&mut self) {
        todo!()
    }

    fn ray_intersect<'a, 'b>(&'a self, _ray: &'b Ray) -> Option<ItsRecord<'a>> {
        todo!()
    }

    fn shadow_ray_intersect(&self, _ray: &ShadowRay) -> bool {
        todo!()
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}
