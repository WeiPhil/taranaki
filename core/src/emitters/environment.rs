use std::{fmt::Debug, path::PathBuf};

use warp::HierarchicalWarp;

use crate::{
    base::records::DirectLightRecord,
    base::records::PositionRecord,
    base::Float,
    base::{
        mipmap::Mipmap,
        records::SamplingMeasure,
        transform::{Transform2Config, Transform3, Transform3Config},
        vector::*,
        warp, INV_2PI, INV_PI, PI,
    },
    emitters::EmitterPlugin,
    gen_struct_config,
    scene::{ConfigureWithScene, Scene},
    textures::BitmapTexture,
    textures::{BitmapTextureConfig, TexturePlugin},
};

/**
 *  An environment map emitter represents a spherical radiance distribution
 *  also called Image-Based Lighting (IBL).
 *  The IBL simulates the emitted radiance from an infinite distance for all
 *  incoming direction.
*/
pub struct Environment {
    /// A texture representing the environment map
    env_map: BitmapTexture,
    scene_center: Option<Point3f>,
    scene_radius: Option<Float>,
    hierarchical: HierarchicalWarp,
    _to_world: Transform3,
}

gen_struct_config!(EnvironmentConfig for Environment, {
    filename: PathBuf where "default_filename" = PathBuf::new(),
    to_world: Transform3Config where "default_to_world" = Transform3Config::default(),
    uv_transform: Transform2Config where "default_uv_transform" = Transform2Config::default(),
});

impl Environment {
    /// Create a new area emitter with the given intensity and associated mesh
    pub fn new(config: EnvironmentConfig) -> Environment {
        let env_map = BitmapTexture::new(BitmapTextureConfig::new(
            config.filename,
            config.uv_transform,
        ));

        // Create mipmap for hierarchicalwarp
        info!("Creating a mipmap for the hierarchical sampling..");
        // The hierarchical warp will Convert Bitmap to luminance values and adjust luminance for spherical mapping distortion
        let hierarchical = HierarchicalWarp::new(Mipmap::new(env_map.storage(), true));
        info!("Done!");

        Environment {
            env_map,
            scene_center: None,
            scene_radius: None,
            hierarchical,
            _to_world: config.to_world.into(),
        }
    }
}

impl ConfigureWithScene for Environment {
    fn configure_with_scene(&mut self, scene: &mut Scene) {
        let bbox = scene.bbox().unwrap();
        let center = Point3f::from((bbox.min.coords + bbox.max.coords) * 0.5);
        self.scene_center = Some(center);
        self.scene_radius = Some((bbox.max - center).norm());
    }
}

impl EmitterPlugin for Environment {
    fn emitted_radiance(&self, dir: &Vector3f) -> Color3f {
        // Compute theta and phi in spherical coordinates from
        let theta = (na::clamp(dir.y, -1.0, 1.0)).acos();
        let phi = dir.x.atan2(-dir.z) + PI;
        let v = theta * INV_PI;
        let u = phi * INV_2PI;
        // Note that 2*PI*u -> phi and PI*v -> theta.
        let uv = Point2f::new(u, v);
        self.env_map.eval(&uv)
    }

    fn eval(&self, _emit_pos_rec: &PositionRecord, _dir: &Vector3f) -> Color3f {
        // No position can be created on an environment emitter as it is not tied to a mesh
        // `emitted_radiance` is used instead to evaluate the radiance incoming from a certain
        // direction
        Color3f::zeros()
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, sample: Vector2f) -> Color3f {
        rec.measure = SamplingMeasure::SolidAngle;

        // TODO : compute sample from non-uniform distribution
        let u = sample.y;
        let v = sample.x;
        // eval / pdf
        let eval_emit = self.env_map.eval(&Point2f::new(1.0 - u, v));

        // Compute corresponding spherical coordinates
        let theta = v * PI;
        let phi = u * 2.0 * PI;

        let (sin_theta, cos_theta) = theta.sin_cos();
        let (sin_phi, cos_phi) = phi.sin_cos();

        // Note that world coordinates have y pointing up
        rec.dir = Some(Vector3f::new(
            sin_theta * sin_phi,
            cos_theta,
            sin_theta * cos_phi,
        ));
        rec.dist = Some(self.scene_radius.unwrap());

        // Apply the jacobian of the transformation from the envmap pdf to solid angle measure
        // g(u,v)  = (PI * sample.y, 2*PI * sample.x) = (theta,phi) -> det|J| = 2*PI^2
        // then from spherical to cartesian det|J| = sin_theta
        if sin_theta != 0.0 {
            rec.pdf = 1.0 / (2.0 * PI * PI * sin_theta);
            eval_emit / rec.pdf
        } else {
            rec.pdf = 0.0;
            Color3f::zeros()
        }
    }

    fn pdf_direct(&self, rec: &DirectLightRecord) -> Float {
        let dir = rec.dir.unwrap();
        let theta = (na::clamp(dir.y, -1.0, 1.0)).acos();

        assert_eq!(rec.measure, SamplingMeasure::SolidAngle);
        let sin_theta = theta.sin();
        if sin_theta != 0.0 {
            1.0 / (2.0 * PI * PI * sin_theta)
        } else {
            0.0
        }
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        let dir = warp::square_to_uniform_sphere(sample);

        PositionRecord {
            pos: self.scene_center.unwrap() + dir * self.scene_radius.unwrap(),
            n: -dir,
            pdf: warp::square_to_uniform_sphere_pdf(),
            measure: SamplingMeasure::SolidAngle,
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = warp::square_to_uniform_sphere_pdf();
        pos_sample.measure = SamplingMeasure::SolidAngle;
        pos_sample.pdf
    }

    fn is_environment(&self) -> bool {
        true
    }
}

impl Debug for Environment {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "EnvironmentEmitter [ env_map = {:?} ]", self.env_map,)
    }
}
