use std::sync::atomic::Ordering;

use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    base::{
        bitmap::DataFormat,
        logger::{self, error, info, warn},
    },
    renderer::{render, ProgressData, RenderError, RenderSuccess},
    renderjob::ActiveRenderJob,
};

fn main() {
    let render_job = parse_command_line(true).unwrap();

    logger::init();

    if cfg!(feature = "rgb") {
        info!("Running in CLI mode (Rgb)");
    } else {
        info!("Running in CLI mode (Spectral)");
    }

    if !render_job.scene().valid() {
        error!("At least one emitter and shape need to be present in the scene!");
        return;
    }

    let ctrlhandler_should_stop = render_job.clone_should_stop();
    let end_render_stop = render_job.clone_should_stop();

    ctrlc::set_handler(move || {
        ctrlhandler_should_stop.store(true, Ordering::Relaxed);
    })
    .unwrap();

    // Compute total number of blocks
    let num_blocks_samples = render_job.num_blocks_samples();

    let active_render_job = ActiveRenderJob::new(render_job);
    let render_job_clone = active_render_job.job.clone();
    let render_progress_sender = active_render_job.progress_sender().clone();
    // Spawn the main rendering thread
    let handle = std::thread::spawn(move || {
        info!("Rendering... ");
        let result = render(render_job_clone, Some(render_progress_sender));
        end_render_stop.store(true, Ordering::Relaxed);
        result
    });

    let pb = indicatif::ProgressBar::new(num_blocks_samples as u64);
    pb.set_style(
        indicatif::ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{wide_bar:.green}] ETA : {eta} ")
            .progress_chars("#>-"),
    );

    let mut increment;
    let mut last_processed = 0;
    let mut processed = 0;
    loop {
        processed = if let Ok(ProgressData::EndBlock((spp, _))) =
            active_render_job.progress_receiver().recv()
        {
            processed += spp;
            processed
        } else {
            processed
        };
        increment = processed - last_processed;
        last_processed = processed;
        pb.inc(increment as u64);
        if active_render_job.job.should_stop() || processed == num_blocks_samples {
            pb.finish_and_clear();

            let elapsed_time = pb.elapsed().as_secs();
            if elapsed_time > 60 {
                info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
            } else {
                info!("Done in {}s", elapsed_time);
            }

            if let Ok(join_result) = handle.join() {
                match join_result {
                    Ok(RenderSuccess) => info!(
                        "Writting {:?} to disk...",
                        active_render_job.job.output_filename
                    ),
                    Err(RenderError::Interrupted) => warn!(
                        "Writting partial result {:?} to disk...",
                        active_render_job.job.output_filename
                    ),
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
    }
}
