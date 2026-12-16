//! Subscriptions and stream helpers for iced, without an executor.
//!
//! This is a `no_std` take on upstream `iced_futures` for microcontrollers
//! like the ESP32-C2, which have no atomic compare-and-swap. There are no
//! executors, channels or `Arc`s here: the runtime polls the streams of
//! [`Subscription`]s itself (see `iced_runtime::Instance`), and everything
//! shared is reference counted with [`Rc`](alloc::rc::Rc).
//!
//! - [`Subscription`]: describes streams of messages to keep running, such
//!   as [`time::every`] or [`event::listen`].
//! - [`subscription::Tracker`]: starts and stops those streams as the
//!   subscription changes, and polls them.
//! - [`BoxStream`] and [`MaybeSend`]: the stream types tasks and
//!   subscriptions are made of.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/iced-rs/iced/9ab6923e943f784985e9ef9ca28b10278297225d/docs/logo.svg"
)]
#![no_std]

extern crate alloc;

pub mod event;
pub mod keyboard;
pub mod subscription;
pub mod time;

pub use futures_core::Stream;
pub use futures_util as futures;
pub use iced_core as core;
pub use subscription::Subscription;

use ::core::future::Future;
use ::core::pin::Pin;
use alloc::boxed::Box;

/// A trait that would require [`Send`] on platforms with threads.
///
/// The runtime runs everything on the thread (or core) that drives the user
/// interface, so nothing needs to be [`Send`]: every type implements it.
pub trait MaybeSend {}

impl<T: ?Sized> MaybeSend for T {}

/// A boxed, pinned [`Stream`].
pub type BoxStream<T> = Pin<Box<dyn Stream<Item = T>>>;

/// A boxed, pinned [`Future`].
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// Boxes a [`Stream`].
pub fn boxed_stream<T, S>(stream: S) -> BoxStream<T>
where
    S: Stream<Item = T> + 'static,
{
    Box::pin(stream)
}
