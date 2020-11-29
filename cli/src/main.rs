use log::{debug, info};
use taranaki_cli::{cliparsing::parse_command_line, clirenderer::render};
use taranaki_core::utils::logger;

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in CLI mode");

    debug!(
        "Command line settings: spp {} , scene_name {} , output_filename {} , depth {}, width {}, height {}, single_threaded? {}, progressive? {}",
        config.spp, config.scene_name, config.output_filename, config.max_depth, config.im_width, config.im_height, config.single_threaded, config.progressive
    );

    render(config, None);
}
