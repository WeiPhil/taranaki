use crate::{
    bbox::Bbox3f,
    bsdfs::{BsdfConfig, DiffuseConfig},
    emitters::{Emitter, EmitterConfig},
    gen_struct_config, impl_shape_plugin,
    ray::Ray,
    records::{EmitterDirectRecord, ShapePositionSample},
    shapes::instance::InstanceConfig,
    textures::TextureConfig,
    utils::{
        transform::{Transform, TransformConfig},
        vector::*,
        Float,
    },
};
use std::{
    fmt::Display,
    ops::{Deref, DerefMut},
    sync::Arc,
};

use super::{ItsRecord, PrimIdx, ShapeId, ShapePlugin, Triangle, TriangleMesh};

/// A cube defined to be initially in [-1,1] x [-1,1] x [-1,1]
#[derive(Debug)]
pub struct Cube(TriangleMesh);

/// A cube can be entirely seen as a TriangleMesh and we thus implement the deref operator for it
impl Deref for Cube {
    type Target = TriangleMesh;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// A cube can be entirely seen as a TriangleMesh and we thus implement the derefmut operator for it
impl DerefMut for Cube {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

gen_struct_config!(CubeConfig for Cube, {
    // min: Point3f where "default_min" = Point3f::new(0.0,0.0,0.0),
    // max: Point3f where "default_max" = Point3f::new(1.0,1.0,1.0),
    bsdf: BsdfConfig where "default_bsdf" = BsdfConfig::from(DiffuseConfig::new(TextureConfig::from(Color3f::new(1.0,1.0,1.0)))),
    instances : Option<Vec<InstanceConfig>> where "default_instances" = None,
    emitter : Option<EmitterConfig> where "default_emitter" = None,
    to_world: TransformConfig where "default_to_world" = TransformConfig::default(),
});

#[rustfmt::skip]
static CUBE_VERTEX_POSITIONS: [[Float; 3]; 24] = [[-1.0, 1.0, -1.0],[1.0, 1.0, 1.0],[1.0, 1.0, -1.0],[1.0, 1.0, 1.0],[-1.0, -1.0, 1.0],[1.0, -1.0, 1.0],[-1.0, 1.0, 1.0],[-1.0, -1.0, -1.0],[-1.0, -1.0, 1.0],[1.0, -1.0, -1.0],[-1.0, -1.0, 1.0],[-1.0, -1.0, -1.0],[1.0, 1.0, -1.0],[1.0, -1.0, 1.0],[1.0, -1.0, -1.0],[-1.0, 1.0, -1.0],[1.0, -1.0, -1.0],[-1.0, -1.0, -1.0],[-1.0, 1.0, 1.0],[-1.0, 1.0, 1.0],[-1.0, 1.0, -1.0],[1.0, -1.0, 1.0],[1.0, 1.0, 1.0],[1.0, 1.0, -1.0]];
#[rustfmt::skip]
static CUBE_VERTEX_NORMALS: [[Float; 3]; 24] = [[0.0, 1.0, 0.0],[0.0, 1.0, 0.0],[0.0, 1.0, 0.0],[0.0, 0.0, 1.0],[0.0, 0.0, 1.0],[0.0, 0.0, 1.0],[-1.0, 0.0, 0.0],[-1.0, 0.0, 0.0],[-1.0, 0.0, 0.0],[0.0, -1.0, 0.0],[0.0, -1.0, 0.0],[0.0, -1.0, 0.0],[1.0, 0.0, 0.0],[1.0, 0.0, 0.0],[1.0, 0.0, 0.0],[0.0, 0.0, -1.0],[0.0, 0.0, -1.0],[0.0, 0.0, -1.0],[0.0, 1.0, 0.0],[0.0, 0.0, 1.0],[-1.0, 0.0, 0.0],[0.0, -1.0, 0.0],[1.0, 0.0, 0.0],[0.0, 0.0, -1.0]];
#[rustfmt::skip]
static CUBE_TEXT_COORDS: [[Float; 2]; 24] = [[0.0, 1.0],[1.0, 0.0],[1.0, 1.0],[1.0, 1.0],[0.0, 0.0],[1.0, 0.0],[0.0, 1.0],[1.0, 0.0],[0.0, 0.0],[1.0, 1.0],[0.0, 0.0],[0.0, 1.0],[1.0, 1.0],[0.0, 0.0],[1.0, 0.0],[0.0, 1.0],[1.0, 0.0],[0.0, 0.0],[0.0, 0.0],[0.0, 1.0],[1.0, 1.0],[1.0, 0.0],[0.0, 1.0],[1.0, 1.0]];
#[rustfmt::skip]
static CUBE_FACES: [[usize; 3]; 12] = [[0, 1, 2],[3, 4, 5],[6, 7, 8],[9, 10, 11],[12, 13, 14],[15, 16, 17],[0, 18, 1],[3, 19, 4],[6, 20, 7],[9, 21, 10],[12, 22, 13],[15, 23, 16]];

impl Cube {
    pub fn new(config: CubeConfig) -> Cube {
        let mut vertex_positions = Vec::with_capacity(CUBE_VERTEX_POSITIONS.len());
        let mut triangles = Vec::with_capacity(CUBE_FACES.len());
        let mut vertex_normals = Vec::with_capacity(CUBE_VERTEX_POSITIONS.len());
        let mut vertex_text_coords = Vec::with_capacity(CUBE_VERTEX_POSITIONS.len());
        let to_world = Transform::from(config.to_world);

        for i in 0..CUBE_VERTEX_POSITIONS.len() {
            let vertex = Point3f::new(
                CUBE_VERTEX_POSITIONS[i][0],
                CUBE_VERTEX_POSITIONS[i][1],
                CUBE_VERTEX_POSITIONS[i][2],
            );
            let normal = Normal3f::new(
                CUBE_VERTEX_NORMALS[i][0],
                CUBE_VERTEX_NORMALS[i][1],
                CUBE_VERTEX_NORMALS[i][2],
            );
            let uv_coord = Point2f::new(CUBE_TEXT_COORDS[i][0], CUBE_TEXT_COORDS[i][1]);

            vertex_positions.push(to_world * vertex);
            // normals need to be multiplied by the inverse transposed of the original matrix
            vertex_normals.push(to_world.transform_normal(&normal));
            vertex_text_coords.push(uv_coord);
        }

        for &indexes in CUBE_FACES.iter() {
            triangles.push(Triangle { indexes })
        }

        let mesh = TriangleMesh::construct(
            vertex_positions,
            triangles,
            Some(vertex_normals),
            Some(vertex_text_coords),
            None,
            Arc::new(config.bsdf.into()),
        );

        Cube(mesh)
    }

