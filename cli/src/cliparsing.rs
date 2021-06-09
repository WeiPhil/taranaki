use std::path::PathBuf;

use clap::{App, Arg};

use taranaki_core::renderer::RenderJob;

pub fn parse_command_line() -> RenderJob {
    let matches = App::new("Taranaki")
        .version("0.1.0")
        .about("A physically-based raytracer in Rust")
        .arg(Arg::new("scene_filename").required(true).about("Input scene filename"))
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("FILE")
                .about("Output filename, supported formats are (png/exr/jpg/tiff/gif/ppm) [default: *.exr]")
                .takes_value(true),
        )
        .arg(
            Arg::new("samples_per_progression")
                .short('b')
                .long("samples_per_progression")
                .about("Samples per pixel per block")
                .default_value("16")
        )
        .arg(
            Arg::new("single_threaded")
                .short('t')
                .long("singlethreaded")
                .about("Use only one core?")
        )
        .arg(
            Arg::new("verbosity")
                .short('v')
                .long("verbosity")
                .value_name("LOG_LEVEL")
                .about("Log level (trace,debug,info,warn,error)")
                .default_value("info"),
        ).get_matches();

    // Required set to true, it's safe unwrapping
    let scene_filename = PathBuf::from(matches.value_of("scene_filename").unwrap());

    let single_threaded = matches.occurrences_of("single_threaded") > 0;
    let samples_per_progression = matches.value_of("samples_per_progression").unwrap();
    let samples_per_progression = match samples_per_progression.parse::<usize>() {
        Ok(number) => number,
        Err(parse_error) => {
            panic!("samples_per_progression parsing error : {:?}", parse_error);
        }
    };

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

    let possible_log_levels = ["trace", "debug", "info", "warn", "error"];

    let log_level_str = matches.value_of("verbosity").unwrap();
    let log_level = if possible_log_levels.contains(&log_level_str) {
        log_level_str
    } else {
        panic!("Invalid log level")
    };

    // setting the logger verbosity
    std::env::set_var("TARANAKI_LOG_LEVEL", log_level);

    RenderJob::new(
        scene_filename,
        output_filename,
        single_threaded,
        samples_per_progression,
    )
}
