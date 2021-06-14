use std::fmt::Debug;

use crate::{
    base::configparsing::variants::texture_or_illuminant_spectrum,
    base::records::{DirectLightRecord, Measure, PositionRecord},
    base::Float,
    base::{
        bitmap::DataFormat,
        configparsing::TnkiConfigId,
        ray::Ray,
        spectrum::{rgb::RgbSpectrum, Spectrum, Zero},
        vector::*,
    },
    emitters::EmitterPlugin,
    gen_struct_config,
    scene::{Scene, ShapeKey},
    shapes::{Shape, ShapePlugin},
    textures::Texture,
    textures::TextureConfig,
    textures::TexturePlugin,
};

#[derive(Clone)]
pub struct Area {
    radiance: Texture,
    shape: ShapeKey,
    id: TnkiConfigId,
}

gen_struct_config!(AreaConfig for Area, {
    #[serde(deserialize_with = "texture_or_illuminant_spectrum")]
    radiance: TextureConfig where "default_radiance" = TextureConfig::from(RgbSpectrum::Illuminant{ rgb : Color3f::repeat(1.0)}),
    #[serde(skip)]
    shape: ShapeKey where "default_shape" = ShapeKey::default(),
});

impl Area {
    /// Create a new area emitter with the given intensity and associated mesh
    pub fn new(mut config: AreaConfig) -> Area {
        if let TextureConfig::Bitmap(config) = &mut config.radiance {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::IlluminantRgb;
            }
        }

        Area {
            radiance: config.radiance.into(),
            shape: config.shape,
            id: config.id,
        }
    }

    fn shape_unchecked<'a, 'b>(&'a self, scene: &'b Scene) -> &'b Shape {
        scene.shape(self.shape)
    }
}

impl EmitterPlugin for Area {
    #[allow(unused_variables)]
    fn emitted_radiance(&self, ray: &Ray) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.radiance.eval_at(&Point2f::origin())
        }
        #[cfg(feature = "spectral")]
        {
            self.radiance.eval_at(&Point2f::origin(), &ray.wavelengths)
        }
    }

    fn eval(&self, emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum {
        // Check that we are not on the backside of the light assuming dir to point to the light
        if ray.dir.dot(&emit_pos_rec.n) < 0.0 {
            #[cfg(feature = "rgb")]
            {
                self.radiance.eval_at(&Point2f::origin())
            }
            #[cfg(feature = "spectral")]
            {
                self.radiance.eval_at(&Point2f::origin(), &ray.wavelengths)
            }
        } else {
            Spectrum::zero()
        }
    }

    /**
     *  When sampling an area light we sample a position on the shape and
     *  converts from Area Measure to Solid Angle measure when neeeded.
     */
    fn sample_direct(
        &self,
        rec: &mut DirectLightRecord,
        sample: Vector2f,
        scene: &Scene,
    ) -> Spectrum {
        self.shape_unchecked(scene).sample_direct(rec, sample);

        let dir = rec.dir.unwrap();
        let emit_n = rec.emit_pos_rec.as_ref().unwrap().n;

        assert_eq!(rec.measure, Measure::SolidAngle);

        // Check that normals on the two surfaces point towards each other and that the pdf is non-zero
        if rec.pdf != 0.0
            && dir.dot(&emit_n) < 0.0
            && rec.ref_n.map_or_else(|| true, |n| dir.dot(&n) > 0.0)
        {
            #[cfg(feature = "rgb")]
            {
                self.radiance.eval_at(&Point2f::origin()) / rec.pdf
            }
            #[cfg(feature = "spectral")]
            {
                self.radiance
                    .eval_at(&Point2f::origin(), &rec.ref_its.wavelengths)
                    / rec.pdf
            }
        } else {
            rec.pdf = 0.0;
            Spectrum::zero()
        }
    }

    fn pdf_direct(&self, rec: &DirectLightRecord, scene: &Scene) -> Float {
        let dir = rec.dir.unwrap();
        let emit_n = rec.emit_pos_rec.as_ref().unwrap().n;
        // Check that normals on the two surfaces point towards each other and that the pdf is non-zero
        if dir.dot(&emit_n) < 0.0 && rec.ref_n.map_or_else(|| true, |n| dir.dot(&n) > 0.0) {
            self.shape_unchecked(scene).pdf_direct(rec)
        } else {
            0.0
        }
    }

    fn sample_position(&self, sample: Vector2f, scene: &Scene) -> PositionRecord {
        self.shape_unchecked(scene).sample_position(sample)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord, scene: &Scene) -> Float {
        self.shape_unchecked(scene).pdf_position(pos_sample)
    }

    fn shape<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Shape> {
        Some(scene.shape(self.shape.clone()))
    }

    fn id(&self) -> TnkiConfigId {
        self.id
    }
}

impl Debug for Area {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "AreaEmitter [ radiance = {:?}  
            shape = {:?}]",
            self.radiance, self.shape
        )
    }
}
