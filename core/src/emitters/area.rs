use crate::textures::TextureConfig;
use crate::textures::TexturePlugin;
use crate::utils::parsing::from_texture_or_array;
use std::{
    fmt::Display,
    sync::{Arc, Weak},
};

use crate::{
    emitters::EmitterPlugin,
    gen_struct_config,
    records::EmitterDirectRecord,
    shapes::{Shape, ShapePlugin},
    textures::Texture,
    utils::vector::*,
    utils::Float,
};

#[derive(Debug, Clone)]
pub struct Area {
    radiance: Texture,
    shape: Arc<Shape>,
}

gen_struct_config!(AreaConfig for Area, {
    #[serde(deserialize_with = "from_texture_or_array")]
    radiance: TextureConfig where "default_radiance" = TextureConfig::from(Color3f::new(1.0,1.0,1.0)),
    #[serde(skip)]
    shape: Weak<Shape> where "default_shape" = Weak::new(),
});

impl Area {
    /// Create a new area emitter with the given intensity and associated mesh
    pub fn new(config: AreaConfig) -> Area {
        if let Some(shape) = config.shape.upgrade() {
            Area {
                radiance: config.radiance.into(),
                shape,
            }
        } else {
            panic!("Incomplete AreaConfig : Impossible to create an area emitter without a reference to a shape.")
        }
    }
}

impl EmitterPlugin for Area {
    /**
     *  When sampling an area light we sample a position on the shape and assume
     *  area measure if not specified.
     */
    fn sample_direct(&self, rec: &mut EmitterDirectRecord, sample: Vector2f) -> Color3f {
        self.shape.sample_direct(rec, sample);

        let dir = rec.dir.unwrap();
        let pdf = rec.pdf.unwrap();

        if pdf != 0.0
            && dir.dot(&rec.ref_n.unwrap()) < 0.0
            && dir.dot(&rec.emit_pos_rec.as_ref().unwrap().n) >= 0.0
        {
            self.radiance
                .eval(Point2f::origin(), rec.emit_pos_rec.as_ref().unwrap().pos)
                / pdf
        } else {
            rec.pdf = Some(0.0);
            Color3f::zeros()
        }
    }

    fn eval_direct(&self, rec: &EmitterDirectRecord) -> Color3f {
        let dir = rec.dir.unwrap();
        let emit_pos_rec = rec.emit_pos_rec.as_ref().unwrap();

        // Check that we are not on the backside of the light
        if emit_pos_rec.n.dot(&dir) > 0.0 {
            self.radiance.eval(Point2f::origin(), emit_pos_rec.pos)
        } else {
            Color3f::zeros()
        }
    }

    fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }

    fn shape(&self) -> Option<&Arc<Shape>> {
        Some(&self.shape)
    }
}

impl Display for Area {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "AreaEmitter [ radiance = {}  
            shape = {}]",
            self.radiance, self.shape
        )
    }
}
