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
pub struct Collimated {
    radiance: Texture,
    exponent: Float,
    shape: ShapeKey,
    id: TnkiConfigId,
}

gen_struct_config!(CollimatedConfig for Collimated, {
    #[serde(deserialize_with = "texture_or_illuminant_spectrum")]
    radiance: TextureConfig where "default_radiance" = TextureConfig::from(RgbSpectrum::Illuminant{ rgb : Color3f::repeat(1.0)}),
    exponent: Float where "default_exponent" = 2.0,
    #[serde(skip)]
    shape: ShapeKey where "default_shape" = ShapeKey::default(),
});

impl Collimated {
    /// Create a new area emitter with the given intensity and associated mesh
    pub fn new(mut config: CollimatedConfig) -> Collimated {
        if let TextureConfig::Bitmap(config) = &mut config.radiance {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::IlluminantRgb;
            }
        }

        Collimated {
            radiance: config.radiance.into(),
            shape: config.shape,
            exponent: config.exponent,
            id: config.id,
        }
    }

    fn shape_unchecked<'a, 'b>(&'a self, scene: &'b Scene) -> &'b Shape {
        scene.shape(self.shape.clone())
    }
}

impl EmitterPlugin for Collimated {
    #[allow(unused_variables)]
    fn emitted_radiance(&self, ray: &Ray) -> Spectrum {
        // #[cfg(feature = "rgb")]
        // {
        //     self.radiance.eval_at(&Point2f::origin())
        // }
        // #[cfg(feature = "spectral")]
        // {
        //     self.radiance.eval_at(&Point2f::origin(), &ray.wavelengths)
        // }
        todo!()
    }

    fn eval(&self, emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum {
        // Check that we are not on the backside of the light assuming dir to point to the light
        let cos_theta = -ray.dir.dot(&emit_pos_rec.n);
        if cos_theta > 0.0 {
            let intensity;
            #[cfg(feature = "rgb")]
            {
                intensity = self.radiance.eval_at(&Point2f::origin());
            }
            #[cfg(feature = "spectral")]
            {
                intensity = self.radiance.eval_at(&Point2f::origin(), &ray.wavelengths)
            }
            intensity * cos_theta.powf(self.exponent)
        } else {
            Spectrum::zero()
        }
    }

    /**
     *  When sampling an area light we sample a position on the shape and
     *  converts from Collimated Measure to Solid Angle measure when neeeded.
     */
    fn sample_direct(
        &self,
        rec: &mut DirectLightRecord,
        sample: Vector2f,
        scene: &Scene,
    ) -> Spectrum {
        self.shape_unchecked(scene).sample_direct(rec, sample);

        assert_eq!(rec.measure, Measure::SolidAngle);

        let dir = rec.dir.unwrap();
        let emit_n = rec.emit_pos_rec.as_ref().unwrap().n;

        let cos_theta = -dir.dot(&emit_n);

        // Check that normals on the two surfaces point towards each other (if available) and that the pdf is non-zero
        if rec.pdf != 0.0
            && cos_theta > 0.0
            && rec.ref_n.map_or_else(|| true, |n| dir.dot(&n) > 0.0)
        {
            let intensity;
            #[cfg(feature = "rgb")]
            {
                intensity = self.radiance.eval_at(&Point2f::origin());
            }
            #[cfg(feature = "spectral")]
            {
                intensity = self
                    .radiance
                    .eval_at(&Point2f::origin(), &rec.ref_its.wavelengths);
            }
            intensity * cos_theta.powf(self.exponent) / rec.pdf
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

impl Debug for Collimated {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "CollimatedEmitter [ radiance = {:?}  
            shape = {:?}]",
            self.radiance, &self.shape
        )
    }
}
