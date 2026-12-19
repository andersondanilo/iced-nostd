//! Do common `f32` math fast whether or not there is an FPU.
//!
//! Targets without an FPU (the ESP32-C2/C3 among them) run every `f32`
//! operation as a software routine: an addition takes about 45 instructions
//! and `f32::max`, which becomes a call to `fmaximum_numf`, about 70. Layout
//! and hit testing do thousands of them per frame, most of them comparisons,
//! or additions of a zero padding or offset.
//!
//! On those targets the functions of this module compare the bits of the
//! values with integer instructions, and only fall back to the software
//! routines when real arithmetic is needed. On targets with an FPU they are
//! the plain `f32` operations, which are single instructions there.
//!
//! The FPU is detected from the target where stable Rust can see it:
//! `aarch64` (except the `softfloat` ABI), ARM with the `eabihf` ABI and
//! `x86`/`x86_64` with SSE. Elsewhere (RISC-V with the `F` extension, the
//! ESP32/ESP32-S3, or an FPU enabled with `-C target-feature`), enable the
//! `fpu` feature of the crate.
//!
//! Both give the same results as the `f32` operations. The only observable
//! difference is the sign of a zero result, which `f32::min` and `f32::max`
//! leave unspecified as well.

/// The plain `f32` operations, for targets with an FPU.
#[cfg(any(
    feature = "fpu",
    all(target_arch = "aarch64", not(target_abi = "softfloat")),
    all(target_arch = "arm", target_abi = "eabihf"),
    all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "sse"
    ),
    all(
        any(target_arch = "riscv32", target_arch = "riscv64"),
        target_feature = "f"
    ),
))]
use native as imp;

/// The integer versions, for targets without an FPU.
#[cfg(not(any(
    feature = "fpu",
    all(target_arch = "aarch64", not(target_abi = "softfloat")),
    all(target_arch = "arm", target_abi = "eabihf"),
    all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "sse"
    ),
    all(
        any(target_arch = "riscv32", target_arch = "riscv64"),
        target_feature = "f"
    ),
)))]
use soft as imp;

/// Returns `true` if this build uses the FPU, `false` if it compares and
/// adds with integer instructions.
pub const fn uses_fpu() -> bool {
    imp::FPU
}

/// Returns whether the value is `NaN`.
#[inline(always)]
pub const fn is_nan(value: f32) -> bool {
    imp::is_nan(value)
}

/// Returns the maximum of two values, like [`f32::max`]: if one of them is
/// `NaN`, the other is returned.
#[inline(always)]
pub const fn max(a: f32, b: f32) -> f32 {
    imp::max(a, b)
}

/// Returns the minimum of two values, like [`f32::min`]: if one of them is
/// `NaN`, the other is returned.
#[inline(always)]
pub const fn min(a: f32, b: f32) -> f32 {
    imp::min(a, b)
}

/// Returns `a < b`.
#[inline(always)]
pub const fn lt(a: f32, b: f32) -> bool {
    imp::lt(a, b)
}

/// Returns `a <= b`.
#[inline(always)]
pub const fn le(a: f32, b: f32) -> bool {
    imp::le(a, b)
}

/// Returns `a > b`.
#[inline(always)]
pub const fn gt(a: f32, b: f32) -> bool {
    imp::lt(b, a)
}

/// Returns `a >= b`.
#[inline(always)]
pub const fn ge(a: f32, b: f32) -> bool {
    imp::le(b, a)
}

/// Returns `a + b`. Without an FPU, the addition is skipped when one of
/// them is `0.0`.
#[inline(always)]
pub fn add(a: f32, b: f32) -> f32 {
    imp::add(a, b)
}

/// Returns `a - b`. Without an FPU, the subtraction is skipped when one of
/// them is `0.0`.
#[inline(always)]
pub fn sub(a: f32, b: f32) -> f32 {
    imp::sub(a, b)
}

/// Returns `a / 2.0`. Without an FPU, the exponent is decremented when the
/// value is a normal number.
#[inline(always)]
pub fn half(a: f32) -> f32 {
    imp::half(a)
}

