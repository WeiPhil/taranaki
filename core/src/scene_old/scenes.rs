use crate::{
    bsdfs::*,
    config::RenderConfiguration,
    emitters::PointEmitter,
    emitters::{ConstantEmitter, Emitter},
    film::Film,
    integrators::normal::NormalIntegrator,
    integrators::simple::SimpleIntegrator,
    integrators::{
        ao::AmbientOcclusionIntegrator, raytracerlight::RaytracerLight, Integrator,
        SamplingIntegrator,
    },
    scene::Scene,
    sensors::Perspective,
    sensors::{Sensor, Thinlens},
    shapes::*,
    utils::vector::Point2f,
    utils::vector::{Color3f, Matrix4f, Point3f, Transform3f, Vector3f},
};

use std::sync::Arc;

// pub fn riowir_first_weekend(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut rng = PCG32::new();

//     let mut bvh = BVH::new();

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.9, 0.3, 0.1)))),
//     )));
//     bvh.add_shape(sphere);

//     for a in -11..11 {
//         for b in -11..11 {
//             let (a, b) = (a as Float, b as Float);
//             let choose_mat: Float = rng.gen();
//             let center = Point3f::new(
//                 a + 0.9 * rng.gen::<Float>(),
//                 0.2,
//                 b + 0.9 * rng.gen::<Float>(),
//             );
//             if (center - Point3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
//                 if choose_mat < 0.8 {
//                     // diffuse
//                     let albedo = rng.gen::<Color3f>().component_mul(&rng.gen::<Color3f>());
//                     let size = rng.gen::<Float>() * 0.2 + 0.05;

//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
//                     )));
//                     bvh.add_shape(sphere);
//                 } else if choose_mat < 0.95 {
//                     // metal
//                     let albedo = 0.5 * rng.gen::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
//                     let fuzz = rng.gen::<Float>() * 0.5;
//                     let size = rng.gen::<Float>() * 0.2 + 0.05;

//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
//                     )));
//                     bvh.add_shape(sphere);
//                 } else {
//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         0.2,
//                         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//                     )));
//                     bvh.add_shape(sphere);
//                 }
//             }
//         }
//     }

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.2, 0.4, 0.7)))),
//     )));
//     bvh.add_shape(sphere);

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::RoughMirror(RoughMirror::new(
//             Vector3f::new(0.8, 0.8, 0.8),
//             0.0,
//         ))),
//     )));
//     bvh.add_shape(sphere);

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     )));
//     bvh.add_shape(sphere);

//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(13.0, 2.0, 3.0),
//         &Point3f::new(0.0, 0.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor = Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.1, 10.0));

//     Scene {
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::Raytracer(Raytracer::new())),
//     }
// }

// pub fn riowir_second_weekend_moving(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut rng = PCG32::new();

//     let mut bvh = BVH::new();
//     let mut shapes = Vec::new();

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
//             CheckerboardTexture::new(
//                 Color3f::new(0.9, 0.95, 0.9),
//                 Color3f::new(0.01, 0.02, 0.02),
//                 Vector2f::new(5000.0, 2000000.0), // it must really be that big...
//             ),
//         )))),
//     )));

//     bvh.add_shape(sphere);
//     shapes.push(sphere);

//     for a in -11..11 {
//         for b in -11..11 {
//             let (a, b) = (a as Float, b as Float);
//             let choose_mat: Float = rng.gen();
//             let center = Point3f::new(
//                 a + 0.9 * rng.gen::<Float>(),
//                 0.2,
//                 b + 0.9 * rng.gen::<Float>(),
//             );
//             if (center - Point3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
//                 if choose_mat < 0.8 {
//                     // diffuse
//                     let albedo = rng.gen::<Color3f>().component_mul(&rng.gen::<Color3f>());
//                     let size = rng.gen::<Float>() * 0.2 + 0.05;

//                     let sphere = Arc::new(Shape::MovingSphere(MovingSphere::new(
//                         center,
//                         center + Vector3f::new(0.0, rng.gen::<Float>() * 0.5, 0.0),
//                         size,
//                         Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
//                         0.0,
//                         1.0,
//                     )));
//                     bvh.add_shape(sphere);
//                 } else if choose_mat < 0.95 {
//                     // metal
//                     let albedo = 0.5 * rng.gen::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
//                     let fuzz = rng.gen::<Float>() * 0.5;
//                     let size = rng.gen::<Float>() * 0.2 + 0.05;

