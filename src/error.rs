// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::error::Error;
use core::fmt;

/// The reason a text could not be read as a number.
///
/// Each `position` is the zero-based UTF-8 byte offset of the word in the
/// original text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ParseNumberError {
    /// The text has no words.
    Empty,
    /// The word is not a number word.
    UnknownWord {
        /// Where the word starts.
        position: usize,
    },
    /// The word is a number word, but it cannot stand here.
    UnexpectedWord {
        /// Where the word starts.
        position: usize,
    },
    /// The text ends where another word is needed.
    UnexpectedEnd,
    /// The text is a cardinal number, but an ordinal is needed.
    NotOrdinal,
    /// The number does not fit in an `i64`.
    OutOfRange,
}

impl fmt::Display for ParseNumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the text is empty"),
            Self::UnknownWord { position } => {
                write!(f, "the word at byte {position} is not a number word")
            }
            Self::UnexpectedWord { position } => {
                write!(f, "the number word at byte {position} is out of place")
            }
            Self::UnexpectedEnd => f.write_str("the number is incomplete"),
            Self::NotOrdinal => f.write_str("the number is not an ordinal"),
            Self::OutOfRange => f.write_str("the number is outside the range of i64"),
        }
    }
}

impl Error for ParseNumberError {}
