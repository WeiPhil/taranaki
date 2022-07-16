use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        filemanager::FileManager,
        frame::Frame,
        pmf::Pmf,
        ray::{Ray, ShadowRay, RAY_EPSILON},
        records::{DirectLightRecord, Measure, PositionRecord},
        spectrum::SpectralPdf,
        transform::{Transform3, Transform3Config},
        vector::*,
        Float, ScalarFloat, EPSILON,
    },
    bsdfs::{BsdfConfig, BsdfKey, DiffuseConfig},
    emitters::{Emitter, EmitterConfig},
    gen_struct_config,
    lighthierarchy::EmitterKey,
    mediums::{Medium, MediumConfig},
    scene::Scene,
    shapes::{ItsRecord, PrimIdx, ShapeInterface, ShapeRef},
};

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

use core::panic;
use slotmap::Key;
use std::{fmt::Debug, fs::File, io::BufReader, path::PathBuf};

/// A Mesh composed of triangle shapes   
#[derive(Clone)]
pub struct TriangleMesh {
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

    /**
     *   Tangents dpdu and dpdv for every triangle
     *   If not available returns None
     */
    vertex_tangents: Option<Vec<(Vector3f, Vector3f)>>,

    /// Set if the mesh should behave as an emitter
    emitter: Option<EmitterKey>,

    /// The bsdf of the mesh
    bsdf: BsdfKey,

    /// The bounding box of the entire mesh
    bbox: Bbox3f,

    /// The surface area of the mesh
    area: Float,

    /// The inverse of the surface area of the mesh
    inv_area: Float,

    /// The discrete probability distribution to sample a triangle proportional to its area on the mesh
    area_dist: Pmf,

    /// Should we use geometric normals instead of shading normals
    geometric_normals: bool,

    /// The transform applied to the loaded mesh (only needed for the gui when applying changes)
    #[allow(dead_code)]
    to_world: Transform3,

    /// An interior medium associated with the sphere
    medium: Option<Medium>,

    /// A unique id in sync with the configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(TriangleMeshConfig for TriangleMesh, {
    name : String = String::new(),
    filename: PathBuf = PathBuf::new(),
    geometric_normals : bool = false,
    bsdf: BsdfConfig = BsdfConfig::from(DiffuseConfig::default()),
    emitter : Option<EmitterConfig> = None,
    to_world: Transform3Config = Transform3Config::default(),
    medium : Option<MediumConfig> = None,
    #[serde(skip)]
    changed_filename : bool = false,
});

