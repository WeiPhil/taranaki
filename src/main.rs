use std::fs::File;
use std::io::prelude::*;

use riowir::core::{Vector2f, Vector3f, Vector4f};

fn main() {
    let vec1 = Vector2f::from([0.1, 0.2]);
    let vec2 = Vector2f::from(0.5);
    let vec3 = Vector2f::zero();

    println!("{}\n{}\n{}", vec1, vec2, vec3);

    let vec1 = Vector3f::from([0.1, 0.2, 0.3]);
    let vec2 = Vector3f::from(0.5);
    let vec3 = Vector3f::zero();

    println!("{}\n{}\n{}", vec1, vec2, vec3);

    let vec1 = Vector4f::from([0.1, 0.2, 0.3, 0.4]);
    let vec2 = Vector4f::from(0.5);
    let vec3 = Vector4f::zero();

    println!("{}\n{}\n{}", vec1, vec2, vec3);

    println!("{}", vec1.y());
    println!("{}", vec1 + vec2);

    render_ppm_image(256, 256)
}

fn render_ppm_image(im_width: u32, im_height: u32) {
    let mut file = File::create("image.ppm").expect("Problem creating the file");

    file.write_all(format!("P3\n{} {}\n255\n", im_width, im_height).as_bytes())
        .unwrap();
    for j in (0..im_height).rev() {
        let processed = (((im_height - j) as f64 / im_width as f64) * 100.0) as u32;
        print!("\rRendering... {} %", processed);
        for i in 0..im_width {
            let red = i as f64 / (im_width - 1) as f64;
            let green = j as f64 / (im_height - 1) as f64;
            let blue: f64 = 0.2;

            let (ir, ig, ib) = (
                (255.99 * red) as u64,
                (255.99 * green) as u64,
                (255.99 * blue) as u64,
            );

            file.write_all(format!("{} {} {}\n", ir, ig, ib).as_bytes())
                .unwrap();
        }
    }
    println!("\nDone!");
}
