use crate::{
    bbox::Bbox3f,
    bsdfs::{Bsdf, BsdfConfig, Diffuse, DiffuseConfig},
    emitters::Emitter,
    gen_struct_config,
    ray::Ray,
    shapes::{rectangle::Axis, Rectangle},
    textures::TextureConfig,
    utils::{vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef};

/// A z axis aligned rectangle
#[derive(Debug)]
pub struct Cube {
    /// Unique shape id added at creation
    shape_id: ShapeId,
    min: Point3f,
    max: Point3f,
    bsdf: Arc<Bsdf>,
    emitter: Option<Arc<Emitter>>,
    sides: [Rectangle; 6],
}

gen_struct_config!(CubeConfig for Cube, {
    min: Point3f = Point3f::new(0.0,0.0,0.0),
    max: Point3f = Point3f::new(1.0,1.0,1.0),
    bsdf: BsdfConfig = BsdfConfig::from(DiffuseConfig::new(TextureConfig::from(Color3f::new(1.0,1.0,1.0))))
});

impl Cube {
    fn new_cube_sides(
        shape_id: ShapeId,
        min: Point3f,
        max: Point3f,
        bsdf: Arc<Bsdf>,
    ) -> [Rectangle; 6] {
        #[rustfmt::skip]
        let sides = [
            Rectangle::new_as_primitive(shape_id,Axis::XY,Point2f::new(min.x, max.x),Point2f::new(min.y, max.y),max.z,bsdf.clone()),
            Rectangle::new_as_primitive(shape_id,Axis::XY,Point2f::new(min.x, max.x),Point2f::new(min.y, max.y),min.z,bsdf.clone()),
            Rectangle::new_as_primitive(shape_id,Axis::XZ,Point2f::new(min.x, max.x),Point2f::new(min.z, max.z),max.y,bsdf.clone()),
            Rectangle::new_as_primitive(shape_id,Axis::XZ,Point2f::new(min.x, max.x),Point2f::new(min.z, max.z),min.y,bsdf.clone()),
            Rectangle::new_as_primitive(shape_id,Axis::YZ,Point2f::new(min.y, max.y),Point2f::new(min.z, max.z),max.x, bsdf.clone()),
            Rectangle::new_as_primitive(shape_id,Axis::YZ,Point2f::new(min.y, max.y),Point2f::new(min.z, max.z),min.x,bsdf),
        ];
        sides
    }

    pub fn new(min: Point3f, max: Point3f, bsdf: Bsdf) -> Cube {
        let bsdf = Arc::new(bsdf);
        let shape_id = Shape::gen_shape_id();
        let sides = Cube::new_cube_sides(shape_id, min, max, bsdf.clone());

        Cube {
            shape_id,
            min,
            max,
            bsdf,
            emitter: None,
            sides,
        }
    }

    pub fn new_as_emitter(min: Point3f, max: Point3f, emitter: Arc<Emitter>) -> Cube {
        let shape_id = Shape::gen_shape_id();
        let bsdf = Arc::new(Bsdf::Diffuse(Diffuse::new(
            TextureConfig::from(Color3f::zeros()).into(),
        )));
        let sides = Cube::new_cube_sides(shape_id, min, max, bsdf.clone());
        Cube {
            shape_id,
            min,
            max,
            bsdf,
            emitter: Some(emitter),
            sides,
        }
    }
}

impl ShapePlugin for Cube {
    fn get_num_primitives(&self) -> usize {
        6
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        let mut intersection = None;
        let mut ray = ray.clone();
        for object in self.sides.iter() {
            if let Some(temp_rec) = object.ray_intersect(0, &ray) {
                ray.max_t = temp_rec.t;
                intersection = Some(temp_rec);
            }
        }
        intersection
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        let mut hit = self.sides[idx].ray_intersect(idx, ray);

        if let Some(rec) = &mut hit {
            // change reference to current shape
            rec.shape = ShapeRef::Cube(self);
        }
        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        self.sides[idx].shadow_ray_intersect(idx, &ray)
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox3f> {
        Some(Bbox3f::new(self.min, self.max))
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> Option<&Arc<Emitter>> {
        self.emitter.as_ref()
    }
}

/// Printing Cube
impl Display for Cube {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Cube [ min = {:?}
            max = {:?} 
            bsdf = {}]",
            // bbox = {}
            self.min.coords.as_slice(),
            self.max.coords.as_slice(),
            self.bsdf,
            // self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
