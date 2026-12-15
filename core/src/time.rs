//! Keep track of time without an operating system.
//!
//! This fork of `iced_core` does not depend on `std::time`. Instead, it
//! provides its own monotonic [`Instant`] with microsecond precision.
//!
//! # The frame clock
//! Without the `std` feature, [`Instant::now`] returns the value of a global
//! _frame clock_ that must be advanced by the platform integration (e.g. your
//! main loop on an ESP32) through [`set_now`] before processing events and
//! drawing:
//!
//! ```
//! use iced_core::time::{self, Instant};
//!
//! // e.g. `esp_hal::time::Instant::now().duration_since_epoch().as_micros()`
//! let micros_since_boot = 1_500_000;
//!
//! time::set_now(Instant::from_micros(micros_since_boot));
//!
//! // Widgets will now see `Instant::now() == Instant::from_micros(1_500_000)`
//! ```
//!
//! This makes time deterministic within a single update/draw cycle, and it
//! keeps the library free of `unsafe` code and of any dependency on a
//! particular HAL.
//!
//! With the `std` feature enabled, [`Instant::now`] uses the monotonic clock of
//! the operating system instead and [`set_now`] has no effect.
use core::fmt;
use core::ops::{Add, AddAssign, Sub, SubAssign};

pub use core::time::Duration;

/// A measurement of a monotonically nondecreasing clock, with microsecond
/// precision.
///
/// The epoch is defined by the platform integration (usually the boot of the
/// device).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Instant {
    micros: u64,
}

impl Instant {
    /// The epoch of the clock.
    pub const ZERO: Self = Self { micros: 0 };

    /// Creates an [`Instant`] from the amount of microseconds since the epoch.
    pub const fn from_micros(micros: u64) -> Self {
        Self { micros }
    }

    /// Creates an [`Instant`] from the amount of milliseconds since the epoch.
    pub const fn from_millis(millis: u64) -> Self {
        Self {
            micros: millis.saturating_mul(1_000),
        }
    }

    /// Returns the amount of microseconds since the epoch.
    pub const fn as_micros(self) -> u64 {
        self.micros
    }

    /// Returns the amount of milliseconds since the epoch.
    pub const fn as_millis(self) -> u64 {
        self.micros / 1_000
    }

    /// Returns the current [`Instant`].
    ///
    /// Without the `std` feature, this is the last value given to [`set_now`].
    pub fn now() -> Self {
        clock::now()
    }

    /// Returns the [`Duration`] elapsed from `earlier` to `self`, or zero if
    /// `earlier` is later than `self`.
    pub fn duration_since(self, earlier: Self) -> Duration {
        self.saturating_duration_since(earlier)
    }

    /// Returns the [`Duration`] elapsed from `earlier` to `self`, if any.
    pub fn checked_duration_since(self, earlier: Self) -> Option<Duration> {
        self.micros
            .checked_sub(earlier.micros)
            .map(Duration::from_micros)
    }

    /// Returns the [`Duration`] elapsed from `earlier` to `self`, or zero if
    /// `earlier` is later than `self`.
    pub fn saturating_duration_since(self, earlier: Self) -> Duration {
        Duration::from_micros(self.micros.saturating_sub(earlier.micros))
    }

    /// Returns the [`Duration`] elapsed since this [`Instant`].
    pub fn elapsed(self) -> Duration {
        Self::now().saturating_duration_since(self)
    }

    /// Returns `self + duration`, if it can be represented.
    pub fn checked_add(self, duration: Duration) -> Option<Self> {
        let micros = u64::try_from(duration.as_micros()).ok()?;

        self.micros.checked_add(micros).map(Self::from_micros)
    }

    /// Returns `self - duration`, if it can be represented.
    pub fn checked_sub(self, duration: Duration) -> Option<Self> {
        let micros = u64::try_from(duration.as_micros()).ok()?;

        self.micros.checked_sub(micros).map(Self::from_micros)
    }
}

impl fmt::Debug for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Instant({}us)", self.micros)
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;

    fn add(self, duration: Duration) -> Instant {
        self.checked_add(duration)
            .expect("overflow when adding duration to instant")
    }
}

impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, duration: Duration) {
        *self = *self + duration;
    }
}

impl Sub<Duration> for Instant {
    type Output = Instant;

    fn sub(self, duration: Duration) -> Instant {
        self.checked_sub(duration)
            .expect("overflow when subtracting duration from instant")
    }
}

impl SubAssign<Duration> for Instant {
    fn sub_assign(&mut self, duration: Duration) {
        *self = *self - duration;
    }
}

impl Sub<Instant> for Instant {
    type Output = Duration;

    fn sub(self, other: Instant) -> Duration {
        self.saturating_duration_since(other)
    }
}

/// Sets the current value of the frame clock returned by [`Instant::now`].
///
/// Call this from your main loop (the same execution context that drives the
/// user interface) before processing events and drawing. It has no effect when
/// the `std` feature is enabled.
pub fn set_now(now: Instant) {
    clock::set(now);
}

#[cfg(not(feature = "std"))]
mod clock {
    use super::Instant;

    use core::sync::atomic::{AtomicU32, Ordering};

    // Targets like the ESP32-C2 (`riscv32imc`) lack 64-bit atomics and
    // compare-and-swap instructions, but they do support 32-bit atomic loads
    // and stores. The frame clock is only meant to be written and read from
    // the same execution context, so splitting it in two halves is fine.
    static HIGH: AtomicU32 = AtomicU32::new(0);
    static LOW: AtomicU32 = AtomicU32::new(0);

    pub fn now() -> Instant {
        let high = u64::from(HIGH.load(Ordering::Acquire));
        let low = u64::from(LOW.load(Ordering::Acquire));

        Instant::from_micros((high << 32) | low)
    }

    pub fn set(now: Instant) {
        let micros = now.as_micros();

        HIGH.store((micros >> 32) as u32, Ordering::Release);
        LOW.store(micros as u32, Ordering::Release);
    }
}

#[cfg(feature = "std")]
mod clock {
    use super::Instant;

    use std::sync::OnceLock;

    static EPOCH: OnceLock<std::time::Instant> = OnceLock::new();

    pub fn now() -> Instant {
        let epoch = EPOCH.get_or_init(std::time::Instant::now);

        Instant::from_micros(
            u64::try_from(epoch.elapsed().as_micros()).unwrap_or(u64::MAX),
        )
    }

    pub fn set(_now: Instant) {}
}

/// Creates a [`Duration`] representing the given amount of milliseconds.
pub fn milliseconds(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

/// Creates a [`Duration`] representing the given amount of seconds.
pub fn seconds(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// Creates a [`Duration`] representing the given amount of minutes.
pub fn minutes(minutes: u64) -> Duration {
    seconds(minutes * 60)
}

/// Creates a [`Duration`] representing the given amount of hours.
pub fn hours(hours: u64) -> Duration {
    minutes(hours * 60)
}

/// Creates a [`Duration`] representing the given amount of days.
pub fn days(days: u64) -> Duration {
    hours(days * 24)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let a = Instant::from_millis(1_000);
        let b = a + Duration::from_millis(250);

        assert_eq!(b.as_micros(), 1_250_000);
        assert_eq!(b - a, Duration::from_millis(250));
        assert_eq!(a - b, Duration::ZERO);
        assert_eq!(b - Duration::from_millis(250), a);
        assert_eq!(a.checked_duration_since(b), None);
    }
}
