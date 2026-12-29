// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Every written number must be read back as the same number.

use std::ops::RangeInclusive;
use std::thread;

use persian_numbers::{Cardinal, Ordinal};

fn check(value: i64) {
    let cardinal = Cardinal::new(value);
    let text = cardinal.to_string();
    assert_eq!(text.parse(), Ok(cardinal), "{value}: {text}");

    if let Some(ordinal) = Ordinal::new(value) {
        let text = ordinal.to_string();
        assert_eq!(text.parse(), Ok(ordinal), "{value}: {text}");
    }
}

fn check_range(range: RangeInclusive<i64>) {
    let parts = 8;
    let size = (range.end() - range.start()) / parts + 1;
    thread::scope(|scope| {
        for part in 0..parts {
            let start = range.start() + part * size;
            let end = (start + size - 1).min(*range.end());
            scope.spawn(move || (start..=end).for_each(check));
        }
    });
}

#[test]
fn every_number_up_to_a_million() {
    check_range(-1_000_000..=1_000_000);
}

#[test]
fn powers_of_ten_and_limits() {
    for exponent in 0..=18 {
        let power = 10_i64.pow(exponent);
        for value in [power - 1, power, power + 1] {
            check(value);
            check(-value);
        }
    }
    for value in [i64::MIN, i64::MIN + 1, i64::MAX - 1, i64::MAX] {
        check(value);
    }
}

/// Random numbers rarely contain groups of zeros, so these are listed.
#[test]
fn groups_of_zeros() {
    const GROUPS: [i64; 6] = [0, 1, 3, 30, 100, 999];
    for index in 0..GROUPS.len().pow(6) {
        let mut value = 0;
        let mut rest = index;
        for _ in 0..6 {
            value = value * 1000 + GROUPS[rest % GROUPS.len()];
            rest /= GROUPS.len();
        }
        check(value);
        check(value + 1_000_000_000_000_000_000);
    }
}

#[test]
fn random_numbers_of_every_size() {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for index in 0..200_000 {
        // Xorshift with a fixed seed, so a failure can be repeated.
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        check(state as i64 >> (index % 63));
    }
}
