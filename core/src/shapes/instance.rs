use crate::{
    base::{
        bbox::Bbox3f,
        frame::Frame,
        ray::{Ray, ShadowRay},
        records::{DirectLightRecord, ItsRecord, PositionRecord},
        transform::{Transform3, Transform3Config},
        vector::Vector2f,
        Float,
    },
    bsdfs::{Bsdf, BsdfConfig},
    gen_struct_config,
    {emitters::Emitter, shapes::Shape},
};
use std::{
    fmt::Debug,
    sync::{Arc, Weak},
};

use super::{PrimIdx, ShapeId, ShapePlugin, ShapeRef};

/// An instance of a shape
pub struct Instance {
    /// Unique shape id added at creation (independent of the instance)
    shape_id: ShapeId,
    shape: Arc<Shape>,
    object_to_world: Transform3,
    /// An optional bsdf that replaces the underlying shape's bsdf
    opt_bsdf: Option<Arc<Bsdf>>,
}

gen_struct_config!(InstanceConfig for Instance, {
    #[serde(skip)]
    shape: Weak<Shape> where "default_shape" = Weak::new(),
    to_world: Transform3Config where "default_to_world" = Transform3Config::default(),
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

            rec.dpdu = self.object_to_world * rec.dpdu;
            rec.dpdv = self.object_to_world * rec.dpdv;
            let sh_n = self.object_to_world.transform_normal(&rec.sh_frame.n);
            rec.sh_frame = Frame::from_n_dpdu(sh_n, rec.dpdu);

            let geo_n = self.object_to_world.transform_normal(&rec.geo_frame.n);
            rec.geo_frame = Frame::from_n_dpdu(geo_n, rec.dpdu);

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

            rec.wi = self.object_to_world * rec.wi;

            rec.dpdu = self.object_to_world * rec.dpdu;
            rec.dpdv = self.object_to_world * rec.dpdv;
            let sh_n = self.object_to_world.transform_normal(&rec.sh_frame.n);
            rec.sh_frame = Frame::from_n_dpdu(sh_n, rec.dpdu);

            let geo_n = self.object_to_world.transform_normal(&rec.geo_frame.n);
            rec.geo_frame = Frame::from_n_dpdu(geo_n, rec.dpdu);

            if let Some(bsdf) = self.opt_bsdf.as_ref() {
                rec.bsdf = &bsdf;
            }
        }
        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay) -> bool {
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
    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        self.shape.sample_position(sample)
    }

    #[inline(always)]
    fn pdf_position(&self, pos_rec: &mut PositionRecord) -> Float {
        self.shape.pdf_position(pos_rec)
    }

    #[inline(always)]
    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f) {
        self.shape.sample_direct(direct_light_rec, sample)
    }

    #[inline(always)]
    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float {
        self.shape.pdf_direct(direct_light_rec)
    }
}

impl Debug for Instance {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Instance of [ {:?} ]", self.shape,)
    }
}
