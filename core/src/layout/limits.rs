#![allow(clippy::manual_clamp)]
use crate::float;
use crate::{Length, Size};

/// A set of size constraints for layouting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    min: Size,
    max: Size,
    compression: Size<bool>,
}

impl Limits {
    /// No limits
    pub const NONE: Limits = Limits {
        min: Size::ZERO,
        max: Size::INFINITE,
        compression: Size::new(false, false),
    };

    /// Creates new [`Limits`] with the given minimum and maximum [`Size`].
    pub const fn new(min: Size, max: Size) -> Limits {
        Limits::with_compression(min, max, Size::new(false, false))
    }

    /// Creates new [`Limits`] with the given minimun and maximum [`Size`], and
    /// whether fluid lengths should be compressed to intrinsic dimensions.
    pub const fn with_compression(
        min: Size,
        max: Size,
        compress: Size<bool>,
    ) -> Self {
        Limits {
            min,
            max,
            compression: compress,
        }
    }

    /// Returns the minimum [`Size`] of the [`Limits`].
    pub fn min(&self) -> Size {
        self.min
    }

    /// Returns the maximum [`Size`] of the [`Limits`].
    pub fn max(&self) -> Size {
        self.max
    }

    /// Returns the compression of the [`Limits`].
    pub fn compression(&self) -> Size<bool> {
        self.compression
    }

    /// Applies a width constraint to the current [`Limits`].
    pub fn width(mut self, width: impl Into<Length>) -> Limits {
        match width.into() {
            Length::Shrink => {
                self.compression.width = true;
            }
            Length::Fixed(amount) => {
                let new_width = float::max(
                    float::min(amount, self.max.width),
                    self.min.width,
                );

                self.min.width = new_width;
                self.max.width = new_width;
                self.compression.width = false;
            }
            Length::Fill | Length::FillPortion(_) => {}
        }

        self
    }

    /// Applies a height constraint to the current [`Limits`].
    pub fn height(mut self, height: impl Into<Length>) -> Limits {
        match height.into() {
            Length::Shrink => {
                self.compression.height = true;
            }
            Length::Fixed(amount) => {
                let new_height = float::max(
                    float::min(amount, self.max.height),
                    self.min.height,
                );

                self.min.height = new_height;
                self.max.height = new_height;
                self.compression.height = false;
            }
            Length::Fill | Length::FillPortion(_) => {}
        }

        self
    }

    /// Applies a minimum width constraint to the current [`Limits`].
    pub fn min_width(mut self, min_width: f32) -> Limits {
        self.min.width =
            float::min(float::max(self.min.width, min_width), self.max.width);

        self
    }

    /// Applies a maximum width constraint to the current [`Limits`].
    pub fn max_width(mut self, max_width: f32) -> Limits {
        self.max.width =
            float::max(float::min(self.max.width, max_width), self.min.width);

        self
    }

    /// Applies a minimum height constraint to the current [`Limits`].
    pub fn min_height(mut self, min_height: f32) -> Limits {
        self.min.height = float::min(
            float::max(self.min.height, min_height),
            self.max.height,
        );

        self
    }

    /// Applies a maximum height constraint to the current [`Limits`].
    pub fn max_height(mut self, max_height: f32) -> Limits {
        self.max.height = float::max(
            float::min(self.max.height, max_height),
            self.min.height,
        );

        self
    }

    /// Shrinks the current [`Limits`] by the given [`Size`].
    pub fn shrink(&self, size: impl Into<Size>) -> Limits {
        let size = size.into();

        let min = Size::new(
            float::max(float::sub(self.min.width, size.width), 0.0),
            float::max(float::sub(self.min.height, size.height), 0.0),
        );

        let max = Size::new(
            float::max(float::sub(self.max.width, size.width), 0.0),
            float::max(float::sub(self.max.height, size.height), 0.0),
        );

        Limits {
            min,
            max,
            compression: self.compression,
        }
    }

    /// Removes the minimum [`Size`] constraint for the current [`Limits`].
    pub fn loose(&self) -> Limits {
        Limits {
            min: Size::ZERO,
            max: self.max,
            compression: self.compression,
        }
    }

    /// Computes the resulting [`Size`] that fits the [`Limits`] given
    /// some width and height requirements and the intrinsic size of
    /// some content.
    pub fn resolve(
        &self,
        width: impl Into<Length>,
        height: impl Into<Length>,
        intrinsic_size: Size,
    ) -> Size {
        let width = match width.into() {
            Length::Fill | Length::FillPortion(_)
                if !self.compression.width =>
            {
                self.max.width
            }
            Length::Fixed(amount) => {
                float::max(float::min(amount, self.max.width), self.min.width)
            }
            _ => float::max(
                float::min(intrinsic_size.width, self.max.width),
                self.min.width,
            ),
        };

        let height = match height.into() {
            Length::Fill | Length::FillPortion(_)
                if !self.compression.height =>
            {
                self.max.height
            }
            Length::Fixed(amount) => {
                float::max(float::min(amount, self.max.height), self.min.height)
            }
            _ => float::max(
                float::min(intrinsic_size.height, self.max.height),
                self.min.height,
            ),
        };

        Size::new(width, height)
    }
}
