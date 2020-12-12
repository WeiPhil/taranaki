use crate::{
    bbox::Bbox2u,
    bsdfs::{Bsdf, Dielectric, Diffuse},
    emitters::{AreaEmitter, ConstantEmitter, Emitter, PointEmitter},
    filters::mean::Mean,
    integrators::{
        ao::AmbientOcclusionIntegrator, normal::NormalIntegrator, pathbsdf::PathBsdfIntegrator,
        simple::SimpleIntegrator, Integrator, SamplingIntegrator,
    },
    samplers::{Independent, Sampler},
    shapes::{Cube, Shape, Sphere, TriangleMesh},
    textures::{BitmapTexture, ConstantTexture},
    utils::{
        parsing::*,
        vector::{Color3f, Matrix4f, Point3f, Vector3f},
        UInt,
    },
};
use crate::{film::Film, scene::Scene};
use crate::{
    filters::{gaussian::Gaussian, RecFilter},
    textures::Texture,
    utils::vector::{Point2u, Vector2u},
};
use crate::{sensors::Sensor, utils::Float};
use crate::{
    sensors::{Perspective, Thinlens},
    utils::vector::Transform3f,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Arc};

pub struct TnkiParser;

#[derive(Deserialize, Serialize, Debug)]
struct FilmConfig {
    height: UInt,
    width: UInt,
}

