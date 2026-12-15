//! Animate your applications.
//!
//! This is a `no_std` reimplementation of the [`lilt`]-based animation API of
//! upstream `iced_core`, driven by [`crate::time::Instant`].
//!
//! [`lilt`]: https://crates.io/crates/lilt
use crate::time::{Duration, Instant};
use crate::{Color, Point, Size, Vector};

#[allow(unused_imports)] // `std` provides these methods when linked
use num_traits::Float as _;

/// A type that can be represented as a float for animation purposes.
pub trait Float {
    /// Returns the float representation of the value.
    fn float_value(&self) -> f32;
}

impl Float for bool {
    fn float_value(&self) -> f32 {
        if *self { 1.0 } else { 0.0 }
    }
}

impl Float for f32 {
    fn float_value(&self) -> f32 {
        *self
    }
}

impl Float for f64 {
    fn float_value(&self) -> f32 {
        *self as f32
    }
}

macro_rules! impl_float_for_int {
    ($($t:ty),*) => {
        $(impl Float for $t {
            fn float_value(&self) -> f32 {
                *self as f32
            }
        })*
    };
}

impl_float_for_int!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

/// A type that can be interpolated between two values.
pub trait Interpolable {
    /// Interpolates between `self` and `other` given a `ratio`.
    ///
    /// A `ratio` of `0.0` produces `self` and a `ratio` of `1.0` produces
    /// `other`. Easing functions may produce values outside of that range.
    fn interpolated(&self, other: Self, ratio: f32) -> Self;
}

impl Interpolable for f32 {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        self + (other - self) * ratio
    }
}

impl Interpolable for f64 {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        self + (other - self) * f64::from(ratio)
    }
}

impl Interpolable for Color {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        Color {
            r: self.r.interpolated(other.r, ratio),
            g: self.g.interpolated(other.g, ratio),
            b: self.b.interpolated(other.b, ratio),
            a: self.a.interpolated(other.a, ratio),
        }
    }
}

impl Interpolable for Point {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        Point::new(
            self.x.interpolated(other.x, ratio),
            self.y.interpolated(other.y, ratio),
        )
    }
}

impl Interpolable for Vector {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        Vector::new(
            self.x.interpolated(other.x, ratio),
            self.y.interpolated(other.y, ratio),
        )
    }
}

impl Interpolable for Size {
    fn interpolated(&self, other: Self, ratio: f32) -> Self {
        Size::new(
            self.width.interpolated(other.width, ratio),
            self.height.interpolated(other.height, ratio),
        )
    }
}

/// An easing function.
///
/// See the [Easing Functions Cheat Sheet](https://easings.net) for details!
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, Default)]
pub enum Easing {
    Linear,
    #[default]
    EaseInOut,
    EaseIn,
    EaseOut,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseInQuart,
    EaseOutQuart,
    EaseInOutQuart,
    EaseInQuint,
    EaseOutQuint,
    EaseInOutQuint,
    EaseInExpo,
    EaseOutExpo,
    EaseInOutExpo,
    EaseInCirc,
    EaseOutCirc,
    EaseInOutCirc,
    EaseInBack,
    EaseOutBack,
    EaseInOutBack,
    EaseInElastic,
    EaseOutElastic,
    EaseInOutElastic,
    EaseInBounce,
    EaseOutBounce,
    EaseInOutBounce,
    /// A custom easing function.
    Custom(fn(f32) -> f32),
}

