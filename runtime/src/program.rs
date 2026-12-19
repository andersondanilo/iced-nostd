//! Run an iced program from your own main loop.
use crate::Action;
use crate::core::clipboard::{self, Clipboard};
use crate::core::mouse;
use crate::core::renderer;
use crate::core::theme;
use crate::core::time::Instant;
use crate::core::touch;
use crate::core::widget::Operation;
use crate::core::widget::operation::Outcome;
use crate::core::window;
use crate::core::{Color, Element, Event, Size};
use crate::futures::subscription::Tracker;
use crate::futures::{BoxStream, Subscription};
use crate::task::{self, Task};
use crate::user_interface::{self, UserInterface};

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::task::{Context, Poll, Waker};

/// How many items a single task may produce in one poll, so an endless
/// ready stream cannot starve the user interface.
const MAX_ITEMS_PER_POLL: usize = 16;

/// How many rounds of "poll tasks, update the program" one
/// [`Instance::update`] runs at most; the rest is left for the next one.
const MAX_ROUNDS: usize = 8;

/// An interactive application following The Elm Architecture.
///
/// Like upstream iced, [`update`](Program::update) returns a [`Task`] to run
/// asynchronous work, and [`subscription`](Program::subscription) describes
/// the streams of messages to listen to (timers, events...). The
/// [`Instance`] runs both: it polls tasks and subscriptions on every
/// [`Instance::update`], so no executor is needed.
///
/// You can still feed messages from your own main loop with
/// [`Instance::publish`].
pub trait Program {
    /// The type of messages the [`Program`] reacts to.
    type Message: 'static;

    /// The theme of the [`Program`].
    type Theme: theme::Base;

    /// The renderer used to draw the [`Program`].
    type Renderer: crate::core::Renderer;

    /// Updates the state of the [`Program`] given a message, and returns a
    /// [`Task`] to run afterwards ([`Task::none`] for none).
    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;

    /// Returns the [`Subscription`] of the [`Program`]: the streams of
    /// messages to keep running while it is returned.
    ///
    /// It is called again after every batch of messages. By default, there
    /// is none.
    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }

    /// Returns the widgets to display.
    fn view(&self) -> Element<'_, Self::Message, Self::Theme, Self::Renderer>;

    /// Returns the current [`Program::Theme`].
    fn theme(&self) -> Self::Theme;

    /// Returns the base [`theme::Style`] of the [`Program`].
    fn style(&self, theme: &Self::Theme) -> theme::Style {
        theme::Base::base(theme)
    }
}

/// A running [`Program`].
///
/// It keeps the widget state between frames, tracks the cursor (including
/// touch input), runs the tasks and subscriptions of the [`Program`] and
/// decides when a redraw is necessary.
pub struct Instance<P: Program> {
    program: P,
    cache: Option<user_interface::Cache>,
    size: Size,
    cursor: mouse::Cursor,
    reset_cursor: bool,
    events: Vec<Event>,
    messages: Vec<P::Message>,
    redraw_request: window::RedrawRequest,
    mouse_interaction: mouse::Interaction,
    needs_redraw: bool,
    /// Whether [`Program::view`] may return something different from what
    /// the layout in the cache was computed for.
    view_changed: bool,
    tasks: Vec<BoxStream<Action<P::Message>>>,
    operations: Vec<Box<dyn Operation>>,
    tracker: Tracker<P::Message>,
}

impl<P: Program> Instance<P> {
    /// Creates a new [`Instance`] of the given [`Program`] filling a viewport
    /// of the given logical [`Size`].
    ///
    /// The subscription of the [`Program`] starts running right away. To
    /// run a task at startup, pass it to [`Instance::run`].
    pub fn new(program: P, size: Size) -> Self {
        let mut tracker = Tracker::new();
        tracker.update(program.subscription());

        Self {
            program,
            cache: Some(user_interface::Cache::new()),
            size,
            cursor: mouse::Cursor::Unavailable,
            reset_cursor: false,
            events: Vec::new(),
            messages: Vec::new(),
            redraw_request: window::RedrawRequest::NextFrame,
            mouse_interaction: mouse::Interaction::None,
            needs_redraw: true,
            view_changed: true,
            tasks: Vec::new(),
            operations: Vec::new(),
            tracker,
        }
    }

