use crate::utils::{Float, UInt};

#[derive(Clone)]
pub struct RenderConfiguration {
    /// Rendered image width
    pub im_width: UInt,
    /// Rendered image height
    pub im_height: UInt,
    /// Rendered image aspect_ratio (im_width/im_height)
    pub aspect_ratio: Float,
    /// Samples per pixels
    pub spp: UInt,
    /// Maximum number of bounces before terminating a path
    pub max_depth: UInt,
    /// Scene name
    pub scene_name: String,
    /// Ouput path of the render
    pub output_filename: String,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// Use progressive rendering
    pub progressive: bool,
    /// Output only the specified pixel if not None (debug)
    pub debug_pixel: Option<(UInt, UInt)>,
    /// Run in gui mode
    pub gui_mode: bool,
}

impl RenderConfiguration {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        im_width: UInt,
        im_height: UInt,
        spp: UInt,
        max_depth: UInt,
        scene_name: String,
        output_filename: String,
        single_threaded: bool,
        progressive: bool,
        debug_pixel: Option<(UInt, UInt)>,
        gui_mode: bool,
    ) -> RenderConfiguration {
        RenderConfiguration {
            im_width,
            im_height,
            aspect_ratio: im_width as Float / im_height as Float,
            spp,
            max_depth,
            scene_name,
            output_filename,
            single_threaded,
            progressive,
            debug_pixel,
            gui_mode,
        }
    }
}
