pub mod cliparsing;

use std::sync::atomic::Ordering;

use crate::cliparsing::parse_command_line;
use taranaki_core::{
    base::{
        bitmap::DataFormat,
        logger::{self, error, info, warn},
    },
    renderjob::{ActiveRenderJob, ProgressReport, RenderError, RenderSuccess},
};

pub fn run() {
    let Some(render_job) = parse_command_line(true) else {
        eprintln!("Error: an input scene filename is required.");
        std::process::exit(1);
    };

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

    let ctrlhandler_interupted = render_job.clone_interrupted();

    ctrlc::set_handler(move || {
        ctrlhandler_interupted.store(true, Ordering::Relaxed);
    })
    .expect("Failed to register Ctrl-C handler");

    let active_render_job = ActiveRenderJob::new(render_job);
    let (render_job_spawned, render_progress_sender) = active_render_job.spawn_render_job();

    // Spawn the main rendering thread
    let handle = std::thread::spawn(move || {
        info!("Rendering... ");
        render_job_spawned.render(render_progress_sender)
    });

    let pb = indicatif::ProgressBar::new(10000);
    pb.set_style(
        indicatif::ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{wide_bar:.green}] ETA : {eta} ")
            .unwrap()
            .progress_chars("#>-"),
    );

    let mut render_done = false;
    loop {
        match active_render_job.progress_receiver().recv() {
            Ok(ProgressReport::EndBlock((progress, _))) => {
                pb.inc((progress * 10000.0) as u64);
            }
            Ok(ProgressReport::RenderEnd) => {
                render_done = true;
            }
            _ => (),
        }

        if active_render_job.interrupted() || render_done {
            pb.finish_and_clear();

            let elapsed_time = pb.elapsed().as_secs();
            let seconds = elapsed_time % 60;
            let minutes = (elapsed_time / 60) % 60;
            let hours = (elapsed_time / 60) / 60;
            if elapsed_time > 3600 {
                info!("✅ Rendered in {}h {}m {}s", hours, minutes, seconds);
            } else if elapsed_time > 60 {
                info!("✅ Rendered in {}m {}s", minutes, seconds);
            } else {
                info!("✅ Rendered in {}s", seconds);
            }

            if let Ok(join_result) = handle.join() {
                match join_result {
                    Ok(RenderSuccess) => info!(
                        "Writing {:?} to disk...",
                        active_render_job.output_filename()
                    ),
                    Err(RenderError::Interrupted) => warn!(
                        "Writing partial result {:?} to disk...",
                        active_render_job.output_filename()
                    ),
                }

                let mut bitmap = active_render_job.film().create_bitmap_from_film();
                bitmap.write(
                    active_render_job.output_filename(),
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
