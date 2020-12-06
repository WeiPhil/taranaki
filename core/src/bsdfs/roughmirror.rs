use super::{BsdfPlugin, BsdfRecord};
use crate::utils::{frame::Frame, vector::*, warp, Float};
use std::fmt::Display;

#[derive(Debug)]
pub struct RoughMirror {
    albedo: Color3f,
    fuzziness: Float,
}

impl RoughMirror {
    pub fn new(albedo: Color3f, fuzziness: Float) -> RoughMirror {
        RoughMirror { albedo, fuzziness }
    }
}

impl RoughMirror {
    /// Reflects a directions in local coordinates
    #[inline(always)]
    fn reflect(w: &Vector3f) -> Vector3f {
        Vector3f::new(-w.x, -w.y, w.z)
    }
}

impl BsdfPlugin for RoughMirror {
    // A simple labertian surface
    // fn scatter(&self, ray: &Ray, rec: &ItsRecord, sample: Vector2f) -> (Option<Ray>, Color3f) {
    //     let n = rec.sh_frame.n;
    //     let scatter_direction = reflect(ray.dir(), &n);
    //     let scattered = Ray::new(
    //         rec.p,
    //         scatter_direction + self.fuzziness * warp::square_to_uniform_sphere(sample),
    //         ray.time(),
    //     );
    //     if scattered.dir().dot(&n) > 0.0 {
    //         (Some(scattered), self.albedo)
    //     } else {
    //         (None, self.albedo)
    //     }
    // }

    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        let wo = Some(
            Self::reflect(&bsdf_rec.wi) + self.fuzziness * warp::square_to_uniform_sphere(sample),
        );

        if Frame::cos_theta(&bsdf_rec.wo.unwrap()) > 0.0 {
            self.albedo
        } else {
            Color3f::zeros()
        }
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        todo!()
    }
}

/// Printing RoughMirror
impl Display for RoughMirror {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "RoughMirror [ albedo = {:?}
            fuzziness = {} ]",
            self.albedo.as_slice(),
            self.fuzziness,
        )
    }
}
