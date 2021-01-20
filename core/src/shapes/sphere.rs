use crate::{
    bbox::Bbox3f,
    bsdfs::{Bsdf, BsdfConfig, DiffuseConfig},
    emitters::Emitter,
    ray::Ray,
    records::{EmitterDirectRecord, SamplingMeasure, ShapePositionSample},
    shapes::instance::InstanceConfig,
    utils::{
        frame::Frame,
        transform::{Transform, TransformConfig},
        vector::*,
        Float, *,
    },
};
use crate::{emitters::EmitterConfig, impl_shape_plugin};
use crate::{gen_struct_config, textures::TextureConfig};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef};
#[derive(Debug)]
pub struct Sphere {
    /// Unique shape id added at creation
    shape_id: ShapeId,
    /// Center of the sphere after applying transformations
    center: Point3f,
    /// Radius of the sphere after applying transformations
    radius: Float,
    /// Bsdf used by the shape
    bsdf: Arc<Bsdf>,
    /// Optional associated emitter
    emitter: Option<Arc<Emitter>>,
    /// Non-uniform scales not allowed TODO: check for nonunform scales
    object_to_world: Transform,
    world_to_object: Transform,
    /// The surface area of the sphere
    area: Float,
    /// The inverse of the surface area of the sphere
    inv_area: Float,
}

gen_struct_config!(SphereConfig for Sphere, {
    center: Point3f where "default_center" = Point3f::new(0.0,0.0,0.0),
    radius: Float where "default_radius" = 1.0,
    bsdf: BsdfConfig where "default_bsdf" = BsdfConfig::from(DiffuseConfig::new(TextureConfig::from(Color3f::new(1.0,1.0,1.0)))),
    instances : Option<Vec<InstanceConfig>> where "default_instances" = None,
    emitter : Option<EmitterConfig> where "default_emitter" = None,
    to_world: TransformConfig where "default_to_world" = TransformConfig::default(),
});

impl Sphere {
    pub fn new(config: SphereConfig) -> Sphere {
        let translation = Transform::translation(config.center.coords);

        let mut object_to_world = Transform::from(config.to_world);

        let mut radius = (object_to_world * Vector3f::new(1.0, 0.0, 0.0)).norm();

        let inv_rad = 1.0 / radius;
        let unscale = Transform::uniform_scale(inv_rad);
        radius *= config.radius;

        object_to_world = object_to_world * unscale * translation;
        let world_to_object = object_to_world.inverse();
        let area = 4.0 * PI * radius * radius;

        Sphere {
            shape_id: Shape::gen_shape_id(),
            center: object_to_world * Point3f::new(0.0, 0.0, 0.0),
            radius,
            bsdf: Arc::new(config.bsdf.into()),
            emitter: None,
            object_to_world,
            world_to_object,
            area,
            inv_area: 1.0 / area,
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

    /// Sets the associated emitter for this shape
    pub fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        self.emitter = Some(emitter)
    }
}

impl_shape_plugin! { for Sphere;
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
                let n = (p - self.center).normalize();
                let local_p = self.world_to_object * (p - self.center);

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
                    ShapeRef::Sphere(&self),
                ));
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < ray.max_t && t > ray.min_t {
                let p = ray.at(t);
                let n = (p - self.center).normalize();
                let local_p = self.world_to_object * (p - self.center);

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

    fn inverse_area(&self) -> Float {
        self.inv_area
    }

    fn area(&self) -> Float {
        self.area
    }

    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        let dir = warp::square_to_uniform_sphere(sample);
        ShapePositionSample {
            pos: self.center + dir * self.radius,
            n: dir,
            pdf: self.inv_area,
            measure: SamplingMeasure::Area,
        }
    }

    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        self.inv_area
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
