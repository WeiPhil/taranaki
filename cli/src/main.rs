use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    base::{
        bitmap::DataFormat,
        logger::{self, error, info, warn},
    },
    renderer::{render, TnkiEvent},
    renderjob::ActiveRenderJob,
};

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

    let render_job = Arc::new(render_job);
    let render_job_clone = render_job.clone();
    // Spawn the main rendering thread
    let handle = std::thread::spawn(move || {
        render(render_job_clone, should_stop, Some(render_progress), None)
    });
    let mut active_render_job = ActiveRenderJob::new(render_job).with_handle(handle);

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
            pb.finish_and_clear();

            let elapsed_time = pb.elapsed().as_secs();
            if elapsed_time > 60 {
                info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
            } else {
                info!("Done in {}s", elapsed_time);
            }

            if let Some(Ok(join_result)) =
                active_render_job.take_handle().map(|handle| handle.join())
            {
                match join_result {
                    Ok(TnkiEvent::RenderSuccess) => info!(
                        "Writting {:?} to disk...",
                        active_render_job.job.output_filename
                    ),
                    Err(TnkiEvent::RenderInterrupted) => warn!(
                        "Writting partial result {:?} to disk...",
                        active_render_job.job.output_filename
                    ),
                    other => error!("Unspecified event handling for {:?}", other),
                }

                let mut bitmap = active_render_job.film().create_bitmap_from_film();
                bitmap.write(
                    &active_render_job.job.output_filename,
                    active_render_job.film().output_format == DataFormat::Auto,
                );

                info!("Done!");
            } else {
                error!("Could not join active render job")
            }

            break;
        }
        thread::sleep(time::Duration::from_millis(500));
    }
}
