//! Small strings that avoid heap allocations.
use alloc::rc::Rc;
use alloc::string::String;

use core::borrow::Borrow;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::ops::Deref;

const INLINE_CAPACITY: usize = 22;

/// An immutable string that stores small values inline and is cheap to clone.
///
/// This is a minimal, `no_std` replacement of the `smol_str` crate. Unlike the
/// original, heap-allocated strings are reference counted with [`Rc`], so it
/// works on targets without atomic compare-and-swap instructions (like the
/// ESP32-C2).
#[derive(Clone)]
pub struct SmolStr(Repr);

#[derive(Clone)]
enum Repr {
    Inline {
        len: u8,
        buffer: [u8; INLINE_CAPACITY],
    },
    Static(&'static str),
    Heap(Rc<str>),
}

impl SmolStr {
    /// Creates a new [`SmolStr`] from the given string.
    ///
    /// Strings of 22 bytes or less are stored inline.
    pub fn new(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();

        if text.len() <= INLINE_CAPACITY {
            let mut buffer = [0; INLINE_CAPACITY];
            buffer[..text.len()].copy_from_slice(text.as_bytes());

            Self(Repr::Inline {
                len: text.len() as u8,
                buffer,
            })
        } else {
            Self(Repr::Heap(Rc::from(text)))
        }
    }

    /// Creates a new [`SmolStr`] from a `'static` string, without copying it.
    pub const fn new_static(text: &'static str) -> Self {
        Self(Repr::Static(text))
    }

    /// Returns the [`SmolStr`] as a string slice.
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Repr::Inline { len, buffer } => {
                core::str::from_utf8(&buffer[..usize::from(*len)])
                    .expect("inline SmolStr must be valid UTF-8")
            }
            Repr::Static(text) => text,
            Repr::Heap(text) => text,
        }
    }

    /// Returns `true` if the string is stored on the heap.
    pub fn is_heap_allocated(&self) -> bool {
        matches!(self.0, Repr::Heap(_))
    }
}

impl Default for SmolStr {
    fn default() -> Self {
        Self::new_static("")
    }
}

impl Deref for SmolStr {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for SmolStr {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for SmolStr {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for SmolStr {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for SmolStr {}

impl PartialEq<str> for SmolStr {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for SmolStr {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<SmolStr> for str {
    fn eq(&self, other: &SmolStr) -> bool {
        self == other.as_str()
    }
}

impl PartialEq<SmolStr> for &str {
    fn eq(&self, other: &SmolStr) -> bool {
        *self == other.as_str()
    }
}

impl PartialEq<String> for SmolStr {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialOrd for SmolStr {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SmolStr {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Hash for SmolStr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl fmt::Debug for SmolStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for SmolStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl From<&str> for SmolStr {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<&String> for SmolStr {
    fn from(text: &String) -> Self {
        Self::new(text)
    }
}

impl From<String> for SmolStr {
    fn from(text: String) -> Self {
        if text.len() <= INLINE_CAPACITY {
            Self::new(text)
        } else {
            Self(Repr::Heap(Rc::from(text)))
        }
    }
}

impl From<char> for SmolStr {
    fn from(c: char) -> Self {
        let mut buffer = [0; 4];

        Self::new(c.encode_utf8(&mut buffer))
    }
}

impl From<SmolStr> for String {
    fn from(text: SmolStr) -> Self {
        String::from(text.as_str())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for SmolStr {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for SmolStr {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;

        Ok(Self::from(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_and_heap() {
        let small = SmolStr::new("abc");
        let large = SmolStr::new("this string is way too long to be inline");

        assert!(!small.is_heap_allocated());
        assert!(large.is_heap_allocated());
        assert_eq!(small, "abc");
        assert_eq!(large.as_str(), "this string is way too long to be inline");
        assert_eq!(SmolStr::from('ç'), "ç");
        assert_eq!(SmolStr::new_static("x"), SmolStr::new("x"));
    }
}
