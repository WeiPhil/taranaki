use std::fs::File;
use std::io::prelude::*;
use std::io::Error as IOError;

use riowir::core::ray::*;
use riowir::core::*;

fn main() {
    let o = Point3f::from([0.0, 0.0, 0.0]);
    let dir = Vector3f::from([10.0, 23.0, 15.0]).normalized();
    let ray = Ray::new(o, dir);

    println!("{} {}", ray.at(10.0), ray.at(10.0).norm());

    render_ppm_image(256, 256)
}

fn render_ppm_image(im_width: UInt, im_height: UInt) {
    let mut file = File::create("image.ppm").expect("Problem creating the file");

    file.write_all(format!("P3\n{} {}\n255\n", im_width, im_height).as_bytes())
        .unwrap();
    for j in (0..im_height).rev() {
        let processed = (((im_height - j) as Float / im_width as Float) * 100.0) as UInt;
        print!("\rRendering... {} %", processed);
        for i in 0..im_width {
            let color = Color3f::new(
                i as Float / (im_width - 1) as Float,
                j as Float / (im_height - 1) as Float,
                0.2,
            );
            write_color(&mut file, &color).expect("An error occured while writting to the file");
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
