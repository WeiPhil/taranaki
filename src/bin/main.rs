use riowir::{render, RenderConfiguration};

fn main() {
    let config = RenderConfiguration::new(384, 216, 50, 50, String::from("image.ppm"));
    render(config);
}
