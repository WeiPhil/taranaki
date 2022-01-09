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
    _shapes: ShapeMap,
    _shape_keys: Vec<ShapeKey>,
    _bbox: Bbox3f,
    /// Whether the acceleration data-structure is built and valid
    _valid: bool,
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

impl From<BvhConfig> for Bvh {
    /// Create a new BVH from a configuration
    fn from(config: BvhConfig) -> Bvh {
        let config_id = config.id();
        let mut shapes = ShapeMap::with_key();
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
            _valid: false,
            config_id,
        }
    }
}

impl ShapeAccelInterface for Bvh {
    fn shapes(&self) -> &Vec<ShapeKey> {
        todo!()
    }
    fn set_shapes(&mut self, _shapes: Vec<ShapeKey>) {
        todo!()
    }

    fn remove_shape(&mut self, _shape: ShapeKey) {
        // self.shapes.retain(|&key| key != shape);
    }

    fn remove_shapes(&mut self) -> Vec<ShapeKey> {
        // self.shapes.drain(..).collect()
        todo!()
    }

    fn add_shape(&mut self, _shape: ShapeKey) {
        // self.shapes.push(shape);
    }

    fn bbox(&self) -> &Bbox3f {
        todo!()
    }

    fn build(&mut self, _shape_map: &ShapeMap) {
        todo!()
    }

    fn ray_intersect<'a, 'b>(&'a self, _ray: &'b Ray, _scene: &'a Scene) -> Option<ItsRecord<'a>> {
        todo!()
    }

    fn shadow_ray_intersect<'a, 'b>(&'a self, _ray: &'b ShadowRay, _scene: &'a Scene) -> bool {
        todo!()
    }

    fn valid(&self) -> bool {
        self._valid
    }

    fn invalidate(&mut self) {
        self._valid = false;
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {
    use super::*;
    use crate::base::configparsing::ui::UpdateWith;

    impl UpdateWith<BvhConfig> for Bvh {}
}
