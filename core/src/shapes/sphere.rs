use crate::{
    bbox::Bbox3f,
    bsdfs::{Bsdf, BsdfConfig, Diffuse, DiffuseConfig},
    emitters::Emitter,
    ray::Ray,
    utils::{frame::Frame, vector::*, Float, *},
};
use crate::{gen_struct_config, textures::TextureConfig};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef};
#[derive(Debug)]
pub struct Sphere {
    /// Unique shape id added at creation
    shape_id: ShapeId,
    center: Point3f,
    radius: Float,
    bsdf: Arc<Bsdf>,
    emitter: Option<Arc<Emitter>>,
}

gen_struct_config!(SphereConfig for Sphere, {
    center: Point3f = Point3f::new(0.0,0.0,0.0),
    radius: Float = 1.0,
    bsdf: BsdfConfig = BsdfConfig::from(DiffuseConfig::new(TextureConfig::from(Color3f::new(1.0,1.0,1.0))))
});

impl Sphere {
    pub fn new(center: Point3f, radius: Float, bsdf: Bsdf) -> Sphere {
        Sphere {
            shape_id: Shape::gen_shape_id(),
            center,
            radius,
            bsdf: Arc::new(bsdf),
            emitter: None,
        }
    }

    pub fn new_as_emitter(center: Point3f, radius: Float, emitter: Arc<Emitter>) -> Sphere {
        Sphere {
            shape_id: Shape::gen_shape_id(),
            center,
            radius,
            bsdf: Arc::new(Bsdf::Diffuse(Diffuse::new(
                TextureConfig::from(Color3f::zeros()).into(),
            ))),
            emitter: Some(emitter),
        }
    }

    /// Computes the uv coordinate for a sphere. (for a unit sphere centered at the origin)
    /// u and v are respectively theta and phi in spherical coordinates
    fn get_uv(&self, pos: Point3f) -> Point2f {
        let mut phi = pos.y.atan2(pos.x);
        if phi < 0.0 {
            phi += 2.0 * PI;
        }
        let theta = (na::clamp(pos.z / self.radius, -1.0, 1.0)).acos();
        Point2f::new(phi * INV_2PI, theta * INV_PI)
    }
}

impl ShapePlugin for Sphere {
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
        let oc = ray.origin - self.center;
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
                let n = (p - self.center) / self.radius;
                let front_face = ray.dir.dot(&n) < 0.0;

                // Both the shading and geometric frame are equivalent for spheres
                let sh_frame = if front_face {
                    Frame::from_vector(n)
                } else {
                    Frame::from_vector(-n)
                };
                let geo_frame = sh_frame.clone();

                return Some(ItsRecord::new(
                    sh_frame.to_local(&-ray.dir),
                    t,
                    p,
                    geo_frame,
                    sh_frame,
                    self.get_uv(Point3f::from((p - self.center) / self.radius)), // transforming into zero center unit sphere
                    &self.bsdf,
                    ShapeRef::Sphere(&self),
                ));
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < ray.max_t && t > ray.min_t {
                let p = ray.at(t);
                let n = (p - self.center) / self.radius;
                let front_face = ray.dir.dot(&n) < 0.0;

                // Both the shading and geometric frame are equivalent for spheres
                let sh_frame = if front_face {
                    Frame::from_vector(n)
                } else {
                    Frame::from_vector(-n)
                };
                let geo_frame = sh_frame.clone();

                return Some(ItsRecord::new(
                    sh_frame.to_local(&-ray.dir),
                    t,
                    p,
                    geo_frame,
                    sh_frame,
                    self.get_uv(Point3f::from((p - self.center) / self.radius)), // transforming into zero center unit sphere
                    &self.bsdf,
                    ShapeRef::Sphere(&self),
                ));
            }
        }
        None
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, ray: &Ray) -> bool {
        let oc = ray.origin - self.center;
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

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox3f> {
        Some(Bbox3f::new(
            self.center - Vector3f::new(self.radius, self.radius, self.radius),
            self.center + Vector3f::new(self.radius, self.radius, self.radius),
        ))
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> Option<&Arc<Emitter>> {
        self.emitter.as_ref()
    }
}

/// Printing MovingSphere
impl Display for Sphere {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Sphere [ center_start = {:?}
            radius = {} 
            bsdf = {}
            bbox = {} ]",
            self.center.coords.as_slice(),
            self.radius,
            self.bsdf,
            self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
