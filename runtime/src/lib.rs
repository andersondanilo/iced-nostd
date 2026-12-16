//! A synchronous, renderer-agnostic runtime for iced.
//!
//! This is a reduced, `no_std` fork of `iced_runtime` 0.14 meant for
//! microcontrollers like the ESP32-C2. It keeps the [`UserInterface`] (the
//! heart of every iced runtime: layout, event handling and drawing),
//! [`Task`]s and widget operation tasks, and adds a small driver,
//! [`Instance`], that runs a [`Program`] from your own main loop.
//!
//! There is no executor: the [`Instance`] polls the running tasks and
//! [`Subscription`]s on every update (or with your executor's waker, see
//! [`Instance::poll`]). Shared state uses `Rc`, so it runs on chips without
//! atomic compare-and-swap.
//!
//! Upstream concepts that need an operating system (windows, the system
//! clipboard, font loading...) are not part of this crate.
//!
//! # The main loop
//! A typical integration looks like this:
//!
//! ```ignore
//! let mut instance = Instance::new(App::default(), display_size);
//!
//! loop {
//!     // 1. Feed the frame clock (e.g. from `esp_hal::time::Instant`).
//!     let now = Instant::from_micros(hal_micros());
//!     iced_core::time::set_now(now);
//!
//!     // 2. Translate your input devices (touch panel, buttons, encoders...)
//!     //    into `iced_core::Event` and queue them.
//!     while let Some(event) = poll_input() {
//!         instance.queue_event(event);
//!     }
//!
//!     // 3. Process events and messages, and poll tasks and subscriptions.
//!     instance.update(&mut renderer, &mut clipboard::Null);
//!
//!     // 4. Draw only when needed.
//!     if instance.is_redraw_needed(now) {
//!         instance.redraw(now, &mut renderer, &mut clipboard::Null);
//!         renderer.flush(&mut display);
//!     }
//! }
//! ```
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/iced-rs/iced/9ab6923e943f784985e9ef9ca28b10278297225d/docs/logo.svg"
)]
#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod program;
pub mod task;
pub mod user_interface;
pub mod widget;

pub use iced_core as core;
pub use iced_futures as futures;

pub use futures::Subscription;
pub use program::{Instance, Program};
pub use task::Task;
pub use user_interface::UserInterface;

use ::core::convert::Infallible;
use ::core::fmt;
use alloc::boxed::Box;

/// An action that the iced runtime can perform.
///
/// Upstream iced has more actions (windows, clipboard, fonts, system
/// information...). This runtime drives a single viewport without an
/// operating system, so only outputs and widget operations remain.
pub enum Action<T> {
    /// Output some value.
    Output(T),

    /// Run a widget operation.
    Widget(Box<dyn core::widget::Operation>),
}

impl<T> Action<T> {
    /// Creates a new [`Action::Widget`] with the given
    /// [`widget::Operation`](core::widget::Operation).
    pub fn widget(operation: impl core::widget::Operation + 'static) -> Self {
        Self::Widget(Box::new(operation))
    }

    fn output<O>(self) -> Result<T, Action<O>> {
        match self {
            Action::Output(output) => Ok(output),
            Action::Widget(operation) => Err(Action::Widget(operation)),
        }
    }
}

impl<T> fmt::Debug for Action<T>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Output(output) => write!(f, "Action::Output({output:?})"),
            Action::Widget { .. } => write!(f, "Action::Widget"),
        }
    }
}

impl From<Infallible> for Action<Infallible> {
    fn from(never: Infallible) -> Self {
        match never {}
    }
}
