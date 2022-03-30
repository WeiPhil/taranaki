use std::path::PathBuf;

use clap::{Arg, Command};

use taranaki_core::renderjob::RenderJob;

pub fn parse_command_line(scene_required: bool) -> Option<RenderJob> {
    let matches = Command::new("Taranaki")
        .version("0.1.0")
        .about("A physically-based raytracer in Rust")
        .arg(Arg::new("scene_filename").required(scene_required).help("Input scene filename"))
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("FILE")
                .help("Output filename, supported formats are (png/exr/jpg/tiff/gif/ppm) [default: *.exr]")
                .takes_value(true),
        )
        .arg(
            Arg::new("single_threaded")
                .short('t')
                .long("singlethreaded")
                .help("Use only one core?")
        )
        .arg(
            Arg::new("verbosity")
                .short('v')
                .long("verbosity")
                .value_name("LOG_LEVEL")
                .help("Override Log level (trace,debug,info,warn,error)")
                .default_value("info"),
        ).get_matches();

    // We don't return an error as the required scene argument has to be set by the caller
    let scene_filename = if let Some(scene_string) = matches.value_of("scene_filename") {
        PathBuf::from(scene_string)
    } else {
        return None;
    };

    let single_threaded = matches.occurrences_of("single_threaded") > 0;

    let output_filename = match matches.value_of("output") {
        Some(output_filename) => {
            let mut output_filename = PathBuf::from(output_filename);
            match output_filename.extension() {
                Some(_) => output_filename,
                None => {
                    output_filename.set_extension("exr");
                    output_filename
                }
            }
        }
        None => {
            let mut output_filename = scene_filename.clone();
            output_filename.set_extension("exr");
            output_filename
        }
    };

    let log_levels = ["trace", "debug", "info", "warn", "error"];

    let log_level_str = matches.value_of("verbosity").unwrap();
    if log_levels.contains(&log_level_str) {
        if log_level_str != "info" {
            // setting the logger verbosity if not the default one
            std::env::set_var("TNKI_LOG", log_level_str);
        }
        log_level_str
    } else {
        panic!("Invalid log level")
    };

    Some(RenderJob::new(
        scene_filename,
        output_filename,
        single_threaded,
    ))
}
