//! Run an iced program from your own main loop.
use crate::core::clipboard::Clipboard;
use crate::core::mouse;
use crate::core::renderer;
use crate::core::theme;
use crate::core::time::Instant;
use crate::core::touch;
use crate::core::widget::Operation;
use crate::core::window;
use crate::core::{Color, Element, Event, Size};
use crate::user_interface::{self, UserInterface};

use alloc::vec::Vec;

/// An interactive application following The Elm Architecture.
///
/// Unlike upstream iced, updates are synchronous: there are no tasks nor
/// subscriptions. Produce messages from your own main loop (timers,
/// sensors, network...) and feed them with [`Instance::publish`].
pub trait Program {
    /// The type of messages the [`Program`] reacts to.
    type Message;

    /// The theme of the [`Program`].
    type Theme: theme::Base;

    /// The renderer used to draw the [`Program`].
    type Renderer: crate::core::Renderer;

    /// Updates the state of the [`Program`] given a message.
    fn update(&mut self, message: Self::Message);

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
/// touch input) and decides when a redraw is necessary.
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
}

impl<P: Program> Instance<P> {
    /// Creates a new [`Instance`] of the given [`Program`] filling a viewport
    /// of the given logical [`Size`].
    pub fn new(program: P, size: Size) -> Self {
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
        }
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

    /// Processes all the queued events and messages.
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
                ..
            } = self;

            let mut interface = UserInterface::build(
                program.view(),
                *size,
                cache.take().unwrap_or_default(),
                renderer,
            );

            let (state, _statuses) = interface
                .update(events, *cursor, renderer, clipboard, messages);

            *cache = Some(interface.into_cache());
            events.clear();

            match state {
                user_interface::State::Outdated => {
                    self.needs_redraw = true;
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

        if self.messages.is_empty() {
            return false;
        }

        for message in self.messages.drain(..) {
            self.program.update(message);
        }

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
    pub fn redraw(
        &mut self,
        now: Instant,
        renderer: &mut P::Renderer,
        clipboard: &mut dyn Clipboard,
    ) {
        self.redraw_request = window::RedrawRequest::Wait;
        self.queue_event(Event::Window(window::Event::RedrawRequested(now)));
        let _ = self.update(renderer, clipboard);
        self.draw(renderer);
    }

    /// Draws the [`Instance`] with the given renderer, without notifying
    /// widgets of a new frame.
    ///
    /// The renderer is reset to the viewport bounds before drawing. Use
    /// [`Instance::background_color`] to clear the display.
    pub fn draw(&mut self, renderer: &mut P::Renderer) {
        let theme = self.program.theme();
        let style = self.program.style(&theme);

        let mut interface = UserInterface::build(
            self.program.view(),
            self.size,
            self.cache.take().unwrap_or_default(),
            renderer,
        );

        interface.draw(
            renderer,
            &theme,
            &renderer::Style {
                text_color: style.text_color,
            },
            self.cursor,
        );

        self.cache = Some(interface.into_cache());
        self.needs_redraw = false;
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
        let mut interface = UserInterface::build(
            self.program.view(),
            self.size,
            self.cache.take().unwrap_or_default(),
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
