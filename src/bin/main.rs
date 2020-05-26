use riowir::*;
use utils::logger;

fn main() {
    logger::init();

    let config = RenderConfiguration::new(384, 216, 1, 50, String::from("image.exr"), true, true);

    render(config);
}