//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
//                     )));
//                     bvh.add_shape(sphere);
//                 } else {
//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         0.2,
//                         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//                     )));
//                     bvh.add_shape(sphere);
//                 }
//             }
//         }
//     }

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
//             BitmapTexture::new("data/earthmap.jpg"),
//         )))),
//     )));
//     bvh.add_shape(sphere);

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::RoughMirror(RoughMirror::new(
//             Vector3f::new(0.8, 0.8, 0.8),
//             0.0,
//         ))),
//     )));

//     bvh.add_shape(sphere);

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     )));
//     bvh.add_shape(sphere);

//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(13.0, 2.0, 3.0),
//         &Point3f::new(0.0, 0.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor = Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.1, 10.0));

//     Scene::new(
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::Raytracer(Raytracer::new())),
//         shapes,
//     )
// }

// pub fn riowir_second_weekend_lights(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut rng = PCG32::new();

//     let mut bvh = BVH::new();

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, -1000.0, 0.0),
//         1000.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::new(0.9, 0.3, 0.1)))),
//     )));
//     bvh.add_shape(sphere);

//     for a in -11..11 {
//         for b in -11..11 {
//             let (a, b) = (a as Float, b as Float);
//             let choose_mat: Float = rng.gen();
//             let center = Point3f::new(
//                 a + 0.9 * rng.gen::<Float>(),
//                 0.2,
//                 b + 0.9 * rng.gen::<Float>(),
//             );
//             if (center - Point3f::new(4.0, 0.2, 0.0)).norm() > 0.9 {
//                 if choose_mat < 0.8 {
//                     // diffuse
//                     let albedo = rng.gen::<Color3f>().component_mul(&rng.gen::<Color3f>());
//                     let size = rng.gen::<Float>() * 0.2 + 0.05;

//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::Diffuse(Diffuse::new(albedo))),
//                     )));
//                     bvh.add_shape(sphere);
//                 } else if choose_mat < 0.95 {
//                     // metal
//                     let albedo = 0.5 * rng.gen::<Color3f>() + Color3f::new(0.5, 0.5, 0.5);
//                     let fuzz = rng.gen::<Float>() * 0.5;
//                     let size = rng.gen::<Float>() * 0.2 + 0.05;

//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         size,
//                         Arc::new(Bsdf::RoughMirror(RoughMirror::new(albedo, fuzz))),
//                     )));
//                     bvh.add_shape(sphere);
//                 } else {
//                     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//                         center,
//                         0.2,
//                         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//                     )));
//                     bvh.add_shape(sphere);
//                 }
//             }
//         }
//     }

//     let sphere = Arc::new(Shape::Sphere(Sphere::new_as_emitter(
//         Point3f::new(-4.0, 1.0, 0.0),
//         1.0,
//         Emitter::Constant(ConstantEmitter::new(Color3f::new(1.0, 1.0, 1.0))),
//     )));
//     bvh.add_shape(sphere);

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, 1.0, 0.0),
//         1.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     )));
//     bvh.add_shape(sphere);

//     let sphere = Arc::new(Shape::Sphere(Sphere::new_as_emitter(
//         Point3f::new(4.0, 1.0, 0.0),
//         1.0,
//         Emitter::Constant(ConstantEmitter::new(Color3f::new(0.8, 0.8, 1.0))),
//     )));
//     bvh.add_shape(sphere);

//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(13.0, 2.0, 3.0),
//         &Point3f::new(0.0, 0.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     // Camera setup
//     let sensor = Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.1, 10.0));

//     Scene {
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new())),
//     }
// }

// pub fn cornell_box(_config: &RenderConfiguration, film: &Film) -> Scene {
//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(278.0, 278.0, -800.0),
//         &Point3f::new(278.0, 278.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor = Sensor::Perspective(Perspective::new(film, camera_to_world, 40.0));
//     let integrator =
//         Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new()));
//     let mut scene = Scene::empty(sensor, integrator);

//     let red = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.65, 0.05, 0.05))));
//     let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));
//     let green = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.45, 0.15))));
//     let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(15.0, 15.0, 15.0)));

//     let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XZ,
//         Point2f::new(213.0, 343.0),
//         Point2f::new(227.0, 332.0),
//         554.0,
//         light,
//     )));
//     scene.add_shape(light);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::YZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         555.0,
//         green,
//     )));
//     scene.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::YZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         0.0,
//         red,
//     )));
//     scene.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         0.0,
//         white.clone(),
//     )));
//     scene.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         555.0,
//         white.clone(),
//     )));
//     scene.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XY,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         555.0,
//         white.clone(),
//     )));
//     scene.add_shape(rectangle);

