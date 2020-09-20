use riowir::*;
use utils::logger;

fn main() {
    logger::init();

    let config =
        // RenderConfiguration::new(384, 216, 1024, 50, String::from("image.png"), false, true);
    RenderConfiguration::new(300, 300, 10000, 50, String::from("final_scene_riowir_two.exr"), false, true);

    render(config);
}