impl From<TriangleMeshConfig> for TriangleMesh {
    fn from(config: TriangleMeshConfig) -> TriangleMesh {
        let config_id = config.id();
        let to_world = Transform3::from(config.to_world);

        if !FileManager::exists(&config.filename) {
            panic!(
                "The specified mesh file doesn't exist on disk : {}",
                config.filename.display()
            );
        }
        let filename = FileManager::resolve(config.filename).unwrap();

        let mut triangle_mesh_file = BufReader::new(File::open(filename.as_path()).unwrap());

        let load_options = tobj::LoadOptions {
            single_index: true,
            triangulate: true,
            ignore_points: true,
            ignore_lines: true,
        };

        // We ignore any materials defined in the file for now
        let models = match tobj::load_obj_buf(&mut triangle_mesh_file, &load_options, |_| {
            Ok(Default::default())
        }) {
            Ok((models, _)) => models,
            Err(load_error) => panic!("{}", load_error),
        };

        let mut vertex_positions = Vec::new();
        let mut triangles = Vec::new();
        let mut vertex_text_coords = Vec::new();
        let mut vertex_normals = Vec::new();

        if models.len() > 1 {
            info!(
                "Merging all {} objects in the file {} into a single mesh",
                models.len(),
                filename.display()
            );
        }

        let mut index_offset = 0;

        // Consumes the models using the into_iter allowing to directly
        // move ownership of the data to our own structure
        for (_, m) in models.into_iter().enumerate() {
            let mesh = m.mesh;

            vertex_positions.append(
                &mut mesh
                    .positions
                    .chunks_exact(3)
                    .map(|val| {
                        to_world
                            * Point3f::new(
                                val[0] as ScalarFloat,
                                val[1] as ScalarFloat,
                                val[2] as ScalarFloat,
                            )
                    })
                    .collect::<Vec<Point3f>>(),
            );

            triangles.append(
                &mut mesh
                    .indices
                    .chunks_exact(3)
                    .map(|indices| Triangle {
                        indexes: [
                            indices[0] as usize + index_offset,
                            indices[1] as usize + index_offset,
                            indices[2] as usize + index_offset,
                        ],
                    })
                    .collect::<Vec<Triangle>>(),
            );

            index_offset += mesh.positions.len() / 3;

            if !mesh.texcoords.is_empty() {
                vertex_text_coords.append(
                    &mut mesh
                        .texcoords
                        .chunks_exact(2)
                        .map(|val| Point2f::new(val[0] as ScalarFloat, val[1] as ScalarFloat))
                        .collect::<Vec<Point2f>>(),
                );
            }

            if !mesh.normals.is_empty() {
                vertex_normals.append(
                    &mut mesh
                        .normals
                        .chunks_exact(3)
                        .map(|val| {
                            to_world.transform_normal(&Normal3f::new(
                                val[0] as ScalarFloat,
                                val[1] as ScalarFloat,
                                val[2] as ScalarFloat,
                            ))
                        })
                        .collect::<Vec<Normal3f>>(),
                );
            }
        }

        TriangleMesh::construct(
            vertex_positions,
            triangles,
            if vertex_normals.is_empty() {
                None
            } else {
                Some(vertex_normals)
            },
            if vertex_text_coords.is_empty() {
                None
            } else {
                Some(vertex_text_coords)
            },
            None,
            config.geometric_normals,
            config_id,
            to_world,
            config.medium.map(|config| config.into()),
        )
    }
}

impl TriangleMesh {
    pub fn construct(
        vertex_positions: Vec<Point3f>,
        triangles: Vec<Triangle>,
        vertex_normals: Option<Vec<Normal3f>>,
        vertex_text_coords: Option<Vec<Point2f>>,
        emitter: Option<EmitterKey>,
        geometric_normals: bool,
        config_id: TnkiConfigId,
        to_world: Transform3,
        medium: Option<Medium>,
    ) -> TriangleMesh {
        let face_count = triangles.len();
        let vertex_count = vertex_positions.len();

        let bbox = TriangleMesh::compute_bbox(&vertex_positions);

        // Construct a pmf to sample a triangle proportional to its area
        let mut area_dist = Pmf::new(face_count);
        for triangle in triangles.iter().take(face_count) {
            area_dist.add_value(triangle.area(&vertex_positions));
        }
        area_dist.normalize();
        let area = area_dist.sum();
        let inv_area = 1.0 / area;

        let vertex_tangents = if let Some(vt) = vertex_text_coords.as_ref() {
            Some(TriangleMesh::compute_tangents(
                &triangles,
                &vertex_positions,
                vt,
            ))
        } else {
            warn!("Couldn't compute vertex tangents: missing texture coordinates");
            None
        };

        TriangleMesh {
            triangles,
            face_count,
            vertex_count,
            vertex_positions,
            vertex_normals,
            vertex_text_coords,
            vertex_tangents,
            emitter,
            bsdf: BsdfKey::null(),
            bbox,
            area,
            inv_area,
            area_dist,
            geometric_normals,
            config_id,
            to_world,
            medium,
        }
    }

