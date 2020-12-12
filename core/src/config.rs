use std::path::PathBuf;

use crate::utils::UInt;

#[derive(Clone, Debug)]
pub struct RenderConfiguration {
    /// Scene input filename
    pub scene_filename: PathBuf,
    /// Ouput path of the render
    pub output_filename: PathBuf,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// Use progressive rendering
    pub progressive: bool,
    /// Output only the specified pixel if not None (debug)
    pub debug_pixel: Option<(UInt, UInt)>,
}

impl RenderConfiguration {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
        progressive: bool,
        debug_pixel: Option<(UInt, UInt)>,
    ) -> RenderConfiguration {
        RenderConfiguration {
            scene_filename,
            output_filename,
            single_threaded,
            progressive,
            debug_pixel,
        }
    }
}
