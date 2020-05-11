use std::fs::File;
use std::io::prelude::*;
use std::io::Error as IOError;

use riowir::core::ray::*;
use riowir::core::*;

fn main() {
    render(200, 100)
}

fn ray_color(ray: &Ray) -> Color3f {
    let dir = ray.dir().normalized();
    let t = 0.5 * (dir.y() + 1.0);
    Scalar(1.0 - t) * Color3f::from(1.0) + Scalar(t) * Color3f::from([0.5, 0.7, 1.0])
}

fn render(im_width: UInt, im_height: UInt) {
    let mut file = File::create("image.ppm").expect("Problem creating the file");

    file.write_all(format!("P3\n{} {}\n255\n", im_width, im_height).as_bytes())
        .unwrap();

    let origin = Point3f::from([0.0, 0.0, 0.0]);
    let horizontal = Vector3f::from([4.0, 0.0, 0.0]);
    let vertical = Vector3f::from([0.0, 2.25, 0.0]);

    let lower_left_corner = &origin
        - &horizontal / Scalar(2.0)
        - &vertical / Scalar(2.0)
        - Vector3f::from([0.0, 0.0, 1.0]);

    for j in (0..im_height).rev() {
        let processed = (((im_height - j) as Float / im_height as Float) * 100.0) as UInt;
        print!("\rRendering... {} %", processed);
        for i in 0..im_width {
            let (u, v) = (
                i as Float / (im_width - 1) as Float,
                j as Float / (im_height - 1) as Float,
            );
            let ray = Ray::new(
                origin.clone(),
                &lower_left_corner + Scalar(u) * &horizontal + Scalar(v) * &vertical,
            );
            let pixel_color = ray_color(&ray);
            write_color(&mut file, &pixel_color)
                .expect("An error occured while writting to the file");
        }
    }
    println!("\nDone!");
}

fn write_color(file: &mut File, color: &Color3f) -> Result<(), IOError> {
    file.write_all(
        format!(
            "{} {} {}\n",
            (255.999 as Float * color.r()) as UInt,
            (255.999 as Float * color.g()) as UInt,
            (255.999 as Float * color.b()) as UInt
        )
        .as_bytes(),
    )
}