    /// Runs a [`Task`], e.g. one that loads data when the program starts.
    ///
    /// It is polled from the next [`Instance::update`] on; the messages it
    /// produces are given to [`Program::update`].
    pub fn run(&mut self, task: Task<P::Message>) {
        if let Some(stream) = task::into_stream(task) {
            self.tasks.push(stream);
        }
    }

    /// Returns `true` if some [`Task`] is still running.
    pub fn has_pending_tasks(&self) -> bool {
        !self.tasks.is_empty()
    }

    /// Returns a reference to the [`Program`].
    pub fn program(&self) -> &P {
        &self.program
    }

    /// Returns a mutable reference to the [`Program`].
    ///
    /// The [`Instance`] will be redrawn afterwards, since the state may have
    /// changed.
    pub fn program_mut(&mut self) -> &mut P {
        self.needs_redraw = true;
        self.view_changed = true;
        &mut self.program
    }

    /// Returns the viewport [`Size`] of the [`Instance`].
    pub fn size(&self) -> Size {
        self.size
    }

    /// Changes the viewport [`Size`] of the [`Instance`].
    pub fn resize(&mut self, size: Size) {
        if self.size != size {
            self.size = size;
            self.events
                .push(Event::Window(window::Event::Resized(size)));
            self.needs_redraw = true;
        }
    }

    /// Returns the current [`mouse::Cursor`].
    pub fn cursor(&self) -> mouse::Cursor {
        self.cursor
    }

    /// Returns the [`mouse::Interaction`] of the last update.
    ///
    /// Useful if you draw a pointer on the display.
    pub fn mouse_interaction(&self) -> mouse::Interaction {
        self.mouse_interaction
    }

