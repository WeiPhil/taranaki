use crate::shapes::{PrimIdx, ShapePlugin, ShapeRef};
use crate::{
    ray::Ray,
    shapes::{ItsRecord, TriangleMesh},
    utils::{frame::Frame, vector::*, Float},
};
use std::fmt::Display;

#[derive(Debug, Clone)]
/// A triangle only stores the indices to the three vertices stored in a some vertex buffer (usually vertex_positions in a TriMesh)
pub struct Triangle {
    pub indexes: [usize; 3],
}

impl Triangle {
    /// Ray-triangle intersection using the Moeller and Trumbore algorithm (https://en.wikipedia.org/wiki/M%C3%B6ller%E2%80%93Trumbore_intersection_algorithm)
    #[allow(clippy::many_single_char_names)]
    pub fn ray_intersect<'its>(
        idx: PrimIdx,
        trimesh: &'its TriangleMesh,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord<'its>> {
        let triangle = &trimesh.triangles()[idx];

        let idx0 = triangle.indexes[0];
        let idx1 = triangle.indexes[1];
        let idx2 = triangle.indexes[2];

        let p0: Point3f = trimesh.vertex_positions()[idx0];
        let p1: Point3f = trimesh.vertex_positions()[idx1];
        let p2: Point3f = trimesh.vertex_positions()[idx2];

        let edge1: Vector3f = p1 - p0;
        let edge2: Vector3f = p2 - p0;
        let h: Vector3f = ray.dir().cross(&edge2);

        let det = edge1.dot(&h);
        if det > -1.0e-8 && det < 1.0e-8 {
            return None; // If This ray is parallel to this triangle.
        }
        let f = 1.0 / det;
        let s: Vector3f = ray.origin() - p0;

        // Using barycentric coordinates u and v check for intersection
        let u = f * s.dot(&h);
        if u < 0.0 || u > 1.0 {
            return None;
        }
        let q = s.cross(&edge1);
        let v = f * ray.dir().dot(&q);
        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        // At this stage we can compute t to find out where the intersection point is on the line.
        let t = f * edge2.dot(&q);
        // println!("t_min: {} t_max : {} t : {}", t_min, t_max, t);

        if t > t_min && t < t_max {
            let n = edge1.cross(&edge2).normalize();
            // println!("t_min: {} t_max : {} t : {}", t_min, t_max, t);

            // An intersection was found and we can fill the intersection record
            // Get the barycentric coordinates
            let bary = Vector3f::new(1.0 - (u + v), u, v);

            let front_face = ray.dir().dot(&n) < 0.0;

            // For better precision calculate p using barycentric coordinates
            let p =
                Point3f::from((bary.x * p0).coords + (bary.y * p1).coords + (bary.z * p2).coords);

            let geo_frame = if front_face {
                Frame::from_vector(n)
            } else {
                Frame::from_vector(-n)
            };
            // If vertex normals are available compute correct shading frame else fallback to geo_frame
            let sh_frame = if let Some(vertex_normals) = trimesh.vertex_normals() {
                if front_face {
                    Frame::from_vector(
                        (bary.x * vertex_normals[idx0]
                            + bary.y * vertex_normals[idx1]
                            + bary.z * vertex_normals[idx2])
                            .normalize(),
                    )
                } else {
                    Frame::from_vector(
                        -(bary.x * vertex_normals[idx0]
                            + bary.y * vertex_normals[idx1]
                            + bary.z * vertex_normals[idx2])
                            .normalize(),
                    )
                }
            } else {
                geo_frame.clone()
            };

            // TODO : replace U,V with the given texture coordinates!

            Some(ItsRecord::new(
                sh_frame.to_local(&-ray.dir()), // TODO: Add condition if flat normals
                t,
                p,
                geo_frame,
                sh_frame,
                Point2f::from(bary.yz()),
                trimesh.bsdf(),
                ShapeRef::TriangleMesh(trimesh),
            ))
        } else {
            None
        }
    }

    #[allow(clippy::many_single_char_names)]
    pub fn shadow_ray_intersect<'a>(
        idx: PrimIdx,
        trimesh: &'a TriangleMesh,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> bool {
        let triangle = &trimesh.triangles()[idx];

        let idx0 = triangle.indexes[0];
        let idx1 = triangle.indexes[1];
        let idx2 = triangle.indexes[2];

        let p0: Point3f = trimesh.vertex_positions()[idx0];
        let p1: Point3f = trimesh.vertex_positions()[idx1];
        let p2: Point3f = trimesh.vertex_positions()[idx2];

        let edge1: Vector3f = p1 - p0;
        let edge2: Vector3f = p2 - p0;
        let h: Vector3f = ray.dir().cross(&edge2);
        let a = edge1.dot(&h);
        if a > -Float::EPSILON && a < Float::EPSILON {
            return false; // This ray is parallel to this triangle.
        }
        let f = 1.0 / a;
        let s: Vector3f = ray.origin() - p0;
        let u = f * s.dot(&h);
        if u < 0.0 || u > 1.0 {
            return false;
        }
        let q = s.cross(&edge1);
        let v = f * ray.dir().dot(&q);
        if v < 0.0 || u + v > 1.0 {
            return false;
        }

        // At this stage we can compute t to find out where the intersection point is on the line.
        let t = f * edge2.dot(&q);

        t > t_min && t < t_max
    }
}

/// Printing MovingTriangle
impl Display for Triangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Triangle [ indexes = {:?} ]", self.indexes)
    }
}
