//! Listen to external events in your application.
mod tracker;

pub use tracker::Tracker;

use crate::core::Event;
use crate::core::event;
use crate::core::time::Instant;
use crate::{BoxStream, MaybeSend, Stream, boxed_stream};

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::rc::{Rc, Weak};
use alloc::vec::Vec;
use core::any::TypeId;
use core::cell::{Cell, RefCell};
use core::hash::Hash;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use futures_util::StreamExt;

/// The hasher used to identify a [`Recipe`].
pub type Hasher = rustc_hash::FxHasher;

/// A request to listen to external events.
///
/// Besides performing async actions on demand with tasks, most applications
/// also need to listen to external events passively: timers, sensors, user
/// input...
///
/// A [`Subscription`] describes the streams of messages that should be
/// running while it is returned by the application. The runtime starts the
/// streams of new subscriptions, keeps running the ones that are still
/// returned (identified by a hash of their [`Recipe`]) and stops the rest.
///
/// This works like upstream iced, without an executor: the runtime polls the
/// streams itself.
#[must_use = "`Subscription` must be returned to the runtime to take effect."]
pub struct Subscription<T> {
    recipes: Vec<Box<dyn Recipe<Output = T>>>,
}

impl<T> Subscription<T> {
    /// Returns an empty [`Subscription`] that will not produce any output.
    pub fn none() -> Self {
        Self {
            recipes: Vec::new(),
        }
    }

    /// Batches all the provided subscriptions and returns the resulting
    /// [`Subscription`].
    pub fn batch(
        subscriptions: impl IntoIterator<Item = Subscription<T>>,
    ) -> Self {
        Self {
            recipes: subscriptions
                .into_iter()
                .flat_map(|subscription| subscription.recipes)
                .collect(),
        }
    }

    /// Returns a [`Subscription`] that runs the stream returned by
    /// `builder`.
    ///
    /// The function pointer identifies the subscription: the stream keeps
    /// running while a subscription with the same `builder` is returned.
    pub fn run<S>(builder: fn() -> S) -> Self
    where
        S: Stream<Item = T> + MaybeSend + 'static,
        T: 'static,
    {
        from_recipe(Runner {
            data: builder as usize,
            spawn: move |_: &usize, _| builder(),
        })
    }

    /// Returns a [`Subscription`] that runs the stream returned by `builder`
    /// with the given `data`.
    ///
    /// Both the `data` and the function pointer identify the subscription.
    pub fn run_with<D, S>(data: D, builder: fn(&D) -> S) -> Self
    where
        D: Hash + 'static,
        S: Stream<Item = T> + MaybeSend + 'static,
        T: 'static,
    {
        from_recipe(Runner {
            data: (data, builder as usize),
            spawn: move |(data, _): &(D, usize), _| builder(data),
        })
    }

    /// Adds a value to the [`Subscription`] context.
    ///
    /// The value is part of the identity of the [`Subscription`].
    pub fn with<A>(self, value: A) -> Subscription<(A, T)>
    where
        T: 'static,
        A: Hash + Clone + MaybeSend + 'static,
    {
        Subscription {
            recipes: self
                .recipes
                .into_iter()
                .map(|recipe| {
                    Box::new(With::new(recipe, value.clone()))
                        as Box<dyn Recipe<Output = (A, T)>>
                })
                .collect(),
        }
    }

    /// Transforms the [`Subscription`] output with the given function.
    ///
    /// # Panics
    /// The closure provided must be a non-capturing closure. The method will
    /// panic in debug mode otherwise, like upstream iced: only the type of
    /// the closure identifies the subscription, so captured values would be
    /// ignored.
    pub fn map<F, A>(self, f: F) -> Subscription<A>
    where
        T: 'static,
        F: Fn(T) -> A + MaybeSend + Clone + 'static,
        A: 'static,
    {
        debug_assert!(
            core::mem::size_of::<F>() == 0,
            "the closure {} provided in `Subscription::map` is capturing",
            core::any::type_name::<F>(),
        );

        Subscription {
            recipes: self
                .recipes
                .into_iter()
                .map(move |recipe| {
                    Box::new(Map::new(recipe, f.clone()))
                        as Box<dyn Recipe<Output = A>>
                })
                .collect(),
        }
    }

