use crate::{
    bsdfs::{Bsdf, BsdfConfig},
    gen_struct_config,
    records::{EmitterDirectRecord, ShapePositionSample},
    utils::{
        frame::Frame,
        transform::{Transform, TransformConfig},
        vector::Vector2f,
        Float,
    },
    {bbox::Bbox3f, emitters::Emitter, ray::Ray, shapes::Shape},
};
use std::{
    fmt::Display,
    sync::{Arc, Weak},
};

use super::{ItsRecord, PrimIdx, ShapeId, ShapePlugin, ShapeRef};

/// An instance of a shape
#[derive(Debug)]
pub struct Instance {
    /// Unique shape id added at creation (independent of the instance)
    shape_id: ShapeId,
    shape: Arc<Shape>,
    object_to_world: Transform,
    /// An optional bsdf that replaces the underlying shape's bsdf
    opt_bsdf: Option<Arc<Bsdf>>,
}

gen_struct_config!(InstanceConfig for Instance, {
    #[serde(skip)]
    shape: Weak<Shape> where "default_shape" = Weak::new() ,
    to_world: TransformConfig where "default_to_world" = TransformConfig::default(),
    bsdf: Option<BsdfConfig> where "default_bsdf" = None,
});

impl Instance {
    pub fn new(config: InstanceConfig) -> Instance {
        if let Some(shape) = config.shape.upgrade() {
            let mut opt_bsdf = None;
            if let Some(bsdf) = config.bsdf {
                opt_bsdf = Some(Arc::new(bsdf.into()))
            }

            Instance {
                shape_id: Shape::gen_shape_id(),
                shape,
                object_to_world: config.to_world.into(),
                opt_bsdf,
            }
        } else {
            panic!("Incomplete InstanceConfig : Impossible to create an instance without a reference to a shape.")
        }
    }
}

impl ShapePlugin for Instance {
    fn get_num_primitives(&self) -> usize {
        self.shape.get_num_primitives()
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = self.shape.ray_intersect_shape(&transformed_ray);

        if let Some(rec) = &mut hit {
            // change reference to current instance
            rec.shape = ShapeRef::Instance(self);
            rec.pos = self.object_to_world * rec.pos;

            rec.sh_frame =
                Frame::from_vector(self.object_to_world.transform_normal(&rec.sh_frame.n));
            rec.geo_frame =
                Frame::from_vector(self.object_to_world.transform_normal(&rec.geo_frame.n));

            rec.wi = self.object_to_world * rec.wi;

            if let Some(bsdf) = self.opt_bsdf.as_ref() {
                rec.bsdf = &bsdf;
            }
        }
        hit
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = self.shape.ray_intersect(idx, &transformed_ray);

        if let Some(rec) = &mut hit {
            rec.pos = self.object_to_world * rec.pos;

            rec.sh_frame =
                Frame::from_vector(self.object_to_world.transform_normal(&rec.sh_frame.n));
            rec.geo_frame =
                Frame::from_vector(self.object_to_world.transform_normal(&rec.geo_frame.n));

            rec.wi = self.object_to_world * rec.wi;

            if let Some(bsdf) = self.opt_bsdf.as_ref() {
                rec.bsdf = &bsdf;
            }
        }
        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        let transformed_ray = self.object_to_world.inverse() * ray;
        self.shape.shadow_ray_intersect(idx, &transformed_ray)
    }

    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        if let Some(bbox) = &mut self.shape.bbox(idx, time_start, time_end) {
            // To compute the transformed bounding box we need to transform each point of the bbox
            let mut transformed_bbox: Bbox3f =
                Bbox3f::new_collapsed(self.object_to_world * bbox.corner(0));
            for i in 1..8 {
                transformed_bbox.expand_with(&(self.object_to_world * bbox.corner(i)));
            }

            return Some(transformed_bbox);
        }
        None
    }

    #[inline(always)]
    fn is_emitter(&self) -> bool {
        self.shape.is_emitter()
    }

    #[inline(always)]
    fn emitter(&self) -> Option<&Arc<Emitter>> {
        self.shape.emitter()
    }

    #[inline(always)]
    fn set_emitter(&mut self, _emitter: Arc<Emitter>) {
        panic!("`set_emitter` Not implemented for Instances")
    }

    #[inline(always)]
    fn inverse_area(&self) -> Float {
        self.shape.inverse_area()
    }

    #[inline(always)]
    fn area(&self) -> Float {
        self.shape.area()
    }

    #[inline(always)]
    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        self.shape.sample_position(sample)
    }

    #[inline(always)]
    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        self.shape.pdf_position(pos_sample)
    }

    #[inline(always)]
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (crate::utils::vector::Color3f, Float) {
        self.shape.sample_direct(emit_direct_rec, sample)
    }

    #[inline(always)]
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        self.shape.pdf_direct(emit_direct_rec)
    }
}

/// Printing Instance
impl Display for Instance {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Instanceof [ {} ]",
            // bbox = {}
            self.shape,
            // self.bbox(0.0, 0.0).unwrap(),
        )
    }
}
