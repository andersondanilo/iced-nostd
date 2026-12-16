//! Create runtime tasks.
use crate::Action;
use crate::core::widget;
use crate::futures::futures::future::{self, FutureExt};
use crate::futures::futures::stream::{self, Stream, StreamExt};
use crate::futures::{BoxStream, MaybeSend, boxed_stream};

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::convert::Infallible;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

/// A set of concurrent actions to be performed by the iced runtime.
///
/// A [`Task`] _may_ produce a bunch of values of type `T`.
///
/// Unlike upstream iced, tasks are not spawned on an executor: the runtime
/// (`Instance`) polls them on every update, so a plain main loop runs them
/// without any extra setup.
#[must_use = "`Task` must be returned to the runtime to take effect; normally in your `update` function."]
pub struct Task<T> {
    stream: Option<BoxStream<Action<T>>>,
    units: usize,
}

impl<T> Task<T> {
    /// Creates a [`Task`] that does nothing.
    pub fn none() -> Self {
        Self {
            stream: None,
            units: 0,
        }
    }

    /// Creates a new [`Task`] that instantly produces the given value.
    pub fn done(value: T) -> Self
    where
        T: MaybeSend + 'static,
    {
        Self::future(future::ready(value))
    }

    /// Creates a [`Task`] that runs the given [`Future`] to completion and
    /// maps its output with the given closure.
    pub fn perform<A>(
        future: impl Future<Output = A> + MaybeSend + 'static,
        f: impl FnOnce(A) -> T + MaybeSend + 'static,
    ) -> Self
    where
        T: MaybeSend + 'static,
        A: MaybeSend + 'static,
    {
        Self::future(future.map(f))
    }

    /// Creates a [`Task`] that runs the given [`Stream`] to completion and
    /// maps each item with the given closure.
    pub fn run<A>(
        stream: impl Stream<Item = A> + MaybeSend + 'static,
        f: impl Fn(A) -> T + MaybeSend + 'static,
    ) -> Self
    where
        T: 'static,
    {
        Self::stream(stream.map(f))
    }

    /// Combines the given tasks and produces a single [`Task`] that will
    /// run all of them concurrently.
    pub fn batch(tasks: impl IntoIterator<Item = Self>) -> Self
    where
        T: 'static,
    {
        let mut streams = Vec::new();
        let mut units = 0;

        for task in tasks {
            if let Some(stream) = task.stream {
                streams.push(stream);
            }

            units += task.units;
        }

        Self {
            stream: (!streams.is_empty())
                .then(|| boxed_stream(Batch { streams, next: 0 })),
            units,
        }
    }

    /// Maps the output of a [`Task`] with the given closure.
    pub fn map<O>(
        self,
        mut f: impl FnMut(T) -> O + MaybeSend + 'static,
    ) -> Task<O>
    where
        T: MaybeSend + 'static,
        O: MaybeSend + 'static,
    {
        self.then(move |output| Task::done(f(output)))
    }

    /// Performs a new [`Task`] for every output of the current [`Task`]
    /// using the given closure.
    ///
    /// This is the monadic interface of [`Task`]—analogous to [`Future`]
    /// and [`Stream`].
    pub fn then<O>(
        self,
        mut f: impl FnMut(T) -> Task<O> + MaybeSend + 'static,
    ) -> Task<O>
    where
        T: MaybeSend + 'static,
        O: MaybeSend + 'static,
    {
        Task {
            stream: self.stream.map(|stream| {
                boxed_stream(stream.flat_map(move |action| {
                    match action.output() {
                        Ok(output) => f(output)
                            .stream
                            .unwrap_or_else(|| boxed_stream(stream::empty())),
                        Err(action) => {
                            boxed_stream(stream::once(future::ready(action)))
                        }
                    }
                }))
            }),
            units: self.units,
        }
    }

    /// Chains a new [`Task`] to be performed once the current one finishes
    /// completely.
    pub fn chain(self, task: Self) -> Self
    where
        T: 'static,
    {
        match self.stream {
            None => task,
            Some(first) => match task.stream {
                None => Self {
                    stream: Some(first),
                    units: self.units,
                },
                Some(second) => Self {
                    stream: Some(boxed_stream(first.chain(second))),
                    units: self.units + task.units,
                },
            },
        }
    }

