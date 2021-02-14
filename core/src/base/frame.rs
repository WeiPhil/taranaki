use super::{
    vector::{Normal3f, Vector3f},
    Float,
};
/**
 *  A structure for 3 dimmensional orhtonormal basis representation
 *  and methods to convert from local to world space coordinates and vice-versa.
 *  The convention in Taranaki is to use a right-handed system with s.cross(t) = n
*/
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub s: Vector3f,
    pub t: Vector3f,
    pub n: Normal3f,
}

impl Frame {
    /// Creates a new right handed orthonormal basis from a single vector
    pub fn from_vector(n: Normal3f) -> Frame {
        // The conditional ensures s,t,n form an onb such that s.cross(t) = n
        let s;
        if n.x.abs() > n.y.abs() {
            let inv_len = 1.0 / (n.x * n.x + n.z * n.z).sqrt();
            s = Vector3f::new(n.z * inv_len, 0.0, -n.x * inv_len);
        } else {
            let inv_len = 1.0 / (n.y * n.y + n.z * n.z).sqrt();
            s = Vector3f::new(0.0, n.z * inv_len, -n.y * inv_len);
        }
        let t = n.cross(&s);
        Frame { s, t, n }
    }

    /// Constructs a shading frame from a normal (assumed normalized) and a dpdu vector
    pub fn from_n_dpdu(n: Normal3f, dpdu: Vector3f) -> Frame {
        // We make sure that the normal and dpdu are perpendicular
        let s = (dpdu - n * n.dot(&dpdu)).normalize();
        Frame {
            n,
            s,
            t: n.cross(&s),
        }
    }

    /// Converts a vector from world coordinates to local coordinates (synthesis operator)
    pub fn to_local(&self, v: &Vector3f) -> Vector3f {
        Vector3f::new(v.dot(&self.s), v.dot(&self.t), v.dot(&self.n))
    }

    /// Converts a vector from local coordinates to world coordinates (analysis operator)
    pub fn to_world(&self, v: &Vector3f) -> Vector3f {
        v.x * self.s + v.y * self.t + v.z * self.n
    }

    /// If v is in local coordinates returns the cos(theta)
    #[inline(always)]
    pub fn cos_theta(v: &Vector3f) -> Float {
        v.z
    }

    /// If v is in local coordinates returns the cos(theta)^2
    #[inline(always)]
    pub fn cos_theta_sqr(v: &Vector3f) -> Float {
        v.z * v.z
    }

    /// If v is in local coordinates returns the tan(theta)
    #[inline(always)]
    pub fn tan_theta(v: &Vector3f) -> Float {
        let sin_theta_sqr = 1.0 - v.z * v.z;
        if sin_theta_sqr <= 0.0 {
            0.0
        } else {
            sin_theta_sqr.sqrt() / v.z
        }
    }

    /// If v is in local coordinates returns the sin^2(theta)
    #[inline(always)]
    pub fn sin_theta_sqr(v: &Vector3f) -> Float {
        1.0 - v.z * v.z
    }

    /// If v is in local coordinates returns the sin(theta)
    #[inline(always)]
    pub fn sin_theta(v: &Vector3f) -> Float {
        let sin_theta_sqr = 1.0 - v.z * v.z;
        if sin_theta_sqr <= 0.0 {
            0.0
        } else {
            sin_theta_sqr.sqrt()
        }
    }
}

#[test]
fn build_onb_from_vector() {
    extern crate approx;

    use approx::abs_diff_eq;

    let n = Normal3f::new(3.0, 1.0, -2.0).normalize();
    let frame = Frame::from_vector(n);
    let n_same: Vector3f = frame.s.cross(&frame.t);

    // The dot products should be 0
    assert!(abs_diff_eq!(frame.s.dot(&frame.t), 0.0));
    assert!(abs_diff_eq!(frame.s.dot(&frame.n), 0.0));
    assert!(abs_diff_eq!(frame.t.dot(&frame.n), 0.0));
    // The cross product s x t should equal n
    assert!(abs_diff_eq!(n_same, frame.n));
}
