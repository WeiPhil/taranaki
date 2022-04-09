#![allow(dead_code)]

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

use super::{
    frame::Frame, mipmap::Mipmap, pmf::Pmf, Float, ScalarFloat, INV_2PI, INV_4PI, INV_PI, PI,
};
use crate::base::vector::*;

/// Returns the cartesian coordinates corresponding to theta, phi and r in spherical coordinates
pub fn cartesian_from_spherical(theta: Float, phi: Float, r: Float) -> Vector3f {
    let (sin_theta, cos_theta) = theta.sin_cos();
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(
        r * sin_theta * cos_phi,
        r * sin_theta * sin_phi,
        r * cos_theta,
    )
}

pub fn square_to_random_unit_vector(sample: Vector2f) -> Vector3f {
    let a = 2.0 * PI * sample[0];
    let z = 2.0 * sample[1] - 1.0;
    let r = (1.0 - z * z).sqrt();
    Vector3f::new(r * a.cos(), r * a.sin(), z)
}

pub fn square_to_cosine_hemisphere(sample: Vector2f) -> Vector3f {
    let phi = sample[1] * 2.0 * PI;
    let sin_theta = (sample[0]).sqrt();
    let cos_theta = (1.0 - sample[0]).sqrt();
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta)
}

pub fn square_to_cosine_hemisphere_pdf(v: &Vector3f) -> Float {
    Frame::cos_theta(v) * INV_PI
}

pub fn square_to_uniform_sphere(sample: Vector2f) -> Vector3f {
    let z = 2.0 * sample[0] - 1.0;
    let r = (1.0 - (z * z)).sqrt();
    let phi = 2.0 * PI * sample[1];
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(r * cos_phi, r * sin_phi, z)
}

pub fn square_to_uniform_sphere_pdf() -> Float {
    Float::from(INV_4PI)
}

pub fn square_to_uniform_hemisphere_pdf(v: &Vector3f) -> Float {
    if Frame::cos_theta(v) < 0.0 {
        Float::from(0.0)
    } else {
        Float::from(INV_2PI)
    }
}

pub fn square_to_uniform_hemisphere(sample: Vector2f) -> Vector3f {
    let z = 2.0 * sample.x - 1.0;
    let r = (1.0 - (z * z)).sqrt();
    let phi = PI * sample.y;
    let (sin_phi, cos_phi) = phi.sin_cos();
    let x = r * sin_phi;
    let y = r * cos_phi;
    let result = Vector3f::new(x, y, z);
    if result.dot(&Normal3f::new(0.0, 0.0, 1.0)) < 0.0 {
        -result
    } else {
        result
    }
}

pub fn square_to_uniform_disk(sample: Vector2f) -> Vector2f {
    let r = (sample[0]).sqrt();
    let theta = 2.0 * PI * sample[1];
    let (sin_theta, cos_theta) = theta.sin_cos();
    Vector2f::new(r * cos_theta, r * sin_theta)
}

/// Linear interpolation between start and end given a fraction
pub fn lerp_1d(frac: Float, start: Float, end: Float) -> Float {
    (start * (1.0 - frac)) + (end * frac)
}

/// A hierarchical warping strategy given a mipmap
#[derive(Debug, Clone)]
pub struct HierarchicalWarp {
    /// The mipmap used for the hierarchical sampling
    mipmap: Mipmap,
    /// The precomputed inverse resolution of the level 0 mipmap
    root_inv_res: Vector2f,
    /// The resolution of the level 0 mipmap
    root_res: Vector2s,
    /// The precomputed weight to normalize and rescale the pdf of the sampling strategy
    pdf_weighting: Float,
}

/**
 *  This is an implementation of the hierarchical sampling for environment maps described in
 *  "Wavelet importance sampling: efficiently evaluating products of complex functions, Petrik et al. 2005"
*/
impl HierarchicalWarp {
    pub fn new(mipmap: Mipmap) -> HierarchicalWarp {
        let widht = mipmap.width_at(0) as ScalarFloat;
        let height = mipmap.height_at(0) as ScalarFloat;
        let inv_width = 1.0 / widht;
        let inv_height = 1.0 / height;
        let pdf_weighting = widht * height / mipmap.mip_at(0).iter().flatten().sum::<Float>();
        HierarchicalWarp {
            root_res: Vector2s::new(mipmap.width_at(0), mipmap.height_at(0)),
            root_inv_res: Vector2f::new(inv_width, inv_height),
            mipmap,
            pdf_weighting,
        }
    }

