use crate::bsdfs::DiffuseConfig;
use crate::emitters::EmitterConfig;
use crate::{
    bbox::Bbox3f,
    bsdfs::Bsdf,
    emitters::Emitter,
    gen_struct_config,
    ray::Ray,
    records::{EmitterDirectRecord, ShapePositionSample},
    shapes::instance::InstanceConfig,
    textures::TextureConfig,
    utils::{
        frame::Frame,
        transform::{Transform, TransformConfig},
        vector::*,
        Float,
    },
};
use crate::{bsdfs::BsdfConfig, impl_shape_plugin};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef};

/// A z axis aligned rectangle in [-1,1] x [-1,1]
#[derive(Debug)]
pub struct Rectangle {
    /// Unique shape id added at creation (points to the parent if considered a primitive)
    shape_id: ShapeId,
    bsdf: Arc<Bsdf>,
    emitter: Option<Arc<Emitter>>,
    is_primitive: bool,
    /// Shears not allowed TODO: check for shears
    object_to_world: Transform,
    world_to_object: Transform,
}

gen_struct_config!(RectangleConfig for Rectangle, {
    bsdf: BsdfConfig where "default_bsdf" = BsdfConfig::from(DiffuseConfig::new(TextureConfig::from(Color3f::new(1.0,1.0,1.0)))),
    instances : Option<Vec<InstanceConfig>> where "default_instances" = None,
    emitter : Option<EmitterConfig> where "default_emitter" = None,
    to_world: TransformConfig where "default_to_world" = TransformConfig::default(),
});

impl Rectangle {
    pub fn new(config: RectangleConfig) -> Rectangle {
        let object_to_world: Transform = config.to_world.into();
        let world_to_object: Transform = object_to_world.inverse();
        Rectangle {
            shape_id: Shape::gen_shape_id(),
            bsdf: Arc::new(config.bsdf.into()),
            emitter: None,
            is_primitive: false,
            object_to_world,
            world_to_object,
        }
    }

    /// Sets the associated emitter for this shape
    pub fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        self.emitter = Some(emitter)
    }
}

impl_shape_plugin! { for Rectangle;
    fn get_num_primitives(&self) -> usize {
        1
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        self.ray_intersect(0, ray)
    }

    fn ray_intersect(&self, _idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        // Transform ray from world to object coordinates
        let local_ray = self.world_to_object * ray;

        let t = -local_ray.origin.z / local_ray.dir.z;

        if t < local_ray.min_t || t > local_ray.max_t {
            return None;
        }

        let local_p = local_ray.at(t);

        if local_p.x.abs() > 1.0 || local_p.y.abs() > 1.0 {
            return None;
        }

        let uv = Point2f::new(0.5 * (local_p.x + 1.0), 0.5 * (local_p.y + 1.0));

        let n: Normal3f = self
            .object_to_world
            .transform_normal(&Normal3f::new(0.0, 0.0, 1.0));

        // Both the shading and geometric frame are equivalent for rectangles
        let sh_frame = Frame::from_vector(n);
        let geo_frame = sh_frame.clone();

        Some(ItsRecord::new(
            sh_frame.to_local(&-ray.dir),
            t,
            ray.at(t),
            geo_frame,
            sh_frame,
            uv,
            &self.bsdf,
            ShapeRef::Rectangle(&self),
        ))
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, ray: &Ray) -> bool {
        // Transform ray from world to object coordinates
        let local_ray = self.world_to_object * ray;

        let t = -local_ray.origin.z / local_ray.dir.z;

        if t < local_ray.min_t || t > local_ray.max_t {
            return false;
        }

        let local_p = local_ray.at(t);

        return local_p.x.abs() <= 1.0 && local_p.y.abs() <= 1.0;
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox3f> {
        let mut bbox = Bbox3f::new_collapsed(&self.object_to_world * Point3f::new(-1.0, -1.0, 0.0));
        bbox.expand_with(&(&self.object_to_world * Point3f::new(1.0, 1.0, 0.0)));
        bbox.expand_with(&(&self.object_to_world * Point3f::new(1.0, -1.0, 0.0)));
        bbox.expand_with(&(&self.object_to_world * Point3f::new(-1.0, 1.0, 0.0)));
        return Some(bbox);
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> Option<&Arc<Emitter>> {
        self.emitter.as_ref()
    }

    fn inverse_area(&self) -> Float {
        todo!()
    }

    fn area(&self) -> Float {
        todo!()
    }

    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        todo!()
    }

    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        todo!()
    }

    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        todo!()
    }

    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }


}

/// Printing Rectangle
impl Display for Rectangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Rectangle [ bsdf = {}
            bbox = {} ]",
            self.bsdf,
            self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