    pub fn compute_tangents(
        triangles: &[Triangle],
        vertex_positions: &[Point3f],
        vertex_text_coords: &[Point2f],
    ) -> Vec<(Vector3f, Vector3f)> {
        let mut vertex_tangents = Vec::with_capacity(vertex_positions.len());

        for triangle in triangles {
            let idx0 = triangle.indexes[0];
            let idx1 = triangle.indexes[1];
            let idx2 = triangle.indexes[2];

            let p0 = vertex_positions[idx0];
            let p1 = vertex_positions[idx1];
            let p2 = vertex_positions[idx2];

            let dp1: Vector3f = p1 - p0;
            let dp2: Vector3f = p2 - p0;

            let uv0 = vertex_text_coords[idx0];
            let uv1 = vertex_text_coords[idx1];
            let uv2 = vertex_text_coords[idx2];

            // Compute partial derivatives with respect to the intersected position
            // First we compute the finite differences needed to compute the determinant
            let (du1, dv1) = (uv1.x - uv0.x, uv1.y - uv0.y);
            let (du2, dv2) = (uv2.x - uv0.x, uv2.y - uv0.y);

            let det = du1 * dv2 - du2 * dv1;

            // Compute shading frame, geometric frame, dpdu and dpdv
            let dpdu;
            let dpdv;
            if det == 0.0 {
                let n = dp1.cross(&dp2).normalize();
                // Singularity encountered, fall-back to using the shading frame's tangent vectors
                let frame = Frame::from_vector(n);
                dpdu = frame.s;
                dpdv = frame.t;
            } else {
                let inv_det = 1.0 / det;
                dpdu = inv_det * (dv2 * dp1 - dv1 * dp2);
                dpdv = inv_det * (-du2 * dp1 + du1 * dp2);
            }
            vertex_tangents.push((dpdu, dpdv));
        }

        vertex_tangents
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
        self.vertex_normals.as_deref()
    }

    /// Returns a reference to the vertex texture coordinates or None if not available
    pub fn vertex_text_coords(&self) -> Option<&[Point2f]> {
        self.vertex_text_coords.as_deref()
    }

    /// Returns a reference to the vertex tangents or None if not available
    pub fn vertex_tangents(&self) -> Option<&[(Vector3f, Vector3f)]> {
        self.vertex_tangents.as_deref()
    }

    /// Returns the mesh's bounding box. (To access an individual triangle use the bbox(idx,...) method instead)
    pub fn mesh_bbox(&self) -> Bbox3f {
        self.bbox.clone()
    }

    /// Computes the bounding box of the triangle mesh
    fn compute_bbox(vertex_positions: &[Point3f]) -> Bbox3f {
        let mut bbox = Bbox3f::empty();
        for vertex_position in vertex_positions {
            bbox.expand_with(vertex_position);
        }
        bbox
    }

    /// Returns wether the mesh uses geometric normals instead of shading normals
    pub fn geometric_normals(&self) -> bool {
        self.geometric_normals
    }
}

impl ShapeInterface for TriangleMesh {
    fn stored_prim_num(&self) -> usize {
        self.face_count
    }

    fn effective_prim_num(&self, _scene: &Scene) -> usize {
        self.face_count
    }

    fn ray_intersect<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord> {
        self.triangles[idx].ray_intersect(self, ray, idx, scene)
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay, _scene: &Scene) -> bool {
        self.triangles[idx].shadow_ray_intersect(self, ray)
    }

