use std::path::PathBuf;

use clap::{App, Arg};

use taranaki_core::{renderer::RenderConfiguration, utils::UInt};

pub fn parse_command_line() -> RenderConfiguration {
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
        ).arg(
            Arg::new("debugx")
                .short('x')
                .long("debugx")
                .about("Debug pixel x value")
                .default_value("-1")
                .takes_value(true),
        ).arg(
            Arg::new("debugy")
                .short('y')
                .long("debugY")
                .about("Debug pixel y value")
                .default_value("-1")
                .takes_value(true),
        ) 
        .arg(
            Arg::new("batch")
                .short('b')
                .long("batch")
                .about("Batch rendering? (instead of progressive)")
        )
        .arg(
            Arg::new("singlethreaded")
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

    let singlethreaded: bool = matches.occurrences_of("singlethreaded") > 0;
    let batched: bool = matches.occurrences_of("batch") > 0;

    // Both x and y debug pixels need to be specified to be a valid position
    let debug_pixel: Option<(UInt, UInt)> = if matches.occurrences_of("debugx") > 0
        && matches.occurrences_of("debugy") > 0
    {
        let debugx_string = matches.value_of("debugx").unwrap();
        match debugx_string.parse::<UInt>() {
            Ok(x) => {
                let debugy_string = matches.value_of("debugy").unwrap();
                match debugy_string.parse::<UInt>() {
                Ok(y) => {
                    // Out of bounds exceptions are handled in renderer.rs
                    Some((x,y))
                },
                Err(_) => panic!("debugy : \"{}\" is not a valid unsigned integer (make sure you specified both x and y)", debugy_string)
            }
            }
            Err(_) => panic!(
                "debugx : \"{}\" is not a valid unsigned integer",
                debugx_string
            ),
        }
    } else if matches.occurrences_of("debugx") > 1 || matches.occurrences_of("debugy") > 1 {
        panic!("You must specify both debugx and debugy for pixel debugging")
    } else {
        None
    };

    let output_filename: PathBuf = match matches.value_of("output") {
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

    // RenderConfiguration::new(384, 216, 1024, 50, String::from("image.png"), false, true);
    RenderConfiguration::new(
        scene_filename,
        output_filename,
        singlethreaded || debug_pixel != None,
        !batched && debug_pixel == None,
        debug_pixel,
    )
}
