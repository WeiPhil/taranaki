use std::fs::File;
use std::io::Error as IOError;
use std::{
    io::{BufWriter, Write},
    rc::Rc,
};

use bsdfs::dielectric::Dielectric;
use bsdfs::diffuse::Diffuse;
use bsdfs::roughmirror::RoughMirror;

use riowir::core::camera::*;
use riowir::core::geometry::sphere::Sphere;
use riowir::core::hittable::{Hittable, HittableList};
use riowir::core::random::*;
use riowir::core::ray::*;
use riowir::core::vector::*;
use riowir::core::*;
use riowir::{Float, UInt};

use nalgebra::clamp;
use num::Float as math;

fn main() {
    let ratio = 16.0 / 9.0;
    let width = 1920.0;
    let height = width / ratio;

    let spp = 50;
    render(width as UInt, height as UInt, spp)
}

fn ray_color(mut ray: Ray, world: &HittableList, max_depth: UInt, rng: &mut PCG32) -> Color3f {
    let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
    let mut bounces = 0;

    while let Some(rec) = world.ray_intersect(&ray, 0.001, math::infinity()) {
        if bounces < max_depth {
            let (intersection, attenuation) = rec.bsdf().scatter(&ray, &rec, rng.next());
            if let Some(new_ray) = intersection {
                ray = new_ray;
                throughput.component_mul_assign(&attenuation);
                bounces += 1;
                continue;
            }
        }
        return Vector3f::zeros();
    }

    let unit_direction = ray.dir().normalize();
    let t = 0.5 * (unit_direction[1] + 1.0);
    let envmap_color = (1. - t) * Vector3f::new(1.0, 1.0, 1.0) + t * Vector3f::new(0.5, 0.7, 1.0);
    throughput.component_mul(&envmap_color)
}

fn random_scene(rng: &mut PCG32) -> HittableList {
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

fn render(im_width: UInt, im_height: UInt, spp: UInt) {
    let file = File::create("image.ppm").expect("Problem creating the file");
    // Using a BufWriter is ESSENTIAL, this speeds up the writting process to the file by 10 easilly
    let mut buf = BufWriter::new(file);

    buf.write_all(format!("P3\n{} {}\n255\n", im_width, im_height).as_bytes())
        .unwrap();

    // Scene camera
    let vfov = 20.0;
    let aspect_ratio = im_width as Float / im_height as Float;
    let lookfrom = Vector3f::new(13.0, 2.0, 3.0);
    let lookat = Vector3f::new(0.0, 0.0, 0.0);
    let vup = Vector3f::new(0.0, 1.0, 0.0);
    let aperture = 0.1;
    let dist_to_focus = 10.0;

    let camera = Camera::new(
        lookfrom,
        lookat,
        vup,
        vfov,
        aspect_ratio,
        aperture,
        dist_to_focus,
    );

    // Mutable Random Number Generator
    let mut rng = PCG32::new();
    let max_depth = 50;

    let world = random_scene(&mut rng);

    for j in (0..im_height).rev() {
        let processed = (((im_height - j) as Float / im_height as Float) * 100.0) as UInt;
        eprint!("\rRendering... {} %", processed);

        for i in 0..im_width {
            let mut pixel_color = Color3f::zeros();

            let (i, j) = (i as Float, j as Float);
            let (im_width, im_height) = (im_width as Float, im_height as Float);
            (0..spp).for_each(|_| {
                let (s, t) = (
                    (i + rng.next::<Float>()) / (im_width - 1.0),
                    (j + rng.next::<Float>()) / (im_height - 1.0),
                );

                let ray = camera.get_ray(s, t, rng.next());
                pixel_color = pixel_color + ray_color(ray, &world, max_depth, &mut rng);
            });

            write_color(&mut buf, pixel_color, spp)
                .expect("An error occured while writting to the file");
        }
    }
    eprintln!("\nDone!");
}

fn write_color<W: Write>(
    buf: &mut BufWriter<W>,
    pixel_color: Color3f,
    spp: UInt,
) -> Result<(), IOError> {
    let scale = 1.0 / spp as Float;
    let mut pixel_color = scale * pixel_color;

    // Apply gamma correction of 2.2 as an approximation
    pixel_color
        .iter_mut()
        .for_each(|elem| *elem = clamp(elem.powf(1.0 / 2.2), 0.0, 0.999));

    pixel_color = 256.0 * pixel_color;

    buf.write_all(
        format!(
            "{} {} {}\n",
            pixel_color[0] as UInt, pixel_color[1] as UInt, pixel_color[2] as UInt
        )
        .as_bytes(),
    )
}