//     let cube_one = Arc::new(Shape::Cube(Cube::new(
//         Point3f::new(0.0, 0.0, 0.0),
//         Point3f::new(165.0, 330.0, 165.0),
//         white.clone(),
//     )));

//     let cube_two = Arc::new(Shape::Cube(Cube::new(
//         Point3f::new(0.0, 0.0, 0.0),
//         Point3f::new(165.0, 165.0, 165.0),
//         white,
//     )));

//     let cube_one_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(cube_one, 15.0)));
//     let cube_one_rot_translated = Arc::new(Shape::Instance(Instance::new(
//         cube_one_rot,
//         Vector3f::new(265.0, 0.0, 295.0),
//     )));
//     scene.add_shape(cube_one_rot_translated);

//     let cube_two_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(cube_two, -18.0)));
//     let cube_two_rot_translated = Arc::new(Shape::Instance(Instance::new(
//         cube_two_rot,
//         Vector3f::new(130.0, 0.0, 65.0),
//     )));
//     scene.add_shape(cube_two_rot_translated);

//     scene
// }

// pub fn cornell_box_smoke(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut bvh = BVH::new();

//     let red = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.65, 0.05, 0.05))));
//     let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));
//     let green = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.45, 0.15))));
//     let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

//     let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XZ,
//         Point2f::new(113.0, 443.0),
//         Point2f::new(127.0, 432.0),
//         554.0,
//         light,
//     )));
//     bvh.add_shape(light);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::YZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         555.0,
//         green,
//     )));
//     bvh.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::YZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         0.0,
//         red,
//     )));
//     bvh.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         0.0,
//         white.clone(),
//     )));
//     bvh.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         555.0,
//         white.clone(),
//     )));
//     bvh.add_shape(rectangle);

//     let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XY,
//         Point2f::new(0.0, 555.0),
//         Point2f::new(0.0, 555.0),
//         555.0,
//         white,
//     )));
//     bvh.add_shape(rectangle);

//     let cube_one = Arc::new(Shape::Cube(Cube::new(
//         Point3f::new(0.0, 0.0, 0.0),
//         Point3f::new(165.0, 330.0, 165.0),
//         Arc::new(Bsdf::Null(Null)),
//     )));

//     let cube_two = Arc::new(Shape::Cube(Cube::new(
//         Point3f::new(0.0, 0.0, 0.0),
//         Point3f::new(165.0, 165.0, 165.0),
//         Arc::new(Bsdf::Null(Null)),
//     )));

//     let cube_one_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(cube_one, 15.0)));
//     let cube_one_rot_translated = Arc::new(Shape::Instance(Instance::new(
//         cube_one_rot,
//         Vector3f::new(265.0, 0.0, 295.0),
//     )));

//     let cube_two_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(cube_two, -18.0)));
//     let cube_two_rot_translated = Arc::new(Shape::Instance(Instance::new(
//         cube_two_rot,
//         Vector3f::new(130.0, 0.0, 65.0),
//     )));

//     let smoke = Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
//         Isotropic::new(Color3f::zeros()),
//     )));
//     let fog = Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
//         Isotropic::new(Color3f::new(1.0, 1.0, 1.0)),
//     )));

//     let cube_smoke = Arc::new(Shape::Medium(Medium::Homogeneous(Homogeneous::new(
//         cube_one_rot_translated,
//         smoke,
//         0.01,
//     ))));

//     let cube_fog = Arc::new(Shape::Medium(Medium::Homogeneous(Homogeneous::new(
//         cube_two_rot_translated,
//         fog,
//         0.01,
//     ))));
//     bvh.add_shape(cube_smoke);
//     bvh.add_shape(cube_fog);

//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(278.0, 278.0, -800.0),
//         &Point3f::new(278.0, 278.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor =
//         Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.1, 10.0).with_time(0.0, 1.0));

//     Scene {
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new())),
//     }
// }

// pub fn riowir_second_weekend_final(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut rng = PCG32::new();

//     let mut bvh = BVH::new();

//     let ground_color = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.48, 0.83, 0.53))));

