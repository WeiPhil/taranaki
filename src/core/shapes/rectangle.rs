use crate::{
    core::{
        bbox::Bbox,
        bsdfs::{Bsdf, Diffuse},
        emitters::Emitter,
        ray::Ray,
    },
    utils::{frame::Frame, vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, Shape, ShapeId, ShapePlugin};

#[derive(Debug)]
pub enum Axis {
    XY,
    XZ,
    YZ,
}

/** A z axis aligned rectangle
 *  Rectangles can both be shapes or primitives depending on the context.
 *  For example, if used to form a cube they will be considered primitives while they
 *  can also be used in isolation, similar to how spheres are both considered a shape and a primitive.
 */
#[derive(Debug)]
pub struct Rectangle {
    /// Unique shape id added at creation (points to the parent if considered a primitive)
    shape_id: ShapeId,
    /// On which axis the rectangle leaves (TODO: remove when adding transformations)
    axis: Axis,
    coords_0: Point2f, //> limits of first axis  eg. for Axis::XY -> X
    coords_1: Point2f, //> limits of second axis eg. for Axis::XY -> Y
    fixed: Float,      //> fixed component       eg. for Axis::XY -> Z
    bsdf: Arc<Bsdf>,
    emitter: Option<Emitter>,
    is_primitive: bool,
}

impl Rectangle {
    pub fn new(
        axis: Axis,
        coords_0: Point2f,
        coords_1: Point2f,
        fixed: Float,
        bsdf: Arc<Bsdf>,
    ) -> Rectangle {
        Rectangle {
            shape_id: Shape::gen_shape_id(),
            axis,
            coords_0,
            coords_1,
            fixed,
            bsdf,
            emitter: None,
            is_primitive: false,
        }
    }

    pub fn new_as_primitive(
        shape_id: ShapeId,
        axis: Axis,
        coords_0: Point2f,
        coords_1: Point2f,
        fixed: Float,
        bsdf: Arc<Bsdf>,
    ) -> Rectangle {
        Rectangle {
            shape_id: shape_id,
            axis,
            coords_0,
            coords_1,
            fixed,
            bsdf,
            emitter: None,
            is_primitive: true,
        }
    }

    pub fn new_as_emitter(
        axis: Axis,
        coords_0: Point2f,
        coords_1: Point2f,
        fixed: Float,
        emitter: Emitter,
    ) -> Rectangle {
        Rectangle {
            shape_id: Shape::gen_shape_id(),
            axis,
            coords_0,
            coords_1,
            fixed,
            bsdf: Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::zeros()))),
            emitter: Some(emitter),
            is_primitive: false,
        }
    }

    /// Computes the uv coordinates for a rectangle.
    fn get_uv(&self, pos: Point3f) -> Point2f {
        let swizzled_pos = match self.axis {
            Axis::XY => pos.xyz(),
            Axis::XZ => pos.xzy(),
            Axis::YZ => pos.yzx(),
        };

        Point2f::new(
            (swizzled_pos.x - self.coords_0[0]) / (self.coords_0[1] - self.coords_0[0]),
            (swizzled_pos.y - self.coords_1[0]) / (self.coords_1[1] - self.coords_1[0]),
        )
    }
}

impl ShapePlugin for Rectangle {
    fn get_num_primitives(&self) -> usize {
        1
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    #[inline(always)]
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
        self.ray_intersect(0, ray, t_min, t_max)
    }

    fn ray_intersect(
        &self,
        _idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord> {
        // instead of rewritting the whole function we just order the component accordingly to the plane's orientation
        // the base algorithm is the one for XY aligned planes
        let (swizzled_origin, swizzled_dir) = match self.axis {
            Axis::XY => (ray.origin().xyz(), ray.dir().xyz()),
            Axis::XZ => (ray.origin().xzy(), ray.dir().xzy()),
            Axis::YZ => (ray.origin().yzx(), ray.dir().yzx()),
        };

        let t = (self.fixed - swizzled_origin.z) / swizzled_dir.z;

        if t < t_min || t > t_max {
            return None;
        }

        let coord_0 = swizzled_origin.x + t * swizzled_dir.x;
        let coord_1 = swizzled_origin.y + t * swizzled_dir.y;
        let n = match self.axis {
            Axis::XY => Normal3f::new(0.0, 0.0, 1.0),
            Axis::XZ => Normal3f::new(0.0, 1.0, 0.0),
            Axis::YZ => Normal3f::new(1.0, 0.0, 0.0),
        };

        if coord_0 < self.coords_0[0]
            || coord_0 > self.coords_0[1]
            || coord_1 < self.coords_1[0]
            || coord_1 > self.coords_1[1]
        {
            return None;
        }

        let front_face = ray.dir().dot(&n) < 0.0;
        let p = ray.at(t);

        // Both the shading and geometric frame are equivalent for rectangles
        let sh_frame = if front_face {
            Frame::from_vector(n)
        } else {
            Frame::from_vector(-n)
        };
        let geo_frame = sh_frame.clone();

        Some(ItsRecord::new(
            t,
            p,
            geo_frame,
            sh_frame,
            self.get_uv(p),
            &self.bsdf,
            front_face,
            self.emitter(),
        ))
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        // instead of rewritting the whole function we just order the component accordingly to the plane's orientation
        // the base algorithm is the one for XY aligned planes
        let (swizzled_origin, swizzled_dir) = match self.axis {
            Axis::XY => (ray.origin().xyz(), ray.dir().xyz()),
            Axis::XZ => (ray.origin().xzy(), ray.dir().xzy()),
            Axis::YZ => (ray.origin().yzx(), ray.dir().yzx()),
        };

        let t = (self.fixed - swizzled_origin.z) / swizzled_dir.z;

        if t < t_min || t > t_max {
            return false;
        }

        let coord_0 = swizzled_origin.x + t * swizzled_dir.x;
        let coord_1 = swizzled_origin.y + t * swizzled_dir.y;

        if coord_0 < self.coords_0[0]
            || coord_0 > self.coords_0[1]
            || coord_1 < self.coords_1[0]
            || coord_1 > self.coords_1[1]
        {
            return false;
        }

        return true;
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox> {
        match self.axis {
            Axis::XY => Some(Bbox::new(
                Point3f::new(self.coords_0[0], self.coords_1[0], self.fixed - 1e-4),
                Point3f::new(self.coords_0[1], self.coords_1[1], self.fixed + 1e-4),
            )),
            Axis::XZ => Some(Bbox::new(
                Point3f::new(self.coords_0[0], self.fixed - 1e-4, self.coords_1[0]),
                Point3f::new(self.coords_0[1], self.fixed + 1e-4, self.coords_1[1]),
            )),
            Axis::YZ => Some(Bbox::new(
                Point3f::new(self.fixed - 1e-4, self.coords_0[0], self.coords_1[0]),
                Point3f::new(self.fixed + 1e-4, self.coords_0[1], self.coords_1[1]),
            )),
        }
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> &Option<Emitter> {
        &self.emitter
    }
}

/// Printing Rectangle
impl Display for Rectangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Rectangle [ coords_0 = {:?}
            coords_1 = {:?} 
            fixed = {}
            bsdf = {}
            bbox = {} ]",
            self.coords_0.as_slice(),
            self.coords_1.as_slice(),
            self.fixed,
            self.bsdf,
            self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
