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
    vector::{Color3f, Point3f, Vector2f, Vector3f},
    Float,
};
use std::sync::Arc;

// pub fn simple_scene() -> Scene {
//     let mut rng = PCG32::new();

//     let mut objects: Vec<Primitive> = Vec::new();

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::RoughMirror(RoughMirror::new(
//             Vector3f::new(0.8, 0.8, 0.8),
//             0.0,
//         ))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     ));
//     objects.push(sphere);

//     let bvh = BVH::new(objects, 0.0, 1.0, &mut rng);

//     Scene(bvh)
// }

// pub fn random_scene() -> Scene {
//     let mut rng = PCG32::new();

//     let mut objects = Vec::new();

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
//     ));
//     objects.push(sphere);

//     for a in -11..11 {
//         for b in -11..11 {
//             let (a, b) = (a as Float, b as Float);
//             let choose_mat: Float = rng.next();
//             let center = Vector3f::new(
//                 a + 0.9 * rng.next::<Float>(),
//                 0.2,
//                 b + 0.9 * rng.next::<Float>(),
//             );
//             if (center - Vector3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
//                 if choose_mat < 0.8 {
//                     // diffuse
//                     let albedo = rng.next::<Color3f>().component_mul(&rng.next::<Color3f>());
//                     let size = rng.next::<Float>() * 0.2 + 0.05;

//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
//                     ));
//                     objects.push(sphere);
//                 } else if choose_mat < 0.95 {
//                     // metal
//                     let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
//                     let fuzz = rng.next::<Float>() * 0.5;
//                     let size = rng.next::<Float>() * 0.2 + 0.05;

//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
//                     ));
//                     objects.push(sphere);
//                 } else {
//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         0.2,
//                         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//                     ));
//                     objects.push(sphere);
//                 }
//             }
//         }
//     }

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::RoughMirror(RoughMirror::new(
//             Vector3f::new(0.8, 0.8, 0.8),
//             0.0,
//         ))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     ));
//     objects.push(sphere);

//     Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
// }

// pub fn random_moving_scene() -> Scene {
//     let mut rng = PCG32::new();

//     let mut objects = Vec::new();

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
//             CheckerboardTexture::new(
//                 Color3f::new(0.9, 0.95, 0.9),
//                 Color3f::new(0.01, 0.02, 0.02),
//                 Vector2f::new(5000.0, 2000000.0), // it must really be that big...
//             ),
//         )))),
//     ));

//     objects.push(sphere);

//     for a in -11..11 {
//         for b in -11..11 {
//             let (a, b) = (a as Float, b as Float);
//             let choose_mat: Float = rng.next();
//             let center = Vector3f::new(
//                 a + 0.9 * rng.next::<Float>(),
//                 0.2,
//                 b + 0.9 * rng.next::<Float>(),
//             );
//             if (center - Vector3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
//                 if choose_mat < 0.8 {
//                     // diffuse
//                     let albedo = rng.next::<Color3f>().component_mul(&rng.next::<Color3f>());
//                     let size = rng.next::<Float>() * 0.2 + 0.05;

//                     let sphere = Primitive::MovingSphere(MovingSphere::new(
//                         center,
//                         center + Vector3f::new(0.0, rng.next::<Float>() * 0.5, 0.0),
//                         size,
//                         Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
//                         0.0,
//                         1.0,
//                     ));
//                     objects.push(sphere);
//                 } else if choose_mat < 0.95 {
//                     // metal
//                     let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
//                     let fuzz = rng.next::<Float>() * 0.5;
//                     let size = rng.next::<Float>() * 0.2 + 0.05;

//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
//                     ));
//                     objects.push(sphere);
//                 } else {
//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         0.2,
//                         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//                     ));
//                     objects.push(sphere);
//                 }
//             }
//         }
//     }

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
//             BitmapTexture::new("earthmap.jpg"),
//         )))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::RoughMirror(RoughMirror::new(
//             Vector3f::new(0.8, 0.8, 0.8),
//             0.0,
//         ))),
//     ));

//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     ));
//     objects.push(sphere);

//     Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
// }

// pub fn random_scene_with_lights() -> Scene {
//     let mut rng = PCG32::new();

//     let mut objects = Vec::new();

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
//     ));
//     objects.push(sphere);

//     for a in -11..11 {
//         for b in -11..11 {
//             let (a, b) = (a as Float, b as Float);
//             let choose_mat: Float = rng.next();
//             let center = Vector3f::new(
//                 a + 0.9 * rng.next::<Float>(),
//                 0.2,
//                 b + 0.9 * rng.next::<Float>(),
//             );
//             if (center - Vector3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
//                 if choose_mat < 0.8 {
//                     // diffuse
//                     let albedo = rng.next::<Color3f>().component_mul(&rng.next::<Color3f>());
//                     let size = rng.next::<Float>() * 0.2 + 0.05;

//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
//                     ));
//                     objects.push(sphere);
//                 } else if choose_mat < 0.95 {
//                     // metal
//                     let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
//                     let fuzz = rng.next::<Float>() * 0.5;
//                     let size = rng.next::<Float>() * 0.2 + 0.05;

//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
//                     ));
//                     objects.push(sphere);
//                 } else {
//                     let sphere = Primitive::Sphere(Sphere::new(
//                         center,
//                         0.2,
//                         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//                     ));
//                     objects.push(sphere);
//                 }
//             }
//         }
//     }

//     let sphere = Primitive::Sphere(Sphere::new_as_emitter(
//         Vector3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Emitter::Constant(ConstantEmitter::new(Color3f::new(1.0, 1.0, 1.0))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     ));
//     objects.push(sphere);

//     let sphere = Primitive::Sphere(Sphere::new_as_emitter(
//         Vector3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Emitter::Constant(ConstantEmitter::new(Color3f::new(0.8, 0.8, 1.0))),
//     ));
//     objects.push(sphere);

//     Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
// }

// pub fn rectangle_light_scene() -> Scene {
//     let mut rng = PCG32::new();

//     let mut objects = Vec::new();

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
//             CheckerboardTexture::new(
//                 Color3f::new(0.9, 0.95, 0.9),
//                 Color3f::new(0.01, 0.02, 0.02),
//                 Vector2f::new(5000.0, 2000000.0), // it must really be that big...
//             ),
//         )))),
//     ));
//     objects.push(sphere);

//     let rectangle = Primitive::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XY,
//         Vector2f::new(3.0, 5.0),
//         Vector2f::new(1.0, 3.0),
//         -2.0,
//         Emitter::Constant(ConstantEmitter::new(Color3f::new(4.0, 4.0, 4.0))),
//     ));
//     objects.push(rectangle);

//     let sphere = Primitive::Sphere(Sphere::new(
//         Vector3f::new(0.0, 2.0, 0.0),
//         2.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
//             BitmapTexture::new("grid.png"),
//         )))),
//     ));
//     objects.push(sphere);

//     Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
// }

pub fn cornell_box() -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let red = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.65, 0.05, 0.05))));
    let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));
    let green = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.45, 0.15))));
    let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(15.0, 15.0, 15.0)));

    let light = Arc::new(Primitive::Rectangle(Rectangle::new_as_emitter(
        rectangle::Axis::XZ,
        Vector2f::new(213.0, 343.0),
        Vector2f::new(227.0, 332.0),
        554.0,
        light,
    )));
    objects.push(light);

    let rectangle = Arc::new(Primitive::Rectangle(Rectangle::new(
        rectangle::Axis::YZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        555.0,
        green,
    )));
    objects.push(rectangle);

    let rectangle = Arc::new(Primitive::Rectangle(Rectangle::new(
        rectangle::Axis::YZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        0.0,
        red,
    )));
    objects.push(rectangle);

    let rectangle = Arc::new(Primitive::Rectangle(Rectangle::new(
        rectangle::Axis::XZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        0.0,
        white.clone(),
    )));
    objects.push(rectangle);

    let rectangle = Arc::new(Primitive::Rectangle(Rectangle::new(
        rectangle::Axis::XZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        555.0,
        white.clone(),
    )));
    objects.push(rectangle);

    let rectangle = Arc::new(Primitive::Rectangle(Rectangle::new(
        rectangle::Axis::XY,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        555.0,
        white.clone(),
    )));
    objects.push(rectangle);

    let cube_one = Arc::new(Primitive::Cube(Cube::new(
        Point3f::new(0.0, 0.0, 0.0),
        Point3f::new(165.0, 330.0, 165.0),
        white.clone(),
    )));

    let cube_two = Arc::new(Primitive::Cube(Cube::new(
        Point3f::new(0.0, 0.0, 0.0),
        Point3f::new(165.0, 165.0, 165.0),
        white,
    )));

    let cube_one_rot = Arc::new(Primitive::InstanceRot(InstanceRot::new(cube_one, 15.0)));
    let cube_one_rot_translated = Arc::new(Primitive::Instance(Instance::new(
        cube_one_rot,
        Point3f::new(265.0, 0.0, 295.0),
    )));
    objects.push(cube_one_rot_translated);

    let cube_two_rot = Arc::new(Primitive::InstanceRot(InstanceRot::new(cube_two, -18.0)));
    let cube_two_rot_translated = Arc::new(Primitive::Instance(Instance::new(
        cube_two_rot,
        Point3f::new(130.0, 0.0, 65.0),
    )));
    objects.push(cube_two_rot_translated);

    Scene(BVH::new(objects, 0.0, 1.0, &mut rng))
}