    fn bbox(&self, idx: PrimIdx, _time_start: ScalarFloat, _time_end: ScalarFloat) -> Bbox3f {
        debug_assert!(idx < self.triangles.len());

        let triangle = &self.triangles[idx];

        let p0 = self.vertex_positions[triangle.indexes[0]];
        let p1 = self.vertex_positions[triangle.indexes[1]];
        let p2 = self.vertex_positions[triangle.indexes[2]];

        let mut bbox = Bbox3f::new_collapsed(p0);
        bbox.expand_with(&p1);
        bbox.expand_with(&p2);
        bbox.expand_with(&Point3f::new(
            p1.x + RAY_EPSILON,
            p1.y + RAY_EPSILON,
            p1.z + RAY_EPSILON,
        ));

        bbox
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter_key(&self) -> Option<EmitterKey> {
        self.emitter
    }

    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter> {
        self.emitter.map(|key| scene.emitter(key))
    }

    fn set_emitter(&mut self, emitter: Option<EmitterKey>) {
        self.emitter = emitter
    }

    fn set_bsdf(&mut self, bsdf: BsdfKey) {
        self.bsdf = bsdf;
    }

    fn bsdf_key(&self) -> BsdfKey {
        self.bsdf
    }

    fn inverse_area(&self) -> Float {
        self.inv_area
    }

    fn area(&self) -> Float {
        self.area
    }

    fn medium(&self) -> Option<&Medium> {
        self.medium.as_ref()
    }

    fn medium_mut(&mut self) -> Option<&mut Medium> {
        self.medium.as_mut()
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        // First sample a triangle proportionally to its surface area
        let mut sample = sample;
        let triangle_idx = self.area_dist.sample_reuse(&mut sample.x);
        let triangle = &self.triangles[triangle_idx];

        // Sample a barycentric coordinate by sampling the uv coordinates
        let temp = (1.0 - sample.x).sqrt();
        let u = 1.0 - temp;
        let v = sample.y * temp;

        // Compute the barycentric coordinates
        let bary = Vector3f::new(1.0 - (u + v), u, v);

        // Get the positions of the triangle vertices
        let p0 = self.vertex_positions()[triangle.indexes[0]];
        let p1 = self.vertex_positions()[triangle.indexes[1]];
        let p2 = self.vertex_positions()[triangle.indexes[2]];

        // Calculate p using barycentric coordinates
        let pos = Point3f::from((bary.x * p0).coords + (bary.y * p1).coords + (bary.z * p2).coords);

        // If vertex normals are available compute correct shading normal else fallback to the face normal
        let n = if let Some(normals) = &self.vertex_normals {
            (bary.x * normals[triangle.indexes[0]]
                + bary.y * normals[triangle.indexes[1]]
                + bary.z * normals[triangle.indexes[2]])
                .normalize()
        } else {
            (p1 - p0).cross(&(p2 - p0)).normalize()
        };

        PositionRecord::new(pos, n)
            .with_pdf(self.inv_area)
            .with_measure(Measure::Area)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = self.inv_area;
        pos_sample.measure = Measure::Area;
        self.inv_area
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, sample: Vector2f) {
        let mut emit_pos_rec = self.sample_position(sample);

        let dir: Vector3f = emit_pos_rec.pos - rec.ref_its.pos;

        let norm_squared = dir.norm_squared();
        rec.dist = Some(norm_squared.sqrt());
        rec.dir = Some(dir / rec.dist.unwrap());

        // We convert the pdf to solid angle measure giving one of the cosine factor (cos_theta_o)
        // of the geometric term, the other cosine factor is always embeded in the bsdf
        // sampling (which returns eval/pdf * cos_theta_i)
        debug_assert_eq!(emit_pos_rec.measure, Measure::Area);

        let abs_cos_theta = ((rec.dir.unwrap()).dot(&emit_pos_rec.n)).abs();
        let measure_factor = if abs_cos_theta != 0.0 {
            norm_squared / abs_cos_theta
        } else {
            Float::from(0.0)
        };
        emit_pos_rec.pdf *= measure_factor;

        rec.pdf = SpectralPdf::from(emit_pos_rec.pdf);
        rec.emit_pos_rec = Some(emit_pos_rec);
        rec.measure = Measure::SolidAngle;
    }

    fn pdf_direct(&self, rec: &DirectLightRecord) -> Float {
        let mut emit_pos_rec = rec.emit_pos_rec.clone().unwrap();

        let pdf = self.pdf_position(&mut emit_pos_rec);
        let dist = rec.dist.unwrap();

        // We convert the pdf to solid angle measure giving one of the cosine factor (cos_theta_o)
        // of the geometric term, the other cosine factor is always embeded in the bsdf
        // sampling (which returns eval/pdf * cos_theta_i)
        if rec.measure == Measure::SolidAngle {
            let abs_cos_theta = ((rec.dir.unwrap()).dot(&emit_pos_rec.n)).abs();
            let measure_factor = if abs_cos_theta != 0.0 {
                (dist * dist) / abs_cos_theta
            } else {
                Float::from(0.0)
            };
            pdf * measure_factor
        } else if rec.measure == Measure::Area {
            pdf
        } else {
            panic!("Can't convert the pdf to {:?}", rec.measure);
        }
    }
}

impl Debug for TriangleMesh {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        for f in 0..self.face_count() {
            trace!(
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
            trace!(
                "    v[{}] = ({}, {}, {})",
                v,
                self.vertex_positions()[v].x,
                self.vertex_positions()[v].y,
                self.vertex_positions()[v].z
            );
        }