    /// Queues an [`Event`] to be processed in the next [`Instance::update`].
    ///
    /// Mouse and touch events update the cursor position used by widgets.
    pub fn queue_event(&mut self, event: Event) {
        match &event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                self.cursor = mouse::Cursor::Available(*position);
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                self.cursor = mouse::Cursor::Unavailable;
            }
            Event::Touch(
                touch::Event::FingerPressed { position, .. }
                | touch::Event::FingerMoved { position, .. },
            ) => {
                self.cursor = mouse::Cursor::Available(*position);
                self.reset_cursor = false;
            }
            Event::Touch(
                touch::Event::FingerLifted { position, .. }
                | touch::Event::FingerLost { position, .. },
            ) => {
                // Widgets check the cursor position when the finger is
                // lifted, so we only forget it after the next update.
                self.cursor = mouse::Cursor::Available(*position);
                self.reset_cursor = true;
            }
            _ => {}
        }

        self.events.push(event);
    }

    /// Publishes a message directly to the [`Program`].
    ///
    /// It will be processed in the next [`Instance::update`].
    pub fn publish(&mut self, message: P::Message) {
        self.messages.push(message);
    }

    /// Processes all the queued events and messages, and runs tasks and
    /// subscriptions.
    ///
    /// In order:
    /// 1. queued events go to the widgets, and to the subscriptions that
    ///    listen to events;
    /// 2. running tasks and subscriptions are polled (with a no-op waker:
    ///    they are simply polled again on the next update), and their
    ///    widget operations are applied;
    /// 3. the resulting messages go to [`Program::update`]; the tasks it
    ///    returns are polled right away, so [`Task::done`] resolves within
    ///    the same update;
    /// 4. the subscription is refreshed.
    ///
    /// Steps 2 and 3 repeat while they produce work, a few rounds at most.
    ///
    /// Returns `true` if any message was processed.
    pub fn update(
        &mut self,
        renderer: &mut P::Renderer,
        clipboard: &mut dyn Clipboard,
    ) -> bool {
        if !self.events.is_empty() {
            let Self {
                program,
                cache,
                size,
                cursor,
                events,
                messages,
                tracker,
                view_changed,
                ..
            } = self;

            let mut interface =
                build(program, *size, cache, view_changed, renderer);

            let (state, statuses) = interface
                .update(events, *cursor, renderer, clipboard, messages);

            *cache = Some(interface.into_cache());

            for (event, status) in events.drain(..).zip(statuses) {
                tracker.broadcast(&event, status);
            }

            match state {
                user_interface::State::Outdated => {
                    self.needs_redraw = true;
                    self.view_changed = true;
                }
                user_interface::State::Updated {
                    mouse_interaction,
                    redraw_request,
                    has_layout_changed,
                    ..
                } => {
                    self.mouse_interaction = mouse_interaction;
                    self.redraw_request =
                        self.redraw_request.min(redraw_request);
                    self.needs_redraw |= has_layout_changed;
                }
            }

            if self.reset_cursor {
                self.cursor = mouse::Cursor::Unavailable;
                self.reset_cursor = false;
                self.needs_redraw = true;
            }
        }

        let mut context = Context::from_waker(Waker::noop());
        let mut processed = false;

        for _ in 0..MAX_ROUNDS {
            let _ = self.poll_work(&mut context);
            let operated = self.run_operations(renderer);

            if self.messages.is_empty() {
                if operated {
                    // Operations may have outputs for their tasks.
                    continue;
                }

                break;
            }

            // The buffer is given back afterwards to keep its capacity.
            let mut messages = core::mem::take(&mut self.messages);

            for message in messages.drain(..) {
                let task = self.program.update(message);
                self.run(task);
            }

            self.messages = messages;

            self.tracker.update(self.program.subscription());
            self.needs_redraw = true;
            self.view_changed = true;
            processed = true;
        }

        processed
    }

    /// Polls the running tasks and subscriptions with the waker of the
    /// given [`Context`], for main loops that run on an async executor
    /// (e.g. Embassy).
    ///
    /// Returns [`Poll::Ready`] when there is work for [`Instance::update`]
    /// (new messages, events or widget operations); otherwise the futures
    /// will wake the waker when they make progress. Timers driven by the
    /// frame clock do not wake it: also wake up at
    /// [`Instance::next_wakeup`].
    pub fn poll(&mut self, context: &mut Context<'_>) -> Poll<()> {
        let produced = self.poll_work(context);

        if produced
            || !self.messages.is_empty()
            || !self.events.is_empty()
            || !self.operations.is_empty()
        {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }

    /// Returns the next time the main loop should call
    /// [`Instance::update`] (and maybe [`Instance::redraw`]), if any: the
    /// earliest of a pending redraw and the deadlines of the running timer
    /// subscriptions.
    ///
    /// [`Instant::ZERO`] means as soon as possible. Input events and tasks
    /// that wait on other futures are not included.
    pub fn next_wakeup(&self) -> Option<Instant> {
        let pending = (!self.messages.is_empty()
            || !self.events.is_empty()
            || !self.operations.is_empty())
        .then_some(Instant::ZERO);

        [pending, self.next_redraw(), self.tracker.next_deadline()]
            .into_iter()
            .flatten()
            .min()
    }

    /// Polls tasks and subscriptions once, queueing their messages and
    /// widget operations. Returns `true` if they produced anything.
    fn poll_work(&mut self, context: &mut Context<'_>) -> bool {
        let mut produced = false;
        let mut index = 0;

        while index < self.tasks.len() {
            let mut finished = false;

            for _ in 0..MAX_ITEMS_PER_POLL {
                match self.tasks[index].as_mut().poll_next(context) {
                    Poll::Ready(Some(Action::Output(message))) => {
                        self.messages.push(message);
                        produced = true;
                    }
                    Poll::Ready(Some(Action::Widget(operation))) => {
                        self.operations.push(operation);
                        produced = true;
                    }
                    Poll::Ready(None) => {
                        finished = true;
                        break;
                    }
                    Poll::Pending => break,
                }
            }

            if finished {
                let _ = self.tasks.remove(index);
            } else {
                index += 1;
            }
        }

        self.tracker.poll(context, &mut self.messages) || produced
    }

    /// Applies the queued widget operations, following their chains.
    /// Returns `true` if any was applied.
    fn run_operations(&mut self, renderer: &mut P::Renderer) -> bool {
        if self.operations.is_empty() {
            return false;
        }

        let mut interface = build(
            &self.program,
            self.size,
            &mut self.cache,
            &mut self.view_changed,
            renderer,
        );

        for operation in core::mem::take(&mut self.operations) {
            let mut current = Some(operation);

            while let Some(mut operation) = current.take() {
                interface.operate(renderer, operation.as_mut());

                if let Outcome::Chain(next) = operation.finish() {
                    current = Some(next);
                }
            }
        }

        self.cache = Some(interface.into_cache());
        self.needs_redraw = true;

        true
    }

    /// Returns `true` if the [`Instance`] should be redrawn at the given time.
    pub fn is_redraw_needed(&self, now: Instant) -> bool {
        self.needs_redraw
            || match self.redraw_request {
                window::RedrawRequest::NextFrame => true,
                window::RedrawRequest::At(at) => at <= now,
                window::RedrawRequest::Wait => false,
            }
    }

    /// Returns the next time the [`Instance`] wants to be redrawn, if any.
    ///
    /// Useful to sleep until then when there is no input.
    pub fn next_redraw(&self) -> Option<Instant> {
        if self.needs_redraw {
            return Some(Instant::ZERO);
        }

        match self.redraw_request {
            window::RedrawRequest::NextFrame => Some(Instant::ZERO),
            window::RedrawRequest::At(at) => Some(at),
            window::RedrawRequest::Wait => None,
        }
    }

    /// Notifies widgets of a new frame at the given time (so they can animate)
    /// and draws the [`Instance`] with the given renderer.
    ///
    /// Queued events and messages are processed first. Then the frame is
    /// requested and drawn on the same [`UserInterface`], so widgets draw
    /// with the status (hovered, pressed...) they computed for this frame.
    pub fn redraw(
        &mut self,
        now: Instant,
        renderer: &mut P::Renderer,
        clipboard: &mut dyn Clipboard,
    ) {
        let _ = self.update(renderer, clipboard);
        self.draw_frame(now, renderer, clipboard);
    }

    /// Draws the [`Instance`] with the given renderer.
    ///
    /// Widgets are notified of a frame at [`Instant::now`] right before
    /// drawing, so they can compute their status. Prefer
    /// [`Instance::redraw`], which also processes pending events.
    ///
    /// The renderer is reset to the viewport bounds before drawing. Use
    /// [`Instance::background_color`] to clear the display.
    pub fn draw(&mut self, renderer: &mut P::Renderer) {
        self.draw_frame(Instant::now(), renderer, &mut clipboard::Null);
    }

    /// Requests a frame at `now` and draws the same [`UserInterface`].
    fn draw_frame(
        &mut self,
        now: Instant,
        renderer: &mut P::Renderer,
        clipboard: &mut dyn Clipboard,
    ) {
        let theme = self.program.theme();
        let style = self.program.style(&theme);

        let mut interface = build(
            &self.program,
            self.size,
            &mut self.cache,
            &mut self.view_changed,
            renderer,
        );

        self.redraw_request = window::RedrawRequest::Wait;

        let (state, _statuses) = interface.update(
            &[Event::Window(window::Event::RedrawRequested(now))],
            self.cursor,
            renderer,
            clipboard,
            &mut self.messages,
        );

        match state {
            user_interface::State::Updated {
                mouse_interaction,
                redraw_request,
                ..
            } => {
                self.mouse_interaction = mouse_interaction;
                self.redraw_request = redraw_request;
            }
            user_interface::State::Outdated => {
                self.view_changed = true;
            }
        }

        interface.draw(
            renderer,
            &theme,
            &renderer::Style {
                text_color: style.text_color,
            },
            self.cursor,
        );

        self.cache = Some(interface.into_cache());
        // Messages produced while drawing are processed by the next update.
        self.needs_redraw = !self.messages.is_empty();
    }

    /// Returns the background [`Color`] of the current theme.
    pub fn background_color(&self) -> Color {
        let theme = self.program.theme();

        self.program.style(&theme).background_color
    }

    /// Applies a widget [`Operation`] (e.g. focusing a text input).
    pub fn operate(
        &mut self,
        renderer: &mut P::Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut interface = build(
            &self.program,
            self.size,
            &mut self.cache,
            &mut self.view_changed,
            renderer,
        );

        interface.operate(renderer, operation);

        self.cache = Some(interface.into_cache());
        self.needs_redraw = true;
    }

    /// Consumes the [`Instance`] and returns the [`Program`].
    pub fn into_program(self) -> P {
        self.program
    }
}

/// Builds the [`UserInterface`] of a [`Program`].
///
/// The layout kept in the cache is reused unless the view may have changed
/// (`view_changed`) since it was computed.
fn build<'a, P: Program>(
    program: &'a P,
    size: Size,
    cache: &mut Option<user_interface::Cache>,
    view_changed: &mut bool,
    renderer: &mut P::Renderer,
) -> UserInterface<'a, P::Message, P::Theme, P::Renderer> {
    let cache = cache.take().unwrap_or_default();

    if core::mem::take(view_changed) {
        UserInterface::build(program.view(), size, cache, renderer)
    } else {
        UserInterface::rebuild(program.view(), size, cache, renderer)
    }
}
