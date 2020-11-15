use super::vector::{Normal3f, Vector3f};
/**
 *  A structure for 3 dimmensional orhtonormal basis representation
 *  and methods to convert from local to world space coordinates and vice-versa.
 *  The convention in Taranaki is to use a right-handed system with s.cross(t) = n
*/
#[derive(Clone, Debug)]
pub struct Frame {
    s: Vector3f,
    t: Vector3f,
    n: Normal3f,
}

impl Frame {
    /// Creates a new frame from a normal and two orthogonal tangent vectors
    pub fn new(s: Vector3f, t: Vector3f, n: Normal3f) -> Frame {
        Frame { s, t, n }
    }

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

    pub fn s(&self) -> &Vector3f {
        &self.s
    }

    pub fn t(&self) -> &Vector3f {
        &self.t
    }

    pub fn n(&self) -> &Normal3f {
        &self.n
    }
}

#[test]
fn build_onb_from_vector() {
    use approx::abs_diff_eq;

    let n = Normal3f::new(3.0, 1.0, -2.0).normalize();
    let frame = Frame::from_vector(n);
    let n_same: Vector3f = frame.s().cross(&frame.t());

    // The dot products should be 0
    assert!(abs_diff_eq!(frame.s().dot(&frame.t()), 0.0));
    assert!(abs_diff_eq!(frame.s().dot(&frame.n()), 0.0));
    assert!(abs_diff_eq!(frame.t().dot(&frame.n()), 0.0));
    // The cross product s x t should equal n
    assert!(abs_diff_eq!(n_same, frame.n()));
}
