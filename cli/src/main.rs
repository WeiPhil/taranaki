use log::info;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{base::logger, renderer::render};

use std::{
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering},
        Arc,
    },
    thread, time,
};

fn main() {
    let render_job = parse_command_line(true).unwrap();

    logger::init();

    info!("Running in CLI mode");

    let should_stop = Arc::new(AtomicBool::new(false));
    let should_stop_main = should_stop.clone();
    let ctrlhandler_should_stop = should_stop.clone();

    ctrlc::set_handler(move || {
        ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
    })
    .unwrap();

    let progress = Arc::new(AtomicUsize::new(0));
    let render_progress = progress.clone();

    // Compute total number of blocks
    let num_blocks_samples = render_job.num_blocks_samples();

    // Spawn the main rendering thread
    let handle = std::thread::spawn(move || {
        render(
            Arc::new(render_job),
            should_stop,
            Some(render_progress),
            None,
        );
    });

    let pb = indicatif::ProgressBar::new(num_blocks_samples as u64);
    pb.set_style(
        indicatif::ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{wide_bar:.green}] ETA : {eta} ")
            .progress_chars("#>-"),
    );

    let mut increment;
    let mut last_processed = 0;
    loop {
        let processed = progress.load(AtomicOrdering::Relaxed);
        increment = processed - last_processed;
        last_processed = processed;
        pb.inc(increment as u64);
        if should_stop_main.load(AtomicOrdering::Relaxed) || processed == num_blocks_samples {
            handle.join().unwrap();
            println!("");
            break;
        }
        thread::sleep(time::Duration::from_millis(500));
    }
}
