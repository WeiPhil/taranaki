use riowir::*;
use utils::logger;

fn main() {
    logger::init();

    let config =
        RenderConfiguration::new(384, 216, 1024, 50, String::from("image.png"), false, true);

    render(config);
}
