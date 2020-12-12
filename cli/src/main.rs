use std::sync::Arc;

use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{parser::TnkiParser, renderer::render, utils::logger};

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in CLI mode");

    let (scene, film) = TnkiParser::load_scene(&config.scene_filename);

    render(scene, Arc::new(film), config);
}
