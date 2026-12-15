//! A synchronous, renderer-agnostic runtime for iced.
//!
//! This is a heavily reduced, `no_std` fork of `iced_runtime` 0.14 meant for
//! microcontrollers like the ESP32-C2. It keeps the [`UserInterface`] (the
//! heart of every iced runtime: layout, event handling and drawing) and adds a
//! tiny synchronous driver, [`Instance`], that runs a [`Program`] from your own
//! main loop.
//!
//! Upstream concepts that need an async executor or an operating system
//! (`Task`, futures, subscriptions, windows, the system clipboard, font
//! loading...) are not part of this crate.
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
//!     // 3. Process events and messages.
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
pub mod user_interface;

pub use iced_core as core;

pub use program::{Instance, Program};
pub use user_interface::UserInterface;
