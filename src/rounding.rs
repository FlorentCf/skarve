//! Sums and products of numbers that are not negative, and that are certainly not too large or
//! not too small.

/// A rounded sum, and what the exact one has more.
#[inline]
pub(crate) fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

#[inline]
fn next_up(x: f64) -> f64 {
    if x == 0. {
        f64::from_bits(1)
    } else {
        f64::from_bits(x.to_bits() + 1)
    }
}

#[inline]
fn next_down(x: f64) -> f64 {
    if x == 0. {
        0.
    } else {
        f64::from_bits(x.to_bits() - 1)
    }
}

/// At most the exact sum.
#[inline]
pub(crate) fn add_lo(a: f64, b: f64) -> f64 {
    let (s, err) = two_sum(a, b);
    if !s.is_finite() {
        return if s.is_infinite() && s.is_sign_positive() && a.is_finite() && b.is_finite() {
            f64::MAX
        } else {
            s
        };
    }
    if err < 0. { next_down(s) } else { s }
}

/// At least the exact sum.
#[inline]
pub(crate) fn add_hi(a: f64, b: f64) -> f64 {
    let (s, err) = two_sum(a, b);
    if err > 0. { next_up(s) } else { s }
}

/// At most the exact product.
#[inline]
pub(crate) fn mul_lo(a: f64, b: f64) -> f64 {
    let p = a * b;
    if !p.is_finite() {
        return if p.is_infinite() && p.is_sign_positive() && a.is_finite() && b.is_finite() {
            f64::MAX
        } else {
            p
        };
    }
    if p < 1e-290 {
        return next_down(p);
    }
    let err = a.mul_add(b, -p);
    if err < 0. { next_down(p) } else { p }
}

/// At least the exact product.
#[inline]
pub(crate) fn mul_hi(a: f64, b: f64) -> f64 {
    let p = a * b;
    if !p.is_finite() {
        return p;
    }
    if p < 1e-290 {
        return if p == 0. && (a == 0. || b == 0.) {
            0.
        } else {
            next_up(p)
        };
    }
    let err = a.mul_add(b, -p);
    if err > 0. { next_up(p) } else { p }
}
