use clap::{App, Arg};

use crate::RenderConfiguration;

use crate::utils::UInt;

pub fn parse_command_line() -> RenderConfiguration {
    let matches = App::new("Taranaki")
        .version("0.1.0")
        .about("A physically-based raytracer in Rust")
        .arg(
            Arg::new("scene")
                .short('S')
                .long("scene")
                .value_name("SCENE_NAME")
                .about("The scene to render (simple_scene, random_scene, random_moving_scene, random_scene_with_lights, rectangle_light_scene, cornell_box, cornell_box_smoke, final_scene_taranaki_two")
                .default_value("simple_scene")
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
        )
        .arg(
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
        )
        .get_matches();

    let singlethreaded: bool = matches.occurrences_of("singlethreaded") > 0;
    let batched: bool = matches.occurrences_of("batch") > 0;

    let spp_string = matches.value_of("spp").unwrap();
    let spp: UInt = match spp_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!("{} is not a valid unsigned integer", spp_string),
    };

    let depth_string = matches.value_of("depth").unwrap();
    let depth: UInt = match depth_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!("{} is not a valid unsigned integer", depth_string),
    };

    let width_string = matches.value_of("width").unwrap();
    let width: UInt = match width_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!("{} is not a valid unsigned integer", width_string),
    };

    let height_string = matches.value_of("height").unwrap();
    let height: UInt = match height_string.parse::<UInt>() {
        Ok(num) => num,
        Err(_) => panic!("{} is not a valid unsigned integer", height_string),
    };

    let possible_scenes = [
        "simple_scene",
        "random_scene",
        "random_moving_scene",
        "random_scene_with_lights",
        "rectangle_light_scene",
        "cornell_box",
        "cornell_box_smoke",
        "final_scene_taranaki_two",
    ];

    let scene_name = match matches.value_of("scene").unwrap() {
        name => {
            if possible_scenes.contains(&name) {
                String::from(name)
            } else {
                panic!("Invalid scene name \"{}\" specified", name)
            }
        }
    };

    let output_filename: String = match matches.value_of("output") {
        Some(output_filename) => String::from(output_filename),
        None => scene_name.clone() + ".exr",
    };

    let possible_log_levels = ["trace", "debug", "info", "warn", "error"];

    let log_level = match matches.value_of("verbosity").unwrap() {
        level => {
            if possible_log_levels.contains(&level) {
                level
            } else {
                panic!("Invalid log level")
            }
        }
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
        singlethreaded,
        !batched,
    )
}
