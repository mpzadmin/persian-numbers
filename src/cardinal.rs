// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::fmt;

use crate::write::{pad, write_cardinal};

/// A whole number that is displayed as Persian words.
///
/// ```
/// use persian_numbers::Cardinal;
///
/// assert_eq!(Cardinal::new(111).to_string(), "صد و یازده");
/// assert_eq!(Cardinal::new(-5).to_string(), "منفی پنج");
/// assert_eq!("سیصد و دو".parse::<Cardinal>()?.get(), 302);
/// # Ok::<(), persian_numbers::ParseNumberError>(())
/// ```
///
/// `Display` respects width, fill and alignment, counted in characters. It
/// ignores precision.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Cardinal(i64);

impl Cardinal {
    /// Wraps a number.
    #[must_use]
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the number.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl fmt::Display for Cardinal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pad(f, self.0, write_cardinal)
    }
}

impl From<i64> for Cardinal {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<Cardinal> for i64 {
    fn from(cardinal: Cardinal) -> Self {
        cardinal.0
    }
}
