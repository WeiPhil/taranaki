use riowir::*;
use utils::logger;

fn main() {
    logger::init();

    let config =
        // RenderConfiguration::new(384, 216, 1024, 50, String::from("image.png"), false, true);
    RenderConfiguration::new(300, 300, 1024, 50, String::from("cornel_box.exr"), false, true);

    render(config);
}
