// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Reading words as numbers.

use core::str::FromStr;

use crate::words::{AND, HUNDREDS, MILLIARD, MILLION, MINUS, SMALL, TENS, THOUSAND};
use crate::{Cardinal, Ordinal, ParseNumberError};

/// Reads a cardinal number. The accepted forms are listed in the
/// [crate documentation](crate#reading).
impl FromStr for Cardinal {
    type Err = ParseNumberError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut number = Number::new();
        for (position, text) in split_words(text) {
            number.push(find_word(position, text)?, position)?;
        }
        number.finish().map(Self::new)
    }
}

/// Reads an ordinal number. The accepted forms are listed in the
/// [crate documentation](crate#reading).
impl FromStr for Ordinal {
    type Err = ParseNumberError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut number = Number::new();
        let mut words = split_words(text).peekable();
        let mut is_ordinal = false;
        while let Some((position, text)) = words.next() {
            // Only the last word has an ordinal ending.
            if words.peek().is_none() {
                if number.ends_with_thirty() && same(text, "ام") {
                    is_ordinal = true;
                    break;
                }
                if number.previous == Previous::Nothing && same(text, "اول") {
                    return Ok(Self::FIRST);
                }
                if let Some(word) = Word::find_ordinal(text) {
                    if number.reads_as_fraction(word) {
                        return Err(ParseNumberError::UnexpectedWord { position });
                    }
                    number.push(word, position)?;
                    is_ordinal = true;
                    break;
                }
            }
            let word = find_word(position, text)?;
            if word == Word::Minus {
                return Err(ParseNumberError::UnexpectedWord { position });
            }
            number.push(word, position)?;
        }
        let value = number.finish()?;
        if is_ordinal {
            Self::new(value).ok_or(ParseNumberError::NotOrdinal)
        } else {
            Err(ParseNumberError::NotOrdinal)
        }
    }
}

/// Splits at white space and half-spaces, and gives each word its byte offset.
fn split_words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut position = 0;
    text.split(|c: char| c.is_whitespace() || c == '\u{200c}')
        .map(move |word| {
            let start = position;
            // The separator follows the word. Its length is found from the text.
            position += word.len();
            position += text[position..].chars().next().map_or(0, char::len_utf8);
            (start, word)
        })
        .filter(|(_, word)| !word.is_empty())
}

/// Compares a word with Persian text, treating Arabic letters as Persian ones.
fn same(word: &str, persian: &str) -> bool {
    word.chars()
        .map(|c| match c {
            'ي' | 'ى' => 'ی',
            'ك' => 'ک',
            _ => c,
        })
        .eq(persian.chars())
}

fn find_word(position: usize, text: &str) -> Result<Word, ParseNumberError> {
    Word::find(text).ok_or(ParseNumberError::UnknownWord { position })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    And,
    Minus,
    /// 0 to 19.
    Small(u32),
    /// 2 to 9, for 20 to 90.
    Tens(u32),
    /// 1 to 9, for 100 to 900.
    Hundreds(u32),
    /// "صد", which can also follow a separate word, as in "پنج صد". "یکصد"
    /// cannot, so it is `Hundreds(1)`.
    PlainHundred,
    Thousand,
    Million,
    Milliard,
}

impl Word {
    fn find(text: &str) -> Option<Self> {
        let index = |words: &[&str]| {
            let index = words.iter().position(|word| same(text, word))?;
            u32::try_from(index).ok()
        };
        let other = [
            (HUNDREDS[0], Self::PlainHundred),
            (AND, Self::And),
            (MINUS, Self::Minus),
            (THOUSAND, Self::Thousand),
            (MILLION, Self::Million),
            (MILLIARD, Self::Milliard),
            ("یکصد", Self::Hundreds(1)),
            ("هیجده", Self::Small(18)),
        ];
        index(&SMALL)
            .map(Self::Small)
            .or_else(|| index(&TENS).map(|i| Self::Tens(i + 2)))
            .or_else(|| index(&HUNDREDS[1..]).map(|i| Self::Hundreds(i + 2)))
            .or_else(|| {
                let found = other.iter().find(|(word, _)| same(text, word));
                found.map(|&(_, word)| word)
            })
    }

