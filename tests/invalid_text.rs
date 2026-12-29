// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Text that must be rejected, with the exact reason.

use std::thread;

use persian_numbers::ParseNumberError::{self, *};
use persian_numbers::{Cardinal, Ordinal};

/// Byte offset of the word with this index.
fn at(text: &str, index: usize) -> usize {
    let word = text
        .split([' ', '\t', '\u{200c}'])
        .filter(|word| !word.is_empty())
        .nth(index)
        .unwrap();
    word.as_ptr() as usize - text.as_ptr() as usize
}

fn unknown(text: &str, index: usize) -> ParseNumberError {
    let position = at(text, index);
    UnknownWord { position }
}

fn unexpected(text: &str, index: usize) -> ParseNumberError {
    let position = at(text, index);
    UnexpectedWord { position }
}

#[test]
fn positions_are_byte_offsets() {
    let error = "بیست و پنجاه".parse::<Cardinal>().unwrap_err();
    assert_eq!(error, UnexpectedWord { position: 12 });
    let error = "  بیست\u{200c}و foo".parse::<Cardinal>().unwrap_err();
    assert_eq!(error, UnknownWord { position: 16 });
}

#[test]
fn empty_and_incomplete() {
    for text in ["", "  ", "\u{200c}"] {
        assert_eq!(text.parse::<Cardinal>(), Err(Empty));
        assert_eq!(text.parse::<Ordinal>(), Err(Empty));
    }
    for text in ["منفی", "بیست و", "هزار و ", "یک میلیارد و"] {
        assert_eq!(text.parse::<Cardinal>(), Err(UnexpectedEnd), "{text}");
    }
    assert_eq!("بیست و".parse::<Ordinal>(), Err(UnexpectedEnd));
}

#[test]
fn words_out_of_place() {
    let texts = [
        // Missing "و"
        ("یک دو سه", 1),
        ("بیست سه", 1),
        ("هزار یک", 1),
        ("یک میلیارد پنج", 2),
        // Wrong order or repeated
        ("بیست بیست", 1),
        ("بیست و سی", 2),
        ("سه و بیست", 2),
        ("ده و یک", 2),
        ("صد و هزار", 2),
        ("هزار و میلیون", 2),
        ("هزار و دو هزار", 3),
        ("یک میلیون و یک میلیون", 4),
        ("بیست و و یک", 2),
        // Nothing to count
        ("و", 0),
        ("میلیون", 0),
        ("میلیارد", 0),
        ("منفی میلیون", 1),
        // Scales that do not combine
        ("هزار هزار", 1),
        ("هزار میلیون", 1),
        ("یک میلیون هزار", 2),
        ("یک هزار میلیارد و پانصد میلیارد", 5),
        ("یک میلیارد و پنج میلیارد", 4),
        ("یک میلیارد میلیارد میلیارد", 3),
        ("یک میلیارد میلیارد و دو میلیارد میلیارد", 6),
        // Hundreds
        ("دو صد", 1),
        ("ده صد", 1),
        ("بیست و سه صد", 3),
        ("صد و پنج صد", 3),
        ("سی صد صد", 2),
        // Zero and signs
        ("صفر و یک", 1),
        ("صفر هزار", 1),
        ("بیست و صفر", 2),
        ("منفی صفر", 1),
        ("منفی منفی یک", 1),
        ("یک منفی", 1),
    ];
    for (text, index) in texts {
        let expected = Err(unexpected(text, index));
        assert_eq!(text.parse::<Cardinal>(), expected, "{text}");
    }
}

#[test]
fn unknown_words() {
    let texts = [
        ("یک بیلیون", 1),
        ("یک تریلیون", 1),
        ("یک تریلیارد", 1),
        ("۱۲ هزار", 0),
        ("12", 0),
        ("بیستوسه", 0),
        ("سه ممیز پنج", 1),
        ("پنجم", 0),
        ("اول", 0),
        ("سی\u{200c}ام", 1),
    ];
    for (text, index) in texts {
        let expected = Err(unknown(text, index));
        assert_eq!(text.parse::<Cardinal>(), expected, "{text}");
    }
}

