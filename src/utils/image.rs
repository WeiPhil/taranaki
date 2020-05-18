use crate::utils::{vector::*, Float, UInt};
use std::io::{BufWriter, Error, Write};

pub fn write_pixel<W: Write>(
    buf: &mut BufWriter<W>,
    pixel_color: Color3f,
    spp: UInt,
) -> Result<(), Error> {
    let scale = 1.0 / spp as Float;
    let mut pixel_color = scale * pixel_color;

    // Apply gamma correction of 2.2 as an approximation
    pixel_color
        .iter_mut()
        .for_each(|elem| *elem = na::clamp(elem.powf(1.0 / 2.2), 0.0, 0.999));

    pixel_color = 256.0 * pixel_color;

    buf.write_all(
        format!(
            "{} {} {}\n",
            pixel_color[0] as UInt, pixel_color[1] as UInt, pixel_color[2] as UInt
        )
        .as_bytes(),
    )
}

pub struct Image {
    pub pixels: Vec<Color3f>,
    pub im_height: UInt,
    pub im_widht: UInt,
}
