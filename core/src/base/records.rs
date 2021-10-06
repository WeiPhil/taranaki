use crate::bsdfs::BsdfInterface;
use crate::mediums::MediumRef;
use crate::scene::Scene;
use crate::{
    base::{frame::Frame, vector::*, Float},
    bsdfs::Bsdf,
    emitters::Emitter,
    shapes::{ShapeInterface, ShapeRef},
};
use std::fmt::Debug;

#[cfg(feature = "spectral")]
use super::spectrum::SampledWavelengths;
use super::spectrum::Spectrum;
/// The different type of sampling measures used for query records
#[derive(Copy, Debug, Clone, PartialEq)]
pub enum Measure {
    Unknown,
    Dirac,
    Area,
    SolidAngle,
}

bitflags! {
    pub struct BsdfLobe: u32 {
        /* Types of BSDF lobes */
        const NULL = 0x1;
        const DIRAC_REFLECTION = 0x2;
        const DIRAC_TRANSMISSION = 0x4;
        const DIFFUSE_REFLECTION = 0x8;
        const DIFFUSE_TRANSMISSION = 0x10;
        const GLOSSY_REFLECTION = 0x20;
        const GLOSSY_TRANSMISSION = 0x40;
        /* Properties of BSDFs (not used as a sampled component) */
        // Indicates wether the lobes of the bsdf can be sampled on the front or backside of the geometry
        const FRONT_SIDE = 0x80;
        const BACK_SIDE = 0x100;
        const ANISOTROPIC = 0x200;
        /* Combinations of sampled types */
        const DIRAC = Self::NULL.bits | Self::DIRAC_REFLECTION.bits | Self::DIRAC_TRANSMISSION.bits;
        const DIFFUSE = Self::DIFFUSE_REFLECTION.bits | Self::DIFFUSE_TRANSMISSION.bits;
        const GLOSSY = Self::GLOSSY_REFLECTION.bits | Self::GLOSSY_TRANSMISSION.bits;
        const SMOOTH = Self::DIFFUSE.bits | Self::GLOSSY.bits;
        const TRANSMISSION = Self::NULL.bits | Self::GLOSSY_TRANSMISSION.bits | Self::DIFFUSE_TRANSMISSION.bits | Self::DIRAC_TRANSMISSION.bits;
    }
}

#[derive(Clone)]
pub struct BsdfRecord<'its> {
    /// Reference to the intersection record
    pub its: &'its ItsRecord<'its>,

    /// Incident direction in local coordinates
    pub wi: Vector3f,

    /// Outgoing sampled direction in local coordinates
    pub wo: Option<Vector3f>,

    /**
     *  The relative index of refraction to account for the solid angle
     *  compression at refractive interfaces.
     */
    pub eta: Float,

    /// The sambled bsdf lobe
    pub sampled_lobe: BsdfLobe,

    /// The associated measure for evaluating the reflectance function and the pdf.
    /// If not specified this defaults to SolidAngle measure.
    /// Note that the sampling process is not affected by the chosen measure.
    pub measure: Measure,

    #[cfg(feature = "spectral")]
    /// The incident wavelengths at the intersection
    pub wavelengths: SampledWavelengths,

    #[cfg(feature = "spectral")]
    /// The probability of sampling the current path with the associated wavelengths
    pub wavelengths_pdfs: Spectrum,
}

impl<'its> BsdfRecord<'its> {
    /// Create a new BsdfRecord with an unitialized outgoing direction from an intersection record
    pub fn from_its(its: &'its ItsRecord) -> BsdfRecord<'its> {
        #[cfg(feature = "rgb")]
        {
            BsdfRecord {
                its,
                wi: its.wi,
                wo: None,
                eta: 1.0,
                sampled_lobe: BsdfLobe::empty(),
                measure: Measure::SolidAngle,
            }
        }
        #[cfg(feature = "spectral")]
        {
            BsdfRecord {
                its,
                wi: its.wi,
                wo: None,
                eta: 1.0,
                sampled_lobe: BsdfLobe::empty(),
                measure: Measure::SolidAngle,
                wavelengths: its.wavelengths.clone(),
                wavelengths_pdfs: its.wavelengths_pdfs.clone(),
            }
        }
    }

    /// Fills the record with the specified outgoing direction
    pub fn with_wo(mut self, wo: Vector3f) -> Self {
        self.wo = Some(wo);
        self
    }

    // Sets a measure for evaluating the function and the pdf
    pub fn with_measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }
}

