use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    bbox::Bbox2u, film::Film, filters::RecFilter, utils::logger, utils::vector::Point2u,
};
use taranaki_gui::gui::Gui;

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in GUI mode");

    let film = Film::new(
        Point2u::new(config.im_width, config.im_height),
        Some(Bbox2u::new(
            Point2u::new(0, 0),
            Point2u::new(config.im_width, config.im_height),
        )),
        RecFilter { radius: 4.0 },
        config.output_filename.clone(),
    );

    Gui::run(film, config)
}
