// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Compares cardinals below 10^12 with the `parsitext` crate, in both
//! directions.
//!
//! The two crates spell 1000 differently, so the texts are compared after
//! "یک هزار" is changed to "هزار" where it stands for one thousand.

use persian_numbers::Cardinal;

fn main() {
    let mut count = 0;
    let mut check = |value: i64| {
        let ours = Cardinal::new(value).to_string();
        let theirs = parsitext::numbers::to_words(value);
        assert_eq!(ours, one_thousand(&theirs), "{value}");
        assert_eq!(parsitext::numbers::from_words(&ours), Some(value), "{ours}");
        assert_eq!(theirs.parse(), Ok(Cardinal::new(value)), "{theirs}");
        count += 1;
    };

    (0..=1_000_000).for_each(&mut check);
    // Steps through the rest of the range without a common factor with 1000.
    (1_000_000..1_000_000_000_000)
        .step_by(1_234_567)
        .for_each(&mut check);

    println!("{count} numbers match parsitext");
}

fn one_thousand(text: &str) -> String {
    let text = text.replace("میلیون و یک هزار", "میلیون و هزار");
    let text = text.replace("میلیارد و یک هزار", "میلیارد و هزار");
    match text.strip_prefix("یک هزار") {
        Some(rest) => format!("هزار{rest}"),
        None => text,
    }
}
