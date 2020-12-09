use clap::{App, Arg};

use taranaki_core::{config::RenderConfiguration, utils::UInt};

pub fn parse_command_line() -> RenderConfiguration {
    let possible_scenes = [
        "ajax_simple",
        "ajax_ao",
        "debug_scene",
        "bunny_scene",
        "susanne_sss",
        "susanne_instances",
        "cornell_box",
        "cornell_box_smoke",
        "riowir_first_weekend",
        "riowir_second_weekend_moving",
        "riowir_second_weekend_lights",
        "riowir_second_weekend_final",
    ];

    let matches = App::new("Taranaki")
        .version("0.1.0")
        .about("A physically-based raytracer in Rust")
        .arg(
            Arg::new("scene")
                .short('S')
                .long("scene")
                .value_name("SCENE_NAME")
                .about(format!("The scene to render ({})",possible_scenes.join(", ")).as_str())
                .default_value("cornell_box")
                .takes_value(true),
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("FILE")
                .about("Output filename, supported formats are (png/exr/jpg/tiff/gif/ppm) [default: *.exr]")
                .takes_value(true),
        ).arg(
            Arg::new("spp")
                .short('s')
                .long("spp")
                .value_name("num")
                .about("Define number of samples per pixels")
                .default_value("128")
                .takes_value(true),
        )
        .arg(
            Arg::new("width")
                .short('W')
                .long("width")
                .about("Image width")
                .default_value("256")
                .takes_value(true),
        ).arg(
            Arg::new("height")
                .short('H')
                .long("height")
                .about("Image height")
                .default_value("256")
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
        ).arg(
            Arg::new("depth")
                .short('d')
                .long("depth")
                .about("Path depth")
                .default_value("50")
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
        ).arg(
            Arg::new("gui")
                .short('g')
                .long("gui")
                .about("Use the gui mode")
        )
        .get_matches();

    let singlethreaded: bool = matches.occurrences_of("singlethreaded") > 0;
    let batched: bool = matches.occurrences_of("batch") > 0;
    let gui_mode: bool = matches.occurrences_of("gui") > 0;

    let spp_string = matches.value_of("spp").unwrap();
    let spp: UInt = match spp_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!("spp : \"{}\" is not a valid unsigned integer", spp_string),
    };

    let depth_string = matches.value_of("depth").unwrap();
    let depth: UInt = match depth_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!(
            "depth : \"{}\" is not a valid unsigned integer",
            depth_string
        ),
    };

    let width_string = matches.value_of("width").unwrap();
    let width: UInt = match width_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!(
            "width : \"{}\" is not a valid unsigned integer",
            width_string
        ),
    };

    let height_string = matches.value_of("height").unwrap();
    let height: UInt = match height_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!(
            "height : \"{}\" is not a valid unsigned integer",
            height_string
        ),
    };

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

    let scene_name_str = matches.value_of("scene").unwrap();
    let scene_name = if possible_scenes.contains(&scene_name_str) {
        String::from(scene_name_str)
    } else {
        panic!("Invalid scene name \"{}\" specified", scene_name_str)
    };

    let output_filename: String = match matches.value_of("output") {
        Some(output_filename) => String::from(output_filename),
        None => scene_name.clone() + ".exr",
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
        width,
        height,
        spp,
        depth,
        scene_name,
        output_filename,
        singlethreaded || debug_pixel != None,
        !batched && debug_pixel == None,
        debug_pixel,
        gui_mode,
    )
}