    /// Finds the number word inside an ordinal such as "پنجم".
    fn find_ordinal(text: &str) -> Option<Self> {
        if same(text, "سوم") {
            return Some(Self::Small(3));
        }
        match Self::find(text.strip_suffix('م')?)? {
            // These have no ordinal, or do not form it with "م".
            Self::And | Self::Minus | Self::Small(0 | 3) | Self::Tens(3) => None,
            word => Some(word),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Previous {
    Nothing,
    Minus,
    Zero,
    And,
    /// A number below 1000.
    Number,
    /// "هزار" or "میلیون".
    Scale,
    Milliard,
}

/// A number that is built word by word.
///
/// Words must come in descending order. Each limit is the value that the next
/// word of its kind must stay below.
struct Number {
    previous: Previous,
    negative: bool,
    /// Complete milliards. Wide enough for any text the rules allow.
    total: i128,
    /// Millions and thousands since the last "میلیارد".
    section: u32,
    section_limit: u32,
    /// The number below 1000 that is being read.
    group: u32,
    group_limit: u32,
    has_milliards: bool,
    has_milliard_milliards: bool,
}

const MILLIARD_VALUE: u32 = 1_000_000_000;

impl Number {
    const fn new() -> Self {
        Self {
            previous: Previous::Nothing,
            negative: false,
            total: 0,
            section: 0,
            section_limit: MILLIARD_VALUE,
            group: 0,
            group_limit: 1000,
            has_milliards: false,
            has_milliard_milliards: false,
        }
    }

    fn push(&mut self, word: Word, position: usize) -> Result<(), ParseNumberError> {
        let accepted = match word {
            Word::And => self.push_and(),
            Word::Minus => self.push_minus(),
            Word::Small(0) => self.push_zero(),
            Word::Small(value) => self.push_number(value, 1),
            Word::Tens(tens) => self.push_number(tens * 10, 10),
            Word::Hundreds(hundreds) => self.push_number(hundreds * 100, 100),
            Word::PlainHundred if self.previous == Previous::Number => self.push_separate_hundred(),
            Word::PlainHundred => self.push_number(100, 100),
            Word::Thousand => self.push_scale(1000),
            Word::Million => self.push_scale(1_000_000),
            Word::Milliard => self.push_milliard(),
        };
        accepted.ok_or(ParseNumberError::UnexpectedWord { position })
    }

    fn finish(&self) -> Result<i64, ParseNumberError> {
        match self.previous {
            Previous::Nothing => return Err(ParseNumberError::Empty),
            Previous::Minus | Previous::And => return Err(ParseNumberError::UnexpectedEnd),
            _ => {}
        }
        let value = self.total + i128::from(self.section + self.group);
        let value = if self.negative { -value } else { value };
        i64::try_from(value).map_err(|_| ParseNumberError::OutOfRange)
    }

    fn ends_with_thirty(&self) -> bool {
        self.previous == Previous::Number && self.group % 100 == 30
    }

    /// Whether this word would end an ordinal that usually means a fraction.
    ///
    /// "پنج صدم" is 5/100 and "یک هزارم" is 1/1000. The ordinals of 500 and 1000
    /// are "پانصدم" and "هزارم".
    fn reads_as_fraction(&self, last: Word) -> bool {
        self.previous == Previous::Number
            && match last {
                Word::PlainHundred => true,
                Word::Thousand => self.group == 1,
                _ => false,
            }
    }

    /// Whether a new part of the number can start here.
    fn can_start_part(&self) -> bool {
        matches!(
            self.previous,
            Previous::Nothing | Previous::Minus | Previous::And
        )
    }

    fn push_and(&mut self) -> Option<()> {
        if !matches!(
            self.previous,
            Previous::Number | Previous::Scale | Previous::Milliard
        ) {
            return None;
        }
        self.previous = Previous::And;
        Some(())
    }

    fn push_minus(&mut self) -> Option<()> {
        if self.previous != Previous::Nothing {
            return None;
        }
        self.negative = true;
        self.previous = Previous::Minus;
        Some(())
    }

    fn push_zero(&mut self) -> Option<()> {
        if self.previous != Previous::Nothing {
            return None;
        }
        self.previous = Previous::Zero;
        Some(())
    }

    fn push_number(&mut self, value: u32, next_limit: u32) -> Option<()> {
        if !self.can_start_part() || value >= self.group_limit {
            return None;
        }
        self.group += value;
        self.group_limit = next_limit;
        self.previous = Previous::Number;
        Some(())
    }

    /// Reads "صد" after a separate word, as in "پنج صد".
    fn push_separate_hundred(&mut self) -> Option<()> {
        self.group = match self.group {
            // "دو صد" is not used.
            1 | 3..=9 => self.group * 100,
            // "سی صد" is "سیصد" in two pieces.
            30 => 300,
            _ => return None,
        };
        self.group_limit = 100;
        Some(())
    }

    /// Reads "هزار" or "میلیون".
    fn push_scale(&mut self, scale: u32) -> Option<()> {
        let count = if self.previous == Previous::Number {
            self.group
        } else if scale == 1000 && self.can_start_part() && self.group == 0 {
            1
        } else {
            return None;
        };
        if scale >= self.section_limit {
            return None;
        }
        self.section += count * scale;
        self.section_limit = scale;
        self.group = 0;
        self.group_limit = 1000;
        self.previous = Previous::Scale;
        Some(())
    }

    fn push_milliard(&mut self) -> Option<()> {
        match self.previous {
            Previous::Number | Previous::Scale if !self.has_milliards => {
                let count = self.section + self.group;
                self.total += i128::from(count) * i128::from(MILLIARD_VALUE);
                self.has_milliards = true;
            }
            // "میلیارد میلیارد" is 10^18 and can only come first.
            Previous::Milliard if !self.has_milliard_milliards => {
                self.total *= i128::from(MILLIARD_VALUE);
                self.has_milliards = false;
                self.has_milliard_milliards = true;
            }
            _ => return None,
        }
        self.section = 0;
        self.section_limit = MILLIARD_VALUE;
        self.group = 0;
        self.group_limit = 1000;
        self.previous = Previous::Milliard;
        Some(())
    }
}