/// Structure holding information about a medium interaction
pub struct MediumRecord<'medium> {
    /// Absorption coefficient of the collided particle
    pub mu_a: Spectrum,

    /// Scattering coefficient of the collided particle
    pub mu_s: Spectrum,

    /// The probability of sampling distance t in the volume
    pub dist_pdf: Float,

    /// The sampled position along the ray (in world coordinates)
    pub pos: Point3f,

    /// The sampled distance t
    pub t: Float,

    /// The sampled transmittance
    pub transmittance: Spectrum,

    /// The incident ray direction at the collided particle in world coordinates
    pub wi: Vector3f,

    /// A reference to the underlying medium
    pub medium: MediumRef<'medium>,

    #[cfg(feature = "spectral")]
    /// The incident wavelengths at the collided particle
    pub wavelengths: SampledWavelengths,
}

#[derive(Clone)]
pub struct PhaseRecord {
    /// Incident direction in **world** coordinates
    pub wi: Vector3f,

    /// Outgoing sampled direction in **world** coordinates
    pub wo: Option<Vector3f>,

    /// The associated measure for evaluating the phase function and the pdf.
    /// If not specified this defaults to SolidAngle measure.
    /// Note that the sampling process is not affected by the chosen measure.  
    pub measure: Measure,

    #[cfg(feature = "spectral")]
    /// The incident wavelengths at the intersection
    pub wavelengths: SampledWavelengths,
}

impl PhaseRecord {
    /// Create a new PhaseRecord with an unitialized outgoing direction constructed from a ray
    pub fn from_medium_rec(medium_rec: &MediumRecord) -> PhaseRecord {
        #[cfg(feature = "rgb")]
        {
            PhaseRecord {
                wi: medium_rec.wi,
                wo: None,
                measure: Measure::SolidAngle,
            }
        }
        #[cfg(feature = "spectral")]
        {
            PhaseRecord {
                wi: medium_rec.wi,
                wo: None,
                measure: Measure::SolidAngle,
                wavelengths: medium_rec.wavelengths.clone(),
            }
        }
    }

    /// Fills the record with the specified outgoing direction
    pub fn with_wo(mut self, wo: Vector3f) -> Self {
        self.wo = Some(wo);
        self
    }

    // Sets a measure for evaluating the function and the pdf
    pub fn with_measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }
}

/// An intersection record storing all the relevant information to represent the information at an intersection.
#[derive(Clone)]
pub struct ItsRecord<'its> {
    /// The incident ray's direction (in local coordinates)
    pub wi: Vector3f,

    /// The distance travelled along a ray
    pub t: Float,

    /// The position in world coordinates of the intersection
    pub pos: Point3f,

    /// The geometric frame of the intersection using the true geometry normal
    pub geo_frame: Frame,

    /// The shading frame of the intersection with interpolated vertex normals
    pub sh_frame: Frame,

    /// Partial derivative of the intersection point with respect to the u-parameterization of the surface
    pub dpdu: Vector3f,

    /// Partial derivative of the intersection point with respect to the v-parameterization of the surface
    pub dpdv: Vector3f,

    /// The uv coordinate at the intersection
    pub uv: Point2f,

    /// A refernce to the BSDF at the intersection point
    pub bsdf: &'its Bsdf,

    /// A reference to the underlying shape if any
    pub shape: ShapeRef<'its>,

    #[cfg(feature = "spectral")]
    /// The wavelengths at the intersection
    pub wavelengths: SampledWavelengths,

    #[cfg(feature = "spectral")]
    /// The probability of sampling the current path with the associated wavelengths
    pub wavelengths_pdfs: Spectrum,
}