#[test]
fn numbers_too_large() {
    let texts = [
        "ده میلیارد میلیارد",
        "نه میلیارد میلیارد و دویست و بیست و چهار میلیون میلیارد",
        "نهصد و نود و نه میلیون میلیارد میلیارد",
    ];
    for text in texts {
        assert_eq!(text.parse::<Cardinal>(), Err(OutOfRange), "{text}");
    }
    // One more than `i64::MAX`, which only exists as a negative number.
    let smallest = Cardinal::new(i64::MIN).to_string();
    let text = smallest.strip_prefix("منفی ").unwrap();
    assert_eq!(text.parse::<Cardinal>(), Err(OutOfRange));
    assert_eq!(format!("{text}م").parse::<Ordinal>(), Err(OutOfRange));
}

#[test]
fn ordinals() {
    for text in ["پنج", "بیست و سه", "سی", "صفر", "هزار"] {
        assert_eq!(text.parse::<Ordinal>(), Err(NotOrdinal), "{text}");
    }
    let unknown_words = [
        ("سیم", 0),
        ("سهم", 0),
        ("صفرم", 0),
        ("ام", 0),
        ("م", 0),
        ("وم", 0),
        ("بیست و سهم", 2),
        ("بیست و اول", 2),
        ("سوم و یکم", 0),
        ("بیست ام", 1),
        ("سی هزار ام", 2),
    ];
    for (text, index) in unknown_words {
        let expected = Err(unknown(text, index));
        assert_eq!(text.parse::<Ordinal>(), expected, "{text}");
    }
    let misplaced_words = [
        ("منفی پنجم", 0),
        ("منفی پنج", 0),
        ("یک دوم", 1),
        ("بیست و سی ام", 2),
    ];
    for (text, index) in misplaced_words {
        let expected = Err(unexpected(text, index));
        assert_eq!(text.parse::<Ordinal>(), expected, "{text}");
    }
}

/// "یکصد" is already complete, so only "صد" can follow a separate word.
#[test]
fn complete_hundred_after_a_number() {
    let cardinals = [
        ("یک یکصد", 1),
        ("پنج یکصد", 1),
        ("سی یکصد", 1),
        ("شش يكصد", 1),
        ("پنج\u{200c}یکصد", 1),
        ("هزار و پنج یکصد", 3),
        ("پنج یکصد هزار", 1),
    ];
    for (text, index) in cardinals {
        let expected = Err(unexpected(text, index));
        assert_eq!(text.parse::<Cardinal>(), expected, "{text}");
    }
    let ordinals = [
        ("پنج یکصدم", 1),
        ("شش يكصدم", 1),
        ("پنج یکصد و یکم", 1),
        ("پنج یکصد هزارم", 1),
        ("شش يكصد و سی\u{200c}ام", 1),
    ];
    for (text, index) in ordinals {
        let expected = Err(unexpected(text, index));
        assert_eq!(text.parse::<Ordinal>(), expected, "{text}");
    }
}

/// These are fractions in ordinary text: 1/100, 5/100 and 1/1000.
#[test]
fn fractions_are_not_ordinals() {
    let texts = [
        ("یک صدم", 1),
        ("پنج صدم", 1),
        ("یک سوم", 1),
        ("یک هزارم", 1),
        ("يك\u{200c}هزارم", 1),
        ("یک میلیون و یک هزارم", 4),
    ];
    for (text, index) in texts {
        let expected = Err(unexpected(text, index));
        assert_eq!(text.parse::<Ordinal>(), expected, "{text}");
    }
}

