use std::sync::Arc;

use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    bbox::Bbox2u,
    film::Film,
    filters::{gaussian::Gaussian, RecFilter},
    renderer::render,
    utils::logger,
    utils::vector::Point2u,
    utils::vector::Vector2u,
};

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in CLI mode");

    let film = Film::new(
        Vector2u::new(config.im_width, config.im_height),
        Some(Bbox2u::new(
            Point2u::new(0, 0),
            Point2u::new(config.im_width, config.im_height),
        )),
        RecFilter::Gaussian(Gaussian::default()),
        config.output_filename.clone(),
    );

    render(Arc::new(film), config);
}