#[derive(Deserialize, Serialize, Debug)]
struct SceneConfig {
    name: String,
    sampler: SamplerConfig,
    integrator: IntegratorConfig,
    sensor: SensorConfig,
    shape: Vec<ShapeConfig>,
    emitter: Option<Vec<EmitterConfig>>,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum SamplerConfig {
    #[serde(rename = "independent")]
    Independent(IndependentConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct IndependentConfig {
    sample_count: UInt,
    seed: Option<u64>,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum IntegratorConfig {
    #[serde(rename = "ao")]
    Ao(AoConfig),
    #[serde(rename = "simple")]
    Simple(SimpleConfig),
    #[serde(rename = "normal")]
    Normal(NormalConfig),
    #[serde(rename = "path_bsdf")]
    PathBsdf(PathBsdfConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct AoConfig;

#[derive(Deserialize, Serialize, Debug)]
struct SimpleConfig;

#[derive(Deserialize, Serialize, Debug)]
struct NormalConfig;

#[derive(Deserialize, Serialize, Debug)]
struct PathBsdfConfig {
    #[serde(default = "max_depth_default")]
    max_depth: UInt,
}

fn max_depth_default() -> UInt {
    5
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum SensorConfig {
    #[serde(rename = "perspective")]
    Perspective(PerspectiveConfig),
    #[serde(rename = "thinlens")]
    Thinlens(ThinlensConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct PerspectiveConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: Vec<TransformConfig>,
    fov: Float,
}

#[derive(Deserialize, Serialize, Debug)]
struct ThinlensConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: Vec<TransformConfig>,
    fov: Float,
    aperture: Float,
    focus_dist: Float,
    shutter_start: Float,
    shutter_end: Float,
}

// #[serde(default = "path_to_function")]

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum RecFilterConfig {
    #[serde(rename = "gaussian")]
    Gaussian(GaussianConfig),
    #[serde(rename = "mean")]
    Mean(MeanConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct GaussianConfig {
    radius: Float,
    std_dev: Float,
}

#[derive(Deserialize, Serialize, Debug)]
struct MeanConfig {
    radius: Float,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum BsdfConfig {
    #[serde(rename = "diffuse")]
    Diffuse(DiffuseConfig),
    #[serde(rename = "dielectric")]
    Dieletric(DielectricConfig),
}

#[derive(Deserialize, Serialize, Debug)]
enum TextureConfig {
    #[serde(rename = "bitmap")]
    Bitmap(String),
    #[serde(rename = "constant")]
    Constant(Color3f),
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum ShapeConfig {
    #[serde(rename = "sphere")]
    SphereConfig(SphereConfig),
    #[serde(rename = "cube")]
    CubeConfig(CubeConfig),
    #[serde(rename = "obj")]
    ObjMeshConfig(ObjMeshConfig),
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum EmitterConfig {
    #[serde(rename = "area")]
    Area(AreaConfig),
    #[serde(rename = "point")]
    Point(PointConfig),
    #[serde(rename = "constant")]
    ConstantConfig(ConstantConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct AreaConfig {
    radiance: Color3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct PointConfig {
    intensity: Color3f,
    position: Point3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct ConstantConfig {
    radiance: Color3f,
}

#[derive(Deserialize, Serialize, Debug)]
enum TransformConfig {
    #[serde(rename = "matrix")]
    #[serde(deserialize_with = "from_row_vectors")]
    Matrix(Matrix4f),
    #[serde(rename = "scale")]
    Scale(Vector3f),
    #[serde(rename = "translate")]
    Translate(Vector3f),
    #[serde(rename = "lookat")]
    Lookat(Lookat),
}

#[derive(Deserialize, Serialize, Debug)]
struct Lookat {
    origin: Point3f,
    target: Point3f,
    up: Vector3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct SphereConfig {
    center: Point3f,
    radius: Float,
    bsdf: BsdfConfig,
    instances: Option<Vec<TransformConfig>>,
}

#[derive(Deserialize, Serialize, Debug)]
struct ObjMeshConfig {
    filename: String,
    bsdf: BsdfConfig,
    instances: Option<Vec<TransformConfig>>,
}
#[derive(Deserialize, Serialize, Debug)]
struct CubeConfig {
    min: Point3f,
    max: Point3f,
    bsdf: BsdfConfig,
    instance: Option<Vec<TransformConfig>>,
}

#[derive(Deserialize, Serialize, Debug)]
struct DiffuseConfig {
    albedo: TextureConfig,
}
#[derive(Deserialize, Serialize, Debug)]
struct DielectricConfig {
    eta: Float,
}

impl TnkiParser {
    pub fn load_scene(filename: &PathBuf) -> (Scene, Film) {
        info!("Loading scene file {:?}..", filename.file_name().unwrap());

        let toml_string =
            fs::read_to_string(filename).expect("The specified scene file couldn't be loaded!");

        let config: SceneConfig = toml::from_str(&toml_string).unwrap();

        debug!("{:#?}", config);

        let film: Film;

        let sensor: Sensor;

        let rec_filter: RecFilter;

        match config.sensor {
            SensorConfig::Perspective(perspective) => {
                match perspective.filter {
                    RecFilterConfig::Gaussian(_) => {
                        rec_filter = RecFilter::Gaussian(Gaussian::default())
                    }
                    RecFilterConfig::Mean(_) => rec_filter = RecFilter::Mean(Mean::default()),
                }

                film = Film::new(
                    Vector2u::new(perspective.film.height, perspective.film.width),
                    Some(Bbox2u::new(
                        Point2u::new(0, 0),
                        Point2u::new(perspective.film.height, perspective.film.width),
                    )),
                    rec_filter,
                    config.name,
                );

                let to_world = TnkiParser::parse_transform(perspective.to_world);

                sensor = Sensor::Perspective(Perspective::new(&film, to_world, perspective.fov));
            }
            SensorConfig::Thinlens(thinlens) => {
                match thinlens.filter {
                    RecFilterConfig::Gaussian(_) => {
                        rec_filter = RecFilter::Gaussian(Gaussian::default())
                    }
                    RecFilterConfig::Mean(_) => rec_filter = RecFilter::Mean(Mean::default()),
                }

                film = Film::new(
                    Vector2u::new(thinlens.film.height, thinlens.film.width),
                    Some(Bbox2u::new(
                        Point2u::new(0, 0),
                        Point2u::new(thinlens.film.height, thinlens.film.width),
                    )),
                    rec_filter,
                    config.name,
                );

                let to_world = TnkiParser::parse_transform(thinlens.to_world);

                sensor = Sensor::Thinlens(Thinlens::new(
                    &film,
                    to_world,
                    thinlens.fov,
                    thinlens.aperture,
                    thinlens.focus_dist,
                ));
            }
        }

        let integrator = TnkiParser::parse_integrator_config(config.integrator);

        let sampler = TnkiParser::parse_sampler_config(config.sampler);

        let mut scene = Scene::empty(sensor, integrator, sampler);

        for shape_config in config.shape {
            for shape in TnkiParser::parse_shape_config(shape_config) {
                scene.add_shape(Arc::new(shape));
            }
        }

        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                scene.add_emitter(Arc::new(TnkiParser::parse_emitter_config(emitter_config)));
            }
        }

        info!("Scene Loaded!");

        scene.init();

        (scene, film)
    }

    fn parse_shape_config(shape_config: ShapeConfig) -> Vec<Shape> {
        match shape_config {
            ShapeConfig::ObjMeshConfig(obj_mesh_config) => {
                let bsdf = TnkiParser::parse_bsdf_config(obj_mesh_config.bsdf);

                let meshes =
                    TriangleMesh::load_from_obj(obj_mesh_config.filename.as_ref(), Arc::new(bsdf));

                meshes
                    .into_iter()
                    .map(|mesh| Shape::TriangleMesh(mesh))
                    .collect()
            }
            ShapeConfig::CubeConfig(cube_config) => {
                let bsdf = TnkiParser::parse_bsdf_config(cube_config.bsdf);

                let cube = Shape::Cube(Cube::new(cube_config.min, cube_config.max, Arc::new(bsdf)));
                vec![cube]
            }
            ShapeConfig::SphereConfig(sphere_config) => {
                let bsdf = TnkiParser::parse_bsdf_config(sphere_config.bsdf);

                let sphere = Shape::Sphere(Sphere::new(
                    sphere_config.center,
                    sphere_config.radius,
                    Arc::new(bsdf),
                ));
                vec![sphere]
            }
        }
    }

    fn parse_emitter_config(emitter_config: EmitterConfig) -> Emitter {
        match emitter_config {
            EmitterConfig::Area(area_config) => {
                Emitter::Area(AreaEmitter::new(area_config.radiance))
            }
            EmitterConfig::Point(point_config) => Emitter::Point(PointEmitter::new(
                point_config.intensity,
                point_config.position,
            )),
            EmitterConfig::ConstantConfig(constant_config) => {
                Emitter::Constant(ConstantEmitter::new(constant_config.radiance))
            }
        }
    }

    fn parse_sampler_config(sampler_config: SamplerConfig) -> Sampler {
        match sampler_config {
            SamplerConfig::Independent(sampler) => Sampler::Independent(Independent::new(
                sampler.seed.or(Some(0)).unwrap(),
                sampler.sample_count,
            )),
        }
    }

    fn parse_integrator_config(integrator_config: IntegratorConfig) -> Integrator {
        match integrator_config {
            IntegratorConfig::Ao(_) => Integrator::Sampling(SamplingIntegrator::AmbientOcclusion(
                AmbientOcclusionIntegrator::new(),
            )),
            IntegratorConfig::Simple(_) => {
                Integrator::Sampling(SamplingIntegrator::Simple(SimpleIntegrator::new()))
            }
            IntegratorConfig::Normal(_) => {
                Integrator::Sampling(SamplingIntegrator::Normal(NormalIntegrator::new()))
            }
            IntegratorConfig::PathBsdf(pathbsdf_config) => Integrator::Sampling(
                SamplingIntegrator::PathBsdf(PathBsdfIntegrator::new(pathbsdf_config.max_depth)),
            ),
        }
    }

    fn parse_bsdf_config(bsdf_config: BsdfConfig) -> Bsdf {
        match bsdf_config {
            BsdfConfig::Diffuse(diffuse_config) => Bsdf::Diffuse(Diffuse::from_texture(
                TnkiParser::parse_texture_config(diffuse_config.albedo),
            )),
            BsdfConfig::Dieletric(dielectric_config) => {
                Bsdf::Dielectric(Dielectric::new(dielectric_config.eta))
            }
        }
    }

    fn parse_texture_config(texture_config: TextureConfig) -> Texture {
        match texture_config {
            TextureConfig::Constant(color) => Texture::Constant(ConstantTexture::new(color)),
            TextureConfig::Bitmap(filename) => {
                Texture::Bitmap(BitmapTexture::new(filename.as_ref()))
            }
        }
    }

    fn parse_transform(transform_configs: Vec<TransformConfig>) -> Transform3f {
        let mut transform = Transform3f::identity();

        for transform_config in transform_configs {
            transform *= match transform_config {
                TransformConfig::Lookat(lookat) => Transform3f::from_matrix_unchecked(
                    Matrix4f::look_at_rh(&lookat.origin, &lookat.target, &lookat.up),
                )
                .inverse(),
                TransformConfig::Matrix(matrix) => {
                    Transform3f::from_matrix_unchecked(matrix.to_owned())
                }
                _ => panic!("Not supported yet"),
            };
        }
        transform
    }
}