    /// Samples a discrete position in the hierarchical structure and the associated probability
    /// The sample can be safely reused for further uses
    fn sample_discrete_reuse(&self, sample: &mut Vector2f) -> (Vector2s, Float) {
        // The sampled position, during the traversal corresponds to the top left corner
        let mut sampled_pos = Vector2s::zeros();
        let mut level = self.mipmap.levels() - 1;

        // The last level is a 1d distribution
        let mut pdf = Float::from(1.0);

        let (width, height) = (self.mipmap.width_at(level), self.mipmap.height_at(level));
        // First handle the special case of the last level
        if height != width {
            if height == 1 {
                // 1d distribution along x
                let mut pmf = Pmf::new(width);
                for x in 0..width {
                    pmf.add_value(self.mipmap.lookup(x, 0, level));
                }
                pmf.normalize();
                // Sample the 1d discrete distribution
                let (idx, pdf_1d) = pmf.sample_reuse_pdf(&mut sample.x);
                sampled_pos.x += idx;
                pdf *= pdf_1d;
            } else if width == 1 {
                // 1d distribution along y
                let mut pmf = Pmf::new(height);
                for y in 0..height {
                    pmf.add_value(self.mipmap.lookup(0, y, level));
                }
                pmf.normalize();
                let (idx, pdf_1d) = pmf.sample_reuse_pdf(&mut sample.x);
                sampled_pos.y += idx;
                pdf *= pdf_1d;
            }
        }

        if level != 0 {
            sampled_pos.x *= 2;
            sampled_pos.y *= 2;
            level -= 1;
        } else {
            return (sampled_pos, pdf);
        }

        loop {
            // create a 1d pmf from which to sample
            let mut pmf = Pmf::new(4);
            // top left
            pmf.add_value(self.mipmap.lookup(sampled_pos.x, sampled_pos.y, level));
            // top right
            pmf.add_value(self.mipmap.lookup(sampled_pos.x + 1, sampled_pos.y, level));
            // bottom left
            pmf.add_value(self.mipmap.lookup(sampled_pos.x, sampled_pos.y + 1, level));
            // bottom right
            pmf.add_value(
                self.mipmap
                    .lookup(sampled_pos.x + 1, sampled_pos.y + 1, level),
            );
            pmf.normalize();

            let (idx, pdf_1d) = pmf.sample_reuse_pdf(&mut sample.x);
            assert!(pdf_1d != 0.0);
            pdf *= pdf_1d;
            // Offset for next level or terminate
            sampled_pos.x += idx % 2;
            sampled_pos.y += idx / 2;

            // If we haven't reached the top level adjust sampled_pos else finish
            if level != 0 {
                sampled_pos.x *= 2;
                sampled_pos.y *= 2;
            } else {
                break;
            }
            level -= 1;
        }
        (sampled_pos, pdf)
    }

    /// Samples the uv coordinate in the hierarchical structure and the associated probability
    pub fn sample(&self, sample: Vector2f) -> (Vector2f, Float) {
        let mut sample = sample;
        assert!(sample.x >= 0.0);
        assert!(sample.y >= 0.0);
        let (sampled_pos, pdf) = self.sample_discrete_reuse(&mut sample);

        // Transform the sampled position to the continous coordinates in [0,1]x[0,1] and adjusts the pdf
        (
            Vector2f::new(
                (sampled_pos.x as ScalarFloat + sample.x) * self.root_inv_res.x,
                (sampled_pos.y as ScalarFloat + sample.y) * self.root_inv_res.y,
            ),
            pdf * (self.root_res.x * self.root_res.y) as ScalarFloat,
        )
    }

    /// Probability of sampling the sampled position in [0,1]x[0,1]
    pub fn pdf(&self, sampled_pos: Vector2f) -> Float {
        let x =
            (ScalarFloat::from((sampled_pos.x * self.mipmap.width_at(0) as ScalarFloat).floor())
                as usize)
                .clamp(0, self.mipmap.width_at(0) - 1);
        let y =
            (ScalarFloat::from((sampled_pos.y * self.mipmap.height_at(0) as ScalarFloat).floor())
                as usize)
                .clamp(0, self.mipmap.height_at(0) - 1);
        self.mipmap.lookup(x, y, 0) * self.pdf_weighting
    }
}

#[test]
#[ignore]
fn hierachical_sampling() {
    use super::bitmap::{BitmapStorage, DataFormat};
    use crate::samplers::{
        IndependentSampler, IndependentSamplerConfig, Sampler, SamplerInterface,
    };
    use std::path::PathBuf;

    let mut filename = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    filename.push("tests/data/color_5x7.exr");

    let bitmap = BitmapStorage::load_from_file(&filename, DataFormat::Rgb).unwrap();

    let mut sampler = Sampler::from(IndependentSampler::from(IndependentSamplerConfig::default()));

    let hierarchical = HierarchicalWarp::new(Mipmap::new(&bitmap, true));

    let res = Vector2s::new(
        hierarchical.mipmap.width_at(0),
        hierarchical.mipmap.height_at(0),
    );

    let nun_frequencies = 1000000;
    let mut sampling_frequencies = vec![0.0; res.x * res.y];
    for _ in 0..nun_frequencies {
        let mut sample = sampler.next_2d();

        let (pos, pdf) = hierarchical.sample_discrete_reuse(&mut sample);
        // Add frequency
        if pdf != 0.0 {
            sampling_frequencies[res.x * pos.y + pos.x] += 1.0;
        }
    }

    // Bitmap::new_luminance(sampling_frequencies, res).write(&PathBuf::from(format!(
    //     "../data/tests/tmp/{}_frequencies.exr",
    //     file
    // )));
}
