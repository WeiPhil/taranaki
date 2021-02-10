use debug::objdebugger::OBJ_DEBUGGER;

use crate::emitters::EmitterConfig;
use crate::gen_struct_config;
use crate::{
    base::{
        bbox::Bbox3f,
        frame::Frame,
        ray::Ray,
        records::{DirectLightRecord, ItsRecord, PositionRecord, SamplingMeasure},
        transform::{Transform3, Transform3Config},
        vector::*,
        Float, *,
    },
    bsdfs::{Bsdf, BsdfConfig, DiffuseConfig},
    emitters::Emitter,
    shapes::instance::InstanceConfig,
};
use std::{fmt::Debug, sync::Arc};

use super::{PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef};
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
    /// Non-uniform scales not allowed TODO: check for nonuniform scales
    world_to_object: Transform3,
    /// Object to world transform
    object_to_world: Transform3,
    /// The surface area of the sphere
    area: Float,
    /// The inverse of the surface area of the sphere
    inv_area: Float,
}

gen_struct_config!(SphereConfig for Sphere, {
    center: Point3f where "default_center" = Point3f::new(0.0,0.0,0.0),
    radius: Float where "default_radius" = 1.0,
    bsdf: BsdfConfig where "default_bsdf" = BsdfConfig::from(DiffuseConfig::default()),
    instances : Option<Vec<InstanceConfig>> where "default_instances" = None,
    emitter : Option<EmitterConfig> where "default_emitter" = None,
    to_world: Transform3Config where "default_to_world" = Transform3Config::default(),
});

impl Sphere {
    pub fn new(config: SphereConfig) -> Sphere {
        let translation = Transform3::translation(config.center.coords);

        let mut object_to_world = Transform3::from(config.to_world);

        let mut radius = (object_to_world * Vector3f::new(1.0, 0.0, 0.0)).norm();

        let inv_rad = 1.0 / radius;
        let unscale = Transform3::uniform_scale(inv_rad);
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
            world_to_object,
            object_to_world,
            area,
            inv_area: 1.0 / area,
        }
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

            let mut pos = None;
            if t < ray.max_t && t > ray.min_t {
                // an intersection occured
                pos = Some(ray.at(t));
            } else {
                // or the other side of the sphere
                let t = (-half_b + root) / a;
                if t < ray.max_t && t > ray.min_t {
                    pos = Some(ray.at(t));
                }
            }

