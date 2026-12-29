// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Accepted spellings other than the written one.

use persian_numbers::{Cardinal, Ordinal};

fn cardinal(text: &str) -> Option<i64> {
    text.parse().ok().map(Cardinal::get)
}

fn ordinal(text: &str) -> Option<i64> {
    text.parse().ok().map(Ordinal::get)
}

#[test]
fn arabic_letters() {
    assert_eq!(cardinal("يك"), Some(1));
    assert_eq!(cardinal("سى و يک"), Some(31));
    assert_eq!(cardinal("منفي بيست"), Some(-20));
    assert_eq!(ordinal("سي\u{200c}ام"), Some(30));
}

#[test]
fn white_space_and_half_spaces() {
    assert_eq!(cardinal("  بیست \t و\nیک "), Some(21));
    assert_eq!(cardinal("بیست\u{200c}و\u{200c}یک"), Some(21));
    assert_eq!(cardinal("یک\u{200c}هزار"), Some(1000));
    assert_eq!(cardinal("دو\u{a0}هزار"), Some(2000));
}

#[test]
fn one_before_hundred_and_thousand() {
    assert_eq!(cardinal("یکصد"), Some(100));
    assert_eq!(cardinal("یک صد و دو"), Some(102));
    assert_eq!(cardinal("یک هزار"), Some(1000));
    assert_eq!(cardinal("یک میلیون و یک هزار و یکصد"), Some(1_001_100));
    assert_eq!(cardinal("یک هزار میلیارد"), Some(1_000_000_000_000));
    assert_eq!(ordinal("یکصدم"), Some(100));
    assert_eq!(ordinal("یک هزار و یکم"), Some(1001));
    assert_eq!(ordinal("صد و یک هزارم"), Some(101_000));
    assert_eq!(ordinal("یک هزار میلیاردم"), Some(1_000_000_000_000));
}

#[test]
fn separated_hundreds() {
    let texts = [
        (300, "سی صد"),
        (300, "سه صد"),
        (400, "چهار صد"),
        (500, "پنج\u{200c}صد"),
        (600, "شش صد"),
        (700, "هفت صد"),
        (800, "هشت صد"),
        (900, "نه صد"),
        (1650, "هزار و شش صد و پنجاه"),
        (500_000, "پنج صد هزار"),
    ];
    for (value, text) in texts {
        assert_eq!(cardinal(text), Some(value), "{text}");
    }
    assert_eq!(ordinal("پنج صد و یکم"), Some(501));
}

#[test]
fn eighteen() {
    assert_eq!(cardinal("هیجده"), Some(18));
    assert_eq!(ordinal("صد و هیجدهم"), Some(118));
}

#[test]
fn first_and_thirtieth() {
    assert_eq!(ordinal("اول"), Some(1));
    assert_eq!(ordinal(" اول "), Some(1));
    assert_eq!(ordinal("سی ام"), Some(30));
    assert_eq!(ordinal("صد و سی ام"), Some(130));
}
