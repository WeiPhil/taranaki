use crate::core::{
    bsdfs::*,
    bvh::BVH,
    emitters::{ConstantEmitter, Emitter},
    primitives::*,
    scene::Scene,
    textures::{BitmapTexture, CheckerboardTexture, Texture},
};

use super::{
    random::PCG32,
    vector::{Color3f, Vector2f, Vector3f},
    Float,
};
use std::sync::Arc;

pub fn simple_scene() -> Scene {
    let mut rng = PCG32::new();

    let mut objects: Vec<Primitives> = Vec::new();

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Vector3f::new(0.8, 0.8, 0.8),
            0.0,
        ))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    ));
    objects.push(sphere);

    let bvh = BVH::new(objects, 0.0, 1.0, &mut rng);

    Scene(bvh)
}

pub fn random_scene() -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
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

                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
                    ));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
                    ));
                    objects.push(sphere);
                } else {
                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
                    ));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Vector3f::new(0.8, 0.8, 0.8),
            0.0,
        ))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    ));
    objects.push(sphere);

    Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
}

pub fn random_moving_scene() -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
            CheckerboardTexture::new(
                Color3f::new(0.9, 0.95, 0.9),
                Color3f::new(0.01, 0.02, 0.02),
                Vector2f::new(5000.0, 2000000.0), // it must really be that big...
            ),
        )))),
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

                    let sphere = Primitives::MovingSphere(MovingSphere::new(
                        center,
                        center + Vector3f::new(0.0, rng.next::<Float>() * 0.5, 0.0),
                        size,
                        Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
                        0.0,
                        1.0,
                    ));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
                    ));
                    objects.push(sphere);
                } else {
                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
                    ));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
            BitmapTexture::new("earthmap.jpg"),
        )))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Vector3f::new(0.8, 0.8, 0.8),
            0.0,
        ))),
    ));

    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    ));
    objects.push(sphere);

    Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
}

pub fn random_scene_with_lights() -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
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

                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
                    ));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
                    ));
                    objects.push(sphere);
                } else {
                    let sphere = Primitives::Sphere(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
                    ));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere = Primitives::Sphere(Sphere::new_as_emitter(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Emitter::Constant(ConstantEmitter::new(Color3f::new(1.0, 1.0, 1.0))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    ));
    objects.push(sphere);

    let sphere = Primitives::Sphere(Sphere::new_as_emitter(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Emitter::Constant(ConstantEmitter::new(Color3f::new(0.8, 0.8, 1.0))),
    ));
    objects.push(sphere);

    Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
}

pub fn rectangle_light_scene() -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
            CheckerboardTexture::new(
                Color3f::new(0.9, 0.95, 0.9),
                Color3f::new(0.01, 0.02, 0.02),
                Vector2f::new(5000.0, 2000000.0), // it must really be that big...
            ),
        )))),
    ));
    objects.push(sphere);

    let rectangle = Primitives::Rectangle(Rectangle::new_as_emitter(
        Vector2f::new(3.0, 5.0),
        Vector2f::new(1.0, 3.0),
        -2.0,
        Emitter::Constant(ConstantEmitter::new(Color3f::new(4.0, 4.0, 4.0))),
    ));
    objects.push(rectangle);

    let sphere = Primitives::Sphere(Sphere::new(
        Vector3f::new(0.0, 2.0, 0.0),
        2.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
            BitmapTexture::new("grid.png"),
        )))),
    ));
    objects.push(sphere);

    Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
}