/// An intersection record filled when tracing against the acceleration datastructure
impl<'its> ItsRecord<'its> {
    #[cfg(feature = "rgb")]
    pub fn new(
        wi: Vector3f,
        t: Float,
        pos: Point3f,
        geo_frame: Frame,
        sh_frame: Frame,
        uv: Point2f,
        dpdu: Vector3f,
        dpdv: Vector3f,
        bsdf: &'its Bsdf,
        shape: ShapeRef<'its>,
    ) -> ItsRecord<'its> {
        ItsRecord {
            wi,
            t,
            pos,
            geo_frame,
            sh_frame,
            dpdu,
            dpdv,
            uv,
            bsdf,
            shape,
        }
    }

    #[cfg(feature = "spectral")]
    pub fn new(
        wi: Vector3f,
        t: Float,
        pos: Point3f,
        geo_frame: Frame,
        sh_frame: Frame,
        uv: Point2f,
        dpdu: Vector3f,
        dpdv: Vector3f,
        bsdf: &'its Bsdf,
        shape: ShapeRef<'its>,
        wavelengths: SampledWavelengths,
        wavelengths_pdfs : Spectrum,
    ) -> ItsRecord<'its> {
        ItsRecord {
            wi,
            t,
            pos,
            geo_frame,
            sh_frame,
            uv,
            dpdu,
            dpdv,
            bsdf,
            shape,
            wavelengths,
            wavelengths_pdfs
        }
    }

    /// Converts a vector from world coordinates to local coordinates (synthesis operator)
    pub fn to_local(&self, v: &Vector3f) -> Vector3f {
        self.sh_frame.to_local(v)
    }

    /// Converts a vector from local coordinates to world coordinates (analysis operator)
    pub fn to_world(&self, v: &Vector3f) -> Vector3f {
        self.sh_frame.to_world(v)
    }
}

impl Debug for ItsRecord<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nItsRecord [ wi = {}
            t = {}
            p = {:?} 
            geo_frame = {:?} 
            sh_frame = {:?} 
            uv = {:?},
            shape = {:?} ]",
            self.wi,
            self.t,
            self.pos.coords.as_slice(),
            self.geo_frame,
            self.sh_frame,
            self.uv.coords.as_slice(),
            self.shape,
        )
    }
}

/**
 *  A structure representing a position record on a surface.
 *  This can be used when sampling the incident radiance at some reference point (e.g. next-event estimation)
 *  Options are either filled by the sampling process or by passing an emitter intersection to self.to_query(emit_its)
 *  using the builder pattern. (e.g for estimating the probability of sampling a certain direction with another strategy)
 */
#[derive(Debug, Clone)]
pub struct PositionRecord {
    /// Position on the shape in world coordinates
    pub pos: Point3f,
    /// Normal on the shape in world coordinates
    pub n: Normal3f,
    /// Probability of sampling the returned position (invalid if measure = Measure::Unknown)
    pub pdf: Float,
    /// The associated pdf measure
    pub measure: Measure,
}

impl PositionRecord {
    /**
     *  Creates a new PositionRecord with unknown measure and probabiliy 0.
     */
    pub fn new(pos: Point3f, n: Normal3f) -> Self {
        PositionRecord {
            pos,
            n,
            measure: Measure::Unknown,
            pdf: 0.0,
        }
    }

    /**
     *  Creates a new PositionRecord from an intersection record
     *  with unknown measure and probabiliy 0.
     */
    pub fn from_its(its: &ItsRecord) -> Self {
        PositionRecord {
            pos: its.pos,
            n: its.sh_frame.n,
            measure: Measure::Unknown,
            pdf: 0.0,
        }
    }

    /// Sets a measure for evaluating the function and the pdf
    pub fn with_measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    /// Sets the probability of sampling that position
    pub fn with_pdf(mut self, pdf: Float) -> Self {
        self.pdf = pdf;
        self
    }
}

/**
 *  A structure representing a record for direct illumination.
 *  This is used when sampling the incident radiance at some reference point.
 *  Options aswell as the measure are either filled by the sampling process or by using
 *  one of the appropriate builder functions provided. (e.g for estimating the probability
 *  of sampling a certain direction with another strategy)
 */
