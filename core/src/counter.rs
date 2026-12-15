//! Generate unique identifiers on targets with or without atomic CAS.
use core::sync::atomic::{AtomicUsize, Ordering};

/// A monotonic counter used to generate unique identifiers.
///
/// On targets without compare-and-swap instructions (like the ESP32-C2) it
/// falls back to a load followed by a store, which is correct as long as
/// identifiers are generated from a single execution context (i.e. not
/// concurrently from interrupt handlers).
#[derive(Debug)]
pub struct Counter(AtomicUsize);

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}

impl Counter {
    /// Creates a new [`Counter`] starting at zero.
    pub const fn new() -> Self {
        Self(AtomicUsize::new(0))
    }

    /// Returns the current value of the [`Counter`] and increments it.
    pub fn next(&self) -> usize {
        #[cfg(target_has_atomic = "ptr")]
        {
            self.0.fetch_add(1, Ordering::Relaxed)
        }

        #[cfg(not(target_has_atomic = "ptr"))]
        {
            let id = self.0.load(Ordering::Relaxed);
            self.0.store(id.wrapping_add(1), Ordering::Relaxed);
            id
        }
    }
}
