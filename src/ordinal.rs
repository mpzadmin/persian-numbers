// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::fmt;

use crate::write::{pad, write_ordinal};

/// A position, from 1 upwards, that is displayed as a Persian ordinal.
///
/// ```
/// use persian_numbers::Ordinal;
///
/// let third = Ordinal::new(3).expect("3 is positive");
/// assert_eq!(third.to_string(), "سوم");
/// assert_eq!("بیست و یکم".parse::<Ordinal>()?.get(), 21);
/// assert_eq!(Ordinal::new(0), None);
/// # Ok::<(), persian_numbers::ParseNumberError>(())
/// ```
///
/// The ordinal of 30 is written with a half-space (U+200C): "سی‌ام".
///
/// Reading follows the [crate rules](crate#ordinals), which also cover text that
/// looks like a fraction.
///
/// `Display` respects width, fill and alignment, counted in characters. It
/// ignores precision.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Ordinal(i64);

impl Ordinal {
    pub(crate) const FIRST: Self = Self(1);

    /// Creates an ordinal, or returns `None` for zero and negative numbers.
    #[must_use]
    pub const fn new(value: i64) -> Option<Self> {
        if value > 0 { Some(Self(value)) } else { None }
    }

    /// Returns the position, which is at least 1.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl fmt::Display for Ordinal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pad(f, self.0, write_ordinal)
    }
}

impl From<Ordinal> for i64 {
    fn from(ordinal: Ordinal) -> Self {
        ordinal.0
    }
}
