// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Whole numbers as Persian words, and Persian words as whole numbers.
//!
//! ```
//! use persian_numbers::{Cardinal, Ordinal, ParseNumberError};
//!
//! # fn main() -> Result<(), ParseNumberError> {
//! assert_eq!(Cardinal::new(1405).to_string(), "هزار و چهارصد و پنج");
//! assert_eq!("بیست و سه".parse::<Cardinal>()?.get(), 23);
//! assert_eq!("بیست و سوم".parse::<Ordinal>()?.get(), 23);
//! # Ok(())
//! # }
//! ```
//!
//! # Large numbers
//!
//! Persian sources disagree on the names above میلیارد (10^9), so this crate
//! uses none of them. It counts in milliards instead: 10^12 is "هزار میلیارد"
//! and 10^15 is "یک میلیون میلیارد".
//!
//! # Reading
//!
//! Reading accepts the text that this crate writes and these variants:
//!
//! - the Arabic letters ي, ى and ك
//! - any white space, or a half-space (U+200C), between words
//! - "یک هزار" for "هزار", and "یکصد" or "یک صد" for "صد"
//! - separated hundreds, such as "شش صد"
//! - "هیجده" for "هجده"
//!
//! Any other text returns a [`ParseNumberError`]. Nothing is guessed: "یک دو
//! سه" and "بیست سه" are errors.
//!
//! # Ordinals
//!
//! "اول" is accepted for "یکم", but only as the complete text. "بیست و اول" is
//! an error.
//!
//! Some ordinals look like fractions:
//!
//! - "یک صدم", "پنج صدم" and "یک هزارم" are errors, because they usually mean
//!   1/100, 5/100 and 1/1000. The ordinals are "صدم" or "یکصدم", "پانصدم" and
//!   "هزارم".
//! - "پنج هزارم" and "یک میلیونم" have no other ordinal form, so they are read
//!   as 5000th and 1,000,000th.
//!
//! # `no_std`
//!
//! The crate has no dependencies, does not allocate and does not need `std`.

#![no_std]
#![forbid(unsafe_code)]

mod cardinal;
mod error;
mod ordinal;
mod parse;
mod words;
mod write;

pub use cardinal::Cardinal;
pub use error::ParseNumberError;
pub use ordinal::Ordinal;

/// Compiles the README example as a documentation test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