    /// Transforms the [`Subscription`] output with the given function,
    /// discarding the outputs it returns `None` for.
    ///
    /// # Panics
    /// The closure provided must be a non-capturing closure, like for
    /// [`Subscription::map`].
    pub fn filter_map<F, A>(self, f: F) -> Subscription<A>
    where
        T: MaybeSend + 'static,
        F: Fn(T) -> Option<A> + MaybeSend + Clone + 'static,
        A: MaybeSend + 'static,
    {
        debug_assert!(
            core::mem::size_of::<F>() == 0,
            "the closure {} provided in `Subscription::filter_map` is capturing",
            core::any::type_name::<F>(),
        );

        Subscription {
            recipes: self
                .recipes
                .into_iter()
                .map(move |recipe| {
                    Box::new(FilterMap::new(recipe, f.clone()))
                        as Box<dyn Recipe<Output = A>>
                })
                .collect(),
        }
    }

    /// Returns the amount of recipe units in this [`Subscription`].
    pub fn units(&self) -> usize {
        self.recipes.len()
    }
}

impl<T> core::fmt::Debug for Subscription<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Subscription")
            .field("units", &self.recipes.len())
            .finish()
    }
}

impl<T> Default for Subscription<T> {
    fn default() -> Self {
        Self::none()
    }
}

/// Creates a [`Subscription`] from a [`Recipe`] describing it.
pub fn from_recipe<T>(
    recipe: impl Recipe<Output = T> + 'static,
) -> Subscription<T> {
    Subscription {
        recipes: alloc::vec![Box::new(recipe)],
    }
}

/// Returns the different recipes of the [`Subscription`].
pub fn into_recipes<T>(
    subscription: Subscription<T>,
) -> Vec<Box<dyn Recipe<Output = T>>> {
    subscription.recipes
}

/// Creates a [`Subscription`] that filters and maps the runtime events with
/// `f`, identified by `id`.
pub(crate) fn filter_map<I, F, T>(id: I, f: F) -> Subscription<T>
where
    I: Hash + 'static,
    F: Fn(Event, event::Status) -> Option<T> + MaybeSend + 'static,
    T: 'static,
{
    from_recipe(Runner {
        data: id,
        spawn: move |_: &I, events: EventStream| {
            events.filter_map(move |(event, status)| {
                core::future::ready(f(event, status))
            })
        },
    })
}

/// The description of a [`Subscription`].
///
/// A [`Recipe`] is the internal definition of a [`Subscription`]. It is
/// used by the runtime to run and identify subscriptions. You can use it to
/// create your own!
pub trait Recipe {
    /// The events that will be produced by a [`Subscription`] with this
    /// [`Recipe`].
    type Output;

    /// Hashes the [`Recipe`].
    ///
    /// This is used by the runtime to uniquely identify a [`Subscription`].
    fn hash(&self, state: &mut Hasher);

    /// Executes the [`Recipe`] and produces the stream of events of its
    /// [`Subscription`].
    ///
    /// The [`EventStream`] receives the runtime events; drop it if the
    /// recipe does not need them.
    fn stream(self: Box<Self>, input: EventStream) -> BoxStream<Self::Output>;
}

/// The runtime events given to a [`Recipe`]: every event the runtime
/// processed, with whether a widget captured it.
///
/// It is a [`Stream`] that never ends. Events queue up only while the
/// stream is alive, so recipes that do not listen to events can drop it.
#[derive(Debug)]
pub struct EventStream {
    queue: Rc<RefCell<Queue>>,
    timers: Timers,
}

#[derive(Debug, Default)]
pub(crate) struct Queue {
    events: VecDeque<(Event, event::Status)>,
    waker: Option<Waker>,
}

impl Queue {
    pub(crate) fn push(&mut self, event: Event, status: event::Status) {
        self.events.push_back((event, status));

        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }
}

impl EventStream {
    pub(crate) fn new(timers: Timers) -> (Self, Weak<RefCell<Queue>>) {
        let queue = Rc::new(RefCell::new(Queue::default()));
        let weak = Rc::downgrade(&queue);

        (Self { queue, timers }, weak)
    }

    /// Returns a [`Deadline`] the runtime watches: it reports the earliest
    /// deadline of the running subscriptions, so the main loop knows when
    /// to wake up (see `Instance::next_wakeup`).
    ///
    /// Timers driven by the frame clock (like [`time::every`]) use it.
    ///
    /// [`time::every`]: crate::time::every
    pub fn deadline(&self) -> Deadline {
        let deadline = Rc::new(Cell::new(None));

        self.timers.borrow_mut().push(Rc::downgrade(&deadline));

        Deadline(deadline)
    }
}

