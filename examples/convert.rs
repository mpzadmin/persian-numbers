// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Converts a number to Persian words, or Persian words to a number.
//!
//! Run with `cargo run --example convert -- 1405` or
//! `cargo run --example convert -- "بیست و سوم"`.

use std::error::Error;

use persian_numbers::{Cardinal, Ordinal};

fn main() -> Result<(), Box<dyn Error>> {
    let text = std::env::args()
        .nth(1)
        .ok_or("usage: convert NUMBER or convert \"PERSIAN WORDS\"")?;

    if let Ok(value) = text.parse() {
        println!("cardinal: {}", Cardinal::new(value));
        if let Some(ordinal) = Ordinal::new(value) {
            println!("ordinal:  {ordinal}");
        }
    } else if let Ok(ordinal) = text.parse::<Ordinal>() {
        println!("ordinal:  {}", ordinal.get());
    } else {
        println!("cardinal: {}", text.parse::<Cardinal>()?.get());
    }
    Ok(())
}
