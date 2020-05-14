use std::fs::File;
use std::io::Error as IOError;

use riowir::core::ray::*;
use riowir::core::*;

use num::Float as math;

use std::io::{BufWriter, Write};

fn main() {
    let ratio = 16.0 / 9.0;
    let width = 1024.0;
    render(width as UInt, (width / ratio) as UInt)
}

fn hit_sphere(center: &Point3f, radius: Float, ray: &Ray) -> Float {
    let oc = ray.origin() - center;
    let a = ray.dir().dot(&ray.dir());
    // introducing 2h = b for optimization
    let half_b = oc.dot(&ray.dir());
    let c = oc.dot(&oc) - radius * radius;
    let delta = half_b * half_b - a * c;
    if delta < 0.0 {
        -1.0
    } else {
        (-half_b - math::sqrt(delta)) / a
    }
}

fn ray_color(ray: &Ray) -> Color3f {
    let sphere_center = &Vector3f::from(&[0.0, 0.0, -1.0]);
    let t = hit_sphere(&sphere_center, 0.5, &ray);
    if t > 0.0 {
        let sph_normal = (ray.at(t) - sphere_center).normalized();
        // calculate normal color given unit normal [-1,1] -> [0,1]
        return Color3f::from(&[
            sph_normal.x() + 1.0,
            sph_normal.y() + 1.0,
            sph_normal.z() + 1.0,
        ]) * 0.5;
    }
    let dir = ray.dir().normalized();
    let t = 0.5 * (dir.y() + 1.0);
    (1.0 - t) * Color3f::fill(1.0) + t * Color3f::from(&[0.5, 0.7, 1.0])
}

fn render(im_width: UInt, im_height: UInt) {
    let file = File::create("image.ppm").expect("Problem creating the file");
    // Using a BufWriter is ESSENTIAL, this speeds up the writting process to the file by 10 easilly
    let mut buf = BufWriter::new(file);

    buf.write_all(format!("P3\n{} {}\n255\n", im_width, im_height).as_bytes())
        .unwrap();

    let origin = Point3f::from(&[0.0, 0.0, 0.0]);
    let horizontal = Vector3f::from(&[4.0, 0.0, 0.0]);
    let vertical = Vector3f::from(&[0.0, 2.25, 0.0]);

    let lower_left_corner =
        &origin - &horizontal / 2.0 - &vertical / 2.0 - Vector3f::from(&[0.0, 0.0, 1.0]);

    for j in (0..im_height).rev() {
        let processed = (((im_height - j) as Float / im_height as Float) * 100.0) as UInt;
        eprint!("\rRendering... {} %", processed);
        for i in 0..im_width {
            let (u, v) = (
                i as Float / (im_width - 1) as Float,
                j as Float / (im_height - 1) as Float,
            );
            let ray = Ray::new(
                origin.clone(),
                &lower_left_corner + u * &horizontal + v * &vertical,
            );
            let pixel_color = ray_color(&ray);
            write_color(&mut buf, &pixel_color)
                .expect("An error occured while writting to the file");
        }
    }
    eprintln!("\nDone!");
}

fn write_color<W: Write>(buf: &mut BufWriter<W>, color: &Color3f) -> Result<(), IOError> {
    buf.write_all(
        format!(
            "{} {} {}\n",
            (255.999 as Float * color.r()) as UInt,
            (255.999 as Float * color.g()) as UInt,
            (255.999 as Float * color.b()) as UInt
        )
        .as_bytes(),
    )
}