    /// Creates a new [`Task`] that collects all the output of the current
    /// one into a [`Vec`].
    pub fn collect(self) -> Task<Vec<T>>
    where
        T: MaybeSend + 'static,
    {
        match self.stream {
            None => Task::done(Vec::new()),
            Some(stream) => Task {
                stream: Some(boxed_stream(
                    stream::unfold(
                        (stream, Some(Vec::new())),
                        move |(mut stream, outputs)| async move {
                            let mut outputs = outputs?;

                            let Some(action) = stream.next().await else {
                                return Some((
                                    Some(Action::Output(outputs)),
                                    (stream, None),
                                ));
                            };

                            match action.output() {
                                Ok(output) => {
                                    outputs.push(output);

                                    Some((None, (stream, Some(outputs))))
                                }
                                Err(action) => Some((
                                    Some(action),
                                    (stream, Some(outputs)),
                                )),
                            }
                        },
                    )
                    .filter_map(future::ready),
                )),
                units: self.units,
            },
        }
    }

    /// Creates a new [`Task`] that discards the result of the current one.
    ///
    /// Useful if you only care about the side effects of a [`Task`].
    pub fn discard<O>(self) -> Task<O>
    where
        T: MaybeSend + 'static,
        O: MaybeSend + 'static,
    {
        self.then(|_| Task::none())
    }

    /// Creates a new [`Task`] that can be aborted with the returned
    /// [`Handle`].
    pub fn abortable(self) -> (Self, Handle)
    where
        T: 'static,
    {
        let aborted = Rc::new(Cell::new(false));

        let stream = self.stream.map(|stream| {
            boxed_stream(Abortable {
                stream,
                aborted: aborted.clone(),
            })
        });

        (
            Self {
                stream,
                units: self.units,
            },
            Handle {
                aborted,
                abort_on_drop: false,
            },
        )
    }

    /// Creates a new [`Task`] that runs the given [`Future`] and produces
    /// its output.
    pub fn future(future: impl Future<Output = T> + MaybeSend + 'static) -> Self
    where
        T: 'static,
    {
        Self::stream(stream::once(future))
    }

    /// Creates a new [`Task`] that runs the given [`Stream`] and produces
    /// each of its items.
    pub fn stream(stream: impl Stream<Item = T> + MaybeSend + 'static) -> Self
    where
        T: 'static,
    {
        Self {
            stream: Some(boxed_stream(stream.map(Action::Output))),
            units: 1,
        }
    }

    /// Returns the amount of work "units" of the [`Task`].
    pub fn units(&self) -> usize {
        self.units
    }
}

impl<T> core::fmt::Debug for Task<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct(&format!("Task<{}>", core::any::type_name::<T>()))
            .field("units", &self.units)
            .finish()
    }
}

/// A handle to a [`Task`] that can be used for aborting it.
#[derive(Debug)]
pub struct Handle {
    aborted: Rc<Cell<bool>>,
    abort_on_drop: bool,
}

impl Handle {
    /// Aborts the [`Task`] of this [`Handle`]: it produces nothing else.
    pub fn abort(&self) {
        self.aborted.set(true);
    }

    /// Returns a new [`Handle`] that will call [`Handle::abort`] whenever
    /// it is dropped.
    ///
    /// This can be really useful if you do not want to worry about calling
    /// [`Handle::abort`] yourself.
    pub fn abort_on_drop(mut self) -> Self {
        self.abort_on_drop = true;
        self
    }

    /// Returns `true` if the [`Task`] of this [`Handle`] has been aborted.
    pub fn is_aborted(&self) -> bool {
        self.aborted.get()
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if self.abort_on_drop {
            self.abort();
        }
    }
}

impl<T> Task<Option<T>> {
    /// Executes a new [`Task`] after this one, only when it produces
    /// `Some` value.
    ///
    /// The value is provided to the closure to create the subsequent
    /// [`Task`].
    pub fn and_then<A>(
        self,
        f: impl Fn(T) -> Task<A> + MaybeSend + 'static,
    ) -> Task<A>
    where
        T: MaybeSend + 'static,
        A: MaybeSend + 'static,
    {
        self.then(move |option| option.map_or_else(Task::none, &f))
    }
}

