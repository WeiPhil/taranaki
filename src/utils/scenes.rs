use crate::{
    core::{
        bsdfs::*,
        bvh::BVH,
        emitters::{ConstantEmitter, Emitter},
        mediums::{Homogeneous, Medium},
        phases::{Isotropic, PhaseFunction},
        primitives::*,
        scene::Scene,
        sensors::{Sensor, Thinlens},
        textures::{BitmapTexture, CheckerboardTexture, Texture},
    },
    RenderConfiguration,
};

use super::{
    random::PCG32,
    vector::{Color3f, Point3f, Vector2f, Vector3f},
    Float,
};
use std::sync::Arc;

pub fn simple_scene(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Vector3f::new(0.8, 0.8, 0.8),
            0.0,
        ))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(sphere);

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(13.0, 2.0, 3.0),
            Vector3f::new(0.0, 0.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn random_scene(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
    )));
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

                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
                    )));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
                    )));
                    objects.push(sphere);
                } else {
                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
                    )));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Vector3f::new(0.8, 0.8, 0.8),
            0.0,
        ))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(sphere);

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(13.0, 2.0, 3.0),
            Vector3f::new(0.0, 0.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn random_moving_scene(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
            CheckerboardTexture::new(
                Color3f::new(0.9, 0.95, 0.9),
                Color3f::new(0.01, 0.02, 0.02),
                Vector2f::new(5000.0, 2000000.0), // it must really be that big...
            ),
        )))),
    )));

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

                    let sphere = Arc::new(Primitive::MovingSphere(MovingSphere::new(
                        center,
                        center + Vector3f::new(0.0, rng.next::<Float>() * 0.5, 0.0),
                        size,
                        Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
                        0.0,
                        1.0,
                    )));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
                    )));
                    objects.push(sphere);
                } else {
                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
                    )));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
            BitmapTexture::new("data/earthmap.jpg"),
        )))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Vector3f::new(0.8, 0.8, 0.8),
            0.0,
        ))),
    )));

    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(sphere);

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(13.0, 2.0, 3.0),
            Vector3f::new(0.0, 0.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn random_scene_with_lights(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
    )));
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

                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
                    )));
                    objects.push(sphere);
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = 0.5 * rng.next::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
                    let fuzz = rng.next::<Float>() * 0.5;
                    let size = rng.next::<Float>() * 0.2 + 0.05;

                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        size,
                        Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
                    )));
                    objects.push(sphere);
                } else {
                    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
                    )));
                    objects.push(sphere);
                }
            }
        }
    }

    let sphere = Arc::new(Primitive::Sphere(Sphere::new_as_emitter(
        Vector3f::new(-4.0, 1.0, 0.0),
        1.0,
        Emitter::Constant(ConstantEmitter::new(Color3f::new(1.0, 1.0, 1.0))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(sphere);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new_as_emitter(
        Vector3f::new(4.0, 1.0, 0.0),
        1.0,
        Emitter::Constant(ConstantEmitter::new(Color3f::new(0.8, 0.8, 1.0))),
    )));
    objects.push(sphere);

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(13.0, 2.0, 3.0),
            Vector3f::new(0.0, 0.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn rectangle_light_scene(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
            CheckerboardTexture::new(
                Color3f::new(0.9, 0.95, 0.9),
                Color3f::new(0.01, 0.02, 0.02),
                Vector2f::new(5000.0, 2000000.0), // it must really be that big...
            ),
        )))),
    )));
    objects.push(sphere);

    let rectangle = Arc::new(Primitive::Rectangle(Rectangle::new_as_emitter(
        rectangle::Axis::XY,
        Vector2f::new(3.0, 5.0),
        Vector2f::new(1.0, 3.0),
        -2.0,
        Emitter::Constant(ConstantEmitter::new(Color3f::new(4.0, 4.0, 4.0))),
    )));
    objects.push(rectangle);

    let sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 2.0, 0.0),
        2.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
            BitmapTexture::new("data/kitchen_wood_diff_2k.png"),
        )))),
    )));
    objects.push(sphere);

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(13.0, 2.0, 3.0),
            Vector3f::new(0.0, 0.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn cornell_box(config: &RenderConfiguration) -> Scene {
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

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(278.0, 278.0, -800.0),
            Vector3f::new(278.0, 278.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn cornell_box_smoke(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let red = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.65, 0.05, 0.05))));
    let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));
    let green = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.45, 0.15))));
    let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

    let light = Arc::new(Primitive::Rectangle(Rectangle::new_as_emitter(
        rectangle::Axis::XZ,
        Vector2f::new(113.0, 443.0),
        Vector2f::new(127.0, 432.0),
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
        white,
    )));
    objects.push(rectangle);

    let cube_one = Arc::new(Primitive::Cube(Cube::new(
        Point3f::new(0.0, 0.0, 0.0),
        Point3f::new(165.0, 330.0, 165.0),
        Arc::new(Bsdf::Null(Null)),
    )));

    let cube_two = Arc::new(Primitive::Cube(Cube::new(
        Point3f::new(0.0, 0.0, 0.0),
        Point3f::new(165.0, 165.0, 165.0),
        Arc::new(Bsdf::Null(Null)),
    )));

    let cube_one_rot = Arc::new(Primitive::InstanceRot(InstanceRot::new(cube_one, 15.0)));
    let cube_one_rot_translated = Arc::new(Primitive::Instance(Instance::new(
        cube_one_rot,
        Point3f::new(265.0, 0.0, 295.0),
    )));

    let cube_two_rot = Arc::new(Primitive::InstanceRot(InstanceRot::new(cube_two, -18.0)));
    let cube_two_rot_translated = Arc::new(Primitive::Instance(Instance::new(
        cube_two_rot,
        Point3f::new(130.0, 0.0, 65.0),
    )));

    let smoke = Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
        Isotropic::new(Color3f::zeros()),
    )));
    let fog = Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
        Isotropic::new(Color3f::new(1.0, 1.0, 1.0)),
    )));

    let cube_smoke = Arc::new(Primitive::Medium(Medium::Homogeneous(Homogeneous::new(
        cube_one_rot_translated,
        smoke,
        0.01,
    ))));

    let cube_fog = Arc::new(Primitive::Medium(Medium::Homogeneous(Homogeneous::new(
        cube_two_rot_translated,
        fog,
        0.01,
    ))));
    objects.push(cube_smoke);
    objects.push(cube_fog);

    // Camera setup
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(278.0, 278.0, -800.0),
            Vector3f::new(278.0, 278.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.1,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}

