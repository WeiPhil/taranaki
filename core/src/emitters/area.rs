use crate::textures::TextureConfig;
use crate::textures::TexturePlugin;
use crate::utils::parsing::from_texture_or_array;
use std::{
    fmt::Display,
    sync::{Arc, Weak},
};

use crate::{
    emitters::EmitterPlugin, gen_struct_config, records::EmitterDirectRecord, shapes::Shape,
    textures::Texture, utils::vector::*, utils::Float,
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
    fn sample_direct(
        &self,
        _emit_direct_rec: &mut EmitterDirectRecord,
        _sample: Vector2f,
    ) -> (Color3f, Float) {
        todo!()
    }

    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        if let Some(dir) = emit_direct_rec.dir {
            if let Some(emit_sample) = &emit_direct_rec.emitter_sample {
                if emit_sample.n.dot(&dir) > 0.0 {
                    return self.radiance.eval(Point2f::origin(), emit_sample.pos);
                } else {
                    return Color3f::zeros();
                }
            } else {
                panic!("emitter_sample is None")
            }
        } else {
            panic!("dir is None")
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
            "ConstantEmitter [ radiance = {} ]",
            //shape = {}]",
            self.radiance, //self.shape
        )
    }
}
