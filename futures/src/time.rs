//! Listen and react to time, driven by the frame clock.
//!
//! Without the `std` feature, time comes from the frame clock of
//! `iced_core::time`, which your main loop advances with
//! [`set_now`](crate::core::time::set_now). Timers fire when the runtime
//! polls them after their deadline; the runtime reports the deadlines of
//! [`every`] so the main loop can sleep until then
//! (`Instance::next_wakeup`).
use crate::core::time::{Duration, Instant};
use crate::subscription::{
    self, Deadline, EventStream, Hasher, Recipe, Subscription,
};
use crate::{BoxStream, Stream, boxed_stream};

use alloc::boxed::Box;
use core::future::Future;
use core::hash::Hash;
use core::pin::Pin;
use core::task::{Context, Poll};

/// Returns a [`Subscription`] that produces messages at a set interval.
///
/// The first message is produced after a `duration`, and then continuously
/// every `duration` after that. Missed intervals (if the runtime was not
/// polled in time) are skipped, not produced in a burst.
pub fn every(duration: Duration) -> Subscription<Instant> {
    subscription::from_recipe(Every(duration))
}

#[derive(Debug)]
struct Every(Duration);

impl Recipe for Every {
    type Output = Instant;

    fn hash(&self, state: &mut Hasher) {
        core::any::TypeId::of::<Self>().hash(state);
        self.0.hash(state);
    }

    fn stream(self: Box<Self>, input: EventStream) -> BoxStream<Instant> {
        boxed_stream(Ticks {
            interval: self.0,
            next: None,
            deadline: input.deadline(),
        })
    }
}

struct Ticks {
    interval: Duration,
    next: Option<Instant>,
    deadline: Deadline,
}

impl Stream for Ticks {
    type Item = Instant;

    fn poll_next(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Instant>> {
        let now = Instant::now();
        let interval = self.interval.max(Duration::from_micros(1));
        let next = *self.next.get_or_insert(now + interval);

        let poll = if now >= next {
            let mut next = next + interval;

            while next <= now {
                next += interval;
            }

            self.next = Some(next);

            Poll::Ready(Some(now))
        } else {
            Poll::Pending
        };

        self.deadline.set(self.next);

        poll
    }
}

/// Returns a future that completes after the given `duration`, measured
/// with the frame clock.
///
/// It completes when polled after its deadline. The runtime polls pending
/// tasks on every update, so plain main loops need nothing else; async main
/// loops should wake up periodically, or use their executor's own timers
/// (e.g. `embassy_time::Timer`) inside tasks instead.
pub fn sleep(duration: Duration) -> Sleep {
    Sleep {
        until: Instant::now() + duration,
    }
}

/// A future that completes at a given [`Instant`]. See [`sleep`].
#[derive(Debug, Clone, Copy)]
#[must_use = "futures do nothing unless polled"]
pub struct Sleep {
    until: Instant,
}

impl Sleep {
    /// The [`Instant`] the future completes at.
    pub fn deadline(&self) -> Instant {
        self.until
    }
}

impl Future for Sleep {
    type Output = Instant;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Instant> {
        let now = Instant::now();

        if now >= self.until {
            Poll::Ready(now)
        } else {
            Poll::Pending
        }
    }
}