    /// Returns the mesh's bounding box. (To access an individual triangle use the bbox(idx,...) method instead)
    pub fn mesh_bbox(&self) -> Bbox3f {
        self.0.mesh_bbox()
    }

    /// Sets the associated emitter for this shape
    pub fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        self.0.set_emitter(emitter)
    }
}

impl_shape_plugin! { for Cube;
    #[inline(always)]
    fn get_num_primitives(&self) -> usize {
        self.0.get_num_primitives()
    }
    #[inline(always)]
    fn get_shape_id(&self) -> ShapeId {
        self.0.get_shape_id()
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    #[inline(always)]
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        self.0.ray_intersect_shape(ray)
    }

    #[inline(always)]
    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        self.0.ray_intersect(idx, ray)
    }

    #[inline(always)]
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        self.0.shadow_ray_intersect(idx, ray)
    }

    #[inline(always)]
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        self.0.bbox(idx, time_start, time_end)
    }

    #[inline(always)]
    fn is_emitter(&self) -> bool {
        self.0.is_emitter()
    }

    #[inline(always)]
    fn emitter(&self) -> Option<&Arc<Emitter>> {
        self.0.emitter()
    }

    #[inline(always)]
    fn inverse_area(&self) -> Float {
        self.0.inverse_area()
    }

    #[inline(always)]
    fn area(&self) -> Float {
        self.0.area()
    }

    #[inline(always)]
    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        self.0.sample_position(sample)
    }

    #[inline(always)]
    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        self.0.pdf_position(pos_sample)
    }

    #[inline(always)]
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        self.0.sample_direct(emit_direct_rec, sample)
    }

    #[inline(always)]
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        self.0.pdf_direct(emit_direct_rec)
    }
}

/// Printing Cube
impl Display for Cube {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Cube [bsdf = {}]", self.0.bsdf())
    }
}