//     let boxes_per_side = 20;
//     for i in 0..boxes_per_side {
//         for j in 0..boxes_per_side {
//             let w = 100.0;
//             let x0 = -1000.0 + i as Float * w;
//             let z0 = -1000.0 + j as Float * w;
//             let y0 = 0.0;
//             let x1 = x0 + w;
//             let y1 = 1.0 + rng.gen::<Float>() * 100.0;
//             let z1 = z0 + w;

//             let ground_cube = Arc::new(Shape::Cube(Cube::new(
//                 Point3f::new(x0, y0, z0),
//                 Point3f::new(x1, y1, z1),
//                 ground_color.clone(),
//             )));

//             bvh.add_shape(ground_cube);
//         }
//     }

//     let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

//     let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XZ,
//         Point2f::new(123.0, 423.0),
//         Point2f::new(147.0, 412.0),
//         554.0,
//         light,
//     )));
//     bvh.add_shape(light);

//     let center1 = Point3f::new(400.0, 400.0, 200.0);
//     let center2 = center1 + Vector3f::new(30.0, 0.0, 0.0);

//     let moving_sphere_material = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.7, 0.3, 0.1))));

//     let moving_sphere = Arc::new(Shape::MovingSphere(MovingSphere::new(
//         center1,
//         center2,
//         50.0,
//         moving_sphere_material,
//         0.0,
//         1.0,
//     )));
//     bvh.add_shape(moving_sphere);

//     let diel_sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(260.0, 150.0, 45.0),
//         50.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     )));
//     bvh.add_shape(diel_sphere);

//     let metal_sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, 150.0, 145.0),
//         50.0,
//         Arc::new(Bsdf::RoughMirror(RoughMirror::new(
//             Color3f::new(0.8, 0.8, 0.9),
//             10.0,
//         ))),
//     )));
//     bvh.add_shape(metal_sphere);

//     let diel_boundary_sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(360.0, 150.0, 145.0),
//         70.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     )));
//     bvh.add_shape(diel_boundary_sphere.clone());

//     let sphere_subsurface = Arc::new(Shape::Medium(Medium::Homogeneous(Homogeneous::new(
//         diel_boundary_sphere,
//         Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
//             Isotropic::new(Color3f::new(0.2, 0.4, 0.9)),
//         ))),
//         0.2,
//     ))));
//     bvh.add_shape(sphere_subsurface);

//     let diel_boundary_sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(360.0, 150.0, 145.0),
//         70.0,
//         Arc::new(Bsdf::Dielectric(Dielectric::new(1.5))),
//     )));
//     bvh.add_shape(diel_boundary_sphere);

//     let sphere_fog_boundary = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(0.0, 0.0, 0.0),
//         5000.0,
//         Arc::new(Bsdf::Null(Null)),
//     )));

//     let sphere_fog = Arc::new(Shape::Medium(Medium::Homogeneous(Homogeneous::new(
//         sphere_fog_boundary,
//         Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
//             Isotropic::new(Color3f::new(1.0, 1.0, 1.0)),
//         ))),
//         0.0001,
//     ))));
//     bvh.add_shape(sphere_fog);

//     let wood_sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(400.0, 200.0, 400.0),
//         100.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Bitmap(
//             BitmapTexture::new("data/kitchen_wood_diff_2k.png"),
//         )))),
//     )));
//     bvh.add_shape(wood_sphere);

//     let checker_sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(220.0, 280.0, 300.0),
//         80.0,
//         Arc::new(Bsdf::Diffuse(Diffuse::from_texture(Texture::Checkerboard(
//             CheckerboardTexture::new(
//                 Color3f::new(0.9, 0.95, 0.9),
//                 Color3f::new(0.01, 0.02, 0.02),
//                 Vector2f::new(10.0, 10.0), // it must really be that big...
//             ),
//         )))),
//     )));
//     bvh.add_shape(checker_sphere);

//     let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));

//     for _ in 0..1000 {
//         let sphere = Arc::new(Shape::Sphere(Sphere::new(
//             rng.gen::<Point3f>() * 165.0,
//             10.0,
//             white.clone(),
//         )));

//         let sphere_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(sphere, 15.0)));
//         let sphere_rot_translated = Arc::new(Shape::Instance(Instance::new(
//             sphere_rot,
//             Vector3f::new(-100.0, 270.0, 395.0),
//         )));

//         bvh.add_shape(sphere_rot_translated);
//     }

//     // final scene view
//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(478.0, 278.0, -600.0),
//         &Point3f::new(278.0, 278.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor =
//         Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.0, 10.0).with_time(0.0, 1.0));