impl<T, E> Task<Result<T, E>> {
    /// Executes a new [`Task`] after this one, only when it succeeds with
    /// an `Ok` value.
    ///
    /// The success value is provided to the closure to create the
    /// subsequent [`Task`].
    pub fn and_then<A>(
        self,
        f: impl Fn(T) -> Task<Result<A, E>> + MaybeSend + 'static,
    ) -> Task<Result<A, E>>
    where
        T: MaybeSend + 'static,
        E: MaybeSend + 'static,
        A: MaybeSend + 'static,
    {
        self.then(move |result| {
            result.map_or_else(|error| Task::done(Err(error)), &f)
        })
    }

    /// Maps the error type of this [`Task`] to a different one using the
    /// given function.
    pub fn map_err<E2>(
        self,
        f: impl Fn(E) -> E2 + MaybeSend + 'static,
    ) -> Task<Result<T, E2>>
    where
        T: MaybeSend + 'static,
        E: MaybeSend + 'static,
        E2: MaybeSend + 'static,
    {
        self.map(move |result| result.map_err(&f))
    }
}

impl<T> Default for Task<T> {
    fn default() -> Self {
        Self::none()
    }
}

impl<T> From<()> for Task<T> {
    fn from(_value: ()) -> Self {
        Self::none()
    }
}

/// Creates a new [`Task`] that runs the given [`widget::Operation`] and
/// produces its output.
pub fn widget<T>(operation: impl widget::Operation<T> + 'static) -> Task<T>
where
    T: MaybeSend + 'static,
{
    let outputs = Rc::new(RefCell::new(VecDeque::new()));
    let sender = outputs.clone();

    let operation = widget::operation::map(Box::new(operation), move |value| {
        sender.borrow_mut().push_back(value);
    });

    Task {
        stream: Some(boxed_stream(Operate {
            operation: Some(Action::Widget(Box::new(operation))),
            outputs,
        })),
        units: 1,
    }
}

/// Creates a new [`Task`] that executes the given [`Action`] and produces
/// no output.
pub fn effect<T: 'static>(action: impl Into<Action<Infallible>>) -> Task<T> {
    let action = action.into();

    Task {
        stream: Some(boxed_stream(stream::once(future::ready(
            action.output().expect_err("no output"),
        )))),
        units: 1,
    }
}

/// Returns the underlying [`Stream`] of the [`Task`].
pub fn into_stream<T>(task: Task<T>) -> Option<BoxStream<Action<T>>> {
    task.stream
}

/// Runs a set of streams concurrently, polling them in turns (a no-atomics
/// `SelectAll`).
struct Batch<T> {
    streams: Vec<BoxStream<T>>,
    next: usize,
}

impl<T> Stream for Batch<T> {
    type Item = T;

    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<T>> {
        let mut checked = 0;

        while checked < self.streams.len() {
            let index = self.next % self.streams.len();

            match self.streams[index].as_mut().poll_next(cx) {
                Poll::Ready(Some(item)) => {
                    // Start with the next stream next time, for fairness.
                    self.next = index + 1;
                    return Poll::Ready(Some(item));
                }
                Poll::Ready(None) => {
                    let _ = self.streams.remove(index);
                    self.next = index;
                }
                Poll::Pending => {
                    self.next = index + 1;
                    checked += 1;
                }
            }
        }

        if self.streams.is_empty() {
            Poll::Ready(None)
        } else {
            Poll::Pending
        }
    }
}

/// A stream that ends as soon as its [`Handle`] aborts it.
struct Abortable<T> {
    stream: BoxStream<T>,
    aborted: Rc<Cell<bool>>,
}

impl<T> Stream for Abortable<T> {
    type Item = T;

    fn poll_next(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<T>> {
        if self.aborted.get() {
            return Poll::Ready(None);
        }

        self.stream.as_mut().poll_next(cx)
    }
}

/// Produces a widget operation and then its outputs, once the runtime has
/// run it.
struct Operate<T> {
    operation: Option<Action<T>>,
    outputs: Rc<RefCell<VecDeque<T>>>,
}

impl<T> Stream for Operate<T> {
    type Item = Action<T>;

    fn poll_next(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Action<T>>> {
        if let Some(operation) = self.operation.take() {
            return Poll::Ready(Some(operation));
        }

        if let Some(output) = self.outputs.borrow_mut().pop_front() {
            return Poll::Ready(Some(Action::Output(output)));
        }

        // The operation holds the other reference until the runtime runs
        // and drops it; then no more output can come.
        if Rc::strong_count(&self.outputs) == 1 {
            Poll::Ready(None)
        } else {
            Poll::Pending
        }
    }
}

impl<T> Unpin for Operate<T> {}
