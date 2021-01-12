use super::{BsdfPlugin, BsdfRecord};
use crate::gen_struct_config;
use crate::utils::{vector::*, Float};
use std::fmt::Display;

#[derive(Debug)]
pub struct RoughMirror {
    albedo: Color3f,
    fuzziness: Float,
}

gen_struct_config!(RoughMirrorConfig for RoughMirror, {
    albedo: Color3f where "default_albedo" = Color3f::default(),
    fuzziness: Float where "default_fuzziness" = 1.0
});

impl RoughMirror {
    pub fn new(config: RoughMirrorConfig) -> RoughMirror {
        RoughMirror {
            albedo: config.albedo,
            fuzziness: config.fuzziness,
        }
    }
}

impl RoughMirror {
    /// Reflects a directions in local coordinates
    #[inline(always)]
    fn _reflect(w: &Vector3f) -> Vector3f {
        Vector3f::new(-w.x, -w.y, w.z)
    }
}

impl BsdfPlugin for RoughMirror {
    // A simple labertian surface
    // fn scatter(&self, ray: &Ray, rec: &ItsRecord, sample: Vector2f) -> (Option<Ray>, Color3f) {
    //     let n = rec.sh_frame.n;
    //     let scatter_direction = reflect(ray.dir, &n);
    //     let scattered = Ray::new(
    //         rec.p,
    //         scatter_direction + self.fuzziness * warp::square_to_uniform_sphere(sample),
    //         ray.time,
    //     );
    //     if scattered.dir().dot(&n) > 0.0 {
    //         (Some(scattered), self.albedo)
    //     } else {
    //         (None, self.albedo)
    //     }
    // }

    fn sample(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        todo!()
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
