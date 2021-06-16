use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::TnkiConfigId,
        frame::Frame,
        ray::{Ray, ShadowRay},
        records::{DirectLightRecord, ItsRecord, PositionRecord},
        transform::{Transform3, Transform3Config},
        vector::Vector2f,
        Float,
    },
    bsdfs::{Bsdf, BsdfConfig},
    emitters::Emitter,
    gen_struct_config,
    scene::{EmitterKey, Scene, ShapeKey, ShapeSlab},
};
use std::{fmt::Debug, sync::Arc};

use crate::shapes::{PrimIdx, ShapePlugin, ShapeRef};

/// An instance of a shape
#[derive(Clone)]
pub struct Instance {
    pub shape: ShapeKey,
    emitter: Option<EmitterKey>,
    object_to_world: Transform3,
    /// An optional bsdf that replaces the underlying shape's bsdf
    opt_bsdf: Option<Arc<Bsdf>>,
    id: TnkiConfigId,
}

gen_struct_config!(InstanceConfig for Instance, {
    to_world: Transform3Config where "default_to_world" = Transform3Config::default(),
    bsdf: Option<BsdfConfig> where "default_bsdf" = None,
    #[serde(skip)]
    shape : ShapeKey where "default_shape" = std::usize::MAX,
    #[serde(skip)]
    emitter : Option<EmitterKey> where "default_emitter" = None,
});

impl Instance {
    pub fn new(config: InstanceConfig) -> Instance {
        let mut opt_bsdf = None;
        if let Some(bsdf) = config.bsdf {
            opt_bsdf = Some(Arc::new(bsdf.into()))
        }

        Instance {
            shape: config.shape,
            emitter: config.emitter,
            object_to_world: config.to_world.into(),
            opt_bsdf,
            id: config.id,
        }
    }

    pub fn ray_intersect_shape_instance<'a, 'b>(
        &'a self,
        ray: &'b Ray,
        shapes: &'a ShapeSlab,
    ) -> Option<ItsRecord> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = shapes[self.shape].ray_intersect_shape(&transformed_ray);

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

            if let Some(bsdf) = &self.opt_bsdf {
                rec.bsdf = &bsdf;
            }
        }
        hit
    }

    pub fn ray_intersect_instance<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        shapes: &'a ShapeSlab,
    ) -> Option<ItsRecord<'a>> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = shapes[self.shape].ray_intersect(idx, &transformed_ray);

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

    pub fn shadow_ray_intersect_instance(
        &self,
        idx: PrimIdx,
        ray: &ShadowRay,
        shapes: &ShapeSlab,
    ) -> bool {
        let transformed_ray = self.object_to_world.inverse() * ray;
        shapes[self.shape].shadow_ray_intersect(idx, &transformed_ray)
    }

    pub fn bbox_instance(
        &self,
        idx: PrimIdx,
        time_start: Float,
        time_end: Float,
        shapes: &ShapeSlab,
    ) -> Option<Bbox3f> {
        if let Some(bbox) = &mut shapes[self.shape].bbox(idx, time_start, time_end) {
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
}

impl ShapePlugin for Instance {
    fn get_num_primitives(&self) -> usize {
        panic!("get_num_primitives not available for instances use get_num_primitives_instance instead");
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        panic!("ray_intersect_shape not available for instances use ray_intersect_shape_instance instead");
    }

    fn ray_intersect(&self, _idx: PrimIdx, _ray: &Ray) -> Option<ItsRecord> {
        panic!("ray_intersect not available for instances use ray_intersect_instance instead");
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, _ray: &ShadowRay) -> bool {
        panic!("shadow_ray_intersect not available for instances use shadow_ray_intersect_instance instead");
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox3f> {
        panic!("bbox not available for instances use bbox_instance instead");
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter> {
        self.emitter.and_then(|key| Some(scene.emitter(key)))
    }

    fn set_emitter(&mut self, _key: EmitterKey) {
        panic!("Cannot `set_emitter` through instances")
    }

    fn inverse_area(&self) -> Float {
        // self.shape.inverse_area()
        todo!()
    }

    fn area(&self) -> Float {
        // self.shape.area()
        todo!()
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        // self.shape.sample_position(sample)
        todo!()
    }

    fn pdf_position(&self, pos_rec: &mut PositionRecord) -> Float {
        // self.shape.pdf_position(pos_rec)
        todo!()
    }

    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f) {
        // self.shape.sample_direct(direct_light_rec, sample)
        todo!()
    }

    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float {
        // self.shape.pdf_direct(direct_light_rec)
        todo!()
    }

    fn bsdf(&self) -> &Arc<Bsdf> {
        // if let Some(bsdf) = self.opt_bsdf.as_ref() {
        //     bsdf
        // } else {
        //     self.shape.bsdf()
        // }
        todo!()
    }

    fn bsdf_mut(&mut self) -> &mut Arc<Bsdf> {
        // if let Some(bsdf) = self.opt_bsdf.as_mut() {
        //     bsdf
        // } else {
        //     todo!("Can't modify through reference for now")
        // }
        todo!()
    }

    fn id(&self) -> TnkiConfigId {
        self.id
    }
}

impl Debug for Instance {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Instance of [ {:?} ]", &self.shape,)
    }
}