impl Easing {
    /// Applies the [`Easing`] function to the given linear progress in `[0, 1]`.
    pub fn value(self, x: f32) -> f32 {
        use core::f32::consts::PI;

        const C1: f32 = 1.70158;
        const C2: f32 = C1 * 1.525;
        const C3: f32 = C1 + 1.0;
        const C4: f32 = (2.0 * PI) / 3.0;
        const C5: f32 = (2.0 * PI) / 4.5;

        fn bounce_out(x: f32) -> f32 {
            const N1: f32 = 7.5625;
            const D1: f32 = 2.75;

            if x < 1.0 / D1 {
                N1 * x * x
            } else if x < 2.0 / D1 {
                let x = x - 1.5 / D1;
                N1 * x * x + 0.75
            } else if x < 2.5 / D1 {
                let x = x - 2.25 / D1;
                N1 * x * x + 0.9375
            } else {
                let x = x - 2.625 / D1;
                N1 * x * x + 0.984375
            }
        }

        match self {
            Easing::Linear => x,
            Easing::EaseIn => 1.0 - ((x * PI) / 2.0).cos(),
            Easing::EaseOut => ((x * PI) / 2.0).sin(),
            Easing::EaseInOut => -((PI * x).cos() - 1.0) / 2.0,
            Easing::EaseInQuad => x * x,
            Easing::EaseOutQuad => 1.0 - (1.0 - x) * (1.0 - x),
            Easing::EaseInOutQuad => {
                if x < 0.5 {
                    2.0 * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(2) / 2.0
                }
            }
            Easing::EaseInCubic => x * x * x,
            Easing::EaseOutCubic => 1.0 - (1.0 - x).powi(3),
            Easing::EaseInOutCubic => {
                if x < 0.5 {
                    4.0 * x * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
                }
            }
            Easing::EaseInQuart => x.powi(4),
            Easing::EaseOutQuart => 1.0 - (1.0 - x).powi(4),
            Easing::EaseInOutQuart => {
                if x < 0.5 {
                    8.0 * x.powi(4)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(4) / 2.0
                }
            }
            Easing::EaseInQuint => x.powi(5),
            Easing::EaseOutQuint => 1.0 - (1.0 - x).powi(5),
            Easing::EaseInOutQuint => {
                if x < 0.5 {
                    16.0 * x.powi(5)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(5) / 2.0
                }
            }
            Easing::EaseInExpo => {
                if x <= 0.0 {
                    0.0
                } else {
                    2.0f32.powf(10.0 * x - 10.0)
                }
            }
            Easing::EaseOutExpo => {
                if x >= 1.0 {
                    1.0
                } else {
                    1.0 - 2.0f32.powf(-10.0 * x)
                }
            }
            Easing::EaseInOutExpo => {
                if x <= 0.0 {
                    0.0
                } else if x >= 1.0 {
                    1.0
                } else if x < 0.5 {
                    2.0f32.powf(20.0 * x - 10.0) / 2.0
                } else {
                    (2.0 - 2.0f32.powf(-20.0 * x + 10.0)) / 2.0
                }
            }
            Easing::EaseInCirc => 1.0 - (1.0 - x * x).max(0.0).sqrt(),
            Easing::EaseOutCirc => (1.0 - (x - 1.0).powi(2)).max(0.0).sqrt(),
            Easing::EaseInOutCirc => {
                if x < 0.5 {
                    (1.0 - (1.0 - (2.0 * x).powi(2)).max(0.0).sqrt()) / 2.0
                } else {
                    ((1.0 - (-2.0 * x + 2.0).powi(2)).max(0.0).sqrt() + 1.0)
                        / 2.0
                }
            }
            Easing::EaseInBack => C3 * x * x * x - C1 * x * x,
            Easing::EaseOutBack => {
                1.0 + C3 * (x - 1.0).powi(3) + C1 * (x - 1.0).powi(2)
            }
            Easing::EaseInOutBack => {
                if x < 0.5 {
                    ((2.0 * x).powi(2) * ((C2 + 1.0) * 2.0 * x - C2)) / 2.0
                } else {
                    ((2.0 * x - 2.0).powi(2)
                        * ((C2 + 1.0) * (x * 2.0 - 2.0) + C2)
                        + 2.0)
                        / 2.0
                }
            }
            Easing::EaseInElastic => {
                if x <= 0.0 {
                    0.0
                } else if x >= 1.0 {
                    1.0
                } else {
                    -(2.0f32.powf(10.0 * x - 10.0))
                        * ((x * 10.0 - 10.75) * C4).sin()
                }
            }
            Easing::EaseOutElastic => {
                if x <= 0.0 {
                    0.0
                } else if x >= 1.0 {
                    1.0
                } else {
                    2.0f32.powf(-10.0 * x) * ((x * 10.0 - 0.75) * C4).sin()
                        + 1.0
                }
            }
            Easing::EaseInOutElastic => {
                if x <= 0.0 {
                    0.0
                } else if x >= 1.0 {
                    1.0
                } else if x < 0.5 {
                    -(2.0f32.powf(20.0 * x - 10.0)
                        * ((20.0 * x - 11.125) * C5).sin())
                        / 2.0
                } else {
                    (2.0f32.powf(-20.0 * x + 10.0)
                        * ((20.0 * x - 11.125) * C5).sin())
                        / 2.0
                        + 1.0
                }
            }
            Easing::EaseInBounce => 1.0 - bounce_out(1.0 - x),
            Easing::EaseOutBounce => bounce_out(x),
            Easing::EaseInOutBounce => {
                if x < 0.5 {
                    (1.0 - bounce_out(1.0 - 2.0 * x)) / 2.0
                } else {
                    (1.0 + bounce_out(2.0 * x - 1.0)) / 2.0
                }
            }
            Easing::Custom(f) => f(x),
        }
    }
}

