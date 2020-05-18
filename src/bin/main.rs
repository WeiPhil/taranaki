use riowir::core::sensors::Thinlens;
use riowir::utils::vector::Vector3f;
use riowir::*;

fn main() {
    let config = RenderConfiguration::new(384, 216, 50, 50, String::from("image.ppm"));

    // Camera setup
    let camera = Thinlens::new(
        Vector3f::new(13.0, 2.0, 3.0),
        Vector3f::new(0.0, 0.0, 0.0),
        Vector3f::new(0.0, 1.0, 0.0),
        20.0,
        config.ratio,
        0.1,
        10.0,
    );

    // render
    render(config, camera);
}