//     Scene {
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new())),
//     }
// }

// pub fn susanne_sss(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut bvh = BVH::new();

//     let blue = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.35, 0.75))));
//     let dielectric = Arc::new(Bsdf::Dielectric(Dielectric::new(1.5)));
//     let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

//     let meshes = TriangleMesh::load_from_obj("data/susanne.obj", dielectric);

//     for mesh in meshes {
//         let susanne = Arc::new(Shape::TriangleMesh(mesh));

//         bvh.add_shape(susanne.clone());

//         let susanne_subsurface = Arc::new(Shape::Medium(Medium::Homogeneous(Homogeneous::new(
//             susanne,
//             Arc::new(Bsdf::PhaseFunction(PhaseFunction::Isotropic(
//                 Isotropic::new(Color3f::new(0.2, 0.4, 0.9)),
//             ))),
//             2.0,
//         ))));

//         bvh.add_shape(susanne_subsurface);
//     }

//     let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XZ,
//         Point2f::new(-2.0, 2.0),
//         Point2f::new(-2.0, 2.0),
//         4.0,
//         light,
//     )));
//     bvh.add_shape(light);

//     let plane = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(-3.0, 3.0),
//         Point2f::new(-3.0, 3.0),
//         0.0,
//         blue,
//     )));
//     bvh.add_shape(plane);

//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(0.0, 4.0, 10.0),
//         &Point3f::new(0.0, 1.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor =
//         Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.0, 10.0).with_time(0.0, 1.0));

//     Scene {
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new())),
//     }
// }

// pub fn susanne_instances(_config: &RenderConfiguration, film: &Film) -> Scene {
//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(0.0, 4.0, 10.0),
//         &Point3f::new(0.0, 1.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor =
//         Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.5, 10.0).with_time(0.0, 1.0));

//     let integrator =
//         Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new()));
//     let mut scene = Scene::empty(sensor, integrator);

//     let diffuse_red = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.7, 0.2, 0.1))));
//     let meshes = TriangleMesh::load_from_obj("data/susanne.obj", diffuse_red);

//     let blue = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.35, 0.75))));
//     let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

//     for mesh in meshes {
//         let susanne = Arc::new(Shape::TriangleMesh(mesh));

//         for (offset_x, offset_z) in [(-2.0, -2.0), (2.0, 2.0), (-2.0, 2.0), (2.0, -2.0)].iter() {
//             let susanne_copy = Arc::new(Shape::Instance(Instance::new(
//                 susanne.clone(),
//                 Vector3f::new(*offset_x, 0.0, *offset_z),
//             )));

//             scene.add_shape(susanne_copy);
//         }
//         scene.add_shape(susanne);
//     }

//     let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XZ,
//         Point2f::new(-2.0, 2.0),
//         Point2f::new(-2.0, 2.0),
//         4.0,
//         light,
//     )));
//     scene.add_shape(light);

//     let plane = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(-3.0, 3.0),
//         Point2f::new(-3.0, 3.0),
//         0.0,
//         blue,
//     )));
//     scene.add_shape(plane);

//     scene
// }

// pub fn bunny_scene(_config: &RenderConfiguration, film: &Film) -> Scene {
//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(-0.0315182, 0.284011, 0.7331),
//         &Point3f::new(-0.0123771, 0.0540913, -0.239922),
//         &Vector3f::new(0.00717446, 0.973206, -0.229822),
//     ))
//     .inverse();

//     let sensor = Sensor::Thinlens(Thinlens::new(film, camera_to_world, 16.0, 0.0, 0.0001));
//     let integrator = Integrator::Sampling(SamplingIntegrator::Normal(NormalIntegrator::new()));
//     let mut scene = Scene::empty(sensor, integrator);

//     let meshes = TriangleMesh::load_from_obj("data/bunny.obj", Arc::new(Bsdf::Null(Null)));

//     for mesh in meshes {
//         let bunny = Arc::new(Shape::TriangleMesh(mesh));
//         scene.add_shape(bunny);
//     }

//     scene
// }

// pub fn ajax_simple(_config: &RenderConfiguration, film: &Film) -> Scene {
//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(-65.6055, 47.5762, 24.3583),
//         &Point3f::new(-64.8161, 47.2211, 23.8576),
//         &Vector3f::new(0.299858, 0.934836, -0.190177),
//     ))
//     .inverse();

