use crate::{
    bbox::Bbox3f,
    bsdfs::{Bsdf, BsdfConfig},
    emitters::Emitter,
    ray::Ray,
    records::{EmitterDirectRecord, ShapePositionSample},
    shapes::instance::InstanceConfig,
    textures::TextureConfig,
    utils::{frame::Frame, vector::*, Float, *},
};
use crate::{bsdfs::DiffuseConfig, gen_struct_config};
use crate::{emitters::EmitterConfig, impl_shape_plugin};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef};

#[derive(Debug)]
pub struct MovingSphere {
    /// Unique shape id added at creation
    shape_id: ShapeId,
    center_start: Point3f,
    center_end: Point3f,
    radius: Float,
    bsdf: Arc<Bsdf>,
    time_start: Float,
    time_end: Float,
    emitter: Option<Arc<Emitter>>,
    inv_area: Float,
}

gen_struct_config!(MovingSphereConfig for MovingSphere, {
    center_start: Point3f where "default_center_start" = Point3f::new(0.0,0.0,0.0),
    center_end: Point3f where "default_center_end" = Point3f::new(0.0,0.0,0.0),
    radius: Float where "default_radius" = 1.0,
    bsdf: BsdfConfig where "default_bsdf" = BsdfConfig::from(DiffuseConfig::new(TextureConfig::from(Color3f::new(1.0,1.0,1.0)))),
    time_start :Float where "default_time_start" = 0.0,
    time_end :Float where "default_time_end" = 1.0,
    instances : Option<Vec<InstanceConfig>> where "default_instances" = None,
    emitter : Option<EmitterConfig> where "default_emitter" = None,
});

impl MovingSphere {
    pub fn new(config: MovingSphereConfig) -> MovingSphere {
        MovingSphere {
            shape_id: Shape::gen_shape_id(),
            center_start: config.center_start,
            center_end: config.center_end,
            radius: config.radius,
            bsdf: Arc::new(config.bsdf.into()),
            time_start: config.time_start,
            time_end: config.time_end,
            emitter: None,
            inv_area: 1.0 / (4.0 * PI * config.radius * config.radius),
        }
    }

    pub fn center(&self, time: Float) -> Point3f {
        self.center_start
            + ((time - self.time_start) / (self.time_end - self.time_start))
                * (self.center_end - self.center_start)
    }

    /// Computes the uv coordinate for a sphere.
    /// u and v are respectively theta and phi in spherical coordinates
    fn get_uv(&self, pos: Point3f) -> Point2f {
        let phi = pos.z.atan2(pos.x);
        let theta = pos.y.asin();
        Point2f::new(1.0 - (phi + PI) * INV_2PI, (theta + PI_2) * INV_PI)
    }

    /// Sets the associated emitter for this shape
    pub fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        self.emitter = Some(emitter)
    }
}

impl_shape_plugin! { for MovingSphere;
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

    #[allow(clippy::many_single_char_names)]
    fn ray_intersect(&self, _idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        let oc = ray.origin - self.center(ray.time);
        let a = ray.dir.norm_squared();
        // introducing 2h = b for optimization
        let half_b = oc.dot(&ray.dir);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let delta = half_b * half_b - a * c;

        if delta > 0.0 {
            let root = delta.sqrt();

            // the possible intersection on one side of the sphere
            let t = (-half_b - root) / a;
            if t < ray.max_t && t > ray.min_t {
                // an intersection occured
                let p = ray.at(t);
                let n = (p - self.center(ray.time)).normalize();
                let local_p = p - self.center(ray.time);

                // Both the shading and geometric frame are equivalent for spheres
                let sh_frame = Frame::from_vector(n);
                let geo_frame = sh_frame.clone();

                return Some(ItsRecord::new(
                    sh_frame.to_local(&-ray.dir),
                    t,
                    p,
                    geo_frame,
                    sh_frame,
                    self.get_uv(Point3f::from(local_p)),
                    &self.bsdf,
                    ShapeRef::MovingSphere(&self),
                ));
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < ray.max_t && t > ray.min_t {
                let p = ray.at(t);
                let n = (p - self.center(ray.time)).normalize();
                let local_p = p - self.center(ray.time);

                // Both the shading and geometric frame are equivalent for spheres
                let sh_frame = Frame::from_vector(n);
                let geo_frame = sh_frame.clone();

                return Some(ItsRecord::new(
                    sh_frame.to_local(&-ray.dir),
                    t,
                    p,
                    geo_frame,
                    sh_frame,
                    self.get_uv(Point3f::from(local_p)),
                    &self.bsdf,
                    ShapeRef::MovingSphere(&self),
                ));
            }
        }
        None
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, ray: &Ray) -> bool {
        let oc = ray.origin - self.center(ray.time);
        let a = ray.dir.norm_squared();
        // introducing 2h = b for optimization
        let half_b = oc.dot(&ray.dir);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let delta = half_b * half_b - a * c;

        if delta > 0.0 {
            let root = delta.sqrt();

            // the possible intersection on one side of the sphere
            let t = (-half_b - root) / a;
            if t < ray.max_t && t > ray.min_t {
                return true;
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < ray.max_t && t > ray.min_t {
                return true;
            }
        }
        false
    }

    fn bbox(&self, _idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        let bbox_start = Bbox3f::new(
            self.center(time_start) - Vector3f::new(self.radius, self.radius, self.radius),
            self.center(time_start) + Vector3f::new(self.radius, self.radius, self.radius),
        );
        let bbox_end = Bbox3f::new(
            self.center(time_end) - Vector3f::new(self.radius, self.radius, self.radius),
            self.center(time_end) + Vector3f::new(self.radius, self.radius, self.radius),
        );

        Some(bbox_start.expand(&bbox_end))
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> Option<&Arc<Emitter>> {
        self.emitter.as_ref()
    }

    fn inverse_area(&self) -> Float {
        self.inv_area
    }

    fn area(&self) -> Float {
        4.0 * PI * self.radius * self.radius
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

/// Printing MovingSphere
impl Display for MovingSphere {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "MovingSphere [ center_start = {:?}
            center_end = {:?} 
            radius = {} 
            bsdf = \n\t{} 
            time = ({}, {}) ,
            bbox = {} ]",
            self.center_start.coords.as_slice(),
            self.center_end.coords.as_slice(),
            self.radius,
            self.bsdf,
            self.time_start,
            self.time_end,
            self.bbox(0, self.time_start, self.time_end).unwrap(),
        )
    }
}