            if let Some(pos) = pos {
                let n = (pos - self.center).normalize();
                let local_pos = self.world_to_object * (pos - self.center);

                let theta = (na::clamp(local_pos.z / self.radius, -1.0, 1.0)).acos();
                let mut phi = local_pos.y.atan2(local_pos.x);
                if phi < 0.0 {
                    phi += 2.0 * PI;
                }
                let uv = Point2f::new(phi * 0.5 * INV_2PI, theta * INV_PI);

                // Compute partial derivatives with respect to the intersected position
                let dpdu = self.object_to_world
                    * Vector3f::new(2.0 * PI * local_pos.y, -2.0 * PI * local_pos.x, 0.0);

                let rad_z = (local_pos.x * local_pos.x + local_pos.y * local_pos.y).sqrt();

                let (sh_frame, dpdv) = if rad_z > 0.0 {
                    let inv_rad_z = 1.0 / rad_z;
                    let (cos_phi, sin_phi) = (local_pos.x * inv_rad_z, local_pos.y * inv_rad_z);
                    let dpdv = self.object_to_world
                        * Vector3f::new(
                            local_pos.z * cos_phi * PI,
                            local_pos.z * sin_phi * PI,
                            -theta.sin() * self.radius * PI,
                        );

                    use rand::prelude::*;
                    let mut rng = rand::thread_rng();
                    let y: f64 = rng.gen();
                    if y > 0.98 {
                        let mut debugger = OBJ_DEBUGGER.write();
                        debugger.add_line(pos, pos + dpdu.normalize() * 0.2);
                        debugger.add_line(pos, pos + dpdv.normalize() * 0.5);
                        debugger.add_line(pos, pos + n * 3.0);
                        debugger
                            .add_line(pos, pos + dpdu.normalize().cross(&dpdv.normalize()) * 2.0);
                    }
                    // use approx::abs_diff_eq;
                    // if !abs_diff_eq!(dpdu.normalize().cross(&dpdv.normalize()), n, epsilon = 1e-4) {
                    //     error!(
                    //         "got dpdu {:?},dpdv {:?},n {:?}, cross = {:?}",
                    //         dpdu.normalize().as_slice(),
                    //         dpdv.normalize().as_slice(),
                    //         n.as_slice(),
                    //         dpdu.normalize().cross(&dpdv.normalize())
                    //     );
                    // }

                    (
                        Frame {
                            s: dpdu.normalize(),
                            t: dpdv.normalize(),
                            n,
                        },
                        dpdv,
                    )
                } else {
                    // cos(phi) = 0, sin(phi) = 1
                    let dpdv = self.object_to_world
                        * Vector3f::new(0.0, local_pos.z * PI, -theta.sin() * self.radius * PI);
                    (Frame::from_vector(n), dpdv)
                };

                // Both the shading and geometric frame are equivalent for spheres
                let geo_frame = sh_frame.clone();

                Some(ItsRecord::new(
                    sh_frame.to_local(&-ray.dir),
                    t,
                    pos,
                    geo_frame,
                    sh_frame,
                    uv,
                    dpdu,
                    dpdv,
                    &self.bsdf,
                    ShapeRef::Sphere(&self),
                ))
            } else {
                None
            }
        } else {
            None
        }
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

    fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        self.emitter = Some(emitter)
    }

    fn inverse_area(&self) -> Float {
        self.inv_area
    }

    fn area(&self) -> Float {
        self.area
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        let dir = warp::square_to_uniform_sphere(sample);
        PositionRecord {
            pos: self.center + dir * self.radius,
            n: dir,
            pdf: self.inv_area,
            measure: SamplingMeasure::Area,
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = self.inv_area;
        pos_sample.measure = SamplingMeasure::Area;
        self.inv_area
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, sample: Vector2f) {
        let mut emit_pos_rec = self.sample_position(sample);

        // In case we sampled a point on the non visible hemisphere flip the sample for efficiency
        if emit_pos_rec.n.dot(&(rec.ref_pos - self.center)) < 0.0 {
            emit_pos_rec.n = -emit_pos_rec.n;
            emit_pos_rec.pos = self.center + emit_pos_rec.n * self.radius;
        }
        // Change the pdf accordingly (we only sample a hemisphere)
        emit_pos_rec.pdf *= 2.0;

        let dir: Vector3f = emit_pos_rec.pos - rec.ref_pos;

        let norm_squared = dir.norm_squared();
        rec.dist = Some(norm_squared.sqrt());
        rec.dir = Some(dir / rec.dist.unwrap());

        // We convert the pdf to solid angle measure giving one of the cosine factor (cos_theta_o)
        // of the geometric term, the other cosine factor is always embeded in the bsdf
        // sampling (which returns eval/pdf * cos_theta_i)
        assert_eq!(emit_pos_rec.measure, SamplingMeasure::Area);

        let abs_cos_theta = ((rec.dir.unwrap()).dot(&emit_pos_rec.n)).abs();
        let measure_factor = if abs_cos_theta != 0.0 {
            norm_squared / abs_cos_theta
        } else {
            0.0
        };
        emit_pos_rec.pdf *= measure_factor;

        rec.pdf = emit_pos_rec.pdf;
        rec.emit_pos_rec = Some(emit_pos_rec);
        rec.measure = SamplingMeasure::SolidAngle;
    }

    fn pdf_direct(&self, rec: &DirectLightRecord) -> Float {
        // This is identical to the trianglemesh pdf_direct
        let mut emit_pos_rec = rec.emit_pos_rec.clone().unwrap();

        let pdf = self.pdf_position(&mut emit_pos_rec);
        let dist = rec.dist.unwrap();

        // We convert the pdf to solid angle measure giving one of the cosine factor (cos_theta_o)
        // of the geometric term, the other cosine factor is always embeded in the bsdf
        // sampling (which returns eval/pdf * cos_theta_i)
        if rec.measure == SamplingMeasure::SolidAngle {
            let abs_cos_theta = ((rec.dir.unwrap()).dot(&emit_pos_rec.n)).abs();
            let measure_factor = if abs_cos_theta != 0.0 {
                (dist * dist) / abs_cos_theta
            } else {
                0.0
            };
            pdf * measure_factor
        } else if rec.measure == SamplingMeasure::Area {
            pdf
        } else {
            panic!("Can't convert the pdf to {:?}", rec.measure);
        }
    }
}

impl Debug for Sphere {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Sphere [ center = {:?},
            radius = {:?},
            area = {:?},
            inv_area = {:?},
            bsdf = {:?},
            bbox = {:?} ]",
            self.center.coords.as_slice(),
            self.radius,
            self.area,
            self.inv_area,
            self.bsdf,
            self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