//     let sensor = Sensor::Thinlens(Thinlens::new(film, camera_to_world, 30.0, 0.0, 0.0001));
//     let integrator = Integrator::Sampling(SamplingIntegrator::Simple(SimpleIntegrator::new()));
//     let mut scene = Scene::empty(sensor, integrator);

//     // Scene construction //
//     let grey = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(1.0, 1.0, 1.0))));
//     let meshes = TriangleMesh::load_from_obj("data/ajax.obj", grey);

//     for mesh in meshes {
//         let bunny = Arc::new(Shape::TriangleMesh(mesh));
//         scene.add_shape(bunny);
//     }

//     let point_light = Arc::new(Emitter::Point(PointEmitter::new(
//         Color3f::new(3.76e4, 3.76e4, 3.76e4),
//         Point3f::new(-20.0, 40.0, 20.0),
//     )));
//     scene.add_emitter(point_light);

//     scene
// }

// pub fn ajax_ao(_config: &RenderConfiguration, film: &Film) -> Scene {
//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(-65.6055, 47.5762, 24.3583),
//         &Point3f::new(-64.8161, 47.2211, 23.8576),
//         &Vector3f::new(0.299858, 0.934836, -0.190177),
//     ))
//     .inverse();

//     let sensor = Sensor::Thinlens(Thinlens::new(film, camera_to_world, 30.0, 0.0, 0.0001));
//     let integrator = Integrator::Sampling(SamplingIntegrator::AmbientOcclusion(
//         AmbientOcclusionIntegrator::new(),
//     ));

//     let mut scene = Scene::empty(sensor, integrator);

//     // Scene construction //
//     let grey = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(1.0, 1.0, 1.0))));
//     let meshes = TriangleMesh::load_from_obj("data/ajax.obj", grey);

//     for mesh in meshes {
//         let bunny = Arc::new(Shape::TriangleMesh(mesh));
//         scene.add_shape(bunny);
//     }

//     let point_light = Arc::new(Emitter::Point(PointEmitter::new(
//         Color3f::new(3.76e4, 3.76e4, 3.76e4),
//         Point3f::new(-20.0, 40.0, 20.0),
//     )));
//     scene.add_emitter(point_light);

//     scene
// }

// pub fn debug_scene(config: &RenderConfiguration, film: &Film) -> Scene {
//     let mut bvh = BVH::new();

//     let dielectric = Arc::new(Bsdf::Dielectric(Dielectric::new(1.5)));
//     let blue = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.35, 0.75))));
//     let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(7.0, 7.0, 7.0)));

//     let sphere = Arc::new(Shape::Sphere(Sphere::new(
//         Point3f::new(2.0, 1.0, 0.0),
//         1.0,
//         dielectric.clone(),
//     )));
//     bvh.add_shape(sphere);

//     let cube = Arc::new(Shape::Cube(Cube::new(
//         Point3f::new(-2.0, 0.0, 0.0),
//         Point3f::new(-2.0, 1.0, 1.0),
//         dielectric.clone(),
//     )));
//     bvh.add_shape(cube);

//     let susanne = Arc::new(Shape::TriangleMesh(
//         TriangleMesh::load_from_obj("data/susanne.obj", dielectric)
//             .pop()
//             .unwrap(),
//     ));
//     bvh.add_shape(susanne);

//     let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
//         rectangle::Axis::XZ,
//         Point2f::new(-2.0, 2.0),
//         Point2f::new(-2.0, 2.0),
//         4.0,
//         light,
//     )));
//     bvh.add_shape(light);

//     let plane = Arc::new(Shape::Rectangle(Rectangle::new(
//         rectangle::Axis::XZ,
//         Point2f::new(-3.0, 3.0),
//         Point2f::new(-3.0, 3.0),
//         0.0,
//         blue,
//     )));
//     bvh.add_shape(plane);

//     let camera_to_world = Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
//         &Point3f::new(0.0, 4.0, 10.0),
//         &Point3f::new(0.0, 1.0, 0.0),
//         &Vector3f::new(0.0, 1.0, 0.0),
//     ))
//     .inverse();

//     let sensor =
//         Sensor::Thinlens(Thinlens::new(film, camera_to_world, 40.0, 0.0, 10.0).with_time(0.0, 1.0));

//     Scene {
//         bvh,
//         sensor,
//         integrator: Integrator::Sampling(SamplingIntegrator::RaytracerLight(RaytracerLight::new())),
//     }
// }
