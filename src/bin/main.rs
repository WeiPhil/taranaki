use riowir::*;

fn main() {
    let config =
        RenderConfiguration::new(384, 216, 50, 50, String::from("image.exr"), false, false);

    // render
    render(config);
}