pub fn final_scene_taranaki_two(config: &RenderConfiguration) -> Scene {
    let mut rng = PCG32::new();

    let mut objects = Vec::new();

    let ground_color = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.48, 0.83, 0.53))));

    let boxes_per_side = 20;
    for i in 0..boxes_per_side {
        for j in 0..boxes_per_side {
            let w = 100.0;
            let x0 = -1000.0 + i as Float * w;
            let z0 = -1000.0 + j as Float * w;
            let y0 = 0.0;
            let x1 = x0 + w;
            let y1 = 1.0 + rng.next::<Float>() * 100.0;
            let z1 = z0 + w;

            let ground_cube = Arc::new(Primitive::Cube(Cube::new(
                Point3f::new(x0, y0, z0),
                Point3f::new(x1, y1, z1),
                ground_color.clone(),
            )));

            objects.push(ground_cube);
        }
    }

    let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

    let light = Arc::new(Primitive::Rectangle(Rectangle::new_as_emitter(
        rectangle::Axis::XZ,
        Vector2f::new(123.0, 423.0),
        Vector2f::new(147.0, 412.0),
        554.0,
        light,
    )));
    objects.push(light);

    let center1 = Point3f::new(400.0, 400.0, 200.0);
    let center2 = center1 + Vector3f::new(30.0, 0.0, 0.0);

    let moving_sphere_material = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.7, 0.3, 0.1))));

    let moving_sphere = Arc::new(Primitive::MovingSphere(MovingSphere::new(
        center1,
        center2,
        50.0,
        moving_sphere_material.clone(),
        0.0,
        1.0,
    )));
    objects.push(moving_sphere);

    let diel_sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(260.0, 150.0, 45.0),
        50.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(diel_sphere);

    let metal_sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 150.0, 145.0),
        50.0,
        Arc::new(Bsdf::RoughMirror(RoughMirror::new(
            Color3f::new(0.8, 0.8, 0.9),
            10.0,
        ))),
    )));
    objects.push(metal_sphere);

    let diel_boundary_sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(360.0, 150.0, 145.0),
        70.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(diel_boundary_sphere.clone());

    let sphere_subsurface = Arc::new(Primitive::Medium(Medium::Homogeneous(Homogeneous::new(
        diel_boundary_sphere,
        Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
            Isotropic::new(Color3f::new(0.2, 0.4, 0.9)),
        ))),
        0.2,
    ))));
    objects.push(sphere_subsurface);

    let diel_boundary_sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(360.0, 150.0, 145.0),
        70.0,
        Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
    )));
    objects.push(diel_boundary_sphere.clone());

    let sphere_fog_boundary = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(0.0, 0.0, 0.0),
        5000.0,
        Arc::new(Bsdf::Null(Null)),
    )));

    let sphere_fog = Arc::new(Primitive::Medium(Medium::Homogeneous(Homogeneous::new(
        sphere_fog_boundary,
        Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
            Isotropic::new(Color3f::new(1.0, 1.0, 1.0)),
        ))),
        0.0001,
    ))));
    objects.push(sphere_fog);

    let wood_sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(400.0, 200.0, 400.0),
        100.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
            BitmapTexture::new("data/kitchen_wood_diff_2k.png"),
        )))),
    )));
    objects.push(wood_sphere);

    let checker_sphere = Arc::new(Primitive::Sphere(Sphere::new(
        Vector3f::new(220.0, 280.0, 300.0),
        80.0,
        Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
            CheckerboardTexture::new(
                Color3f::new(0.9, 0.95, 0.9),
                Color3f::new(0.01, 0.02, 0.02),
                Vector2f::new(10.0, 10.0), // it must really be that big...
            ),
        )))),
    )));
    objects.push(checker_sphere);

    let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));

    for _ in 0..1000 {
        let sphere = Arc::new(Primitive::Sphere(Sphere::new(
            rng.next::<Vector3f>() * 165.0,
            10.0,
            white.clone(),
        )));

        let sphere_rot = Arc::new(Primitive::InstanceRot(InstanceRot::new(sphere, 15.0)));
        let sphere_rot_translated = Arc::new(Primitive::Instance(Instance::new(
            sphere_rot,
            Point3f::new(-100.0, 270.0, 395.0),
        )));

        objects.push(sphere_rot_translated);
    }

    // final scene view
    let sensor = Sensor::Thinlens(
        Thinlens::new(
            Vector3f::new(478.0, 278.0, -600.0),
            Vector3f::new(278.0, 278.0, 0.0),
            Vector3f::new(0.0, 1.0, 0.0),
            40.0,
            config.aspect_ratio,
            0.0,
            10.0,
        )
        .with_time(0.0, 1.0),
    );

    Scene {
        bvh: BVH::new(objects, 0.0, 1.0, &mut rng),
        sensor: sensor,
    }
}