        if let Some(normals) = &self.vertex_normals {
            for (n, normal) in normals.iter().enumerate().take(self.vertex_count()) {
                trace!("    n[{}] = ({}, {}, {})", n, normal.x, normal.y, normal.z);
            }
        }

        if let Some(texcoords) = &self.vertex_text_coords {
            for (vt, textcoord) in texcoords.iter().enumerate().take(self.vertex_count()) {
                trace!("    vt[{}] = ({}, {})", vt, textcoord.x, textcoord.y,);
            }
        }

        write!(
            fmt,
            "Mesh [ vertices_count = {:?}
            faces_count = {:?} 
            emitter = {:?} ,
            area = {:?},
            inv_area = {:?},
            area_dist = {:?}]",
            self.vertex_count,
            self.face_count,
            self.emitter,
            self.area,
            self.inv_area,
            self.area_dist
        )
    }
}

/****** Triangle Primitive ********/

#[derive(Clone)]
/// A triangle only stores the indices to the three vertices stored in some vertex buffer (usually vertex_positions in a TriMesh)
pub struct Triangle {
    pub indexes: [usize; 3],
}

impl Triangle {
    /// Ray-triangle intersection using the Moeller and Trumbore algorithm (https://en.wikipedia.org/wiki/M%C3%B6ller%E2%80%93Trumbore_intersection_algorithm)
    #[allow(clippy::many_single_char_names)]
    pub fn ray_intersect<'its>(
        &self,
        trimesh: &'its TriangleMesh,
        ray: &Ray,
        prim_idx: PrimIdx,
        scene: &'its Scene,
    ) -> Option<ItsRecord<'its>> {
        let p0 = trimesh.vertex_positions()[self.indexes[0]];
        let p1 = trimesh.vertex_positions()[self.indexes[1]];
        let p2 = trimesh.vertex_positions()[self.indexes[2]];

        let edge1 = p1 - p0;
        let edge2 = p2 - p0;
        let h = ray.dir.cross(&edge2);

        let det = edge1.dot(&h);
        if det.abs() < EPSILON {
            return None; // If This ray is parallel to this triangle.
        }
        let f = 1.0 / det;
        let s: Vector3f = ray.origin - p0;

        // Using the barycentric coordinates u and v,  check for intersection
        let u = f * s.dot(&h);
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = s.cross(&edge1);
        let v = f * ray.dir.dot(&q);

        if v >= 0.0 && (u + v) <= 1.0 {
            // At this stage we can compute t to find out where the intersection point is on the line.
            let t = f * edge2.dot(&q);

            if t > ray.min_t && t < ray.max_t {
                let mut geo_n = edge1.cross(&edge2).normalize();

                // An intersection was found and we can fill the intersection record
                // Get the barycentric coordinates
                let bary = Vector3f::new(1.0 - (u + v), u, v);

                // For better precision calculate p using barycentric coordinates
                let pos = Point3f::from(
                    (bary.x * p0).coords + (bary.y * p1).coords + (bary.z * p2).coords,
                );

                // If vertex normals are available and we don't request geometric normals
                // compute correct shading normal else fallback to geometric normal
                let sh_n = if trimesh.vertex_normals().is_none() || trimesh.geometric_normals() {
                    geo_n
                } else {
                    let vertex_normals = trimesh.vertex_normals().unwrap();
                    let sh_n = (bary.x * vertex_normals[self.indexes[0]]
                        + bary.y * vertex_normals[self.indexes[1]]
                        + bary.z * vertex_normals[self.indexes[2]])
                        .normalize();

                    // Ensures that the geometric and shading normals face the same direction
                    // (The shading normal take precedence over the geometric normal if conflicting)
                    if sh_n.dot(&geo_n) < 0.0 {
                        geo_n = -geo_n;
                    }
                    sh_n
                };

                let uv;
                // Handle any potential uv texture coordinates
                if let Some(texcoords) = trimesh.vertex_text_coords() {
                    let uv0 = texcoords[self.indexes[0]];
                    let uv1 = texcoords[self.indexes[1]];
                    let uv2 = texcoords[self.indexes[2]];

                    uv = Point2f::from(
                        (bary.x * uv0).coords + (bary.y * uv1).coords + (bary.z * uv2).coords,
                    );
                } else {
                    uv = Point2f::from(bary.yz());
                };

                let dpdu;
                let dpdv;
                let sh_frame;
                let geo_frame;
                // Handle possible tangents for anisotropic bsdfs and compute appropriate frames
                if let Some(tangents) = trimesh.vertex_tangents() {
                    dpdu = tangents[prim_idx].0;
                    dpdv = tangents[prim_idx].1;
                } else {
                    dpdu = edge1;
                    dpdv = edge2;
                }

                sh_frame = Frame::from_n_dpdu(sh_n, dpdu);
                geo_frame = Frame::from_vector(geo_n);

                #[cfg(feature = "rgb")]
                {
                    Some(ItsRecord::new(
                        sh_frame.to_local(&-ray.dir), // TODO: Add condition if flat normals
                        t,
                        pos,
                        geo_frame,
                        sh_frame,
                        uv,
                        dpdu,
                        dpdv,
                        scene,
                        scene.bsdf(trimesh.bsdf_key()),
                        ShapeRef::TriangleMesh(trimesh),
                    ))
                }
                #[cfg(feature = "spectral")]
                {
                    Some(ItsRecord::new(
                        sh_frame.to_local(&-ray.dir), // TODO: Add condition if flat normals
                        t,
                        pos,
                        geo_frame,
                        sh_frame,
                        uv,
                        dpdu,
                        dpdv,
                        scene,
                        scene.bsdf(trimesh.bsdf_key()),
                        ShapeRef::TriangleMesh(trimesh),
                        ray.wavelengths.clone(),
                    ))
                }
            } else {
                None
            }
        } else {
            None
        }
    }

    #[allow(clippy::many_single_char_names)]
    pub fn shadow_ray_intersect<'a>(&self, trimesh: &'a TriangleMesh, ray: &ShadowRay) -> bool {
        let p0 = trimesh.vertex_positions()[self.indexes[0]];
        let p1 = trimesh.vertex_positions()[self.indexes[1]];
        let p2 = trimesh.vertex_positions()[self.indexes[2]];

        let dp1 = p1 - p0;
        let dp2 = p2 - p0;
        let h = ray.dir.cross(&dp2);
        let a = dp1.dot(&h);
        if a > -EPSILON && a < EPSILON {
            return false; // This ray is parallel to this triangle.
        }
        let f = 1.0 / a;
        let s = ray.origin - p0;
        let u = f * s.dot(&h);
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let q = s.cross(&dp1);
        let v = f * ray.dir.dot(&q);
        if v >= 0.0 && (u + v) <= 1.0 {
            // At this stage we can compute t to find out where the intersection point is on the line.
            let t = f * dp2.dot(&q);

            t > ray.min_t && t < ray.max_t
        } else {
            false
        }
    }

    pub fn area(&self, vertex_positions: &[Point3f]) -> Float {
        let p0 = vertex_positions[self.indexes[0]];
        let p1 = vertex_positions[self.indexes[1]];
        let p2 = vertex_positions[self.indexes[2]];
        let dp1 = p1 - p0;
        let dp2 = p2 - p0;
        0.5 * dp1.cross(&dp2).norm()
    }
}