/// The animation of some particular state.
///
/// It tracks state changes and allows projecting interpolated values
/// through time.
#[derive(Debug, Clone)]
pub struct Animation<T>
where
    T: Clone + Copy + PartialEq + Float,
{
    value: T,
    origin: T,
    transition: Option<Transition>,
    easing: Easing,
    duration: Duration,
    delay: Duration,
    repetitions: Repetitions,
    auto_reverse: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Transition {
    start: Instant,
    /// The float position where the transition started.
    from: f32,
    /// The fraction of the configured duration that this transition lasts.
    ///
    /// Interrupted transitions only take the time needed to cover the
    /// remaining distance.
    scale: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Repetitions {
    Finite(u32),
    Forever,
}

impl<T> Animation<T>
where
    T: Clone + Copy + PartialEq + Float,
{
    /// Creates a new [`Animation`] with the given initial state.
    pub fn new(state: T) -> Self {
        Self {
            value: state,
            origin: state,
            transition: None,
            easing: Easing::default(),
            duration: Duration::from_millis(100),
            delay: Duration::ZERO,
            repetitions: Repetitions::Finite(0),
            auto_reverse: false,
        }
    }

    /// Sets the [`Easing`] function of the [`Animation`].
    ///
    /// See the [Easing Functions Cheat Sheet](https://easings.net) for
    /// details!
    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Sets the duration of the [`Animation`] to 100ms.
    pub fn very_quick(self) -> Self {
        self.duration(Duration::from_millis(100))
    }

    /// Sets the duration of the [`Animation`] to 200ms.
    pub fn quick(self) -> Self {
        self.duration(Duration::from_millis(200))
    }

    /// Sets the duration of the [`Animation`] to 400ms.
    pub fn slow(self) -> Self {
        self.duration(Duration::from_millis(400))
    }

    /// Sets the duration of the [`Animation`] to 500ms.
    pub fn very_slow(self) -> Self {
        self.duration(Duration::from_millis(500))
    }

    /// Sets the duration of the [`Animation`] to the given value.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Sets a delay for the [`Animation`].
    pub fn delay(mut self, duration: Duration) -> Self {
        self.delay = duration;
        self
    }

    /// Makes the [`Animation`] repeat a given amount of times.
    ///
    /// Providing 1 repetition plays the animation twice in total.
    pub fn repeat(mut self, repetitions: u32) -> Self {
        self.repetitions = Repetitions::Finite(repetitions);
        self
    }

    /// Makes the [`Animation`] repeat forever.
    pub fn repeat_forever(mut self) -> Self {
        self.repetitions = Repetitions::Forever;
        self
    }

    /// Makes the [`Animation`] automatically reverse when repeating.
    pub fn auto_reverse(mut self) -> Self {
        self.auto_reverse = true;
        self
    }

    /// Transitions the [`Animation`] from its current state to the given new state
    /// at the given time.
    pub fn go(mut self, new_state: T, at: Instant) -> Self {
        self.go_mut(new_state, at);
        self
    }

    /// Transitions the [`Animation`] from its current state to the given new state
    /// at the given time, by reference.
    pub fn go_mut(&mut self, new_state: T, at: Instant) {
        if new_state == self.value {
            return;
        }

        let from = self.position(at);
        let target = new_state.float_value();
        let full = (target - self.value.float_value()).abs();

        let scale = if self.is_animating(at) && full > f32::EPSILON {
            ((target - from).abs() / full).clamp(0.0, 1.0)
        } else {
            1.0
        };

        self.origin = self.value;
        self.value = new_state;
        self.transition = Some(Transition {
            start: at,
            from,
            scale,
        });
    }

    /// Returns true if the [`Animation`] is currently in progress.
    ///
    /// An [`Animation`] is in progress when it is transitioning to a different state.
    pub fn is_animating(&self, at: Instant) -> bool {
        let Some(transition) = self.transition else {
            return false;
        };

        match self.repetitions {
            Repetitions::Forever => true,
            Repetitions::Finite(repetitions) => {
                let total = self
                    .cycle(transition)
                    .mul_f32((repetitions as f32 + 1.0).max(1.0))
                    + self.delay;

                at.saturating_duration_since(transition.start) < total
            }
        }
    }

    /// Projects the [`Animation`] into an interpolated value at the given [`Instant`]; using the
    /// closure provided to calculate the different keyframes of interpolated values.
    ///
    /// If the [`Animation`] state is a `bool`, you can use the simpler [`interpolate`] method.
    ///
    /// [`interpolate`]: Animation::interpolate
    pub fn interpolate_with<I>(&self, f: impl Fn(T) -> I, at: Instant) -> I
    where
        I: Interpolable,
    {
        let origin = self.origin.float_value();
        let destination = self.value.float_value();
        let distance = destination - origin;

        let ratio = if distance.abs() <= f32::EPSILON {
            1.0
        } else {
            (self.position(at) - origin) / distance
        };

        f(self.origin).interpolated(f(self.value), ratio)
    }

    /// Retuns the current state of the [`Animation`].
    pub fn value(&self) -> T {
        self.value
    }

    fn cycle(&self, transition: Transition) -> Duration {
        self.duration.mul_f32(transition.scale)
    }

    /// Returns the eased progress of the current transition in `[0, 1]`.
    fn progress(&self, transition: Transition, at: Instant) -> f32 {
        let elapsed = at
            .saturating_duration_since(transition.start)
            .saturating_sub(self.delay);

        let cycle = self.cycle(transition).as_secs_f32();

        if cycle <= 0.0 {
            return 1.0;
        }

        let t = elapsed.as_secs_f32() / cycle;
        let iteration = t.floor();

        let finished = match self.repetitions {
            Repetitions::Forever => false,
            Repetitions::Finite(repetitions) => iteration > repetitions as f32,
        };

        let linear = if finished {
            let last = match self.repetitions {
                Repetitions::Finite(repetitions) => repetitions,
                Repetitions::Forever => 0,
            };

            if self.auto_reverse && last % 2 == 1 {
                0.0
            } else {
                1.0
            }
        } else {
            let fraction = t - iteration;

            if self.auto_reverse && (iteration as u32) % 2 == 1 {
                1.0 - fraction
            } else {
                fraction
            }
        };

        self.easing.value(linear)
    }

    /// Returns the float position of the [`Animation`] at the given time.
    fn position(&self, at: Instant) -> f32 {
        let destination = self.value.float_value();

        match self.transition {
            None => destination,
            Some(transition) => {
                let progress = self.progress(transition, at);

                transition.from + (destination - transition.from) * progress
            }
        }
    }
}

impl Animation<bool> {
    /// Projects the [`Animation`] into an interpolated value at the given [`Instant`]; using the
    /// `start` and `end` values as the origin and destination keyframes.
    pub fn interpolate<I>(&self, start: I, end: I, at: Instant) -> I
    where
        I: Interpolable + Clone,
    {
        start.interpolated(end, self.position(at))
    }

    /// Returns the remaining [`Duration`] of the [`Animation`].
    pub fn remaining(&self, at: Instant) -> Duration {
        Duration::from_secs_f32(
            self.interpolate(self.duration.as_secs_f32(), 0.0, at)
                .max(0.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_animation() {
        let t0 = Instant::from_millis(1_000);
        let animation = Animation::new(false)
            .easing(Easing::Linear)
            .duration(Duration::from_millis(100))
            .go(true, t0);

        assert!(animation.is_animating(t0));
        assert_eq!(animation.interpolate(0.0, 10.0, t0), 0.0);

        let half =
            animation.interpolate(0.0, 10.0, t0 + Duration::from_millis(50));
        assert!((half - 5.0).abs() < 1e-3);

        let end = t0 + Duration::from_millis(100);
        assert!(!animation.is_animating(end));
        assert_eq!(animation.interpolate(0.0, 10.0, end), 10.0);
    }

    #[test]
    fn interrupted_animation_is_continuous() {
        let t0 = Instant::from_millis(0);
        let t1 = t0 + Duration::from_millis(60);

        let mut animation = Animation::new(false)
            .easing(Easing::Linear)
            .duration(Duration::from_millis(100))
            .go(true, t0);

        let before = animation.interpolate(0.0, 1.0, t1);
        animation.go_mut(false, t1);
        let after = animation.interpolate(0.0, 1.0, t1);

        assert!((before - after).abs() < 1e-3);
        assert!(!animation.is_animating(t1 + Duration::from_millis(61)));
    }

    #[test]
    fn interpolate_with_numbers() {
        let t0 = Instant::from_millis(0);
        let animation =
            Animation::new(0.0f32).easing(Easing::Linear).go(10.0, t0);

        let value = animation
            .interpolate_with(|x| x * 2.0, t0 + Duration::from_millis(50));

        assert!((value - 10.0).abs() < 1e-3);
    }
}
