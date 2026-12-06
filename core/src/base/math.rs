use crate::base::Float;

/// This files provides multiple math functions that are not provided by nalgebra
/// such as the error function erf and other helpers to create polynomials up to degree 8

pub fn poly2(x: Float, c0: Float, c1: Float, c2: Float) -> Float {
    c2 * x * x + c1 * x + c0
}

pub fn poly3(x: Float, c0: Float, c1: Float, c2: Float, c3: Float) -> Float {
    let x2 = x * x;

    x * (x2 * c3 + c1) + x2 * c2 + c0
}

pub fn poly4(x: Float, c0: Float, c1: Float, c2: Float, c3: Float, c4: Float) -> Float {
    let x2 = x * x;

    x2 * (x2 * c4 + c2) + x * (x2 * c3 + c1) + c0
}

pub fn poly5(x: Float, c0: Float, c1: Float, c2: Float, c3: Float, c4: Float, c5: Float) -> Float {
    let x2 = x * x;
    x * (x2 * (c5 * x2 + c3) + c1) + x2 * (x2 * c4 + c2) + c0
}

pub fn poly6(
    x: Float,
    c0: Float,
    c1: Float,
    c2: Float,
    c3: Float,
    c4: Float,
    c5: Float,
    c6: Float,
) -> Float {
    let x2 = x * x;

    x2 * (x2 * (c6 * x2 + c4) + c2) + x * (x2 * (c5 * x2 + c3) + c1) + c0
}

pub fn poly7(
    x: Float,
    c0: Float,
    c1: Float,
    c2: Float,
    c3: Float,
    c4: Float,
    c5: Float,
    c6: Float,
    c7: Float,
) -> Float {
    let x2 = x * x;

    x2 * (x2 * (c6 * x2 + c4) + c2) + x * (x2 * (x2 * (c7 * x2 + c5) + c3) + c1) + c0
}

pub fn poly8(
    x: Float,
    c0: Float,
    c1: Float,
    c2: Float,
    c3: Float,
    c4: Float,
    c5: Float,
    c6: Float,
    c7: Float,
    c8: Float,
) -> Float {
    let x2 = x * x;

    x2 * (x2 * (x2 * (c8 * x2 + c6) + c4) + c2) + x * (x2 * (x2 * (c7 * x2 + c5) + c3) + c1) + c0
}

/// Inspired from the Enoki library (Jakob 2020), both single and double precision variants
pub fn erf(x: Float) -> Float {
    let z = x * x;

    let mut r = if cfg!(feature = "double_precision") {
        poly4(
            z,
            Float::from(5.55923013010394962768e4),
            Float::from(7.00332514112805075473e3),
            Float::from(2.23200534594684319226e3),
            Float::from(9.00260197203842689217e1),
            Float::from(9.60497373987051638749e0),
        ) / poly5(
            z,
            Float::from(4.92673942608635921086e4),
            Float::from(2.26290000613890934246e4),
            Float::from(4.59432382970980127987e3),
            Float::from(5.21357949780152679795e2),
            Float::from(3.35617141647503099647e1),
            Float::from(1.00000000000000000000e0),
        )
    } else {
        poly6(
            z,
            Float::from(1.128379165726710e0),
            Float::from(-3.761262582423300e-1),
            Float::from(1.128358514861418e-1),
            Float::from(-2.685381193529856e-2),
            Float::from(5.188327685732524e-3),
            Float::from(-8.010193625184903e-4),
            Float::from(7.853861353153693e-5),
        )
    };

    r *= x;

    return r;
}

// Inverse real error function approximation based on on "Approximating the
// erfinv function" by Mark Giles
pub fn erf_inv(x: Float) -> Float {
    let x = x.clamp(Float::from(-0.999999), Float::from(0.999999));
    let w = -(((1.0 - x) * (1.0 + x)).ln());

    let w1 = w - 2.5;
    let w2 = w.sqrt() - 3.0;

    if w < 5.0 {
        poly8(
            w1,
            Float::from(1.50140941),
            Float::from(0.246640727),
            Float::from(-0.00417768164),
            Float::from(-0.00125372503),
            Float::from(0.00021858087),
            Float::from(-4.39150654e-06),
            Float::from(-3.5233877e-06),
            Float::from(3.43273939e-07),
            Float::from(2.81022636e-08),
        ) * x
    } else {
        poly8(
            w2,
            Float::from(2.83297682),
            Float::from(1.00167406),
            Float::from(0.00943887047),
            Float::from(-0.0076224613),
            Float::from(0.00573950773),
            Float::from(-0.00367342844),
            Float::from(0.00134934322),
            Float::from(0.000100950558),
            Float::from(-0.000200214257),
        ) * x
    }
}

#[test]
fn poly2_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);

    assert_eq!(poly2(x, c0, c1, c2), Float::from(12.0));
}

#[test]
fn poly3_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);
    let c3 = Float::from(4.0);

    assert_eq!(poly3(x, c0, c1, c2, c3), Float::from(44.0));
}

#[test]
fn poly4_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);
    let c3 = Float::from(4.0);
    let c4 = Float::from(-1.0);

    assert_eq!(poly4(x, c0, c1, c2, c3, c4), Float::from(28.0));
}

#[test]
fn poly5_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);
    let c3 = Float::from(4.0);
    let c4 = Float::from(-1.0);
    let c5 = Float::from(1.5);

    assert_eq!(poly5(x, c0, c1, c2, c3, c4, c5), Float::from(76.0));
}

#[test]
fn poly6_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);
    let c3 = Float::from(4.0);
    let c4 = Float::from(-1.0);
    let c5 = Float::from(1.5);
    let c6 = Float::from(-0.5);

    assert_eq!(poly6(x, c0, c1, c2, c3, c4, c5, c6), Float::from(44.0));
}

#[test]
fn poly7_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);
    let c3 = Float::from(4.0);
    let c4 = Float::from(-1.0);
    let c5 = Float::from(1.5);
    let c6 = Float::from(-0.5);
    let c7 = Float::from(1.0);

    assert_eq!(poly7(x, c0, c1, c2, c3, c4, c5, c6, c7), Float::from(172.0));
}

#[test]
fn poly8_check() {
    let x = Float::from(2.0);
    let c0 = Float::from(4.0);
    let c1 = Float::from(-2.0);
    let c2 = Float::from(3.0);
    let c3 = Float::from(4.0);
    let c4 = Float::from(-1.0);
    let c5 = Float::from(1.5);
    let c6 = Float::from(-0.5);
    let c7 = Float::from(1.0);
    let c8 = Float::from(-1.0);

    assert_eq!(
        poly8(x, c0, c1, c2, c3, c4, c5, c6, c7, c8),
        Float::from(-84.0)
    );
}

#[test]
fn erf_inv_endpoints_check() {
    assert_eq!(erf_inv(Float::from(0.0)), Float::from(0.0));
    assert!(erf_inv(Float::from(-1.0)).is_finite());
    assert!(erf_inv(Float::from(1.0)).is_finite());
}