impl Debug for Triangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Triangle [ indexes = {:?} ]", self.indexes)
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{
            browse_obj_file, configure_filename, ConfigurableUi, UpdateWith,
        },
        emitters::{area::AreaEmitterConfig, collimated::CollimatedEmitterConfig},
        mediums::homogeneous::HomogeneousConfig,
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    #[derive(PartialEq)]
    enum AddEmitterType {
        None,
        Area,
        Collimated,
    }

    impl UpdateWith<TriangleMeshConfig> for TriangleMesh {
        /// Updates a loaded mesh with a new config (therefore avoiding any useless mesh reloading)
        fn update_with(&mut self, config: TriangleMeshConfig) {
            if config.id() != self.config_id() {
                debug!("Updating from a configurable with distinct id!");
            }
            if !config.changed_filename {
                let new_to_world = config.to_world.into();

                // Compute the new transform resulting from cancelling
                // the previous one and applying the new one
                let prev_to_world_inv = self.to_world.inverse();
                let prev_to_world_transpose = self.to_world.transpose();
                let to_world_vertex = new_to_world * prev_to_world_inv;

                self.to_world = new_to_world;
                // Apply the new transform to the mesh
                self.vertex_positions
                    .iter_mut()
                    .for_each(|pos| *pos = to_world_vertex * *pos);

                if let Some(normals) = self.vertex_normals.as_mut() {
                    // We need to multiply the old normals by the transpose of the old transform
                    // and finally apply the inverse transpose of the new transform
                    let to_world_normal =
                        self.to_world.inverse().transpose() * prev_to_world_transpose;
                    normals
                        .iter_mut()
                        .for_each(|normal| *normal = to_world_normal * *normal);
                }
                self.bbox = TriangleMesh::compute_bbox(&self.vertex_positions);

                // Rebuild the pmf to sample a triangle proportional to its area
                let mut area_dist = Pmf::new(self.face_count);
                for triangle in self.triangles.iter().take(self.face_count) {
                    area_dist.add_value(triangle.area(&self.vertex_positions));
                }
                area_dist.normalize();
                self.area = area_dist.sum();
                self.inv_area = 1.0 / self.area;
                self.geometric_normals = config.geometric_normals;
                self.medium = config.medium.map(|config| config.into());

                self.vertex_tangents = if let Some(vt) = self.vertex_text_coords.as_ref() {
                    Some(TriangleMesh::compute_tangents(
                        &self.triangles,
                        &self.vertex_positions,
                        vt,
                    ))
                } else {
                    None
                };
            } else {
                *self = config.into()
            }
        }
    }

    impl ConfigurableUi for TriangleMeshConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            let mut medium_change = None;

            let emitter = if self.emitter.is_none() {
                ""
            } else {
                " emitter"
            };
            egui::CollapsingHeader::new(format!(
                "Triangle Mesh{} ({}) {}",
                emitter,
                self.filename
                    .file_name()
                    .map_or(Some("empty filename"), |f| f.to_str())
                    .unwrap(),
                if self.name != String::from("") {
                    String::from("(") + &self.name + ")"
                } else {
                    String::from("")
                }
            ))
            .id_source(self.id)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut self.name);
                });
                ui.vertical(|ui| {
                    ui.label("filename");

                    if let Some(new_filename) =
                        configure_filename(ui, &mut self.filename, &browse_obj_file)
                    {
                        self.filename = new_filename;
                        self.changed_filename = true;
                        should_update = true;
                    } else {
                        self.changed_filename = false;
                    }
                    if !FileManager::exists(&self.filename) {
                        ui.indent(format!("filename_env_{:?}", self.id), |ui| {
                            ui.colored_label(
                                egui::Color32::from_rgb(200, 100, 100),
                                "File does not exist",
                            );
                        });
                    }
                });
                if ui
                    .checkbox(&mut self.geometric_normals, "Use geometric normals")
                    .clicked()
                {
                    should_update = true;
                }
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tbsdf");
                    ui.add_space(-4.0);
                    ui.separator();
                    self.bsdf.configurable_ui(ui, ctx, scene_edits);
                });
                ui.add_space(4.0);
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tto_world");
                    ui.add_space(-4.0);
                    ui.separator();
                    ui.vertical(|ui| {
                        if self.to_world.configurable_ui(ui, ctx, scene_edits) {
                            should_update = true;
                        }
                    });
                });

                if let Some(emitter_config) = &mut self.emitter {
                    let mut remove_emitter = false;
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\temitter");
                        ui.add_space(-4.0);
                        ui.separator();

                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .on_hover_text("Remove the associated emitter")
                                .clicked()
                            {
                                remove_emitter = true;
                            }
                            emitter_config.configurable_ui(ui, ctx, scene_edits);
                        });
                    });
                    if remove_emitter {
                        self.emitter = None;
                        let config_id = self.id();
                        scene_edits.insert(
                            config_id,
                            Box::new(move |scene: &mut Scene| {
                                scene.remove_emitter_from_shape(config_id)
                            }),
                        );
                    }
                } else {
                    let mut emitter_add = AddEmitterType::None;

                    egui::ComboBox::from_id_source(format!("combobox_add_emitter_{:?}", self.id()))
                        .selected_text(format!("\t{:^24}", "➕ 💡"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut emitter_add,
                                AddEmitterType::Area,
                                "Area Emitter",
                            );
                            ui.selectable_value(
                                &mut emitter_add,
                                AddEmitterType::Collimated,
                                "Collimated Emitter",
                            );
                        });

                    let emitter_config_add = match emitter_add {
                        AddEmitterType::Area => {
                            Some(EmitterConfig::AreaEmitter(AreaEmitterConfig::default()))
                        }
                        AddEmitterType::Collimated => Some(EmitterConfig::CollimatedEmitter(
                            CollimatedEmitterConfig::default(),
                        )),
                        AddEmitterType::None => None,
                    };

                    if let Some(new_emitter_config) = emitter_config_add {
                        let new_emitter_config_clone = new_emitter_config.clone();
                        self.emitter = Some(new_emitter_config);
                        let config_id = self.id();
                        scene_edits.insert(
                            config_id,
                            Box::new(move |scene: &mut Scene| {
                                scene.add_emitter(new_emitter_config_clone, Some(config_id))
                            }),
                        );
                    }
                }

                if let Some(medium) = &mut self.medium {
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tmedium");
                        ui.add_space(-4.0);
                        ui.separator();

                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .on_hover_text("Remove the participating medium")
                                .clicked()
                            {
                                medium_change = Some(None);
                                should_update = true;
                            }
                            if medium.configurable_ui(ui, ctx, scene_edits) {
                                should_update = true;
                            }
                        });
                    });
                } else {
                    if ui
                        .button("➕ ☁")
                        .on_hover_text("Add a participating medium")
                        .clicked()
                    {
                        medium_change = Some(Some(MediumConfig::Homogeneous(
                            HomogeneousConfig::default(),
                        )));
                        should_update = true;
                    }
                }
            });

            if should_update {
                if let Some(new_medium) = medium_change {
                    self.medium = new_medium;
                }
                let new_config = self.clone();
                let new_config_id = new_config.id();
                scene_edits.insert(
                    new_config_id,
                    Box::new(move |scene: &mut Scene| {
                        scene.update_shape(new_config_id, new_config.into())
                    }),
                );
            }
            false
        }
    }
}
