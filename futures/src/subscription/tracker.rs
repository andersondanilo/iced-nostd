use crate::BoxStream;
use crate::core::Event;
use crate::core::event;
use crate::core::time::Instant;
use crate::subscription::{
    EventStream, Hasher, Queue, Subscription, Timers, into_recipes,
};

use alloc::rc::Weak;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::hash::Hasher as _;
use core::task::{Context, Poll};

/// How many items a single stream may produce in one [`Tracker::poll`], so
/// an endless ready stream cannot starve the user interface.
const MAX_ITEMS_PER_POLL: usize = 16;

/// A registry of subscription streams.
///
/// Every time the application returns a [`Subscription`], [`update`] it on
/// the [`Tracker`]: streams of new recipes are started, the ones still
/// returned keep running, and the rest are dropped. Then [`poll`] the
/// running streams for their output.
///
/// [`update`]: Tracker::update
/// [`poll`]: Tracker::poll
pub struct Tracker<T> {
    running: Vec<Running<T>>,
    timers: Timers,
}

struct Running<T> {
    id: u64,
    /// `None` once the stream has ended: it is not started again while the
    /// subscription is returned, like upstream iced.
    stream: Option<BoxStream<T>>,
    events: Weak<RefCell<Queue>>,
}

impl<T> Tracker<T> {
    /// Creates a new empty [`Tracker`].
    pub fn new() -> Self {
        Self {
            running: Vec::new(),
            timers: Timers::default(),
        }
    }

    /// Updates the [`Tracker`] with the given [`Subscription`].
    ///
    /// Recipes are identified by their hash: running streams whose recipe
    /// is still present keep running (and keep their state), streams of new
    /// recipes are started, and the rest are dropped.
    pub fn update(&mut self, subscription: Subscription<T>) {
        let mut next = Vec::new();

        for recipe in into_recipes(subscription) {
            let id = {
                let mut hasher = Hasher::default();
                recipe.hash(&mut hasher);
                hasher.finish()
            };

            // The same recipe twice runs once.
            if next.iter().any(|running: &Running<T>| running.id == id) {
                continue;
            }

            if let Some(index) =
                self.running.iter().position(|running| running.id == id)
            {
                next.push(self.running.swap_remove(index));
                continue;
            }

            let (events, queue) = EventStream::new(self.timers.clone());

            next.push(Running {
                id,
                stream: Some(recipe.stream(events)),
                events: queue,
            });
        }

        // Dropped streams drop their deadlines too.
        self.running = next;
        self.timers
            .borrow_mut()
            .retain(|deadline| deadline.strong_count() > 0);
    }

    /// Sends an event to the running subscriptions that listen to events.
    pub fn broadcast(&mut self, event: &Event, status: event::Status) {
        for running in &self.running {
            if let Some(queue) = running.events.upgrade() {
                queue.borrow_mut().push(event.clone(), status);
            }
        }
    }

    /// Polls the running streams, pushing what they produce to `output`.
    ///
    /// Returns `true` if any stream produced something.
    pub fn poll(&mut self, cx: &mut Context<'_>, output: &mut Vec<T>) -> bool {
        let before = output.len();

        for running in &mut self.running {
            let Some(stream) = &mut running.stream else {
                continue;
            };

            for _ in 0..MAX_ITEMS_PER_POLL {
                match stream.as_mut().poll_next(cx) {
                    Poll::Ready(Some(item)) => output.push(item),
                    Poll::Ready(None) => {
                        running.stream = None;
                        break;
                    }
                    Poll::Pending => break,
                }
            }
        }

        output.len() > before
    }

    /// Returns the earliest deadline of the running timers, if any.
    pub fn next_deadline(&self) -> Option<Instant> {
        self.timers
            .borrow()
            .iter()
            .filter_map(|deadline| deadline.upgrade()?.get())
            .min()
    }

    /// Returns the number of running subscriptions.
    pub fn len(&self) -> usize {
        self.running
            .iter()
            .filter(|running| running.stream.is_some())
            .count()
    }

    /// Returns `true` if no subscription is running.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Default for Tracker<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> core::fmt::Debug for Tracker<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Tracker")
            .field("running", &self.running.len())
            .finish()
    }
}
