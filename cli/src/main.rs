use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{parser::TnkiParser, renderer::render, utils::logger};

use std::sync::{
    atomic::{AtomicBool, Ordering as AtomicOrdering},
    Arc,
};

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in CLI mode");

    let (scene, film) = TnkiParser::load_scene(&config.scene_filename);

    let should_stop = Arc::new(AtomicBool::new(false));
    let ctrlhandler_should_stop = should_stop.clone();

    ctrlc::set_handler(move || {
        ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
    })
    .unwrap();

    // render(scene, film, config, should_stop);
}