/// The plain `f32` operations.
#[allow(dead_code)] // Only one of the two modules is used by a build.
mod native {
    pub(super) const FPU: bool = true;

    #[inline(always)]
    pub(super) const fn is_nan(value: f32) -> bool {
        value.is_nan()
    }

    #[inline(always)]
    pub(super) const fn max(a: f32, b: f32) -> f32 {
        a.max(b)
    }

    #[inline(always)]
    pub(super) const fn min(a: f32, b: f32) -> f32 {
        a.min(b)
    }

    #[inline(always)]
    pub(super) const fn lt(a: f32, b: f32) -> bool {
        a < b
    }

    #[inline(always)]
    pub(super) const fn le(a: f32, b: f32) -> bool {
        a <= b
    }

    #[inline(always)]
    pub(super) fn add(a: f32, b: f32) -> f32 {
        a + b
    }

    #[inline(always)]
    pub(super) fn sub(a: f32, b: f32) -> f32 {
        a - b
    }

    #[inline(always)]
    pub(super) fn half(a: f32) -> f32 {
        a / 2.0
    }
}

/// The integer versions: they read the bits of the values.
#[allow(dead_code)] // Only one of the two modules is used by a build.
mod soft {
    pub(super) const FPU: bool = false;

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
    pub(super) const fn is_nan(value: f32) -> bool {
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
    pub(super) const fn max(a: f32, b: f32) -> f32 {
        if is_nan(b) || (!is_nan(a) && key(a) >= key(b)) {
            a
        } else {
            b
        }
    }

    /// Returns the minimum of two values, like [`f32::min`]: if one of them is
    /// `NaN`, the other is returned.
    #[inline]
    pub(super) const fn min(a: f32, b: f32) -> f32 {
        if is_nan(b) || (!is_nan(a) && key(a) <= key(b)) {
            a
        } else {
            b
        }
    }

    /// Returns `a < b`.
    #[inline]
    pub(super) const fn lt(a: f32, b: f32) -> bool {
        !is_nan(a) && !is_nan(b) && key(a) < key(b)
    }

    /// Returns `a <= b`.
    #[inline]
    pub(super) const fn le(a: f32, b: f32) -> bool {
        !is_nan(a) && !is_nan(b) && key(a) <= key(b)
    }

    /// Returns `a + b`, skipping the addition when one of them is `0.0`.
    #[inline]
    pub(super) fn add(a: f32, b: f32) -> f32 {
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
    pub(super) fn sub(a: f32, b: f32) -> f32 {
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
    pub(super) fn half(a: f32) -> f32 {
        let bits = a.to_bits();
        let exponent = (bits >> 23) & 0xff;

        if exponent > 1 && exponent < 0xff {
            f32::from_bits(bits - (1 << 23))
        } else {
            a / 2.0
        }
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

    /// Checks one implementation against the `f32` operations.
    macro_rules! matches_f32 {
        ($imp:path) => {{
            use $imp as imp;

            for a in VALUES {
                assert_eq!(imp::is_nan(a), a.is_nan());
                assert!(same(imp::half(a), a / 2.0), "half({a})");

                for b in VALUES {
                    assert!(same(imp::max(a, b), a.max(b)), "max({a}, {b})");
                    assert!(same(imp::min(a, b), a.min(b)), "min({a}, {b})");
                    assert_eq!(imp::lt(a, b), a < b, "{a} < {b}");
                    assert_eq!(imp::le(a, b), a <= b, "{a} <= {b}");
                    assert!(same(imp::add(a, b), a + b), "{a} + {b}");
                    assert!(same(imp::sub(a, b), a - b), "{a} - {b}");
                }
            }
        }};
    }

    /// The integer versions are tested on every host, whatever the build
    /// uses.
    #[test]
    fn soft_matches_f32() {
        matches_f32!(super::soft);
    }

    #[test]
    fn native_matches_f32() {
        matches_f32!(super::native);
    }

    #[test]
    fn public_functions_match_f32() {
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

    #[test]
    fn the_fpu_is_used_where_the_target_has_one() {
        // The hosts CI runs on have SSE or an aarch64 FPU.
        if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
            assert!(uses_fpu());
        }
    }
}
