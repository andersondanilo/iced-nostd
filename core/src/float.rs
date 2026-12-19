//! Do common `f32` math with integer instructions.
//!
//! Targets without an FPU (the ESP32-C2/C3 among them) run every `f32`
//! operation as a software routine: an addition takes about 45 instructions
//! and `f32::max`, which becomes a call to `fmaximum_numf`, about 70. Layout
//! and hit testing do thousands of them per frame, most of them comparisons,
//! or additions of a zero padding or offset.
//!
//! The functions of this module give the same results as their `f32`
//! counterparts, but they compare the bits of the values, and only fall
//! back to the software routines when real arithmetic is needed.
//!
//! The only observable difference is the sign of a zero result, which
//! `f32::min` and `f32::max` leave unspecified as well.

/// The bits of an `f32` without its sign.
const MAGNITUDE: u32 = 0x7fff_ffff;

/// The bits of an infinite `f32` without its sign; anything above is `NaN`.
const INFINITY: u32 = 0x7f80_0000;

/// Maps a value that is not `NaN` to an integer with the same ordering.
///
/// Both zeros map to `0`.
#[inline(always)]
const fn key(value: f32) -> i32 {
    let bits = value.to_bits();
    let magnitude = (bits & MAGNITUDE) as i32;

    if (bits as i32) < 0 {
        -magnitude
    } else {
        magnitude
    }
}

/// Returns whether the value is `NaN`.
#[inline(always)]
pub const fn is_nan(value: f32) -> bool {
    value.to_bits() & MAGNITUDE > INFINITY
}

/// Returns whether the value is `0.0` (but not `-0.0`).
///
/// A test for both zeros would be turned back into a float comparison by
/// the compiler, which is a software routine as well.
#[inline(always)]
const fn is_positive_zero(value: f32) -> bool {
    value.to_bits() == 0
}

/// Returns the maximum of two values, like [`f32::max`]: if one of them is
/// `NaN`, the other is returned.
#[inline]
pub const fn max(a: f32, b: f32) -> f32 {
    if is_nan(b) || (!is_nan(a) && key(a) >= key(b)) {
        a
    } else {
        b
    }
}

/// Returns the minimum of two values, like [`f32::min`]: if one of them is
/// `NaN`, the other is returned.
#[inline]
pub const fn min(a: f32, b: f32) -> f32 {
    if is_nan(b) || (!is_nan(a) && key(a) <= key(b)) {
        a
    } else {
        b
    }
}

/// Returns `a < b`.
#[inline]
pub const fn lt(a: f32, b: f32) -> bool {
    !is_nan(a) && !is_nan(b) && key(a) < key(b)
}

/// Returns `a <= b`.
#[inline]
pub const fn le(a: f32, b: f32) -> bool {
    !is_nan(a) && !is_nan(b) && key(a) <= key(b)
}

/// Returns `a > b`.
#[inline]
pub const fn gt(a: f32, b: f32) -> bool {
    lt(b, a)
}

/// Returns `a >= b`.
#[inline]
pub const fn ge(a: f32, b: f32) -> bool {
    le(b, a)
}

/// Returns `a + b`, skipping the addition when one of them is `0.0`.
#[inline]
pub fn add(a: f32, b: f32) -> f32 {
    if is_positive_zero(b) {
        a
    } else if is_positive_zero(a) {
        b
    } else {
        a + b
    }
}

/// Returns `a - b`, skipping the subtraction when one of them is `0.0`.
#[inline]
pub fn sub(a: f32, b: f32) -> f32 {
    if is_positive_zero(b) {
        a
    } else if is_positive_zero(a) {
        -b
    } else {
        a - b
    }
}

/// Returns `a * 0.5`, exactly like `a / 2.0`, by decrementing the exponent
/// when the value is a normal number.
#[inline]
pub fn half(a: f32) -> f32 {
    let bits = a.to_bits();
    let exponent = (bits >> 23) & 0xff;

    if exponent > 1 && exponent < 0xff {
        f32::from_bits(bits - (1 << 23))
    } else {
        a / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALUES: [f32; 19] = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        1.5,
        3.0,
        -3.0,
        240.0,
        1.0e-40,
        -1.0e-40,
        f32::MIN_POSITIVE,
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -f32::NAN,
    ];

    /// Equal values, where every `NaN` is the same and zeros have no sign.
    fn same(a: f32, b: f32) -> bool {
        (a.is_nan() && b.is_nan()) || a == b
    }

    #[test]
    fn it_matches_f32() {
        for a in VALUES {
            assert_eq!(is_nan(a), a.is_nan());
            assert!(same(half(a), a / 2.0), "half({a})");

            for b in VALUES {
                assert!(same(max(a, b), a.max(b)), "max({a}, {b})");
                assert!(same(min(a, b), a.min(b)), "min({a}, {b})");
                assert_eq!(lt(a, b), a < b, "{a} < {b}");
                assert_eq!(le(a, b), a <= b, "{a} <= {b}");
                assert_eq!(gt(a, b), a > b, "{a} > {b}");
                assert_eq!(ge(a, b), a >= b, "{a} >= {b}");
                assert!(same(add(a, b), a + b), "{a} + {b}");
                assert!(same(sub(a, b), a - b), "{a} - {b}");
            }
        }
    }
}
