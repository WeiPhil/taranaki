use crate::core::{
    bsdfs::{dielectric::*, diffuse::Diffuse, roughmirror::RoughMirror},
    geometry::sphere::Sphere,
    hittable::{Hittable, HittableList},
};

use super::{
    random::PCG32,
    vector::{Color3f, Vector3f},
    Float,
};
use std::rc::Rc;

pub fn random_scene(rng: &mut PCG32) -> HittableList {
    let mut objects = Vec::new();

    let sphere: Box<dyn Hittable> = Box::new(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Rc::new(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1))),
    ));
    objects.push(sphere);

    for a in -11..11 {
        for b in -11..11 {
            let (a, b) = (a as Float, b as Float);
            let choose_mat: Float = rng.next();
            let center = Vector3f::new(
                a + 0.9 * rng.next::<Float>(),
                0.2,
                b + 0.9 * rng.next::<Float>(),
            );
            if (center - Vector3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
                if choose_mat < 0.8 {
                    // diffuse
                    let albedo = rng.next::<Color3f>().component_mul(&rng.next::<Color3f>());
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere: Box<dyn Hittable> =
                        Box::new(Sphere::new(center, size, Rc::new(Diffuse::new(albedo))));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere: Box<dyn Hittable> = Box::new(Sphere::new(
                        center,
                        size,
                        Rc::new(RoughMirror::new(albedo, fuzz)),
                    ));
                    objects.push(sphere);
                } else {
                    let sphere: Box<dyn Hittable> =
                        Box::new(Sphere::new(center, 0.2, Rc::new(Dielectric::new(1.5))));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere: Box<dyn Hittable> = Box::new(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Rc::new(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7))),
    ));
    objects.push(sphere);

    let sphere: Box<dyn Hittable> = Box::new(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Rc::new(RoughMirror::new(Vector3f::new(0.8, 0.8, 0.8), 0.0)),
    ));
    objects.push(sphere);

    let sphere: Box<dyn Hittable> = Box::new(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Rc::new(Dielectric::new(1.5)),
    ));
    objects.push(sphere);

    HittableList(objects)
}
