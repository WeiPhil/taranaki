use super::{bbox::Bbox, bvh::BVH, hittable::HitRecord, ray::Ray};
use crate::{core::hittable::Hittable, utils::Float};
use std::fmt::Display;

// pub struct Scene(pub Vec<Primitives>);
pub struct Scene(pub BVH);

impl Hittable for Scene {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        (self.0).root.ray_intersect(ray, t_min, t_max)
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        (self.0).root.shadow_ray_intersect(ray, t_min, t_max)
    }

    fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
        (self.0).root.bbox(time_start, time_end)
    }

    // fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
    //     let mut output_bbox: Option<Bbox> = None;

    //     for object in self.0.iter() {
    //         match object {
    //             Primitives::Sphere(sphere) => {
    //                 if let Some(bbox) = sphere.bbox(time_start, time_end) {
    //                     if let Some(current_bbox) = output_bbox {
    //                         output_bbox = Some(current_bbox.expand(&bbox))
    //                     } else {
    //                         output_bbox = Some(bbox);
    //                     };
    //                 }
    //             }
    //             Primitives::MovingSphere(sphere) => {
    //                 if let Some(bbox) = sphere.bbox(time_start, time_end) {
    //                     if let Some(current_bbox) = output_bbox {
    //                         output_bbox = Some(current_bbox.expand(&bbox))
    //                     } else {
    //                         output_bbox = Some(bbox);
    //                     };
    //                 }
    //             }
    //         }
    //     }

    // fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
    //     let mut intersection = None;
    //     let mut closest_so_far = t_max;

    //     for object in self.0.iter() {
    //         match object {
    //             Primitives::Sphere(sphere) => {
    //                 if let Some(temp_rec) = sphere.ray_intersect(&ray, t_min, closest_so_far) {
    //                     closest_so_far = temp_rec.t();
    //                     intersection = Some(temp_rec);
    //                 }
    //             }
    //             Primitives::MovingSphere(sphere) => {
    //                 if let Some(temp_rec) = sphere.ray_intersect(&ray, t_min, closest_so_far) {
    //                     closest_so_far = temp_rec.t();
    //                     intersection = Some(temp_rec);
    //                 }
    //             }
    //         }
    //     }
    //     intersection
    // }

    // fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
    //     for object in self.0.iter() {
    //         match object {
    //             Primitives::Sphere(sphere) => {
    //                 if sphere.shadow_ray_intersect(&ray, t_min, t_max) {
    //                     return true;
    //                 }
    //             }
    //             Primitives::MovingSphere(sphere) => {
    //                 if sphere.shadow_ray_intersect(&ray, t_min, t_max) {
    //                     return true;
    //                 }
    //             }
    //         }
    //     }
    //     false
    // }

    // fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
    //     let mut output_bbox: Option<Bbox> = None;

    //     for object in self.0.iter() {
    //         match object {
    //             Primitives::Sphere(sphere) => {
    //                 if let Some(bbox) = sphere.bbox(time_start, time_end) {
    //                     if let Some(current_bbox) = output_bbox {
    //                         output_bbox = Some(current_bbox.expand(&bbox))
    //                     } else {
    //                         output_bbox = Some(bbox);
    //                     };
    //                 }
    //             }
    //             Primitives::MovingSphere(sphere) => {
    //                 if let Some(bbox) = sphere.bbox(time_start, time_end) {
    //                     if let Some(current_bbox) = output_bbox {
    //                         output_bbox = Some(current_bbox.expand(&bbox))
    //                     } else {
    //                         output_bbox = Some(bbox);
    //                     };
    //                 }
    //             }
    //         }
    //     }

    //     output_bbox
    // }
}

/// Printing MovingSphere
impl Display for Scene {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nScene [ {} 
            ]",
            self.0,
        )
    }
}
