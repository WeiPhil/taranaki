use std::fs::File;
use std::io::Error as IOError;
use std::{
    io::{BufWriter, Write},
    rc::Rc,
};

use bsdfs::{diffuse::Lambertian, mirror::Mirror};
use num::Float as math;
use riowir::core::camera::*;
use riowir::core::geometry::sphere::Sphere;
use riowir::core::hittable::{Hittable, HittableList};
use riowir::core::random::*;
use riowir::core::ray::*;
use riowir::core::*;

fn main() {
    let ratio = 16.0 / 9.0;
    let width = 384.0;
    let height = width / ratio;

    let spp = 256;
    render(width as UInt, height as UInt, spp)
}

fn ray_color(ray: &Ray, world: &HittableList, depth: UInt, rng: &mut PCG32) -> Color3f {
    if depth == 0 {
        return Color3f::fill(0.0);
    }

    let intersection = world.ray_intersect(&ray, 1e-5, math::infinity());

    if let Some(rec) = intersection {
        let sample = rng.next();
        // let target = rec.p() + rec.n() + warp::square_to_random_unit_vector(sample);
        let (some_ray, attenuation) = rec.bsdf().scatter(&ray, &rec, sample);

        if let Some(scattered_ray) = some_ray {
            return attenuation * ray_color(&scattered_ray, world, depth - 1, rng);
        } else {
            return Color3f::fill(0.0);
        }
    }

    let dir = ray.dir().normalized();
    let t = 0.5 * (dir.y() + 1.0);
    (1.0 - t) * Color3f::fill(1.0) + t * Color3f::from(&[0.5, 0.7, 1.0])
}

fn render(im_width: UInt, im_height: UInt, spp: UInt) {
    let file = File::create("image.ppm").expect("Problem creating the file");
    // Using a BufWriter is ESSENTIAL, this speeds up the writting process to the file by 10 easilly
    let mut buf = BufWriter::new(file);

    buf.write_all(format!("P3\n{} {}\n255\n", im_width, im_height).as_bytes())
        .unwrap();

    // Scene camera
    let camera = Camera::new();
    // Mutable Random Number Generator
    let mut rng = PCG32::new();
    let max_depth = 20;

    let diffuse_redish = Lambertian::new(Color3f::from(&[0.9, 0.3, 0.1]));
    let diffuse_blueish = Lambertian::new(Color3f::from(&[0.2, 0.7, 0.6]));
    let mirror_goldish = Mirror::new(Color3f::from(&[0.9, 0.6, 0.2]));
    let mirror = Mirror::new(Color3f::fill(0.8));

    let world: HittableList = HittableList(vec![
        Box::new(Sphere::new(
            Vector3f::from(&[0.0, 0.0, -1.0]),
            0.5,
            Rc::new(diffuse_blueish),
        )),
        Box::new(Sphere::new(
            Vector3f::from(&[-1.0, 0.0, -1.0]),
            0.5,
            Rc::new(mirror_goldish),
        )),
        Box::new(Sphere::new(
            Vector3f::from(&[1.0, 0.0, -1.0]),
            0.5,
            Rc::new(mirror),
        )),
        Box::new(Sphere::new(
            Vector3f::from(&[0.0, -100.5, -1.0]),
            100.0,
            Rc::new(diffuse_redish),
        )),
    ]);

    for j in (0..im_height).rev() {
        let processed = (((im_height - j) as Float / im_height as Float) * 100.0) as UInt;
        eprint!("\rRendering... {} %", processed);

        for i in 0..im_width {
            let mut pixel_color = Color3f::fill(0.0);

            let (i, j) = (i as Float, j as Float);
            let (im_width, im_height) = (im_width as Float, im_height as Float);
            (0..spp).for_each(|_| {
                let rand: Vector2f = rng.next();
                let (u, v) = (
                    (i + rand.x()) / (im_width - 1.0),
                    (j + rand.y()) / (im_height - 1.0),
                );

                let ray = camera.get_ray(u, v);
                pixel_color += ray_color(&ray, &world, max_depth, &mut rng);
            });

            write_color(&mut buf, &pixel_color, spp)
                .expect("An error occured while writting to the file");
        }
    }
    eprintln!("\nDone!");
}

fn write_color<W: Write>(
    buf: &mut BufWriter<W>,
    pixel_color: &Color3f,
    spp: UInt,
) -> Result<(), IOError> {
    let scale = 1.0 / spp as Float;
    let mut pixel_color = scale * pixel_color;

    // Apply gamma correction of 2.2 as an approximation
    pixel_color.powf(1.0 / 2.2);

    pixel_color.clamp(0.0, 0.999);
    pixel_color *= 256.0;

    buf.write_all(
        format!(
            "{} {} {}\n",
            *pixel_color.r() as UInt,
            *pixel_color.g() as UInt,
            *pixel_color.b() as UInt
        )
        .as_bytes(),
    )
}