impl Stream for EventStream {
    type Item = (Event, event::Status);

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>> {
        let mut queue = self.queue.borrow_mut();

        match queue.events.pop_front() {
            Some(event) => Poll::Ready(Some(event)),
            None => {
                queue.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// The deadlines of the running subscriptions.
pub(crate) type Timers = Rc<RefCell<Vec<Weak<Cell<Option<Instant>>>>>>;

/// The next time a subscription needs to be polled, shared with the
/// runtime. See [`EventStream::deadline`].
#[derive(Debug)]
pub struct Deadline(Rc<Cell<Option<Instant>>>);

impl Deadline {
    /// Sets the next deadline, or `None` if there is none.
    pub fn set(&self, at: Option<Instant>) {
        self.0.set(at);
    }
}

/// A [`Recipe`] running a stream built from some identifying data.
struct Runner<I, F, S>
where
    F: FnOnce(&I, EventStream) -> S,
{
    data: I,
    spawn: F,
}

impl<I, F, S> Recipe for Runner<I, F, S>
where
    I: Hash + 'static,
    F: FnOnce(&I, EventStream) -> S,
    S: Stream + 'static,
{
    type Output = S::Item;

    fn hash(&self, state: &mut Hasher) {
        TypeId::of::<I>().hash(state);
        self.data.hash(state);
    }

    fn stream(self: Box<Self>, input: EventStream) -> BoxStream<Self::Output> {
        boxed_stream((self.spawn)(&self.data, input))
    }
}

struct Map<A, B, F>
where
    F: Fn(A) -> B + 'static,
{
    recipe: Box<dyn Recipe<Output = A>>,
    mapper: F,
}

impl<A, B, F> Map<A, B, F>
where
    F: Fn(A) -> B + 'static,
{
    fn new(recipe: Box<dyn Recipe<Output = A>>, mapper: F) -> Self {
        Map { recipe, mapper }
    }
}

impl<A, B, F> Recipe for Map<A, B, F>
where
    A: 'static,
    B: 'static,
    F: Fn(A) -> B + 'static,
{
    type Output = B;

    fn hash(&self, state: &mut Hasher) {
        TypeId::of::<F>().hash(state);
        self.recipe.hash(state);
    }

    fn stream(self: Box<Self>, input: EventStream) -> BoxStream<Self::Output> {
        let mapper = self.mapper;

        boxed_stream(self.recipe.stream(input).map(mapper))
    }
}

struct FilterMap<A, B, F>
where
    F: Fn(A) -> Option<B> + 'static,
{
    recipe: Box<dyn Recipe<Output = A>>,
    mapper: F,
}

impl<A, B, F> FilterMap<A, B, F>
where
    F: Fn(A) -> Option<B> + 'static,
{
    fn new(recipe: Box<dyn Recipe<Output = A>>, mapper: F) -> Self {
        FilterMap { recipe, mapper }
    }
}

impl<A, B, F> Recipe for FilterMap<A, B, F>
where
    A: 'static,
    B: 'static,
    F: Fn(A) -> Option<B> + 'static,
{
    type Output = B;

    fn hash(&self, state: &mut Hasher) {
        TypeId::of::<F>().hash(state);
        self.recipe.hash(state);
    }

    fn stream(self: Box<Self>, input: EventStream) -> BoxStream<Self::Output> {
        let mapper = self.mapper;

        boxed_stream(
            self.recipe
                .stream(input)
                .filter_map(move |a| core::future::ready(mapper(a))),
        )
    }
}

struct With<A, B> {
    recipe: Box<dyn Recipe<Output = A>>,
    value: B,
}

impl<A, B> With<A, B> {
    fn new(recipe: Box<dyn Recipe<Output = A>>, value: B) -> Self {
        With { recipe, value }
    }
}

impl<A, B> Recipe for With<A, B>
where
    A: 'static,
    B: 'static + Hash + Clone,
{
    type Output = (B, A);

    fn hash(&self, state: &mut Hasher) {
        TypeId::of::<B>().hash(state);
        self.value.hash(state);
        self.recipe.hash(state);
    }

    fn stream(self: Box<Self>, input: EventStream) -> BoxStream<Self::Output> {
        let value = self.value;

        boxed_stream(
            self.recipe
                .stream(input)
                .map(move |element| (value.clone(), element)),
        )
    }
}
