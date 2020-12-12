use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{parser::TnkiParser, utils::logger};
use taranaki_gui::gui::Gui;

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in GUI mode");

    let (scene, film) = TnkiParser::load_scene(&config.scene_filename);

    Gui::run(scene, film, config)
}
