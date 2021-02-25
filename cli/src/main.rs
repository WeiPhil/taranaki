use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    base::{logger, UInt},
    film::BLOCK_SIZE,
    parser::TnkiParser,
    renderer::render,
    samplers::SamplerPlugin,
};

use std::{
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering},
        Arc,
    },
    thread, time,
};

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in CLI mode");

    let (scene, film) = TnkiParser::load_scene(&config);

    let should_stop = Arc::new(AtomicBool::new(false));
    let ctrlhandler_should_stop = should_stop.clone();

    ctrlc::set_handler(move || {
        ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
    })
    .unwrap();

    let progress = Arc::new(AtomicUsize::new(0));
    let render_progress = progress.clone();

    // Compute total number of blocks
    let num_blocks_samples = (film.sampling_bounds.extent().fold(1, |acc, val| {
        acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
    }) * scene.sampler.sample_count()) as usize;

    // Spawn the main rendering thread
    std::thread::spawn(move || {
        render(scene, film, config, should_stop, render_progress);
    });

    loop {
        let ten_millis = time::Duration::from_millis(500);

        thread::sleep(ten_millis);

        let processed = progress.load(AtomicOrdering::Relaxed);
        if processed < num_blocks_samples {
            print!(
                "\r{:.2}%",
                100.0 * processed as f32 / num_blocks_samples as f32
            );
        } else {
            break;
        }
    }
}