pub struct DirectLightRecord<'its> {
    /// The associated measure for evaluating the direct lighting and the pdf.
    /// If not specified this defaults to SolidAngle measure.
    /// Note that the sampling process is not affected by the chosen measure.
    pub measure: Measure,

    /// The reference intersection
    pub ref_its: &'its ItsRecord<'its>,

    /// An optional reference normal (in world coordinates)
    pub ref_n: Option<Normal3f>,

    /// Sampled position on the emitter in world coordinates
    pub emit_pos_rec: Option<PositionRecord>,

    /// Unit direction towards the emitter in world coordinates (emit_its.pos - self.ref_pos)
    pub dir: Option<Vector3f>,

    /// Distance between the emitter and the reference point
    pub dist: Option<Float>,

    /// Probability of sampling that direct light contribution (0 by default)
    pub pdf: Float,

    /// An optional pointer to the underlying emitter
    pub emitter: Option<&'its Emitter>,
}

impl<'its> DirectLightRecord<'its> {
    /**
     *  Creates a new emitter record to sample direct illumination at a reference point
     *  given a reference intersection record.
     *  The measure is not known in advance and is set appropriately by the sampling routine.
     *  (e.g. Dirac for a point light).
     */
    pub fn from(ref_its: &'its ItsRecord) -> Self {
        // If the bsdf can be evaluated on the backside or is transmissive the normal
        // is not relevant
        let opt_n = if !(ref_its.bsdf.lobes() & (BsdfLobe::BACK_SIDE | BsdfLobe::TRANSMISSION))
            .is_empty()
        {
            None
        } else {
            Some(ref_its.sh_frame.n)
        };

        DirectLightRecord {
            measure: Measure::Unknown,
            ref_its,
            ref_n: opt_n,
            emit_pos_rec: None,
            dir: None,
            dist: None,
            pdf: 0.0,
            emitter: None,
        }
    }

    /**
     *  Fills an existing record with an emitter position record to evaluate the direct illumination
     *  at a reference position.
     *  (Make sure to also override the measure used during sampling as needed using `with_measure`).
     */
    pub fn fill_with_emit_its(
        mut self,
        emit_its: &'its ItsRecord<'its>,
        scene: &'its Scene,
    ) -> Self {
        let dir = emit_its.pos - self.ref_its.pos;
        self.emit_pos_rec = Some(PositionRecord::from_its(emit_its));
        self.dist = Some(dir.norm());
        self.dir = Some(dir.normalize());
        self.emitter = emit_its.shape.emitter(scene);
        self.measure = Measure::SolidAngle;
        self
    }

    /**
     *  Fills an existing record with an environment emitter to evaluate the direct illumination
     *  at a reference position.
     *  (Make sure to also override the measure used during sampling as needed using `with_measure`).
     */
    pub fn fill_with_env_emitter(mut self, env_emitter: &'its Emitter, dir: &Vector3f) -> Self {
        self.emit_pos_rec = None;
        self.dist = None;
        self.dir = Some(*dir);
        self.emitter = Some(env_emitter);
        self
    }

    /// Sets the measure associated with the record
    pub fn with_measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }
}

#[test]
fn bsdf_types_flags() {
    let a = BsdfLobe::DIRAC_REFLECTION;
    let b = BsdfLobe::DIRAC_TRANSMISSION;
    let c = BsdfLobe::DIFFUSE_REFLECTION;

    assert!(!BsdfLobe::DIFFUSE.contains(a));
    assert!(!BsdfLobe::DIFFUSE.contains(b));
    assert!(BsdfLobe::DIFFUSE.contains(c));

    assert!(BsdfLobe::DIRAC.contains(a));
    assert!(BsdfLobe::DIRAC.contains(b));
    assert!(!BsdfLobe::DIRAC.contains(c));

    assert!(!BsdfLobe::DIFFUSE.contains(BsdfLobe::NULL));

    assert!((BsdfLobe::DIFFUSE & a).is_empty());
    assert!((BsdfLobe::DIFFUSE & b).is_empty());
    assert!(!(BsdfLobe::DIFFUSE & c).is_empty());

    assert!(!(BsdfLobe::DIRAC & BsdfLobe::DIRAC_REFLECTION).is_empty());
    assert!(!BsdfLobe::DIRAC_REFLECTION.contains(BsdfLobe::DIRAC));
    assert!(BsdfLobe::DIRAC.contains(BsdfLobe::DIRAC_REFLECTION));
}
