use crate::{
    core::{bbox::Bbox, bsdfs::Bsdf, emitters::Emitter, hittable::*, ray::Ray},
    utils::{vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

use super::{primitives::Triangle, PrimIdx, Shape, ShapeId, ShapePlugin};

#[derive(Debug)]
/// A Mesh composed of triangle shapes   
pub struct TriangleMesh {
    /// Unique shape id added at creation
    shape_id: ShapeId,

    /// Indices for vertices of each triangle. (e.g. [1st_vertex_of_face_0,2nd_vertex_of_face_0,3rd_vertex_of_face_0,...,1st_vertex_of_face_m,2nd_vertex_of_face_m,3rd_vertex_of_face_m])
    triangles: Vec<Triangle>,

    /// The number of triangles/faces in the mesh
    face_count: usize,

    /// The number of vertices in the mesh
    vertex_count: usize,

    /// Positions of the vertices stored as [(vertex_0.x,vertex_0.y,vertex_0.z),...,(vertex_n.x,vertex_n.y,vertex_n.z)]
    vertex_positions: Vec<Point3f>,

    /**
     *   Normals of the vertices stored as [(vertex_0.x),vertex_0.y,vertex_0.z),..., (vertex_n.x,vertex_n.y,vertex_n.z)]
     *   If not available returns None and will use the triangle's face normal
     */
    vertex_normals: Option<Vec<Normal3f>>,

    /**
     *   Texture coordinates of the vertices stored as [(vertex_0.s,vertex_0.t),..., (vertex_n.s,vertex_n.t)]
     *   If not available returns None
     */
    vertex_text_coords: Option<Vec<Point2f>>,

    /// If set the mesh will act as the specified emitter
    emitter: Option<Emitter>,

    /// The bsdf of the mesh
    bsdf: Arc<Bsdf>,

    /// The bounding box of the entire mesh
    bbox: Bbox,
}

impl ShapePlugin for TriangleMesh {
    fn get_num_primitives(&self) -> usize {
        self.face_count
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let mut intersection = None;
        let mut closest_so_far = t_max;
        for idx in 0..self.triangles.len() {
            if let Some(temp_rec) = self.ray_intersect(idx, &ray, t_min, closest_so_far) {
                closest_so_far = temp_rec.t;
                intersection = Some(temp_rec);
            }
        }
        intersection
    }
}

impl TriangleMesh {
    pub fn load_from_obj(obj_file: &str, bsdf: Arc<Bsdf>) -> Vec<TriangleMesh> {
        // Load triangulated meshes
        let (models, materials) = tobj::load_obj(obj_file, true).expect("Failed to load obj file");

        debug!("# of models: {}", models.len());
        debug!("# of materials: {}", materials.len());

        let mut meshes = Vec::new();

        // Consumes the models using the into_iter allowing to directly
        // move ownership of the data to our own structure
        for (i, m) in models.into_iter().enumerate() {
            let mesh = m.mesh;
            debug!("model[{}].name = \'{}\'", i, m.name);
            debug!("model[{}].mesh.material_id = {:?}", i, mesh.material_id);

            let face_count = mesh.num_face_indices.len();
            debug!("Size of model[{}].num_face_indices: {}", i, face_count);
            for f in 0..face_count {
                debug!(
                    "    face[{}] = {:?}",
                    f,
                    (
                        mesh.indices[3 * f],
                        mesh.indices[3 * f + 1],
                        mesh.indices[3 * f + 2]
                    )
                );
            }

            let vertex_count = mesh.positions.len() / 3;
            // Normals and texture coordinates are also loaded, but not printed in this example
            debug!("model[{}].vertices: {}", i, vertex_count);
            assert!(mesh.positions.len() % 3 == 0);

            for v in 0..vertex_count {
                debug!(
                    "    v[{}] = ({}, {}, {})",
                    v,
                    mesh.positions[3 * v],
                    mesh.positions[3 * v + 1],
                    mesh.positions[3 * v + 2]
                );
            }

            let vertex_positions = mesh
                .positions
                .chunks_exact(3)
                .map(|val| Point3f::new(val[0] as Float, val[1] as Float, val[2] as Float))
                .collect::<Vec<Point3f>>();

            let triangles = mesh
                .indices
                .chunks_exact(3)
                .map(|indices| Triangle {
                    indexes: [
                        indices[0] as usize,
                        indices[1] as usize,
                        indices[2] as usize,
                    ],
                })
                .collect::<Vec<Triangle>>();

            for v in 0..vertex_positions.len() {
                debug!("    v[{}] = {:?}", v, vertex_positions[v]);
            }

            let vertex_text_coords = if mesh.texcoords.is_empty() {
                None
            } else {
                Some(
                    mesh.texcoords
                        .chunks_exact(2)
                        .map(|val| Point2f::new(val[0] as Float, val[1] as Float))
                        .collect::<Vec<Point2f>>(),
                )
            };

            let vertex_normals = if mesh.texcoords.is_empty() {
                None
            } else {
                Some(
                    mesh.normals
                        .chunks_exact(3)
                        .map(|val| Normal3f::new(val[0] as Float, val[1] as Float, val[2] as Float))
                        .collect::<Vec<Normal3f>>(),
                )
            };

            let bbox = TriangleMesh::compute_bbox(&vertex_positions);

            meshes.push(TriangleMesh {
                shape_id: Shape::gen_shape_id(),
                triangles: triangles,
                vertex_count: vertex_count,
                face_count: face_count,
                vertex_positions: vertex_positions,
                vertex_normals: vertex_normals,
                vertex_text_coords: vertex_text_coords,
                emitter: None,
                bsdf: bsdf.clone(),
                bbox: bbox,
            });
        }

        meshes
    }

    /// Returns a reference to the triangles
    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }

    /// Returns a reference to the vertex positions
    pub fn face_count(&self) -> usize {
        self.face_count
    }

    /// Returns a reference to the vertex positions
    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// Returns a reference to the vertex positions
    pub fn vertex_positions(&self) -> &[Point3f] {
        &self.vertex_positions
    }

    /// Returns a reference to the vertex normals or None if not available
    pub fn vertex_normals(&self) -> Option<&[Normal3f]> {
        if let Some(vertex_normals) = &self.vertex_normals {
            Some(&vertex_normals)
        } else {
            None
        }
    }

    /// Returns a reference to the vertex texture coordinates or None if not available
    pub fn vertex_text_coords(&self) -> Option<&[Point2f]> {
        if let Some(vertex_text_coords) = &self.vertex_text_coords {
            Some(&vertex_text_coords)
        } else {
            None
        }
    }

    /// Returns the mesh's bounding box. (To access an individual triangle use the bbox(idx,...) method instead)
    pub fn mesh_bbox(&self) -> Bbox {
        self.bbox.clone()
    }

    /// Computes the bounding box of the triangle mesh
    fn compute_bbox(vertex_positions: &[Point3f]) -> Bbox {
        let (&first_vertex, rest) = vertex_positions.split_first().unwrap();
        let mut bbox = Bbox::new_collapsed(first_vertex);

        for vertex_position in rest {
            bbox.expand_with(&vertex_position);
        }
        bbox
    }
}

impl Hittable for TriangleMesh {
    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<HitRecord> {
        let triangle = &self.triangles[idx];
        // for triangle in self.triangles.iter() {
        let p0: Point3f = self.vertex_positions[triangle.indexes[0]];
        let p1: Point3f = self.vertex_positions[triangle.indexes[1]];
        let p2: Point3f = self.vertex_positions[triangle.indexes[2]];

        if let Some((t, n, uv)) = Triangle::ray_intersect(&p0, &p1, &p2, &ray, t_min, t_max) {
            let front_face = ray.dir().dot(&n) < 0.0;

            let p = ray.at(t);

            Some(HitRecord::new(
                t,
                p,
                if front_face { n } else { -n },
                uv,
                &self.bsdf,
                front_face,
                self.emitter(),
            ))
        } else {
            None
        }
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let triangle = &self.triangles[idx];

        let p0: Point3f = self.vertex_positions[triangle.indexes[1]];
        let p1: Point3f = self.vertex_positions[triangle.indexes[1]];
        let p2: Point3f = self.vertex_positions[triangle.indexes[2]];

        Triangle::shadow_ray_intersect(&p0, &p1, &p2, &ray, t_min, t_max)
    }

    fn bbox(&self, idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox> {
        if idx > self.triangles.len() {
            warn!("An out of bound index has been requested for the bbox request");
            return None;
        }

        let triangle = &self.triangles[idx];
        // for triangle in self.triangles.iter() {
        let p0: Point3f = self.vertex_positions[triangle.indexes[0]];
        let p1: Point3f = self.vertex_positions[triangle.indexes[1]];
        let p2: Point3f = self.vertex_positions[triangle.indexes[2]];

        let mut bbox = Bbox::new_collapsed(p0);
        bbox.expand_with(&p1);
        bbox.expand_with(&p2);

        Some(bbox)
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> &Option<Emitter> {
        &self.emitter
    }
}

/// Printing Mesh
impl Display for TriangleMesh {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        for f in 0..self.face_count() {
            debug!(
                "    face[{}] = {:?}",
                f,
                (
                    &self.triangles()[f].indexes[0],
                    &self.triangles()[f].indexes[1],
                    &self.triangles()[f].indexes[2]
                )
            );
        }

        for v in 0..self.vertex_count() {
            debug!(
                "    v[{}] = ({}, {}, {})",
                v,
                self.vertex_positions()[3 * v],
                self.vertex_positions()[3 * v + 1],
                self.vertex_positions()[3 * v + 2]
            );
        }

        write!(
            fmt,
            "Mesh [ vertices_count = {:?}
            faces_count = {:?} 
            is_emitter = {:?} ]",
            -1, -1, self.emitter
        )
    }
}