#[test]
fn misplaced_ordinal_endings() {
    let unknown_words = [
        ("سوم هزار", 0),
        ("بیستم و سوم", 0),
        ("پنجم هزارم", 0),
        ("سی\u{200c}ام هزار", 1),
        ("سی ام و یکم", 1),
        ("سی ام ام", 1),
        ("اول هزار", 0),
        ("هزار و اول", 2),
        ("بیست \t و\u{200c}اول", 2),
    ];
    for (text, index) in unknown_words {
        let expected = Err(unknown(text, index));
        assert_eq!(text.parse::<Ordinal>(), expected, "{text}");
    }
    let misplaced_words = [
        ("ده و سوم", 2),
        ("بیست سوم", 1),
        ("هزار سوم", 1),
        ("پنج سی ام", 1),
        ("ده و سی\u{200c}ام", 2),
    ];
    for (text, index) in misplaced_words {
        let expected = Err(unexpected(text, index));
        assert_eq!(text.parse::<Ordinal>(), expected, "{text}");
    }
}

/// Tries every sequence of up to five of these words. Accepted text must be the
/// text that the crate writes, apart from the documented variants.
#[test]
fn accepted_sequences_are_real_numbers() {
    const WORDS: [&str; 15] = [
        "و",
        "منفی",
        "صفر",
        "یک",
        "دو",
        "پنج",
        "ده",
        "سی",
        "صد",
        "یکصد",
        "دویست",
        "هزار",
        "میلیون",
        "میلیارد",
        "foo",
    ];

    fn extend(text: &str, words_left: u32) {
        for word in WORDS {
            let text = if text.is_empty() {
                word.to_string()
            } else {
                format!("{text} {word}")
            };
            if let Ok(number) = text.parse::<Cardinal>() {
                assert_eq!(number.to_string(), written_form(&text), "{text}");
            }
            if let Ok(number) = format!("{text}م").parse::<Ordinal>() {
                let cardinal = Cardinal::new(number.get());
                assert_eq!(cardinal.to_string(), written_form(&text), "{text}");
            }
            if words_left > 1 {
                extend(&text, words_left - 1);
            }
        }
    }

    /// Replaces the variants that these words can form.
    fn written_form(text: &str) -> String {
        let mut words: Vec<&str> = Vec::new();
        for word in text.split(' ') {
            let previous = words.last().copied();
            let starts = words.len() < 2 || ["و", "منفی"].contains(&words[words.len() - 2]);
            let joined = match (previous, word) {
                (_, "یکصد") => {
                    words.push("صد");
                    continue;
                }
                (Some("یک"), "صد") => Some("صد"),
                (Some("پنج"), "صد") => Some("پانصد"),
                (Some("سی"), "صد") => Some("سیصد"),
                // "صد و یک هزار" is 101,000 and keeps its "یک".
                (Some("یک"), "هزار") if starts && !counts_before(&words) => Some("هزار"),
                _ => None,
            };
            if joined.is_some() {
                words.pop();
            }
            words.push(joined.unwrap_or(word));
        }
        words.join(" ")
    }

    /// Whether "یک" ends a longer count, as in "صد و یک".
    fn counts_before(words: &[&str]) -> bool {
        words.len() >= 3 && !["هزار", "میلیون", "میلیارد"].contains(&words[words.len() - 3])
    }

    thread::scope(|scope| {
        for word in WORDS {
            scope.spawn(move || extend(word, 4));
        }
    });
}

#[test]
fn error_messages() {
    let message = |text: &str| text.parse::<Ordinal>().unwrap_err().to_string();
    assert_eq!(message(""), "the text is empty");
    assert_eq!(
        message("بیست و foo"),
        "the word at byte 12 is not a number word"
    );
    assert_eq!(
        message("یک دو"),
        "the number word at byte 5 is out of place"
    );
    assert_eq!(message("بیست و"), "the number is incomplete");
    assert_eq!(message("پنج"), "the number is not an ordinal");
    assert_eq!(
        message("ده میلیارد میلیاردم"),
        "the number is outside the range of i64"
    );
}
