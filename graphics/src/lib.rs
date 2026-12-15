//! Backend-agnostic 2D geometry that renderers can implement to support the
//! `canvas` widget.
//!
//! This is a heavily reduced, `no_std` fork of `iced_graphics` 0.14. It only
//! keeps the [`geometry`] API (paths, frames, strokes, fills, gradients and
//! caching) and drops everything tied to GPU or desktop renderers
//! (compositors, layers, meshes, damage tracking, text shaping with
//! `cosmic-text`, image decoding, etc.).
//!
//! Paths are built with [`lyon_path`](geometry::path::lyon_path), which works
//! without `std`. A renderer for small displays can rasterize them by
//! flattening their curves into line segments.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/iced-rs/iced/9ab6923e943f784985e9ef9ca28b10278297225d/docs/logo.svg"
)]
#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod cache;
pub mod geometry;
pub mod gradient;

pub use cache::{Cache, Cached};
pub use gradient::Gradient;

pub use iced_core as core;
